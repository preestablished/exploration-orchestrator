//! Scripted duplicate verdicts over a real fake-backed runner.

#[path = "support/loop_fixture.rs"]
mod loop_fixture;
mod support;

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use loop_fixture::{MalformedResponse, ScriptedScorer, Verdict};
use orch_checkpoint::ExperimentState;
use orch_clients::{
    observatory::{EventEnvelope, PayloadValue},
    snapshot_store::{GetMetadataRequest, GetNodeRequest, MetadataKey, SnapshotStoreClient},
};
use orch_core::types::{NodeId, OnGoal, PruneAction};
use orch_fakes::grid::GridWorld;
use orch_sched::ports::SyncAdapter;
use orch_server::experiment::{
    CrashPoint, CrashPolicy, ExperimentRunner, RunOutcome, RunnerConfig,
};
use support::{config_hash, runner_config, sources, FakeWorld, SharedSink, EXPERIMENT_ID};

fn fixture_config(k: u32, batches: u64) -> RunnerConfig {
    let mut cfg = runner_config(0x5EED);
    cfg.config.burst.k_per_expansion = k;
    cfg.config.budgets.max_expansions = batches;
    cfg.config.on_goal = OnGoal::Continue;
    cfg.config.selection.max_visits_per_node = 1;
    cfg.config.checkpoint.every_commits = u32::MAX;
    cfg.config.checkpoint.every_seconds = u32::MAX;
    cfg.config_hash = config_hash(&cfg.config);
    cfg
}

