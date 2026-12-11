use super::*;

#[allow(dead_code)]
#[path = "../../tests/support/loop_fixture.rs"]
mod loop_fixture;

use crate::test_support::{
    config_hash, runner_config, sources, FakeWorld, SharedSink, EXPERIMENT_ID,
};
use loop_fixture::{ScriptedScorer, Verdict};
use orch_clients::{observatory::PayloadValue, snapshot_store::GetNodeRequest};
use orch_fakes::grid::GridWorld;
use orch_sched::ports::SyncAdapter;

#[tokio::test(start_paused = true)]
async fn transition_log_fast_reordering_reclassifies_a_sealed_regression_on_replay() {
    let world = FakeWorld::new(GridWorld::three_room());
    let scorer = SyncAdapter::new(ScriptedScorer {
        inner: world.scorer.service().lock().await.clone(),
        script: [
            ("0", Verdict::keep(1, 0.0)),
            ("b0-j0", Verdict::keep(2, 1.0)),
            ("b0-j1", Verdict::keep(3, 20.0)),
            ("b1-j0", Verdict::keep(4, 5.0)),
            ("b2-j0", Verdict::keep(4, 5.0)),
        ]
        .into(),
        malformed: None,
        reject_rebin: false,
    });
    let mut cfg = runner_config(0x5EED);
    cfg.config.scheduling.mode = orch_core::types::SchedMode::Fast;
    cfg.config.scheduling.max_inflight_batches = 2;
    cfg.config.burst.k_per_expansion = 2;
    cfg.config.budgets.max_expansions = 3;
    cfg.config.checkpoint.every_commits = u32::MAX;
    cfg.config.checkpoint.every_seconds = u32::MAX;
    cfg.config.on_goal = OnGoal::Continue;
    cfg.config_hash = config_hash(&cfg.config);
    let sink = SharedSink::default();
    let (mut runner, _, _) = ExperimentRunner::start(
        cfg.clone(),
        sources(),
        world.hypervisor.clone(),
        scorer.clone(),
        world.store.clone(),
        world.synth.clone(),
        sink.clone(),
        None,
    )
    .await
    .unwrap();
    let mut pipeline = Pipeline::spawn(
        runner.driver.clone(),
        PipelineConfig {
            mode: cfg.config.scheduling.mode,
            max_inflight_batches: 2,
            retry: runner.retry,
        },
        0,
    );
    let mut intents = BTreeMap::new();
    let intent = |seq, node, k| ExpansionIntent {
        seq,
        node,
        burst_seed: derive_synth_request_seed(cfg.config.seed, seq),
        knobs: IntentKnobs {
            k,
            length_hint_frames: 3,
            escalation_level: 0,
            config_overrides_yaml: Vec::new(),
        },
        client_batch_id: format!("b{seq}"),
    };
    runner
        .dispatch_intent(&pipeline, &mut intents, intent(0, NodeId::ROOT, 2))
        .await
        .unwrap();
    let done = pipeline.next_completed().await.unwrap().unwrap();
    runner
        .commit_completed(done, &intents.remove(&0).unwrap())
        .await
        .unwrap();
    runner.checkpoint().await.unwrap();
    assert_eq!(runner.checkpointed_batch_seq, 1);

    let p = NodeId::new(1);
    let q = NodeId::new(2);
    runner
        .dispatch_intent(&pipeline, &mut intents, intent(1, p, 1))
        .await
        .unwrap();
    runner
        .dispatch_intent(&pipeline, &mut intents, intent(2, q, 1))
        .await
        .unwrap();
    let first = pipeline.next_completed().await.unwrap().unwrap();
    let second = pipeline.next_completed().await.unwrap().unwrap();
    let mut results = BTreeMap::from([(first.seq, first), (second.seq, second)]);
    for seq in [2, 1] {
        runner
            .commit_completed(
                results.remove(&seq).unwrap(),
                &intents.remove(&seq).unwrap(),
            )
            .await
            .unwrap();
    }
    let kept = world
        .store
        .get_node(GetNodeRequest {
            experiment_id: EXPERIMENT_ID.into(),
            node_id: NodeId::new(3),
        })
        .await
        .unwrap()
        .node;
    assert_eq!(kept.parent_node_id, Some(p));
    assert!(sink.0.lock().unwrap().events().iter().any(|event| {
        event.event_type == "node-pruned"
            && event.payload == events::node_pruned_payload(q, PruneReason::Regression, None)
    }));

    let check_stored = |seq| {
        let store = world.store.clone();
        async move {
            let row = store
                .get_metadata(GetMetadataRequest {
                    key: MetadataKey::transition_batch(EXPERIMENT_ID, seq),
                })
                .await
                .unwrap();
            transition_log::decode_batch(&row.value, EXPERIMENT_ID, seq).unwrap()
        }
    };
    let mut seals = BTreeMap::new();
    for (seq, parent) in [(1, p), (2, q)] {
        assert!(world
            .store
            .get_metadata(GetMetadataRequest {
                key: MetadataKey::wal(EXPERIMENT_ID, seq)
            })
            .await
            .is_ok());
        let batch = check_stored(seq).await;
        assert_eq!(batch.parent, parent);
        seals.insert(seq, batch.summary.unwrap());
        assert!(batch.observations.is_empty());
    }
    let completed: Vec<_> = sink
        .0
        .lock()
        .unwrap()
        .events()
        .iter()
        .filter(|event| event.event_type == "batch-completed")
        .map(|event| (event.ts_logical, event.payload["batch_seq"].clone()))
        .collect();
    assert_eq!(
        completed,
        [
            (0, PayloadValue::U64(0)),
            (1, PayloadValue::U64(2)),
            (2, PayloadValue::U64(1))
        ]
    );
    runner.slots_drain.abort();
    drop(runner);
    drop(pipeline);
    world.hypervisor.service().lock().await.reclaim_session();

    let replay = SharedSink::default();
    let (runner, _, mode) = ExperimentRunner::start(
        cfg,
        sources(),
        world.hypervisor.clone(),
        scorer,
        world.store.clone(),
        world.synth.clone(),
        replay.clone(),
        None,
    )
    .await
    .unwrap();
    assert_eq!(
        mode,
        StartMode::Resumed {
            checkpoint_batch_seq: 1
        }
    );
    let outcome = runner.run().await.unwrap();
    assert_eq!(outcome.expansions, 3);
    assert_eq!(outcome.nodes, 4);
    assert!(check_stored(1).await.observations.is_empty());
    let recorded = check_stored(2).await;
    assert_eq!(recorded.summary, seals.remove(&2));
    assert_eq!(recorded.observations.len(), 1);
    assert_eq!(recorded.observations[&0].matched, Some(NodeId::new(3)));
    let replay = replay.0.lock().unwrap();
    let events: Vec<_> = replay
        .events()
        .iter()
        .filter(|event| event.event_type == "duplicate-transition")
        .collect();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].payload["batch_seq"], PayloadValue::U64(2));
    assert_eq!(
        events[0].payload["matched_node_id"],
        PayloadValue::Text("3".into())
    );
}

