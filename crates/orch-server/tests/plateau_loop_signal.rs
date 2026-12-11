#[allow(dead_code)]
#[path = "support/loop_fixture.rs"]
mod loop_fixture;
mod support;

use loop_fixture::{ScriptedScorer, Verdict};
use orch_checkpoint::{decode_checkpoint, ExperimentState};
use orch_clients::snapshot_store::{GetMetadataRequest, MetadataKey};
use orch_core::types::StateHash;
use orch_fakes::grid::GridWorld;
use orch_sched::ports::{AsyncStore, SyncAdapter};
use orch_server::{
    experiment::ExperimentRunner,
    loop_analysis::{analyze, load_graph},
};
use support::{config_hash, runner_config, sources, FakeWorld, SharedSink, EXPERIMENT_ID};

#[tokio::test(start_paused = true)]
async fn online_confirmation_matches_offline_terminal_component() {
    let mut cfg = runner_config(0x5EED);
    cfg.config.burst.k_per_expansion = 16;
    cfg.config.budgets.max_expansions = 3;
    cfg.config.plateau.window_n = 10;
    cfg.config.selection.max_visits_per_node = 64;
    cfg.config.selection.exhaust_after_dup_expansions = 8;
    cfg.config_hash = config_hash(&cfg.config);
    let mut script = std::collections::BTreeMap::from([("0", Verdict::keep(1, 0.0))]);
    for batch in 0..3 {
        for slot in 0..16 {
            let name: &'static str = Box::leak(format!("b{batch}-j{slot}").into_boxed_str());
            script.insert(name, Verdict::duplicate(1));
        }
    }
    let world = FakeWorld::new(GridWorld::three_room());
    let scorer = SyncAdapter::new(ScriptedScorer {
        inner: world.scorer.service().lock().await.clone(),
        script,
        malformed: None,
        reject_rebin: false,
    });
    let sink = SharedSink::default();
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
    assert_eq!(
        runner.run().await.unwrap().state,
        ExperimentState::BudgetExhausted
    );

    let row = world
        .store
        .get_metadata(GetMetadataRequest {
            key: MetadataKey::checkpoint(EXPERIMENT_ID),
        })
        .await
        .unwrap();
    let checkpoint = decode_checkpoint(&row.value, EXPERIMENT_ID, &cfg.config_hash).unwrap();
    let state = checkpoint.loop_signal.restore().unwrap();
    let store = world.store.service();
    let store = store.lock().await;
    let report = analyze(&load_graph(&*store, EXPERIMENT_ID, &cfg.config_hash, None).unwrap());
    assert_eq!(report.terminal_sccs.len(), 1);
    assert_eq!(report.terminal_sccs[0].members, state.confirmed().members);
    assert_eq!(state.confirmed().members, [StateHash::new([1; 32])]);
    assert_eq!(state.confirmed().batches, 3);
    assert_eq!(report.counts.resolved_keys, 48);
    assert_eq!(report.counts.distinct_traversal_arcs, 1);
    assert_eq!(checkpoint.frontier[0].visits, 3);
    assert_eq!(checkpoint.frontier[0].consecutive_all_dup, 3);
    assert_eq!(checkpoint.plateau.level, 1);
    assert_eq!(checkpoint.feature_map_version, 0);
    assert_eq!(
        sink.0
            .lock()
            .unwrap()
            .events()
            .iter()
            .filter(|event| event.event_type == "loop-stall-detected")
            .count(),
        1
    );
}
