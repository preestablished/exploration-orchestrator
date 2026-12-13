use super::*;

use orch_clients::snapshot_store::{
    DeleteMetadataRequest, GetNodeRequest, MetadataExpectation, PutMetadataRequest,
    SnapshotStoreClient,
};
use orch_fakes::{grid::GridWorld, snapshot_store::InMemorySnapshotStore};

use crate::test_support::{config_hash, runner_config, sources, FakeWorld, EXPERIMENT_ID};
use crate::{
    experiment::ExperimentRunner,
    transition_log::{
        DuplicateObservation, TransitionBatchV2, TransitionFormatV2, TRANSITION_FORMAT_VERSION,
    },
};

fn put(store: &mut InMemorySnapshotStore, key: MetadataKey, value: Vec<u8>) {
    store
        .put_metadata(PutMetadataRequest {
            key,
            value,
            expected_generation: MetadataExpectation::Unconditional,
        })
        .unwrap();
}

fn format(experiment_id: &str, version: u8) -> Vec<u8> {
    postcard::to_allocvec(&TransitionFormatV2 {
        version,
        experiment_id: experiment_id.into(),
    })
    .unwrap()
}

#[test]
fn absent_marker_unsupported_version_and_missing_checkpoint_are_distinct() {
    let mut store = InMemorySnapshotStore::new();
    let key = MetadataKey::transition_format(EXPERIMENT_ID);
    let read = |store: &InMemorySnapshotStore| load_graph(store, EXPERIMENT_ID, &[0; 32], None);
    assert_eq!(read(&store), Err(LoopAnalysisError::UnsupportedStore));
    put(&mut store, key.clone(), format(EXPERIMENT_ID, 1));
    assert_eq!(read(&store), Err(LoopAnalysisError::UnsupportedStore));
    put(&mut store, key.clone(), format(EXPERIMENT_ID, 3));
    assert_eq!(read(&store), Err(LoopAnalysisError::UnsupportedStore));
    put(
        &mut store,
        key.clone(),
        format("other", TRANSITION_FORMAT_VERSION),
    );
    assert_eq!(read(&store), Err(LoopAnalysisError::Scope));
    put(&mut store, key.clone(), vec![TRANSITION_FORMAT_VERSION]);
    assert!(matches!(read(&store), Err(LoopAnalysisError::Malformed(_))));
    put(
        &mut store,
        key,
        format(EXPERIMENT_ID, TRANSITION_FORMAT_VERSION),
    );
    assert_eq!(read(&store), Err(LoopAnalysisError::MissingCheckpoint));
}

async fn fixture() -> (FakeWorld, [u8; 32]) {
    let world = FakeWorld::new(GridWorld::three_room());
    let mut config = runner_config(0x5EED);
    config.config.budgets.max_expansions = 3;
    config.config_hash = config_hash(&config.config);
    let hash = config.config_hash;
    let (runner, _, _) = ExperimentRunner::start(
        config,
        sources(),
        world.hypervisor.clone(),
        world.scorer.clone(),
        world.store.clone(),
        world.synth.clone(),
        world.observatory(),
        None,
    )
    .await
    .unwrap();
    assert_eq!(runner.run().await.unwrap().expansions, 3);
    (world, hash)
}

#[tokio::test(start_paused = true)]
async fn rejects_disconnected_cycle_second_root_duplicate_id_and_scope_errors() {
    let (world, _) = fixture().await;
    let store = world.store.service();
    let root = store
        .lock()
        .await
        .get_node(GetNodeRequest {
            experiment_id: EXPERIMENT_ID.into(),
            node_id: NodeId::ROOT,
        })
        .unwrap()
        .node;
    let a = NodeId::new(90);
    let b = NodeId::new(91);
    let row_a = NodeMeta {
        node_id: a,
        parent_node_id: Some(b),
        depth: 5,
        ..root.clone()
    };
    let row_b = NodeMeta {
        node_id: b,
        parent_node_id: Some(a),
        depth: 6,
        ..root.clone()
    };
    assert_eq!(
        validate_rows(EXPERIMENT_ID, &[root.clone(), row_a, row_b]).map(|tree| tree.nodes),
        Err(LoopAnalysisError::Malformed(
            "invalid node parent or depth".into()
        ))
    );
    let second_root = NodeMeta {
        node_id: a,
        ..root.clone()
    };
    assert_eq!(
        validate_rows(EXPERIMENT_ID, &[root.clone(), second_root]).map(|tree| tree.nodes),
        Err(LoopAnalysisError::Malformed(
            "invalid node parent or depth".into()
        ))
    );
    assert_eq!(
        validate_rows(EXPERIMENT_ID, &[root.clone(), root.clone()]).map(|tree| tree.nodes),
        Err(LoopAnalysisError::Malformed("duplicate node ID".into()))
    );
    let wrong_experiment = NodeMeta {
        experiment_id: "other".into(),
        ..root.clone()
    };
    assert_eq!(
        validate_rows(EXPERIMENT_ID, &[wrong_experiment]).map(|tree| tree.nodes),
        Err(LoopAnalysisError::Scope)
    );
    let bad_attrs = NodeMeta {
        attrs: orch_clients::snapshot_store::NodeAttrs(vec![255]),
        ..root
    };
    assert!(matches!(
        validate_rows(EXPERIMENT_ID, &[bad_attrs]).map(|tree| tree.nodes),
        Err(LoopAnalysisError::Malformed(_))
    ));
}