#[tokio::test(start_paused = true)]
async fn confirmed_component_changes_next_intent() {
    confirmed_component_fixture(6, false).await;
}

#[tokio::test(start_paused = true)]
async fn default_like_loop_signal_increases_outside_selection_before_eviction() {
    confirmed_component_fixture(16, true).await;
}

async fn confirmed_component_fixture(k: u32, sweep: bool) {
    let world = FakeWorld::new(GridWorld::three_room());
    let mut script = BTreeMap::from([("0", Verdict::keep(1, 0.0))]);
    for seq in 0..5 {
        for slot in 0..k {
            let verdict = match (seq, slot) {
                (0, 0) => Verdict::keep(2, 1.0),
                (0, 1) => Verdict::keep(4, 0.9),
                (0, _) => Verdict::duplicate(1),
                (1, 0) => Verdict::keep(3, 1.0),
                (1, _) => Verdict::duplicate(2),
                (2 | 4, _) => Verdict::duplicate(2),
                _ => Verdict::duplicate(3),
            };
            script.insert(
                &*Box::leak(format!("b{seq}-j{slot}").into_boxed_str()),
                verdict,
            );
        }
    }
    let scorer = SyncAdapter::new(ScriptedScorer {
        inner: world.scorer.service().lock().await.clone(),
        script,
        malformed: None,
        reject_rebin: false,
    });
    let mut cfg = runner_config(0x5EED);
    cfg.config.burst.k_per_expansion = k;
    if sweep {
        cfg.config.selection = orch_core::types::SelectionConfig::default();
    }
    cfg.config.burst.base_burst_len_frames = 120;
    cfg.config.burst.max_burst_len_frames = 600;
    if !sweep {
        cfg.config.selection.policy = orch_core::types::PolicyKind::Ucb;
        cfg.config.selection.ucb_c = 0.0;
        cfg.config.selection.beta = 0.0;
        cfg.config.selection.gamma = 0.0;
        cfg.config.selection.delta = 0.0;
    }
    cfg.config.plateau.window_n = 10;
    cfg.config_hash = config_hash(&cfg.config);
    let sink = SharedSink::default();
    let (mut runner, _, _) = ExperimentRunner::start(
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
    let mut pipeline = Pipeline::spawn(
        runner.driver.clone(),
        PipelineConfig {
            mode: cfg.config.scheduling.mode,
            max_inflight_batches: 1,
            retry: runner.retry,
        },
        0,
    );
    let mut intents = BTreeMap::new();
    for (seq, parent) in [0, 1, 3, 1, 3].into_iter().enumerate() {
        let seq = seq as u64;
        let mut intent = runner.build_intent().unwrap().unwrap();
        assert_eq!(intent.knobs.escalation_level, 0);
        intent.node = NodeId::new(parent);
        runner
            .dispatch_intent(&pipeline, &mut intents, intent)
            .await
            .unwrap();
        let done = pipeline.next_completed().await.unwrap().unwrap();
        runner
            .commit_completed(done, &intents.remove(&seq).unwrap())
            .await
            .unwrap();
    }
    assert_eq!(
        runner.loop_signal.confirmed().members,
        [StateHash::new([2; 32]), StateHash::new([3; 32])]
    );
    assert_eq!(runner.loop_signal.penalty(), 0.25);
    assert!(runner.loop_signal.epoch_spent);
    let next = runner.build_intent().unwrap().unwrap();
    if !sweep {
        assert_eq!(next.node, NodeId::new(2));
    }
    assert_eq!(next.knobs.escalation_level, 1);
    assert_eq!(next.knobs.length_hint_frames, 180);

    let state = &runner.commit_state;
    let knobs = PlateauKnobs::from_config(&cfg.config);
    let context = || {
        PolicyContext::new(
            &state.tree,
            &state.frontier,
            &state.cell_mirror,
            &knobs,
            &cfg.config.selection,
        )
    };
    let base = context().candidate_snapshots().unwrap();
    let biased = context()
        .with_loop_penalty(&runner.loop_signal.confirmed().members, 0.25)
        .candidate_snapshots()
        .unwrap();
    if !sweep {
        let winner = UcbPolicy::new()
            .select(
                &context(),
                &mut DeterministicRng::selection(cfg.config.seed, runner.batch_seq),
            )
            .unwrap()
            .selected;
        assert!([1, 3].contains(&winner.get()));
        let priority = |id| {
            base.iter()
                .find(|candidate| candidate.id == id)
                .unwrap()
                .priority
        };
        let gap = priority(winner) - priority(NodeId::new(2));
        assert!(gap > 0.0 && gap < 0.25);
    }
    if sweep {
        let outside = NodeId::new(2);
        let members = &runner.loop_signal.confirmed().members;
        assert!(base.iter().any(|candidate| candidate.id == outside));
        assert!(base
            .iter()
            .any(|candidate| [1, 3].contains(&candidate.id.get())
                && candidate.visits < 64
                && candidate.stage == state.tree.get(outside).unwrap().stage));
        for candidate in &base {
            assert_eq!(
                candidate.priority,
                candidate
                    .priority_terms
                    .weighted_priority(&cfg.config.selection)
                    .unwrap()
            );
        }
        let base_context = context();
        let biased_context = context().with_loop_penalty(members, 0.25);
        let select_count = |context: &PolicyContext<'_>| {
            (0..=255)
                .filter(|&seed| {
                    let mut rng = DeterministicRng::selection(seed, runner.batch_seq);
                    SoftmaxPolicy.select(context, &mut rng).unwrap().selected == outside
                })
                .count()
        };
        let (ordinary, adjusted) = (select_count(&base_context), select_count(&biased_context));
        println!("outside selections for seeds 0..255: {ordinary} ordinary, {adjusted} adjusted");
        assert!(adjusted > ordinary);
    }
    for (base, biased) in base.into_iter().zip(biased) {
        let decrement = if [1, 3].contains(&base.id.get()) {
            0.25
        } else {
            0.0
        };
        assert_eq!(biased.priority, base.priority - decrement);
        assert_eq!(biased.visits, base.visits);
    }

    let events = sink.0.lock().unwrap();
    let events = events.events();
    let threshold = events
        .iter()
        .position(|event| event.event_type == "loop-stall-detected")
        .unwrap();
    assert_eq!(events[threshold - 1].event_type, "batch-completed");
    assert_eq!(events[threshold].payload["batch_seq"], PayloadValue::U64(4));
    assert_eq!(events[threshold + 1].event_type, "escalation-changed");
}

