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
use orch_core::types::{NodeId, OnGoal, PruneAction, StateHash};
use orch_fakes::grid::GridWorld;
use orch_sched::ports::SyncAdapter;
use orch_server::experiment::{
    CrashPoint, CrashPolicy, ExperimentRunner, RunOutcome, RunnerConfig,
};
use orch_server::loop_analysis::{
    analyze, load_graph, EdgeEvidence, GraphInput, GraphObservation, ObservationCounts, WitnessHop,
};
use support::{config_hash, runner_config, sources, FakeWorld, SharedSink, EXPERIMENT_ID};

async fn graph(world: &FakeWorld, cfg: &RunnerConfig, bound: Option<u64>) -> GraphInput {
    let store = world.store.service();
    let store = store.lock().await;
    let input = load_graph(&*store, &cfg.experiment_id, &cfg.config_hash, bound).unwrap();
    let exported = orch_server::graph_export::export_graph(
        &*store,
        &cfg.experiment_id,
        &cfg.config_hash,
        bound,
    )
    .unwrap();
    let decoded = orch_server::graph_schema::ExplorationGraphV1::parse(&exported.bytes().unwrap())
        .unwrap()
        .to_graph_input()
        .unwrap();
    assert_eq!(input, decoded);
    assert_eq!(analyze(&input), analyze(&decoded));
    input
}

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
    let mut scorer = scripted_scorer(world, script.iter().copied()).await;
    scorer.malformed = malformed;
    run_scripted(world, cfg, world.store.clone(), scorer, sink, crash).await
}