async fn run_fixture(
    world: &FakeWorld,
    cfg: RunnerConfig,
    script: &[(&'static str, Verdict)],
    malformed: Option<MalformedResponse>,
    sink: SharedSink,
    crash: Option<Box<dyn CrashPolicy>>,
) -> orch_clients::ClientResult<RunOutcome> {
    let scorer = SyncAdapter::new(ScriptedScorer {
        inner: world.scorer.service().lock().await.clone(),
        script: script.iter().copied().collect(),
        malformed,
        reject_rebin: false,
    });
    let mut sources = sources();
    sources.synth_config_yaml = String::from_utf8(sources.synth_config_yaml)
        .unwrap()
        .replace(EXPERIMENT_ID, &cfg.experiment_id)
        .into_bytes();
    let outcome = match ExperimentRunner::start(
        cfg,
        sources,
        world.hypervisor.clone(),
        scorer.clone(),
        world.store.clone(),
        world.synth.clone(),
        sink,
        crash,
    )
    .await
    {
        Ok((runner, _, _)) => runner.run().await,
        Err(error) => Err(error),
    };
    *world.scorer.service().lock().await = scorer.service().lock().await.inner.clone();
    outcome
}

fn projections(sink: &SharedSink) -> Vec<EventEnvelope> {
    sink.0
        .lock()
        .unwrap()
        .events()
        .iter()
        .filter(|e| e.event_type == "duplicate-transition")
        .cloned()
        .collect()
}

fn assert_projection(
    event: &EventEnvelope,
    experiment: &str,
    seq: u64,
    job: u64,
    parent: u64,
    matched: Option<u64>,
    hash: u8,
) {
    let mut expected = std::collections::BTreeMap::from([
        (
            "experiment_id".to_owned(),
            PayloadValue::Text(experiment.to_owned()),
        ),
        (
            "parent_node_id".to_owned(),
            PayloadValue::Text(parent.to_string()),
        ),
        ("batch_seq".to_owned(), PayloadValue::U64(seq)),
        ("job_idx".to_owned(), PayloadValue::U64(job)),
        (
            "state_hash".to_owned(),
            PayloadValue::Text(format!("{hash:02x}").repeat(32)),
        ),
    ]);
    if let Some(matched) = matched {
        expected.insert(
            "matched_node_id".to_owned(),
            PayloadValue::Text(matched.to_string()),
        );
    }
    assert_eq!(event.payload, expected);
}

#[tokio::test(start_paused = true)]
async fn matched_self_loop_projects_before_legacy_prune() {
    let world = FakeWorld::new(GridWorld::three_room());
    let sink = SharedSink::default();
    let outcome = run_fixture(
        &world,
        fixture_config(1, 1),
        &[
            ("0", Verdict::keep(1, 0.0)),
            ("b0-j0", Verdict::duplicate(1)),
        ],
        None,
        sink.clone(),
        None,
    )
    .await
    .unwrap();
    assert_eq!(outcome.expansions, 1);
    assert_eq!(outcome.nodes, 1);
    let events = projections(&sink);
    assert_eq!(events.len(), 1);
    assert_projection(&events[0], EXPERIMENT_ID, 0, 0, 0, Some(0), 1);
    let sink = sink.0.lock().unwrap();
    let expected = sink
        .events()
        .iter()
        .find(|event| event.event_type == "node-pruned")
        .unwrap();
    assert!(events[0].seq < expected.seq);
    assert_eq!(events[0].ts_logical, expected.ts_logical);
}

#[tokio::test(start_paused = true)]
async fn prune_drop_is_distinct_from_unresolved_sibling_duplicate() {
    let world = FakeWorld::new(GridWorld::three_room());
    let sink = SharedSink::default();
    let mut cfg = fixture_config(2, 1);
    cfg.config.prune_action = PruneAction::Drop;
    cfg.config_hash = config_hash(&cfg.config);
    let outcome = run_fixture(
        &world,
        cfg,
        &[
            ("0", Verdict::keep(1, 0.0)),
            (
                "b0-j0",
                Verdict {
                    prune: true,
                    ..Verdict::keep(2, 2.0)
                },
            ),
            ("b0-j1", Verdict::keep(2, 2.0)),
        ],
        None,
        sink.clone(),
        None,
    )
    .await
    .unwrap();
    assert_eq!(outcome.nodes, 1);
    let events = projections(&sink);
    assert_eq!(events.len(), 1);
    assert_projection(&events[0], EXPERIMENT_ID, 0, 1, 0, None, 2);
}

struct CrashOnce {
    point: CrashPoint,
    remaining: usize,
    fired: Arc<AtomicBool>,
}

impl CrashPolicy for CrashOnce {
    fn should_crash(&mut self, point: CrashPoint) -> bool {
        if point != self.point || self.remaining == 0 {
            return false;
        }
        self.remaining -= 1;
        if self.remaining == 0 {
            self.fired.store(true, Ordering::Relaxed);
            return true;
        }
        false
    }
}

#[tokio::test(start_paused = true)]
async fn identical_initial_format_marker_survives_retry() {
    let world = FakeWorld::new(GridWorld::three_room());
    let cfg = fixture_config(1, 1);
    let script = [
        ("0", Verdict::keep(1, 0.0)),
        ("b0-j0", Verdict::duplicate(1)),
    ];
    let fired = Arc::new(AtomicBool::new(false));
    let crash = CrashOnce {
        point: CrashPoint::BeforeCheckpointArchive,
        remaining: 1,
        fired: fired.clone(),
    };
    assert!(run_fixture(
        &world,
        cfg.clone(),
        &script,
        None,
        SharedSink::default(),
        Some(Box::new(crash))
    )
    .await
    .is_err());
    assert!(fired.load(Ordering::Relaxed));
    let marker = GetMetadataRequest {
        key: MetadataKey::transition_format(EXPERIMENT_ID),
    };
    let before = world
        .store
        .service()
        .lock()
        .await
        .get_metadata(marker.clone())
        .unwrap();
    world.hypervisor.service().lock().await.reclaim_session();
    let result = run_fixture(&world, cfg, &script, None, SharedSink::default(), None)
        .await
        .unwrap();
    assert_eq!(result.expansions, 1);
    assert_eq!(
        world
            .store
            .service()
            .lock()
            .await
            .get_metadata(marker)
            .unwrap(),
        before
    );
}

#[tokio::test(start_paused = true)]
async fn malformed_score_responses_fail_before_batch_writes() {
    for (malformed, replay) in [
        (MalformedResponse::Short, false),
        (MalformedResponse::Reordered, false),
        (MalformedResponse::Short, true),
        (MalformedResponse::Reordered, true),
    ] {
        let world = FakeWorld::new(GridWorld::three_room());
        let sink = SharedSink::default();
        let cfg = fixture_config(2, 1);
        let script = [
            ("0", Verdict::keep(1, 0.0)),
            ("b0-j0", Verdict::duplicate(1)),
            ("b0-j1", Verdict::keep(2, 2.0)),
        ];
        if replay {
            let fired = Arc::new(AtomicBool::new(false));
            let crash = CrashOnce {
                point: CrashPoint::AfterWalWrite,
                remaining: 1,
                fired: fired.clone(),
            };
            assert!(run_fixture(
                &world,
                cfg.clone(),
                &script,
                None,
                SharedSink::default(),
                Some(Box::new(crash))
            )
            .await
            .is_err());
            assert!(fired.load(Ordering::Relaxed));
            world.hypervisor.service().lock().await.reclaim_session();
        }
        let outcome = run_fixture(
            &world,
            cfg.clone(),
            &script,
            Some(malformed),
            sink.clone(),
            None,
        )
        .await
        .unwrap();
        assert_eq!(outcome.state, ExperimentState::Failed);
        assert!(outcome
            .failure_reason
            .unwrap()
            .starts_with("runtime-error: ScoreBatch"));
        assert_eq!(outcome.expansions, 0);
        assert_eq!(outcome.nodes, 1);
        let store = world.store.service();
        let store = store.lock().await;
        let root = store
            .get_node(GetNodeRequest {
                experiment_id: EXPERIMENT_ID.into(),
                node_id: NodeId::ROOT,
            })
            .unwrap()
            .node;
        assert_eq!((root.visit_count, root.expand_count), (0, 0));
        assert!(store
            .get_metadata(GetMetadataRequest {
                key: MetadataKey::transition_batch(EXPERIMENT_ID, 0)
            })
            .is_err());
        let checkpoint = store
            .get_metadata(GetMetadataRequest {
                key: MetadataKey::checkpoint(EXPERIMENT_ID),
            })
            .unwrap();
        let checkpoint =
            orch_checkpoint::decode_checkpoint(&checkpoint.value, EXPERIMENT_ID, &cfg.config_hash)
                .unwrap();
        assert_eq!(checkpoint.status, ExperimentState::Failed);
        assert_eq!(
            Some(checkpoint.scorer_archive_seq),
            world
                .scorer
                .service()
                .lock()
                .await
                .archive_seq(EXPERIMENT_ID)
        );
        assert!(projections(&sink).is_empty());
        assert!(
            !sink.0.lock().unwrap().events().iter().any(|event| matches!(
                event.event_type.as_str(),
                "node-pruned" | "node-added" | "batch-completed"
            ))
        );
    }
}

mod fault_store {
    use std::sync::Mutex;

    use orch_clients::{snapshot_store::*, ClientError, ClientErrorKind, ClientResult};
    use orch_fakes::snapshot_store::InMemorySnapshotStore;

    #[derive(Clone, Copy)]
    pub enum Failure {
        BeforePut(usize),
        AfterPut { nth: usize, fail_confirmation: bool },
    }

    pub struct FaultStore {
        pub inner: InMemorySnapshotStore,
        pub target: MetadataKey,
        pub failure: Failure,
        puts: usize,
        pub faults: Mutex<usize>,
    }

    impl FaultStore {
        pub fn new(target: MetadataKey, failure: Failure) -> Self {
            Self {
                inner: InMemorySnapshotStore::new(),
                target,
                failure,
                puts: 0,
                faults: Mutex::new(0),
            }
        }

        fn unavailable<T>(&self) -> ClientResult<T> {
            *self.faults.lock().unwrap() += 1;
            Err(ClientError::new(
                ClientErrorKind::Unavailable,
                "scripted transition metadata outage",
            ))
        }
    }

    macro_rules! forward {
        ($method:ident, $receiver:ty, $request:ty, $response:ty) => {
            fn $method(self: $receiver, request: $request) -> ClientResult<$response> {
                self.inner.$method(request)
            }
        };
    }

    impl SnapshotStoreClient for FaultStore {
        forward!(
            create_node,
            &mut Self,
            CreateNodeRequest,
            CreateNodeResponse
        );
        forward!(
            update_nodes,
            &mut Self,
            UpdateNodesRequest,
            UpdateNodesResponse
        );
        forward!(get_node, &Self, GetNodeRequest, GetNodeResponse);
        forward!(get_children, &Self, GetChildrenRequest, GetChildrenResponse);
        forward!(get_path, &Self, GetPathRequest, GetPathResponse);
        forward!(query_nodes, &Self, QueryNodesRequest, QueryNodesResponse);
        forward!(
            delete_metadata,
            &mut Self,
            DeleteMetadataRequest,
            DeleteMetadataResponse
        );
        forward!(
            prune_subtree,
            &mut Self,
            PruneSubtreeRequest,
            PruneSubtreeResponse
        );

        fn put_metadata(
            &mut self,
            request: PutMetadataRequest,
        ) -> ClientResult<PutMetadataResponse> {
            if request.key != self.target {
                return self.inner.put_metadata(request);
            }
            self.puts += 1;
            match self.failure {
                Failure::BeforePut(nth) if self.puts == nth => self.unavailable(),
                Failure::AfterPut { nth, .. } if self.puts == nth => {
                    self.inner.put_metadata(request)?;
                    self.unavailable()
                }
                _ => self.inner.put_metadata(request),
            }
        }

        fn get_metadata(&self, request: GetMetadataRequest) -> ClientResult<GetMetadataResponse> {
            if request.key == self.target
                && matches!(self.failure,
                Failure::AfterPut { nth, fail_confirmation: true } if self.puts == nth)
            {
                return self.unavailable();
            }
            self.inner.get_metadata(request)
        }
    }
}

#[tokio::test(start_paused = true)]
async fn transition_write_outages_preserve_failure_checkpoints_and_confirmed_events() {
    use fault_store::{Failure, FaultStore};
    let key = MetadataKey::transition_batch(EXPERIMENT_ID, 0);
    for (failure, expected_faults, success, stored, events) in [
        (Failure::BeforePut(1), 1, false, false, 0),
        (Failure::BeforePut(2), 1, false, true, 1),
        (
            Failure::AfterPut {
                nth: 1,
                fail_confirmation: false,
            },
            1,
            true,
            true,
            1,
        ),
        (
            Failure::AfterPut {
                nth: 1,
                fail_confirmation: true,
            },
            2,
            false,
            true,
            0,
        ),
        (
            Failure::AfterPut {
                nth: 2,
                fail_confirmation: true,
            },
            2,
            false,
            true,
            1,
        ),
    ] {
        let world = FakeWorld::new(GridWorld::three_room());
        let store = SyncAdapter::new(FaultStore::new(key.clone(), failure));
        let sink = SharedSink::default();
        let mut cfg = fixture_config(1, 1);
        cfg.config.scheduling.retry_max = 0;
        cfg.config_hash = config_hash(&cfg.config);
        let scorer = SyncAdapter::new(ScriptedScorer {
            inner: world.scorer.service().lock().await.clone(),
            script: [
                ("0", Verdict::keep(1, 0.0)),
                ("b0-j0", Verdict::duplicate(1)),
            ]
            .into(),
            malformed: None,
            reject_rebin: false,
        });
        let (runner, _, _) = ExperimentRunner::start(
            cfg.clone(),
            sources(),
            world.hypervisor.clone(),
            scorer,
            store.clone(),
            world.synth.clone(),
            sink.clone(),
            None,
        )
        .await
        .unwrap();
        let outcome = runner.run().await.unwrap();
        let store = store.service();
        let store = store.lock().await;
        assert_eq!(*store.faults.lock().unwrap(), expected_faults);
        assert_eq!(outcome.expansions, u64::from(success));
        if success {
            assert_eq!(outcome.state, ExperimentState::BudgetExhausted);
        } else {
            assert_eq!(outcome.state, ExperimentState::Failed);
            assert!(outcome
                .failure_reason
                .unwrap()
                .starts_with("transition-log-write-failed:"));
        }
        let checkpoint = store
            .inner
            .get_metadata(GetMetadataRequest {
                key: MetadataKey::checkpoint(EXPERIMENT_ID),
            })
            .unwrap();
        let actual =
            orch_checkpoint::decode_checkpoint(&checkpoint.value, EXPERIMENT_ID, &cfg.config_hash)
                .unwrap();
        assert_eq!(actual.status, outcome.state);
        assert_eq!(
            store
                .inner
                .get_metadata(GetMetadataRequest { key: key.clone() })
                .is_ok(),
            stored
        );
        assert_eq!(projections(&sink).len(), events);
    }
}

#[tokio::test(start_paused = true)]
async fn crashed_batch_reprojects_using_new_envelope_attribution() {
    for point in [
        CrashPoint::MidBatchCommit,
        CrashPoint::AfterCommitBeforeCheckpoint,
    ] {
        let world = FakeWorld::new(GridWorld::three_room());
        let mut cfg = fixture_config(2, 1);
        let script = [
            ("0", Verdict::keep(1, 0.0)),
            ("b0-j0", Verdict::duplicate(1)),
            (
                "b0-j1",
                Verdict {
                    prune: true,
                    ..Verdict::keep(2, 0.0)
                },
            ),
        ];
        let fired = Arc::new(AtomicBool::new(false));
        let crash = CrashOnce {
            point,
            remaining: 1,
            fired: fired.clone(),
        };
        let live = SharedSink::default();
        assert!(run_fixture(
            &world,
            cfg.clone(),
            &script,
            None,
            live.clone(),
            Some(Box::new(crash))
        )
        .await
        .is_err());
        assert!(fired.load(Ordering::Relaxed));
        let observed = projections(&live);
        assert_eq!(observed.len(), 1);
        assert_projection(&observed[0], EXPERIMENT_ID, 0, 0, 0, Some(0), 1);

        world.hypervisor.service().lock().await.reclaim_session();
        cfg.run_id = "resumed-run".into();
        cfg.producer_id = "resumed-producer".into();
        let replay = SharedSink::default();
        run_fixture(&world, cfg, &script, None, replay.clone(), None)
            .await
            .unwrap();
        let replay = projections(&replay);
        assert_eq!(replay.len(), 1);
        assert_eq!(replay[0].payload, observed[0].payload);
        assert_ne!(replay[0].run_id, observed[0].run_id);
        assert_ne!(replay[0].producer_id, observed[0].producer_id);
    }
}

#[tokio::test(start_paused = true)]
async fn shared_run_id_does_not_alias_experiments() {
    for experiment in [EXPERIMENT_ID, "synthetic-other"] {
        let world = FakeWorld::new(GridWorld::three_room());
        let mut cfg = fixture_config(1, 1);
        cfg.experiment_id = experiment.into();
        let sink = SharedSink::default();
        run_fixture(
            &world,
            cfg,
            &[
                ("0", Verdict::keep(1, 0.0)),
                ("b0-j0", Verdict::duplicate(1)),
            ],
            None,
            sink.clone(),
            None,
        )
        .await
        .unwrap();
        let events = projections(&sink);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].run_id, EXPERIMENT_ID);
        assert_projection(&events[0], experiment, 0, 0, 0, Some(0), 1);
    }
}