#[tokio::test(start_paused = true)]
async fn ordered_resume_replays_loop_threshold_once() {
    use orch_clients::observatory::EventEnvelope;

    struct ObserveIntent {
        commit_until_crash: Option<u8>,
        store: SyncAdapter<orch_fakes::snapshot_store::InMemorySnapshotStore>,
        observed: Arc<std::sync::Mutex<Option<ExpansionIntent>>>,
    }
    impl CrashPolicy for ObserveIntent {
        fn should_crash(&mut self, point: CrashPoint) -> bool {
            if point == CrashPoint::AfterWalWrite {
                let row = self
                    .store
                    .with_service_sync(|store| {
                        orch_clients::snapshot_store::SnapshotStoreClient::get_metadata(
                            store,
                            GetMetadataRequest {
                                key: MetadataKey::wal(EXPERIMENT_ID, 4),
                            },
                        )
                    })
                    .expect("uncontended WAL after write");
                if let Ok(row) = row {
                    *self.observed.lock().unwrap() = Some(decode_intent(&row.value).unwrap());
                }
            }
            if point == CrashPoint::AfterCommitBeforeCheckpoint {
                if let Some(remaining) = &mut self.commit_until_crash {
                    *remaining -= 1;
                    return *remaining == 0;
                }
            }
            false
        }
    }

    let logical = |events: &[EventEnvelope]| {
        events
            .iter()
            .filter(|event| {
                matches!(
                    event.event_type.as_str(),
                    "batch-completed"
                        | "best-score-improved"
                        | "stall-detected"
                        | "loop-stall-detected"
                        | "escalation-changed"
                )
            })
            .map(|event| {
                (
                    event.ts_logical,
                    event.event_type.clone(),
                    event.payload.clone(),
                )
            })
            .collect::<Vec<_>>()
    };

    let mut results = Vec::new();
    for crash in [false, true] {
        let world = FakeWorld::new(GridWorld::three_room());
        let mut cfg = runner_config(0x5EED);
        cfg.config.burst.k_per_expansion = 6;
        cfg.config.burst.base_burst_len_frames = 120;
        cfg.config.burst.max_burst_len_frames = 600;
        cfg.config.budgets.max_expansions = 5;
        cfg.config.plateau.window_n = 10;
        cfg.config.checkpoint.every_commits = 3;
        cfg.config.checkpoint.every_seconds = u32::MAX;
        cfg.config_hash = config_hash(&cfg.config);
        let mut script = BTreeMap::from([("0", Verdict::keep(1, 0.0))]);
        for seq in 0..5 {
            for slot in 0..6 {
                script.insert(
                    &*Box::leak(format!("b{seq}-j{slot}").into_boxed_str()),
                    Verdict::duplicate(1),
                );
            }
        }
        // Three six-return batches cross the threshold. Start with a
        // withheld batch so that the crossing is an uncheckpointed sequence.
        script.get_mut("b0-j0").unwrap().prune = true;
        cfg.config.prune_action = orch_core::types::PruneAction::Drop;
        cfg.config_hash = config_hash(&cfg.config);
        let scorer = SyncAdapter::new(ScriptedScorer {
            inner: world.scorer.service().lock().await.clone(),
            script,
            malformed: None,
            reject_rebin: false,
        });
        let observed = Arc::new(std::sync::Mutex::new(None));
        let policy = |commit_until_crash| -> Box<dyn CrashPolicy> {
            Box::new(ObserveIntent {
                commit_until_crash,
                store: world.store.clone(),
                observed: observed.clone(),
            })
        };
        let first = SharedSink::default();
        let (runner, _, _) = ExperimentRunner::start(
            cfg.clone(),
            sources(),
            world.hypervisor.clone(),
            scorer.clone(),
            world.store.clone(),
            world.synth.clone(),
            first.clone(),
            Some(policy(crash.then_some(4))),
        )
        .await
        .unwrap();
        let result = runner.run().await;
        let mut trace = logical(first.0.lock().unwrap().events());
        if crash {
            assert!(result.unwrap_err().message().starts_with(CRASHED_MARKER));
            world.hypervisor.service().lock().await.reclaim_session();
            {
                let service = scorer.service();
                let mut scorer = service.lock().await;
                let rerun = scorer.script.get_mut("b3-j0").unwrap();
                rerun.duplicate = false;
                rerun.score = 123.0;
            }
            let resumed = SharedSink::default();
            cfg.run_id = "resumed-test".into();
            cfg.producer_id = "resumed-producer".into();
            let (runner, _, mode) = ExperimentRunner::start(
                cfg.clone(),
                sources(),
                world.hypervisor.clone(),
                scorer,
                world.store.clone(),
                world.synth.clone(),
                resumed.clone(),
                Some(policy(None)),
            )
            .await
            .unwrap();
            assert_eq!(
                mode,
                StartMode::Resumed {
                    checkpoint_batch_seq: 3
                }
            );
            let _ = runner.run().await.unwrap();
            let suffix = logical(resumed.0.lock().unwrap().events());
            let threshold = |events: &[(u64, String, orch_clients::observatory::Payload)]| {
                events
                    .iter()
                    .filter(|(_, kind, _)| kind == "loop-stall-detected")
                    .cloned()
                    .collect::<Vec<_>>()
            };
            assert_eq!(threshold(&trace).len(), 1);
            assert_eq!(threshold(&trace), threshold(&suffix));
            trace.truncate(
                trace
                    .iter()
                    .rposition(|(ts, kind, _)| *ts == 3 && kind == "batch-completed")
                    .unwrap(),
            );
            trace.extend(suffix);
        } else {
            let _ = result.unwrap();
        }
        let row = world
            .store
            .get_metadata(GetMetadataRequest {
                key: MetadataKey::checkpoint(EXPERIMENT_ID),
            })
            .await
            .unwrap();
        let checkpoint = decode_checkpoint(&row.value, EXPERIMENT_ID, &cfg.config_hash).unwrap();
        let loop_state = checkpoint.loop_signal.restore().unwrap();
        assert_eq!(loop_state.confirmed().members, [StateHash::new([1; 32])]);
        assert_eq!(loop_state.confirmed().batches, 4);
        assert_eq!(checkpoint.plateau.level, 1);
        let intent = observed
            .lock()
            .unwrap()
            .take()
            .expect("fresh intent after threshold");
        assert_eq!(intent.seq, 4);
        assert_eq!(intent.knobs.escalation_level, 1);
        assert_eq!(intent.knobs.length_hint_frames, 180);
        results.push((
            intent,
            trace,
            checkpoint.plateau,
            checkpoint.feature_map_version,
            loop_state.snapshot(),
        ));
    }
    assert_eq!(results[0], results[1]);
}

