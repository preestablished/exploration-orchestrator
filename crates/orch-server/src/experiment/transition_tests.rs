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
        assert!(batch.sealed);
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
    assert!(recorded.sealed);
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