#[tokio::test(start_paused = true)]
async fn rebin_failure_checkpoints_after_duplicate_batch_completion() {
    let world = FakeWorld::new(GridWorld::three_room());
    let sink = SharedSink::default();
    let mut cfg = fixture_config(1, 5);
    cfg.config.plateau.window_n = 1;
    cfg.config.selection.max_visits_per_node = 256;
    cfg.config_hash = config_hash(&cfg.config);
    let scorer = SyncAdapter::new(ScriptedScorer {
        inner: world.scorer.service().lock().await.clone(),
        script: [
            ("0", Verdict::keep(1, 0.0)),
            ("b0-j0", Verdict::duplicate(1)),
            ("b1-j0", Verdict::duplicate(1)),
            ("b2-j0", Verdict::duplicate(1)),
            ("b3-j0", Verdict::duplicate(1)),
            ("b4-j0", Verdict::duplicate(1)),
        ]
        .into(),
        malformed: None,
        reject_rebin: true,
    });
    let (runner, _, _) = ExperimentRunner::start(
        cfg.clone(),
        sources(),
        world.hypervisor.clone(),
        scorer,
        world.store.clone(),
        world.synth.clone(),
        sink.clone(),
        None,
    )
    .await
    .unwrap();
    let outcome = runner.run().await.unwrap();
    assert_eq!(outcome.state, ExperimentState::Failed);
    assert_eq!(outcome.expansions, 4);
    assert!(outcome
        .failure_reason
        .unwrap()
        .contains("scripted rebin failure"));
    assert_eq!(projections(&sink).len(), 4);
    let store = world.store.service();
    let store = store.lock().await;
    let row = store
        .get_metadata(GetMetadataRequest {
            key: MetadataKey::checkpoint(EXPERIMENT_ID),
        })
        .unwrap();
    let checkpoint =
        orch_checkpoint::decode_checkpoint(&row.value, EXPERIMENT_ID, &cfg.config_hash).unwrap();
    assert_eq!(checkpoint.status, ExperimentState::Failed);
    assert_eq!(checkpoint.batch_seq, 4);
}