#[tokio::test(start_paused = true)]
async fn fast_checkpoint_keeps_live_reordering_but_latches_a_lost_hole() {
    for resume in [false, true] {
        let world = FakeWorld::new(GridWorld::three_room());
        let mut cfg = runner_config(0x5EED);
        cfg.config.scheduling.mode = SchedMode::Fast;
        cfg.config.scheduling.max_inflight_batches = 2;
        cfg.config.burst.k_per_expansion = 6;
        cfg.config.budgets.max_expansions = 3;
        cfg.config.checkpoint.every_commits = u32::MAX;
        cfg.config.checkpoint.every_seconds = u32::MAX;
        cfg.config_hash = config_hash(&cfg.config);
        let mut script = BTreeMap::from([("0", Verdict::keep(1, 0.0))]);
        for seq in 0..5 {
            for slot in 0..6 {
                script.insert(
                    &*Box::leak(format!("b{seq}-j{slot}").into_boxed_str()),
                    Verdict::duplicate(1),
                );
            }
        }
        let scorer = SyncAdapter::new(ScriptedScorer {
            inner: world.scorer.service().lock().await.clone(),
            script,
            malformed: None,
            reject_rebin: false,
        });
        let sink = SharedSink::default();
        let (mut runner, _, _) = ExperimentRunner::start(
            cfg.clone(),
            sources(),
            world.hypervisor.clone(),
            scorer.clone(),
            world.store.clone(),
            world.synth.clone(),
            sink.clone(),
            None,
        )
        .await
        .unwrap();
        let mut pipeline = Pipeline::spawn(
            runner.driver.clone(),
            PipelineConfig {
                mode: SchedMode::Fast,
                max_inflight_batches: 2,
                retry: runner.retry,
            },
            0,
        );
        let mut intents = BTreeMap::new();
        let intent = runner.build_intent().unwrap().unwrap();
        runner
            .dispatch_intent(&pipeline, &mut intents, intent)
            .await
            .unwrap();
        let done = pipeline.next_completed().await.unwrap().unwrap();
        runner
            .commit_completed(done, &intents.remove(&0).unwrap())
            .await
            .unwrap();
        for _ in 0..2 {
            let intent = runner.build_intent().unwrap().unwrap();
            runner
                .dispatch_intent(&pipeline, &mut intents, intent)
                .await
                .unwrap();
        }
        let first = pipeline.next_completed().await.unwrap().unwrap();
        let second = pipeline.next_completed().await.unwrap().unwrap();
        let mut done = BTreeMap::from([(first.seq, first), (second.seq, second)]);
        runner
            .commit_completed(done.remove(&2).unwrap(), &intents.remove(&2).unwrap())
            .await
            .unwrap();
        runner.checkpoint().await.unwrap();
        assert_eq!(runner.loop_signal.prefix(), 1);
        let signal = runner.loop_signal.snapshot();
        assert_eq!(signal.sparse, [2]);
        assert_eq!(signal.provisional.1, 2);
        assert_eq!(signal.provisional.2, 12);
        assert_eq!(runner.loop_signal.unavailable(), None);

        assert!(sink
            .0
            .lock()
            .unwrap()
            .events_of_type("loop-stall-detected")
            .is_empty());
        let row_for = |seq| {
            world.store.get_metadata(GetMetadataRequest {
                key: MetadataKey::transition_batch(EXPERIMENT_ID, seq),
            })
        };
        let original_prefix = [row_for(0).await.unwrap(), row_for(2).await.unwrap()];

        if resume {
            runner.slots_drain.abort();
            drop(runner);
            drop(pipeline);
            world.hypervisor.service().lock().await.reclaim_session();
            let replay = SharedSink::default();
            let (resumed, _, mode) = ExperimentRunner::start(
                cfg.clone(),
                sources(),
                world.hypervisor.clone(),
                scorer,
                world.store.clone(),
                world.synth.clone(),
                replay.clone(),
                None,
            )
            .await
            .unwrap();
            assert_eq!(
                mode,
                StartMode::Resumed {
                    checkpoint_batch_seq: 3
                }
            );
            assert_eq!(
                resumed.loop_signal.unavailable(),
                Some(Unavailable::ResumeGap)
            );
            let outcome = resumed.run().await.unwrap();
            assert_eq!(outcome.state, ExperimentState::BudgetExhausted);
            // Fast fills width two at expansion count two and drains the
            // outstanding batch when the first of them reaches the budget.
            assert_eq!(outcome.expansions, 4);
            assert_eq!(
                [row_for(0).await.unwrap(), row_for(2).await.unwrap()],
                original_prefix
            );
            assert_eq!(
                row_for(1).await.unwrap_err().kind(),
                ClientErrorKind::NotFound
            );
            let replay = replay.0.lock().unwrap();
            assert_eq!(replay.events_of_type("loop-signal-unavailable").len(), 1);
            assert!(replay.events_of_type("loop-stall-detected").is_empty());
        } else {
            runner
                .commit_completed(done.remove(&1).unwrap(), &intents.remove(&1).unwrap())
                .await
                .unwrap();
            assert_eq!(runner.loop_signal.prefix(), 3);
            assert_eq!(runner.loop_signal.confirmed().batches, 3);
            let live = sink.0.lock().unwrap();
            let events = live.events_of_type("loop-stall-detected");
            assert_eq!(events.len(), 1);
            assert_eq!(events[0].payload["batch_seq"], PayloadValue::U64(1));
        }
    }
}