async fn scripted_scorer(
    world: &FakeWorld,
    script: impl IntoIterator<Item = (&'static str, Verdict)>,
) -> ScriptedScorer {
    ScriptedScorer {
        inner: world.scorer.service().lock().await.clone(),
        script: script.into_iter().collect(),
        malformed: None,
        reject_rebin: false,
    }
}

async fn run_scripted<S: SnapshotStoreClient + Send + 'static>(
    world: &FakeWorld,
    cfg: RunnerConfig,
    store: SyncAdapter<S>,
    scorer: ScriptedScorer,
    sink: SharedSink,
    crash: Option<Box<dyn CrashPolicy>>,
) -> orch_clients::ClientResult<RunOutcome> {
    let scorer = SyncAdapter::new(scorer);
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
        store,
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
    let cfg = fixture_config(1, 1);
    let outcome = run_fixture(
        &world,
        cfg.clone(),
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
    let graph = graph(&world, &cfg, None).await;
    assert_eq!(
        graph.observations,
        [GraphObservation {
            batch_seq: 0,
            job_idx: 0,
            parent: NodeId::ROOT,
            matched: Some(NodeId::ROOT),
            state_hash: StateHash::new([1; 32]),
            saw_unresolved: false,
        }]
    );
    let report = analyze(&graph);
    assert_eq!(report.cyclic_sccs[0].members, [StateHash::new([1; 32])]);
    assert_eq!(report.attractor_candidates, report.cyclic_sccs);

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
        cfg.clone(),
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
    let graph = graph(&world, &cfg, None).await;
    assert_eq!(
        graph.observations,
        [GraphObservation {
            batch_seq: 0,
            job_idx: 1,
            parent: NodeId::ROOT,
            matched: None,
            state_hash: StateHash::new([2; 32]),
            saw_unresolved: true,
        }]
    );
    let report = analyze(&graph);
    assert_eq!(report.counts.currently_unresolved_keys, 1);
    assert!(report.terminal_sccs[0].has_unresolved_outgoing);
}

struct CrashOnce {
    point: CrashPoint,
    hits_until_crash: usize,
    fired: Arc<AtomicBool>,
}

impl CrashPolicy for CrashOnce {
    fn should_crash(&mut self, point: CrashPoint) -> bool {
        if point != self.point || self.hits_until_crash == 0 {
            return false;
        }
        self.hits_until_crash -= 1;
        if self.hits_until_crash == 0 {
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
        hits_until_crash: 1,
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
    assert_eq!(
        world
            .store
            .service()
            .lock()
            .await
            .get_metadata(GetMetadataRequest {
                key: MetadataKey::checkpoint(EXPERIMENT_ID),
            })
            .unwrap_err()
            .kind(),
        orch_clients::ClientErrorKind::NotFound,
    );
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
                hits_until_crash: 1,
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
        let persisted = load_graph(&*store, EXPERIMENT_ID, &cfg.config_hash, None).unwrap();
        assert_eq!(persisted.nodes.len(), 1);
        assert_eq!(persisted.nodes[0].node_id, NodeId::ROOT);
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
    use orch_core::types::NodeId;
    use orch_fakes::snapshot_store::InMemorySnapshotStore;

    #[derive(Clone, Copy)]
    pub enum Failure {
        BeforePut(usize),
        ChildCreateUnavailable,
        BeforeNodeUpdate(NodeId),
        ConflictingChildCreate { same_snapshot: bool },
        AfterPut { nth: usize, fail_confirmation: bool },
    }

    pub struct FaultStore {
        pub inner: InMemorySnapshotStore,
        target: Option<MetadataKey>,
        pub failure: Failure,
        pub puts: usize,
        pub faults: Mutex<usize>,
    }

    impl FaultStore {
        pub fn new(failure: Failure) -> Self {
            Self {
                inner: InMemorySnapshotStore::new(),
                target: None,
                failure,
                puts: 0,
                faults: Mutex::new(0),
            }
        }

        pub fn with_metadata_fault(target: MetadataKey, failure: Failure) -> Self {
            Self {
                target: Some(target),
                ..Self::new(failure)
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
        fn create_node(&mut self, request: CreateNodeRequest) -> ClientResult<CreateNodeResponse> {
            if !request.node_id.is_root() && matches!(self.failure, Failure::ChildCreateUnavailable)
            {
                return Err(ClientError::new(
                    ClientErrorKind::Unavailable,
                    "scripted child create outage",
                ));
            }
            if let Failure::ConflictingChildCreate { same_snapshot } = self.failure {
                if !request.node_id.is_root() {
                    let mut conflicting = request.clone();
                    let mut attrs = orch_driver::node_attrs::decode_node_attrs(&request.attrs)?;
                    attrs.synth.state_hash = orch_core::types::StateHash::new([3; 32]);
                    conflicting.attrs = orch_driver::node_attrs::encode_node_attrs(&attrs)?;
                    if !same_snapshot {
                        conflicting.snapshot_ref = orch_core::types::SnapshotRef::new([3; 32]);
                    }
                    self.inner.create_node(conflicting)?;
                }
            }
            self.inner.create_node(request)
        }
        fn update_nodes(
            &mut self,
            request: UpdateNodesRequest,
        ) -> ClientResult<UpdateNodesResponse> {
            if let Failure::BeforeNodeUpdate(node_id) = self.failure {
                if request
                    .updates
                    .iter()
                    .any(|update| update.node_id == node_id)
                {
                    return Err(ClientError::new(
                        ClientErrorKind::Unavailable,
                        "scripted node update outage",
                    ));
                }
            }
            self.inner.update_nodes(request)
        }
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
            if self.target.as_ref() != Some(&request.key) {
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
            if self.target.as_ref() == Some(&request.key)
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
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Capture {
        Missing,
        Unsealed,
        Sealed,
    }
    let key = MetadataKey::transition_batch(EXPERIMENT_ID, 0);
    struct Case {
        failure: Failure,
        retry_max: u32,
        expected_faults: usize,
        expected_puts: usize,
        success: bool,
        capture: Capture,
        observations: usize,
        events: usize,
    }
    for Case {
        failure,
        retry_max,
        expected_faults,
        expected_puts,
        success,
        capture,
        observations,
        events,
    } in [
        Case {
            failure: Failure::BeforePut(1),
            retry_max: 0,
            expected_faults: 1,
            expected_puts: 1,
            success: false,
            capture: Capture::Missing,
            observations: 0,
            events: 0,
        },
        Case {
            failure: Failure::BeforePut(2),
            retry_max: 0,
            expected_faults: 1,
            expected_puts: 2,
            success: false,
            capture: Capture::Unsealed,
            observations: 0,
            events: 0,
        },
        Case {
            failure: Failure::BeforePut(3),
            retry_max: 0,
            expected_faults: 1,
            expected_puts: 3,
            success: false,
            capture: Capture::Unsealed,
            observations: 1,
            events: 1,
        },
        Case {
            failure: Failure::AfterPut {
                nth: 1,
                fail_confirmation: true,
            },
            retry_max: 0,
            expected_faults: 2,
            expected_puts: 1,
            success: false,
            capture: Capture::Unsealed,
            observations: 0,
            events: 0,
        },
        Case {
            failure: Failure::AfterPut {
                nth: 1,
                fail_confirmation: false,
            },
            retry_max: 1,
            expected_faults: 1,
            expected_puts: 3,
            success: true,
            capture: Capture::Sealed,
            observations: 1,
            events: 1,
        },
        Case {
            failure: Failure::AfterPut {
                nth: 1,
                fail_confirmation: false,
            },
            retry_max: 0,
            expected_faults: 1,
            expected_puts: 3,
            success: true,
            capture: Capture::Sealed,
            observations: 1,
            events: 1,
        },
        Case {
            failure: Failure::AfterPut {
                nth: 2,
                fail_confirmation: false,
            },
            retry_max: 0,
            expected_faults: 1,
            expected_puts: 3,
            success: true,
            capture: Capture::Sealed,
            observations: 1,
            events: 1,
        },
        Case {
            failure: Failure::AfterPut {
                nth: 2,
                fail_confirmation: false,
            },
            retry_max: 1,
            expected_faults: 1,
            expected_puts: 3,
            success: true,
            capture: Capture::Sealed,
            observations: 1,
            events: 1,
        },
        Case {
            failure: Failure::AfterPut {
                nth: 3,
                fail_confirmation: false,
            },
            retry_max: 0,
            expected_faults: 1,
            expected_puts: 3,
            success: true,
            capture: Capture::Sealed,
            observations: 1,
            events: 1,
        },
        Case {
            failure: Failure::AfterPut {
                nth: 2,
                fail_confirmation: true,
            },
            retry_max: 0,
            expected_faults: 2,
            expected_puts: 2,
            success: false,
            capture: Capture::Unsealed,
            observations: 1,
            events: 0,
        },
        Case {
            failure: Failure::AfterPut {
                nth: 3,
                fail_confirmation: true,
            },
            retry_max: 0,
            expected_faults: 2,
            expected_puts: 3,
            success: false,
            capture: Capture::Sealed,
            observations: 1,
            events: 1,
        },
    ] {
        let world = FakeWorld::new(GridWorld::three_room());
        let store = SyncAdapter::new(FaultStore::with_metadata_fault(key.clone(), failure));
        let sink = SharedSink::default();
        let mut cfg = fixture_config(1, 1);
        cfg.config.scheduling.retry_max = retry_max;
        cfg.config_hash = config_hash(&cfg.config);
        let scorer = scripted_scorer(
            &world,
            [
                ("0", Verdict::keep(1, 0.0)),
                ("b0-j0", Verdict::duplicate(1)),
            ],
        )
        .await;
        let outcome = run_scripted(
            &world,
            cfg.clone(),
            store.clone(),
            scorer,
            sink.clone(),
            None,
        )
        .await
        .unwrap();
        let store = store.service();
        let store = store.lock().await;
        assert_eq!(*store.faults.lock().unwrap(), expected_faults);
        assert_eq!(store.puts, expected_puts);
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
        let signal = actual.loop_signal.restore().unwrap();
        if success {
            assert_eq!(signal.prefix(), 1);
        } else {
            assert_eq!(signal.prefix(), 0);
            assert_eq!(
                signal.unavailable(),
                Some(orch_core::loop_signal::Unavailable::TerminalPartial)
            );
        }
        let captured = load_graph(&store.inner, EXPERIMENT_ID, &cfg.config_hash, Some(1)).unwrap();
        let exported = orch_server::graph_export::export_graph(
            &store.inner,
            EXPERIMENT_ID,
            &cfg.config_hash,
            Some(1),
        )
        .unwrap();
        let decoded =
            orch_server::graph_schema::ExplorationGraphV1::parse(&exported.bytes().unwrap())
                .unwrap()
                .to_graph_input()
                .unwrap();
        assert_eq!(decoded, captured);
        assert_eq!(analyze(&decoded), analyze(&captured));
        let (missing, unsealed, sealed_count) = match capture {
            Capture::Missing => (vec![0], vec![], 0),
            Capture::Unsealed => (vec![], vec![0], 0),
            Capture::Sealed => (vec![], vec![], 1),
        };
        assert_eq!(captured.coverage.missing_batches, missing);
        assert_eq!(captured.coverage.unsealed_batches, unsealed);
        assert_eq!(captured.coverage.sealed_batch_count, sealed_count);
        assert_eq!(captured.observations.len(), observations);
        if observations != 0 {
            assert_eq!(
                captured.observations,
                [GraphObservation {
                    batch_seq: 0,
                    job_idx: 0,
                    parent: NodeId::ROOT,
                    matched: Some(NodeId::ROOT),
                    state_hash: StateHash::new([1; 32]),
                    saw_unresolved: false,
                }]
            );
        } else {
            assert!(captured.observations.is_empty());
        }
        assert_eq!(projections(&sink).len(), events);
    }
}

#[tokio::test(start_paused = true)]
async fn lost_checkpoint_ack_preserves_applied_loop_state_and_ownership() {
    use fault_store::{Failure, FaultStore};

    let world = FakeWorld::new(GridWorld::three_room());
    let key = MetadataKey::checkpoint(EXPERIMENT_ID);
    let store = SyncAdapter::new(FaultStore::with_metadata_fault(
        key.clone(),
        Failure::AfterPut {
            nth: 2,
            fail_confirmation: false,
        },
    ));
    let mut cfg = fixture_config(6, 4);
    cfg.config.selection.max_visits_per_node = 64;
    cfg.config.checkpoint.every_commits = 3;
    cfg.config.scheduling.retry_max = 1;
    cfg.config_hash = config_hash(&cfg.config);
    let mut script = vec![("0", Verdict::keep(1, 0.0))];
    for seq in 0..4 {
        for slot in 0..6 {
            let name: &'static str = Box::leak(format!("b{seq}-j{slot}").into_boxed_str());
            script.push((name, Verdict::duplicate(1)));
        }
    }
    let live = SharedSink::default();
    let first = run_scripted(
        &world,
        cfg.clone(),
        store.clone(),
        scripted_scorer(&world, script.clone()).await,
        live.clone(),
        None,
    )
    .await
    .unwrap();
    assert_eq!(first.state, ExperimentState::Failed);
    assert!(first
        .failure_reason
        .unwrap()
        .starts_with(orch_server::experiment::REASON_CAS_OWNERSHIP_LOST));
    let durable = store.service();
    {
        let durable = durable.lock().await;
        assert_eq!(durable.puts, 3, "initial, lost ack, CAS retry");
        assert_eq!(*durable.faults.lock().unwrap(), 1);
        let row = durable.get_metadata(GetMetadataRequest { key }).unwrap();
        let checkpoint =
            orch_checkpoint::decode_checkpoint(&row.value, EXPERIMENT_ID, &cfg.config_hash)
                .unwrap();
        assert_eq!(checkpoint.batch_seq, 3);
        assert_eq!(checkpoint.plateau.level, 1);
        assert_eq!(
            checkpoint
                .loop_signal
                .restore()
                .unwrap()
                .confirmed()
                .penalty_count,
            3
        );
    }
    assert_eq!(
        live.0
            .lock()
            .unwrap()
            .events_of_type("loop-stall-detected")
            .len(),
        1
    );
    world.hypervisor.service().lock().await.reclaim_session();
    let replay = SharedSink::default();
    let result = run_scripted(
        &world,
        cfg.clone(),
        store.clone(),
        scripted_scorer(&world, script).await,
        replay.clone(),
        None,
    )
    .await
    .unwrap();
    assert_eq!(result.state, ExperimentState::BudgetExhausted);
    assert_eq!(result.expansions, 4);
    let durable = store.service();
    let durable = durable.lock().await;
    let row = durable
        .get_metadata(GetMetadataRequest {
            key: MetadataKey::checkpoint(EXPERIMENT_ID),
        })
        .unwrap();
    let checkpoint =
        orch_checkpoint::decode_checkpoint(&row.value, EXPERIMENT_ID, &cfg.config_hash).unwrap();
    assert_eq!(checkpoint.plateau.level, 1);
    let signal = checkpoint.loop_signal.restore().unwrap();
    assert_eq!(signal.prefix(), 4);
    assert_eq!(signal.confirmed().penalty_count, 4);
    assert!(signal.epoch_spent());

    let replay = replay.0.lock().unwrap();
    assert_eq!(replay.events_of_type("batch-completed").len(), 1);
    assert!(replay.events_of_type("loop-stall-detected").is_empty());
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
            hits_until_crash: 1,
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

        let prefix = graph(&world, &cfg, None).await;
        assert_eq!(prefix.coverage.checkpoint_end_exclusive, 0);
        assert!(prefix.observations.is_empty());
        let tail = graph(&world, &cfg, Some(1)).await;
        assert_eq!(tail.observations.len(), 1);
        match point {
            CrashPoint::MidBatchCommit => assert_eq!(tail.coverage.unsealed_batches, [0]),
            _ => assert_eq!(tail.coverage.sealed_batch_count, 1),
        }
        world.hypervisor.service().lock().await.reclaim_session();
        cfg.run_id = "resumed-run".into();
        cfg.producer_id = "resumed-producer".into();
        let replay = SharedSink::default();
        run_fixture(&world, cfg.clone(), &script, None, replay.clone(), None)
            .await
            .unwrap();
        let recovered = graph(&world, &cfg, None).await;
        assert_eq!(recovered.observations, tail.observations);
        assert_eq!(recovered.coverage.sealed_batch_count, 1);
        assert!(recovered.coverage.unsealed_batches.is_empty());
        assert_eq!(
            world
                .store
                .service()
                .lock()
                .await
                .get_metadata(GetMetadataRequest {
                    key: MetadataKey::wal(EXPERIMENT_ID, 0),
                })
                .unwrap_err()
                .kind(),
            orch_clients::ClientErrorKind::NotFound
        );
        let replay = projections(&replay);
        assert_eq!(replay.len(), 1);
        assert_eq!(replay[0].payload, observed[0].payload);
        assert_ne!(replay[0].run_id, observed[0].run_id);
        assert_ne!(replay[0].producer_id, observed[0].producer_id);
    }
}

#[tokio::test(start_paused = true)]
async fn shared_run_id_does_not_alias_experiments() {
    let world = FakeWorld::new(GridWorld::three_room());
    for (experiment, hash) in [(EXPERIMENT_ID, 1), ("synthetic-other", 2)] {
        let mut cfg = fixture_config(1, 1);
        cfg.experiment_id = experiment.into();
        let sink = SharedSink::default();
        run_fixture(
            &world,
            cfg.clone(),
            &[
                ("0", Verdict::keep(hash, 0.0)),
                ("b0-j0", Verdict::duplicate(hash)),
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
        assert_projection(&events[0], experiment, 0, 0, 0, Some(0), hash);
    }
    for (experiment, hash) in [(EXPERIMENT_ID, 1), ("synthetic-other", 2)] {
        let mut cfg = fixture_config(1, 1);
        cfg.experiment_id = experiment.into();
        let input = graph(&world, &cfg, None).await;
        assert_eq!(
            input.observations,
            [GraphObservation {
                batch_seq: 0,
                job_idx: 0,
                parent: NodeId::ROOT,
                matched: Some(NodeId::ROOT),
                state_hash: StateHash::new([hash; 32]),
                saw_unresolved: false,
            }]
        );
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
    let mut scorer = scripted_scorer(
        &world,
        [
            ("0", Verdict::keep(1, 0.0)),
            ("b0-j0", Verdict::duplicate(1)),
            ("b1-j0", Verdict::duplicate(1)),
            ("b2-j0", Verdict::duplicate(1)),
            ("b3-j0", Verdict::duplicate(1)),
            ("b4-j0", Verdict::duplicate(1)),
        ],
    )
    .await;
    scorer.reject_rebin = true;
    let outcome = run_scripted(
        &world,
        cfg.clone(),
        world.store.clone(),
        scorer,
        sink.clone(),
        None,
    )
    .await
    .unwrap();
    assert_eq!(outcome.state, ExperimentState::Failed);
    assert_eq!(outcome.expansions, 4);
    assert!(outcome
        .failure_reason
        .unwrap()
        .contains("scripted rebin failure"));
    assert_eq!(projections(&sink).len(), 4);
    let graph = graph(&world, &cfg, None).await;
    assert_eq!(graph.coverage.sealed_batch_count, 4);
    assert_eq!(graph.observations.len(), 4);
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
    assert_eq!(checkpoint.feature_map_version, 1);
    assert_eq!(
        checkpoint.loop_signal.clone().restore().unwrap().prefix(),
        4
    );
    drop(store);
    world.hypervisor.service().lock().await.reclaim_session();

    for reject_rebin in [true, false] {
        if !reject_rebin {
            // The grid fake hashes the artifact reference, so represent an
            // older loaded map hash explicitly to exercise the mismatch.
            let mut checkpoint = checkpoint.clone();
            checkpoint.feature_map_hash[0] ^= 1;
            let service = world.store.service();
            service
                .lock()
                .await
                .put_metadata(orch_clients::snapshot_store::PutMetadataRequest {
                    key: MetadataKey::checkpoint(EXPERIMENT_ID),
                    value: orch_checkpoint::encode_checkpoint(&checkpoint).unwrap(),
                    expected_generation:
                        orch_clients::snapshot_store::MetadataExpectation::Generation(
                            row.generation,
                        ),
                })
                .unwrap();
        }
        let metadata = || async {
            let service = world.store.service();
            let row = service
                .lock()
                .await
                .get_metadata(GetMetadataRequest {
                    key: MetadataKey::checkpoint(EXPERIMENT_ID),
                })
                .unwrap();
            row
        };
        let before = metadata().await;
        let mut scorer = scripted_scorer(&world, []).await;
        scorer.reject_rebin = reject_rebin;
        let error = run_scripted(
            &world,
            cfg.clone(),
            world.store.clone(),
            scorer,
            SharedSink::default(),
            None,
        )
        .await
        .unwrap_err();
        assert_eq!(metadata().await, before);
        if reject_rebin {
            assert!(error.message().contains("scripted rebin failure"));
        } else {
            assert_eq!(
                error.kind(),
                orch_clients::ClientErrorKind::FailedPrecondition
            );
            assert!(error
                .message()
                .contains("feature map hash does not match the checkpoint"));
        }
    }
}

#[tokio::test(start_paused = true)]
async fn ancestor_return_reports_a_two_state_cycle() {
    let world = FakeWorld::new(GridWorld::three_room());
    let cfg = fixture_config(1, 2);
    let sink = SharedSink::default();
    let outcome = run_fixture(
        &world,
        cfg.clone(),
        &[
            ("0", Verdict::keep(1, 0.0)),
            ("b0-j0", Verdict::keep(2, 10.0)),
            ("b1-j0", Verdict::duplicate(1)),
        ],
        None,
        sink.clone(),
        None,
    )
    .await
    .unwrap();
    assert_eq!((outcome.expansions, outcome.nodes), (2, 2));

    let input = graph(&world, &cfg, None).await;
    let a = StateHash::new([1; 32]);
    let b = StateHash::new([2; 32]);
    assert_eq!(input.nodes[1].parent, Some(NodeId::ROOT));
    assert_eq!(input.nodes[1].state_hash, b);
    assert_eq!(
        input.observations,
        [GraphObservation {
            batch_seq: 1,
            job_idx: 0,
            parent: NodeId::new(1),
            matched: Some(NodeId::ROOT),
            state_hash: a,
            saw_unresolved: false,
        }]
    );
    assert!(input.coverage.missing_batches.is_empty());
    assert!(input.coverage.unsealed_batches.is_empty());
    assert_eq!(input.coverage.sealed_batch_count, 2);
    assert_eq!(input.coverage.checkpoint_end_exclusive, 2);
    assert!(input.coverage.unknown_tail);
    let events = projections(&sink);
    assert_eq!(events.len(), 1);
    assert_projection(&events[0], EXPERIMENT_ID, 1, 0, 1, Some(0), 1);

    let report = analyze(&input);
    assert_eq!(report.cyclic_sccs.len(), 1);
    assert_eq!(report.cyclic_sccs[0].members, [a, b]);
    assert_eq!(report.vertices[0].nodes[0].node_id, NodeId::ROOT);
    assert_eq!(report.vertices[1].nodes[0].node_id, NodeId::new(1));
    assert_eq!(
        report.cyclic_sccs[0].witness.as_deref().unwrap(),
        [
            WitnessHop {
                from: a,
                to: b,
                evidence: EdgeEvidence::Tree {
                    parent: NodeId::ROOT,
                    child: NodeId::new(1)
                }
            },
            WitnessHop {
                from: b,
                to: a,
                evidence: EdgeEvidence::Duplicate {
                    batch_seq: 1,
                    job_idx: 0
                }
            },
        ]
    );
    assert_eq!(report.terminal_sccs, report.cyclic_sccs);
    assert_eq!(report.attractor_candidates, report.cyclic_sccs);
    assert!(report.attractor_candidates[0].coverage_incomplete);
    assert_eq!(
        report.counts,
        ObservationCounts {
            unique_job_keys: 1,
            resolved_keys: 1,
            currently_unresolved_keys: 0,
            ever_unresolved_keys: 0,
            distinct_traversal_arcs: 2,
        }
    );
    println!("{report:#?}");
}

#[tokio::test(start_paused = true)]
async fn cross_branch_duplicate_has_no_return_cycle() {
    let world = FakeWorld::new(GridWorld::three_room());
    let mut cfg = fixture_config(2, 2);
    cfg.config.prune_action = PruneAction::Drop;
    cfg.config_hash = config_hash(&cfg.config);
    let sink = SharedSink::default();
    let outcome = run_fixture(
        &world,
        cfg.clone(),
        &[
            ("0", Verdict::keep(1, 0.0)),
            ("b0-j0", Verdict::keep(2, 100.0)),
            ("b0-j1", Verdict::keep(3, 0.0)),
            ("b1-j0", Verdict::duplicate(3)),
            (
                "b1-j1",
                Verdict {
                    prune: true,
                    ..Verdict::keep(4, 0.0)
                },
            ),
        ],
        None,
        sink.clone(),
        None,
    )
    .await
    .unwrap();
    assert_eq!((outcome.expansions, outcome.nodes), (2, 3));
    let input = graph(&world, &cfg, None).await;
    assert_eq!(
        input.observations,
        [GraphObservation {
            batch_seq: 1,
            job_idx: 0,
            parent: NodeId::new(1),
            matched: Some(NodeId::new(2)),
            state_hash: StateHash::new([3; 32]),
            saw_unresolved: false,
        }]
    );
    let events = projections(&sink);
    assert_eq!(events.len(), 1);
    assert_projection(&events[0], EXPERIMENT_ID, 1, 0, 1, Some(2), 3);
    let report = analyze(&input);
    assert!(report.cyclic_sccs.is_empty());
    assert_eq!(report.terminal_sccs.len(), 1);
    assert_eq!(report.terminal_sccs[0].members, [StateHash::new([3; 32])]);
    assert_eq!(report.counts.distinct_traversal_arcs, 3);
}

#[tokio::test(start_paused = true)]
async fn post_checkpoint_return_is_only_visible_with_an_explicit_tail_bound() {
    let world = FakeWorld::new(GridWorld::three_room());
    let mut cfg = fixture_config(1, 2);
    cfg.config.checkpoint.every_commits = 1;
    cfg.config_hash = config_hash(&cfg.config);
    let fired = Arc::new(AtomicBool::new(false));
    let crash = CrashOnce {
        point: CrashPoint::AfterCommitBeforeCheckpoint,
        hits_until_crash: 2,
        fired: fired.clone(),
    };
    let script = [
        ("0", Verdict::keep(1, 0.0)),
        ("b0-j0", Verdict::keep(2, 10.0)),
        ("b1-j0", Verdict::duplicate(1)),
    ];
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

    let prefix = graph(&world, &cfg, None).await;
    assert_eq!(prefix.coverage.checkpoint_end_exclusive, 1);
    assert_eq!(prefix.coverage.sealed_batch_count, 1);
    assert!(prefix.observations.is_empty());
    let report = analyze(&prefix);
    assert!(report.cyclic_sccs.is_empty());
    assert!(report.terminal_sccs[0].coverage_incomplete);

    let tail = graph(&world, &cfg, Some(2)).await;
    assert_eq!(tail.coverage.sealed_batch_count, 2);
    assert_eq!(tail.observations.len(), 1);
    assert_eq!(
        analyze(&tail).attractor_candidates[0].members,
        [StateHash::new([1; 32]), StateHash::new([2; 32])]
    );
}

#[tokio::test(start_paused = true)]
async fn deterministic_replay_keeps_the_staged_unmatched_sibling() {
    let world = FakeWorld::new(GridWorld::three_room());
    let mut cfg = fixture_config(2, 2);
    cfg.config.prune_action = PruneAction::Drop;
    cfg.config.selection.max_visits_per_node = 256;
    cfg.config_hash = config_hash(&cfg.config);
    let pruned = Verdict {
        prune: true,
        ..Verdict::keep(2, 0.0)
    };
    let script = [
        ("0", Verdict::keep(1, 0.0)),
        ("b0-j0", pruned),
        ("b0-j1", Verdict::keep(2, 10.0)),
        ("b1-j0", Verdict::keep(2, 10.0)),
        ("b1-j1", pruned),
    ];
    let fired = Arc::new(AtomicBool::new(false));
    let crash = CrashOnce {
        point: CrashPoint::AfterCommitBeforeCheckpoint,
        hits_until_crash: 2,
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
    let before = graph(&world, &cfg, Some(2)).await;
    assert_eq!(before.observations.len(), 1);
    assert_eq!(before.observations[0].matched, None);
    assert!(before.observations[0].saw_unresolved);
    let observed = projections(&live);
    assert_eq!(observed.len(), 1);
    assert_projection(&observed[0], EXPERIMENT_ID, 0, 1, 0, None, 2);

    world.hypervisor.service().lock().await.reclaim_session();
    let replay = SharedSink::default();
    let outcome = run_fixture(&world, cfg.clone(), &script, None, replay.clone(), None)
        .await
        .unwrap();
    assert_eq!(outcome.nodes, 2);
    let after = graph(&world, &cfg, None).await;
    assert_eq!(after.observations, before.observations);
    let events = projections(&replay);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].payload, observed[0].payload);
    let report = analyze(&after);
    assert_eq!(
        report.counts,
        ObservationCounts {
            unique_job_keys: 1,
            resolved_keys: 0,
            currently_unresolved_keys: 1,
            ever_unresolved_keys: 1,
            distinct_traversal_arcs: 1,
        }
    );
}

#[tokio::test(start_paused = true)]
async fn failed_duplicate_capture_checkpoints_only_the_durable_child_prefix() {
    use fault_store::{Failure, FaultStore};

    for (verdicts, child_persisted) in [
        ([Verdict::duplicate(1), Verdict::keep(2, 10.0)], false),
        ([Verdict::keep(2, 10.0), Verdict::duplicate(1)], true),
    ] {
        let world = FakeWorld::new(GridWorld::three_room());
        let store = SyncAdapter::new(FaultStore::with_metadata_fault(
            MetadataKey::transition_batch(EXPERIMENT_ID, 0),
            Failure::BeforePut(2),
        ));
        let mut cfg = fixture_config(2, 1);
        cfg.config.scheduling.retry_max = 0;
        cfg.config_hash = config_hash(&cfg.config);
        let scorer = scripted_scorer(
            &world,
            [
                ("0", Verdict::keep(1, 0.0)),
                ("b0-j0", verdicts[0]),
                ("b0-j1", verdicts[1]),
            ],
        )
        .await;
        let outcome = run_scripted(
            &world,
            cfg.clone(),
            store.clone(),
            scorer,
            SharedSink::default(),
            None,
        )
        .await
        .unwrap();
        assert_eq!(outcome.state, ExperimentState::Failed);
        let store = store.service();
        let store = store.lock().await;
        let row = store
            .inner
            .get_metadata(GetMetadataRequest {
                key: MetadataKey::checkpoint(EXPERIMENT_ID),
            })
            .unwrap();
        let checkpoint =
            orch_checkpoint::decode_checkpoint(&row.value, EXPERIMENT_ID, &cfg.config_hash)
                .unwrap();
        let input = load_graph(&store.inner, EXPERIMENT_ID, &cfg.config_hash, None).unwrap();
        assert_eq!(input.nodes.len(), 1 + usize::from(child_persisted));
        let mut expected_seen: Vec<_> = input
            .nodes
            .iter()
            .map(|node| (node.state_hash, node.node_id))
            .collect();
        expected_seen.sort_unstable();
        assert_eq!(checkpoint.seen, expected_seen);
        assert_eq!(
            checkpoint
                .cell_mirror
                .iter()
                .map(|(_, count)| *count)
                .sum::<u32>(),
            1 + u32::from(child_persisted),
            "an unconfirmed duplicate must not affect checkpoint selection state"
        );
        assert!(checkpoint
            .frontier
            .iter()
            .all(|entry| input.nodes.iter().any(|node| node.node_id == entry.node)));
        let scorer = world.scorer.service();
        let scorer = scorer.lock().await;
        let (_, _, archived, _, _) = scorer.archive_parts(EXPERIMENT_ID).unwrap();
        assert_eq!(archived.contains(&StateHash::new([2; 32])), child_persisted);
    }
}

#[tokio::test(start_paused = true)]
async fn unverified_child_creates_retain_the_last_safe_checkpoint() {
    use fault_store::{Failure, FaultStore};

    for (failure, retained_child) in [
        (
            Failure::ConflictingChildCreate {
                same_snapshot: false,
            },
            true,
        ),
        (
            Failure::ConflictingChildCreate {
                same_snapshot: true,
            },
            true,
        ),
        (Failure::ChildCreateUnavailable, false),
    ] {
        let world = FakeWorld::new(GridWorld::three_room());
        let store = SyncAdapter::new(FaultStore::new(failure));
        let cfg = fixture_config(2, 1);
        let sink = SharedSink::default();
        let scorer = SyncAdapter::new(ScriptedScorer {
            inner: world.scorer.service().lock().await.clone(),
            script: [
                ("0", Verdict::keep(1, 0.0)),
                ("b0-j0", Verdict::keep(2, 10.0)),
                ("b0-j1", Verdict::duplicate(2)),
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
        let checkpoint_key = GetMetadataRequest {
            key: MetadataKey::checkpoint(EXPERIMENT_ID),
        };
        let safe_checkpoint = store
            .service()
            .lock()
            .await
            .inner
            .get_metadata(checkpoint_key.clone())
            .unwrap();
        let outcome = runner.run().await.unwrap();
        assert_eq!(outcome.state, ExperimentState::Failed);
        let reason = outcome.failure_reason.unwrap();
        let expected = if retained_child {
            "stored identity differs for child 1"
        } else {
            "scripted child create outage"
        };
        assert!(reason.contains(expected), "{reason}");
        assert!(projections(&sink).is_empty());
        let store = store.service();
        let store = store.lock().await;
        assert_eq!(
            store.inner.get_metadata(checkpoint_key).unwrap(),
            safe_checkpoint
        );
        assert_eq!(outcome.nodes, 1);
        let input = load_graph(&store.inner, EXPERIMENT_ID, &cfg.config_hash, Some(1)).unwrap();
        assert_eq!(input.nodes.len(), 1 + usize::from(retained_child));
        if retained_child {
            assert_eq!(input.nodes[1].state_hash, StateHash::new([3; 32]));
        }
        assert!(store
            .inner
            .get_metadata(GetMetadataRequest {
                key: MetadataKey::wal(EXPERIMENT_ID, 0),
            })
            .is_ok());
        assert_eq!(input.coverage.checkpoint_end_exclusive, 0);
        assert!(input.coverage.missing_batches.is_empty());
        assert_eq!(input.coverage.unsealed_batches, [0]);
        assert!(input.observations.is_empty());
    }
}

#[tokio::test(start_paused = true)]
async fn failed_node_updates_checkpoint_the_confirmed_scorer_prefix() {
    use fault_store::{Failure, FaultStore};

    for node_id in [NodeId::ROOT, NodeId::new(1)] {
        let world = FakeWorld::new(GridWorld::three_room());
        let store = SyncAdapter::new(FaultStore::new(Failure::BeforeNodeUpdate(node_id)));
        let mut cfg = fixture_config(2, 1);
        cfg.config.scheduling.retry_max = 0;
        cfg.config_hash = config_hash(&cfg.config);
        let scorer = scripted_scorer(
            &world,
            [
                ("0", Verdict::keep(1, 0.0)),
                ("b0-j0", Verdict::keep(2, 10.0)),
                ("b0-j1", Verdict::duplicate(2)),
            ],
        )
        .await;
        let outcome = run_scripted(
            &world,
            cfg.clone(),
            store.clone(),
            scorer,
            SharedSink::default(),
            None,
        )
        .await
        .unwrap();
        assert_eq!(outcome.state, ExperimentState::Failed);
        assert!(outcome
            .failure_reason
            .unwrap()
            .contains("scripted node update outage"));
        let store = store.service();
        let store = store.lock().await;
        let row = store
            .inner
            .get_metadata(GetMetadataRequest {
                key: MetadataKey::checkpoint(EXPERIMENT_ID),
            })
            .unwrap();
        let checkpoint =
            orch_checkpoint::decode_checkpoint(&row.value, EXPERIMENT_ID, &cfg.config_hash)
                .unwrap();
        let graph = load_graph(&store.inner, EXPERIMENT_ID, &cfg.config_hash, None).unwrap();
        assert_eq!(checkpoint.status, ExperimentState::Failed);
        assert_eq!(graph.nodes.len(), 2);
        assert_eq!(graph.observations[0].matched, Some(NodeId::new(1)));
        let scorer = world.scorer.service();
        let scorer = scorer.lock().await;
        let (_, _, archived, _, _) = scorer.archive_parts(EXPERIMENT_ID).unwrap();
        assert!(archived.contains(&StateHash::new([2; 32])));
    }
}

#[tokio::test(start_paused = true)]
async fn deterministic_preseal_crashes_keep_sibling_disposition_and_improving_score() {
    for (point, first_slot, second_slot) in [
        (
            CrashPoint::MidBatchCommit,
            Verdict {
                prune: true,
                ..Verdict::keep(2, 0.0)
            },
            Verdict::keep(2, 1.0),
        ),
        (
            CrashPoint::AfterCreateNode,
            Verdict::keep(2, 1.0),
            Verdict::duplicate(2),
        ),
    ] {
        let mut cfg = fixture_config(2, 1);
        cfg.config.prune_action = PruneAction::Drop;
        cfg.config.selection.max_visits_per_node = 64;
        cfg.config_hash = config_hash(&cfg.config);
        let script = [
            ("0", Verdict::keep(1, 0.0)),
            ("b0-j0", first_slot),
            ("b0-j1", second_slot),
        ];
        let mut results = Vec::new();
        for crash in [false, true] {
            let world = FakeWorld::new(GridWorld::three_room());
            let fired = Arc::new(AtomicBool::new(false));
            let first = run_fixture(
                &world,
                cfg.clone(),
                &script,
                None,
                SharedSink::default(),
                crash.then(|| {
                    Box::new(CrashOnce {
                        point,
                        hits_until_crash: 1,
                        fired: fired.clone(),
                    }) as Box<dyn CrashPolicy>
                }),
            )
            .await;
            let outcome = if crash {
                assert!(first.is_err());
                assert!(fired.load(Ordering::Relaxed));
                world.hypervisor.service().lock().await.reclaim_session();
                run_fixture(
                    &world,
                    cfg.clone(),
                    &script,
                    None,
                    SharedSink::default(),
                    None,
                )
                .await
                .unwrap()
            } else {
                first.unwrap()
            };
            assert_eq!(outcome.state, ExperimentState::BudgetExhausted);
            let store = world.store.service();
            let store = store.lock().await;
            let row = store
                .get_metadata(GetMetadataRequest {
                    key: MetadataKey::checkpoint(EXPERIMENT_ID),
                })
                .unwrap();
            let checkpoint =
                orch_checkpoint::decode_checkpoint(&row.value, EXPERIMENT_ID, &cfg.config_hash)
                    .unwrap();
            let graph = load_graph(&*store, EXPERIMENT_ID, &cfg.config_hash, None).unwrap();
            assert_eq!(graph.observations.len(), 1);
            assert_eq!(graph.coverage.sealed_batch_count, 1);
            assert_eq!(
                checkpoint.plateau.best_score,
                Some(if first_slot.prune { 0.0 } else { 1.0 })
            );
            assert_eq!(
                graph.observations[0].matched,
                (!first_slot.prune).then_some(NodeId::new(1))
            );
            results.push((
                checkpoint.plateau,
                checkpoint.loop_signal,
                checkpoint.cell_mirror,
                checkpoint.seen,
                graph.observations,
            ));
        }
        assert_eq!(results[0], results[1], "{point:?}");
    }
}