#[tokio::test(start_paused = true)]
async fn validates_empty_seal_parent_batch_scope_and_matched_hash() {
    let (world, hash) = fixture().await;
    let store = world.store.service();
    let mut store = store.lock().await;
    let key = MetadataKey::transition_batch(EXPERIMENT_ID, 0);
    put(
        &mut store,
        key.clone(),
        postcard::to_allocvec(&(
            1u8,
            EXPERIMENT_ID,
            0u64,
            NodeId::ROOT,
            BTreeMap::<u32, DuplicateObservation>::new(),
            true,
        ))
        .unwrap(),
    );
    let error = load_graph(&*store, EXPERIMENT_ID, &hash, None).unwrap_err();
    assert!(error
        .to_string()
        .contains("unsupported transition format; start a fresh run"));
    let mut record = TransitionBatchV2 {
        version: TRANSITION_FORMAT_VERSION,
        experiment_id: EXPERIMENT_ID.into(),
        batch_seq: 0,
        parent: NodeId::new(u64::MAX),
        observations: BTreeMap::new(),
        decisions: None,
        summary: Some(crate::transition_log::SealedLoopBatch {
            slots: vec![crate::transition_log::SealedSlot::Other; 1],
            observed_node: NodeId::ROOT,
            score_bits: 0,
            raw_goal: false,
        }),
    };
    let load = |store: &InMemorySnapshotStore| load_graph(store, EXPERIMENT_ID, &hash, None);
    put(
        &mut store,
        key.clone(),
        postcard::to_allocvec(&record).unwrap(),
    );
    assert_eq!(
        load(&store),
        Err(LoopAnalysisError::DanglingEndpoint(record.parent))
    );
    record.parent = NodeId::ROOT;
    record.experiment_id = "other".into();
    put(
        &mut store,
        key.clone(),
        postcard::to_allocvec(&record).unwrap(),
    );
    assert_eq!(load(&store), Err(LoopAnalysisError::Scope));
    put(&mut store, key.clone(), vec![TRANSITION_FORMAT_VERSION]);
    assert!(matches!(load(&store), Err(LoopAnalysisError::Malformed(_))));
    record.experiment_id = EXPERIMENT_ID.into();
    record.observations.insert(
        0,
        DuplicateObservation {
            state_hash: StateHash::new([0; 32]),
            matched: Some(NodeId::ROOT),
            saw_unresolved: false,
        },
    );
    put(&mut store, key, postcard::to_allocvec(&record).unwrap());
    assert_eq!(
        load(&store),
        Err(LoopAnalysisError::HashMismatch {
            batch_seq: 0,
            job_idx: 0,
            matched: NodeId::ROOT
        })
    );
}

#[tokio::test(start_paused = true)]
async fn offline_graph_uses_a_match_resolved_after_first_seal() {
    use crate::transition_log::{SealedLoopBatch, SealedSlot};
    let (world, hash) = fixture().await;
    let service = world.store.service();
    let mut store = service.lock().await;
    let key = MetadataKey::transition_batch(EXPERIMENT_ID, 0);
    let root = store
        .get_node(GetNodeRequest {
            experiment_id: EXPERIMENT_ID.into(),
            node_id: NodeId::ROOT,
        })
        .unwrap()
        .node;
    let state_hash = orch_driver::node_attrs::decode_node_attrs(&root.attrs)
        .unwrap()
        .synth
        .state_hash;
    let row = TransitionBatchV2 {
        version: TRANSITION_FORMAT_VERSION,
        experiment_id: EXPERIMENT_ID.into(),
        batch_seq: 0,
        parent: NodeId::ROOT,
        observations: BTreeMap::from([(
            0,
            DuplicateObservation {
                state_hash,
                matched: Some(NodeId::ROOT),
                saw_unresolved: true,
            },
        )]),
        decisions: None,
        summary: Some(SealedLoopBatch {
            slots: vec![SealedSlot::Unresolved],
            observed_node: NodeId::ROOT,
            score_bits: root.progress_score.get().to_bits(),
            raw_goal: false,
        }),
    };
    put(&mut store, key, postcard::to_allocvec(&row).unwrap());
    let graph = load_graph(&*store, EXPERIMENT_ID, &hash, None).unwrap();
    let exported = crate::graph_export::export_graph(&*store, EXPERIMENT_ID, &hash, None).unwrap();
    let occurrence = exported
        .edges
        .iter()
        .find(|edge| {
            edge.kind == crate::graph_schema::EdgeKind::Duplicate && edge.batch_seq == Some(0)
        })
        .unwrap();
    assert!(occurrence.label.is_none());
    assert_eq!(occurrence.to, Some(0));
    assert!(occurrence.saw_unresolved);
    let decoded = crate::graph_schema::ExplorationGraphV1::parse(&exported.bytes().unwrap())
        .unwrap()
        .to_graph_input()
        .unwrap();
    assert_eq!(graph, decoded);
    assert_eq!(analyze(&graph), analyze(&decoded));
    assert!(graph.observations.iter().any(|occurrence| {
        occurrence.batch_seq == 0
            && occurrence.matched == Some(NodeId::ROOT)
            && occurrence.saw_unresolved
    }));
    assert!(crate::loop_analysis::analyze(&graph)
        .cyclic_sccs
        .iter()
        .any(|component| component.members.contains(&state_hash)));
}