#[tokio::test(start_paused = true)]
async fn checkpoint_mid_ordered_replay_can_resume_remaining_adopted_children() {
    let world = FakeWorld::new(GridWorld::three_room());
    let scorer = SyncAdapter::new(ScriptedScorer {
        inner: world.scorer.service().lock().await.clone(),
        script: [
            ("0", Verdict::keep(1, 0.0)),
            ("b0-j0", Verdict::keep(2, 1.0)),
            ("b1-j0", Verdict::keep(3, 2.0)),
        ]
        .into(),
        malformed: None,
        reject_rebin: false,
    });
    let mut cfg = runner_config(0x5EED);
    cfg.config.burst.k_per_expansion = 1;
    cfg.config.budgets.max_expansions = 2;
    cfg.config.checkpoint.every_commits = u32::MAX;
    cfg.config.checkpoint.every_seconds = u32::MAX;
    cfg.config_hash = config_hash(&cfg.config);
    let start = || {
        ExperimentRunner::start(
            cfg.clone(),
            sources(),
            world.hypervisor.clone(),
            scorer.clone(),
            world.store.clone(),
            world.synth.clone(),
            SharedSink::default(),
            None,
        )
    };
    let (mut runner, _, _) = start().await.unwrap();
    let mut pipeline = Pipeline::spawn(
        runner.driver.clone(),
        PipelineConfig {
            mode: SchedMode::Deterministic,
            max_inflight_batches: 1,
            retry: runner.retry,
        },
        0,
    );
    let mut intents = BTreeMap::new();
    for seq in 0..2 {
        let intent = runner.build_intent().unwrap().unwrap();
        runner
            .dispatch_intent(&pipeline, &mut intents, intent)
            .await
            .unwrap();
        let done = pipeline.next_completed().await.unwrap().unwrap();
        runner
            .commit_completed(done, &intents.remove(&seq).unwrap())
            .await
            .unwrap();
    }
    let uninterrupted = runner.build_checkpoint("test", "test", 0).unwrap();
    runner.slots_drain.abort();
    drop(runner);
    drop(pipeline);
    world.hypervisor.service().lock().await.reclaim_session();

    let (mut runner, _, _) = start().await.unwrap();
    let intent = runner.replay_queue.pop_front().unwrap();
    assert_eq!(intent.seq, 0);
    let mut pipeline = Pipeline::spawn(
        runner.driver.clone(),
        PipelineConfig {
            mode: SchedMode::Deterministic,
            max_inflight_batches: 1,
            retry: runner.retry,
        },
        0,
    );
    runner.dispatch_replay(&pipeline, &intent).await.unwrap();
    let done = pipeline.next_completed().await.unwrap().unwrap();
    runner.commit_replayed(done, &intent).await.unwrap();
    runner.checkpoint().await.unwrap();
    assert_eq!(runner.checkpointed_batch_seq, 1);
    runner.slots_drain.abort();
    drop(runner);
    drop(pipeline);
    world.hypervisor.service().lock().await.reclaim_session();

    let (runner, _, _) = start().await.unwrap();
    let outcome = runner.run().await.unwrap();
    assert_eq!(
        outcome.state,
        ExperimentState::BudgetExhausted,
        "{outcome:?}"
    );
    assert_eq!(outcome.expansions, 2);
    let row = world
        .store
        .get_metadata(GetMetadataRequest {
            key: MetadataKey::checkpoint(EXPERIMENT_ID),
        })
        .await
        .unwrap();
    let resumed = decode_checkpoint(&row.value, EXPERIMENT_ID, &cfg.config_hash).unwrap();
    assert_eq!(resumed.frontier, uninterrupted.frontier);
    assert_eq!(resumed.seen, uninterrupted.seen);
    assert_eq!(resumed.cell_mirror, uninterrupted.cell_mirror);
    assert_eq!(resumed.plateau, uninterrupted.plateau);
    assert_eq!(resumed.loop_signal, uninterrupted.loop_signal);
}

