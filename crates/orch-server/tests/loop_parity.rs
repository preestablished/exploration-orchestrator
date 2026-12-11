//! Emits the transcript for the pinned baseline diff in the loop-detection
//! execution handoff. Run this same fixture on both revisions and diff the
//! tagged node and event lines.

mod support;

use orch_checkpoint::ExperimentState;
use orch_clients::snapshot_store::{OrderBy, QueryNodesRequest, SnapshotStoreClient};
use orch_driver::node_attrs::decode_node_attrs;
use orch_fakes::grid::GridWorld;
use orch_server::experiment::ExperimentRunner;
use support::{config_hash, runner_config, sources, FakeWorld, SharedSink, EXPERIMENT_ID};

#[tokio::test(start_paused = true)]
async fn legacy_transcript() {
    let mut cfg = runner_config(0x5EED);
    cfg.config.checkpoint.every_seconds = u32::MAX;
    cfg.config_hash = config_hash(&cfg.config);
    let world = FakeWorld::new(GridWorld::three_room());
    let sink = SharedSink::default();
    let (runner, _handle, _mode) = ExperimentRunner::start(
        cfg,
        sources(),
        world.hypervisor.clone(),
        world.scorer.clone(),
        world.store.clone(),
        world.synth.clone(),
        sink.clone(),
        None,
    )
    .await
    .expect("runner starts");
    let outcome = runner.run().await.expect("run completes");
    assert_eq!(outcome.state, ExperimentState::GoalReached, "{outcome:?}");

    let store = world.store.service();
    let store = store.lock().await;
    let mut nodes = store
        .query_nodes(QueryNodesRequest {
            experiment_id: EXPERIMENT_ID.to_owned(),
            statuses: Vec::new(),
            min_progress: None,
            max_progress: None,
            min_novelty: None,
            min_depth: None,
            max_depth: None,
            created_after: None,
            updated_after: None,
            order_by: OrderBy::CreatedAt,
            limit: None,
        })
        .expect("query")
        .nodes;
    nodes.sort_by_key(|node| node.node_id);
    for node in nodes {
        let attrs = decode_node_attrs(&node.attrs).expect("attrs");
        println!(
            "PARITY_NODE {:?}",
            (
                node.node_id,
                node.parent_node_id,
                attrs.synth.state_hash,
                node.status,
                node.visit_count,
                node.expand_count,
                node.progress_score,
                attrs.synth.cell_key,
            )
        );
    }

    let sink = sink.0.lock().unwrap();
    let mut new_events = 0;
    for event in sink.events() {
        if event.event_type == "duplicate-transition" {
            new_events += 1;
        } else {
            println!(
                "PARITY_EVENT {:?}",
                (event.ts_logical, &event.event_type, &event.payload)
            );
        }
    }
    println!("PARITY_NEW_EVENTS {new_events}");
}
