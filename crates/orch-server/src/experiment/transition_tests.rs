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
        assert!(batch.summary.is_some());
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
    assert!(recorded.summary.is_some());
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

    struct CrashOnFourthCommit(u8);
    impl CrashPolicy for CrashOnFourthCommit {
        fn should_crash(&mut self, point: CrashPoint) -> bool {
            if point == CrashPoint::AfterCommitBeforeCheckpoint {
                self.0 += 1;
                return self.0 == 4;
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
        let first = SharedSink::default();
        let (runner, _, _) = ExperimentRunner::start(
            cfg.clone(),
            sources(),
            world.hypervisor.clone(),
            scorer.clone(),
            world.store.clone(),
            world.synth.clone(),
            first.clone(),
            crash.then(|| Box::new(CrashOnFourthCommit(0)) as Box<dyn CrashPolicy>),
        )
        .await
        .unwrap();
        let result = runner.run().await;
        let mut trace = logical(first.0.lock().unwrap().events());
        if crash {
            assert!(result.unwrap_err().message().starts_with(CRASHED_MARKER));
            world.hypervisor.service().lock().await.reclaim_session();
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
        results.push((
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
        assert_eq!(runner.loop_signal.snapshot().sparse, [2]);
        assert_eq!(runner.loop_signal.unavailable(), None);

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
            assert_eq!(outcome.expansions, 4);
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
            assert_eq!(
                sink.0
                    .lock()
                    .unwrap()
                    .events_of_type("loop-stall-detected")
                    .len(),
                1
            );
        }
    }
}