#[tokio::test(start_paused = true)]
async fn checkpoint_capacity_round_trips_and_retries_with_compact_loop_state() {
    use orch_checkpoint::MAX_CHECKPOINT_BYTES;
    use orch_clients::snapshot_store::SnapshotStoreClient as _;
    use orch_core::loop_signal::{LoopSnapshot, ARC_CAP, VERTEX_CAP};

    let world = FakeWorld::new(GridWorld::three_room());
    let cfg = runner_config(0x5EED);
    let sink = SharedSink::default();
    let (mut runner, _, _) = ExperimentRunner::start(
        cfg.clone(),
        sources(),
        world.hypervisor.clone(),
        world.scorer.clone(),
        world.store.clone(),
        world.synth.clone(),
        sink.clone(),
        None,
    )
    .await
    .unwrap();
    let count = VERTEX_CAP as u32;
    let vertices = (0..count)
        .map(|id| {
            let mut bytes = [0; 32];
            bytes[..4].copy_from_slice(&id.to_be_bytes());
            StateHash::new(bytes)
        })
        .collect();
    let arcs = (count - 8..count)
        .flat_map(|from| (count / 2..count).map(move |to| (from, to)))
        .collect::<Vec<_>>();
    assert_eq!(arcs.len(), ARC_CAP);
    let full = LoopSnapshot {
        vertices,
        arcs,
        prefix: 0,
        sparse: Vec::new(),
        unavailable: None,
        confirmed: (Vec::new(), 0),
        provisional: (Vec::new(), 0, 0),
        epoch_spent: false,
    };
    runner.loop_signal = LoopSignal::restore(full.clone()).unwrap();
    let template = runner.build_checkpoint("test", "", 0).unwrap();
    let key = MetadataKey::checkpoint(EXPERIMENT_ID);
    let service = world.store.service();
    let mut store = service.lock().await;
    let mut put = |bytes: Vec<u8>| {
        if bytes.len() > MAX_CHECKPOINT_BYTES {
            return Err(ClientError::new(
                ClientErrorKind::InvalidRequest,
                "store value exceeds 16 MiB",
            ));
        }
        store.put_metadata(PutMetadataRequest {
            key: key.clone(),
            value: bytes,
            expected_generation: MetadataExpectation::Unconditional,
        })?;
        let row = store.get_metadata(GetMetadataRequest { key: key.clone() })?;
        decode_checkpoint(&row.value, EXPERIMENT_ID, &cfg.config_hash).map_err(loop_data_loss)
    };
    let pure = runner
        .encode_checkpoint_for_store(template.clone())
        .unwrap();
    assert_eq!(
        put(pure).unwrap().loop_signal.restore().unwrap().snapshot(),
        full
    );

    let mut large = template.clone();
    large.scorer_archive_ref = "x".repeat(MAX_CHECKPOINT_BYTES - 4096);
    assert_eq!(
        put(encode_checkpoint(&large).unwrap()).unwrap_err().kind(),
        ClientErrorKind::InvalidRequest
    );
    let compact = runner.encode_checkpoint_for_store(large).unwrap();
    assert_eq!(
        runner.loop_signal.unavailable(),
        Some(Unavailable::CheckpointBytes)
    );
    assert_eq!(
        put(compact)
            .unwrap()
            .loop_signal
            .restore()
            .unwrap()
            .unavailable(),
        Some(Unavailable::CheckpointBytes)
    );

    runner.loop_signal = LoopSignal::restore(full).unwrap();
    let mut too_large = template;
    too_large.scorer_archive_ref = "x".repeat(MAX_CHECKPOINT_BYTES);
    let error = runner.encode_checkpoint_for_store(too_large).unwrap_err();
    assert!(error.message().contains("checkpoint exceeds 16 MiB"));
    assert_eq!(
        runner.loop_signal.unavailable(),
        Some(Unavailable::CheckpointBytes)
    );
    let diagnostic = sink.0.lock().unwrap();
    assert_eq!(
        diagnostic.events_of_type("loop-signal-unavailable").len(),
        2
    );
}