#[tokio::test(start_paused = true)]
async fn scans_after_missing_keys_and_ignores_removed_wal() {
    let (world, hash) = fixture().await;
    let store = world.store.service();
    let mut store = store.lock().await;
    let known = load_graph(&*store, EXPERIMENT_ID, &hash, None).unwrap();
    assert_eq!(known.coverage.checkpoint_end_exclusive, 3);
    assert_eq!(known.coverage.sealed_batch_count, 3);
    assert!(known.coverage.missing_batches.is_empty());
    assert!(known.coverage.unsealed_batches.is_empty());
    assert_eq!(
        store
            .get_metadata(GetMetadataRequest {
                key: MetadataKey::wal(EXPERIMENT_ID, 0)
            })
            .unwrap_err()
            .kind(),
        ClientErrorKind::NotFound
    );
    store
        .delete_metadata(DeleteMetadataRequest {
            key: MetadataKey::transition_batch(EXPERIMENT_ID, 1),
            expected_generation: MetadataExpectation::Unconditional,
        })
        .unwrap();
    let gap = load_graph(&*store, EXPERIMENT_ID, &hash, None).unwrap();
    assert_eq!(gap.coverage.missing_batches, [1]);
    assert_eq!(gap.coverage.sealed_batch_count, 2);
    assert_eq!(
        load_graph(&*store, EXPERIMENT_ID, &hash, Some(2)),
        Err(LoopAnalysisError::BoundBelowCheckpoint {
            requested: 2,
            checkpoint: 3
        })
    );
}

#[tokio::test(start_paused = true)]
async fn export_requires_sealed_retained_rows_and_preserves_their_labels() {
    use crate::graph_export::export_graph;
    use crate::graph_schema::{EdgeKind, Hex32, LabelV1};
    use crate::transition_log::{RetainedSlot, SealedSlot};
    use orch_clients::snapshot_store::{NodeUpdate, UpdateNodesRequest};
    use orch_driver::node_attrs::{decode_node_attrs, encode_node_attrs};
    let (world, hash) = fixture().await;
    let service = world.store.service();
    let mut store = service.lock().await;
    let key = MetadataKey::transition_batch(EXPERIMENT_ID, 0);
    let bytes = store
        .get_metadata(GetMetadataRequest { key: key.clone() })
        .unwrap()
        .value;
    let mut batch = decode_batch(&bytes, EXPERIMENT_ID, 0).unwrap();
    let retained = batch
        .summary
        .as_ref()
        .unwrap()
        .slots
        .iter()
        .find_map(|s| {
            if let SealedSlot::Retained(r) = s {
                Some(*r)
            } else {
                None
            }
        })
        .unwrap();
    let row = store
        .get_node(GetNodeRequest {
            experiment_id: EXPERIMENT_ID.into(),
            node_id: retained.node,
        })
        .unwrap()
        .node;
    let mut attrs = decode_node_attrs(&row.attrs).unwrap();
    attrs.synth.created_by_burst = None;
    store
        .update_nodes(UpdateNodesRequest {
            experiment_id: EXPERIMENT_ID.into(),
            updates: vec![NodeUpdate {
                node_id: retained.node,
                status: None,
                progress_score: None,
                novelty_score: None,
                visit_count_delta: 0,
                expand_count_delta: 0,
                touch_visited: false,
                attrs: Some(encode_node_attrs(&attrs).unwrap()),
            }],
        })
        .unwrap();
    let exported = export_graph(&*store, EXPERIMENT_ID, &hash, None).unwrap();
    let edge = exported
        .edges
        .iter()
        .find(|e| e.kind == EdgeKind::Tree && e.to == Some(retained.node.get()))
        .unwrap();
    assert_eq!(
        edge.label,
        Some(LabelV1::Burst {
            value: Hex32(*retained.burst.as_bytes())
        })
    );
    // A sealed slot claims a committed leaf; silently omitting it loses a recorded transition.
    batch.decisions = None;
    batch.observations.clear();
    batch.summary.as_mut().unwrap().slots = vec![SealedSlot::Retained(RetainedSlot {
        node: NodeId::new(u64::MAX),
        ..retained
    })];
    put(&mut store, key, postcard::to_allocvec(&batch).unwrap());
    assert_eq!(
        export_graph(&*store, EXPERIMENT_ID, &hash, None).unwrap_err(),
        LoopAnalysisError::Malformed("conflicting tree origin".into())
    );
    // The pre-existing analyzer's partial-store tolerance remains independent of export provenance.
    assert!(load_graph(&*store, EXPERIMENT_ID, &hash, None).is_ok());
}