#[tokio::test(start_paused = true)]
async fn missing_ordered_wal_disables_a_streak_before_replaying_higher_sequence() {
    let world = FakeWorld::new(GridWorld::three_room());
    let mut script = BTreeMap::from([("0", Verdict::keep(1, 0.0))]);
    for seq in 0..4 {
        for slot in 0..6 {
            script.insert(
                &*Box::leak(format!("b{seq}-j{slot}").into_boxed_str()),
                Verdict::duplicate(1),
            );
        }
    }
    let scorer = SyncAdapter::new(ScriptedScorer {
        inner: world.scorer.service().lock().await.clone(),
        script,
        malformed: None,
        reject_rebin: false,
    });
    let mut cfg = runner_config(0x5EED);
    cfg.config.burst.k_per_expansion = 6;
    cfg.config.budgets.max_expansions = 3;
    cfg.config.checkpoint.every_commits = u32::MAX;
    cfg.config.checkpoint.every_seconds = u32::MAX;
    cfg.config_hash = config_hash(&cfg.config);
    let start = |sink| {
        ExperimentRunner::start(
            cfg.clone(),
            sources(),
            world.hypervisor.clone(),
            scorer.clone(),
            world.store.clone(),
            world.synth.clone(),
            sink,
            None,
        )
    };
    let (mut runner, _, _) = start(SharedSink::default()).await.unwrap();
    let mut pipeline = Pipeline::spawn(
        runner.driver.clone(),
        PipelineConfig {
            mode: SchedMode::Deterministic,
            max_inflight_batches: 1,
            retry: runner.retry,
        },
        0,
    );
    let mut intents = BTreeMap::new();
    for seq in 0..4 {
        let intent = runner.build_intent().unwrap().unwrap();
        runner
            .dispatch_intent(&pipeline, &mut intents, intent)
            .await
            .unwrap();
        let done = pipeline.next_completed().await.unwrap().unwrap();
        if seq < 2 {
            runner
                .commit_completed(done, &intents.remove(&seq).unwrap())
                .await
                .unwrap();
        }
        if seq == 1 {
            runner.checkpoint().await.unwrap();
            assert_eq!(runner.loop_signal.snapshot().provisional.1, 2);
        }
    }
    world
        .store
        .delete_metadata(DeleteMetadataRequest {
            key: MetadataKey::wal(EXPERIMENT_ID, 2),
            expected_generation: MetadataExpectation::Unconditional,
        })
        .await
        .unwrap();
    runner.slots_drain.abort();
    drop(runner);
    drop(pipeline);
    world.hypervisor.service().lock().await.reclaim_session();

    let sink = SharedSink::default();
    let (resumed, _, _) = start(sink.clone()).await.unwrap();
    assert_eq!(
        resumed.loop_signal.unavailable(),
        Some(Unavailable::ResumeGap)
    );
    assert_eq!(resumed.expansions, 2);
    let result = resumed.run().await.unwrap();
    assert_eq!(result.state, ExperimentState::BudgetExhausted);
    assert_eq!(result.expansions, 3);
    let row = world
        .store
        .get_metadata(GetMetadataRequest {
            key: MetadataKey::checkpoint(EXPERIMENT_ID),
        })
        .await
        .unwrap();
    let checkpoint = decode_checkpoint(&row.value, EXPERIMENT_ID, &cfg.config_hash).unwrap();
    assert_eq!(checkpoint.plateau.observations, 4);
    assert_eq!(checkpoint.plateau.level, 0);
    assert_eq!(checkpoint.feature_map_version, 0);
    let events = sink.0.lock().unwrap();
    assert_eq!(events.events_of_type("loop-signal-unavailable").len(), 1);
    assert_eq!(
        events.events_of_type("batch-completed")[0].payload["batch_seq"],
        PayloadValue::U64(3)
    );
    assert!(events.events_of_type("loop-stall-detected").is_empty());
}
