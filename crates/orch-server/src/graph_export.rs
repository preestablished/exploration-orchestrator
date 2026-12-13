//! One shared checkpoint-bounded scan retains rich metadata and analyzer facts.
use crate::{
    graph_schema::*,
    loop_analysis::{scan_store, LoopAnalysisError},
};
use orch_clients::snapshot_store::SnapshotStoreClient;
use orch_driver::node_attrs::decode_node_attrs;
use std::collections::BTreeMap;
pub fn export_graph<S: SnapshotStoreClient>(
    store: &S,
    experiment: &str,
    config: &[u8; 32],
    end: Option<u64>,
) -> Result<ExplorationGraphV1, LoopAnalysisError> {
    let scan = scan_store(store, experiment, config, end)?;
    if scan.provenance_conflict {
        return Err(LoopAnalysisError::Malformed(
            "conflicting tree origin".into(),
        ));
    }
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for row in scan.rows {
        let a = decode_node_attrs(&row.attrs)
            .map_err(|_| LoopAnalysisError::Malformed("node attrs".into()))?;
        let mut attrs = BTreeMap::from([
            (
                "frame_counter".into(),
                Json::U64(u64::from(a.synth.frame_counter.get())),
            ),
            ("cell_key".into(), Json::U64(a.synth.cell_key.get())),
            ("goal".into(), Json::Bool(a.goal)),
        ]);
        if let Some(reason) = a.prune_reason {
            attrs.insert("prune_reason".into(), Json::String(reason));
        }
        let hash = Hex32(a.synth.state_hash.0);
        if let Some(parent) = row.parent_node_id {
            let origin = scan.origins.get(&row.node_id);
            edges.push(GraphEdgeV1 {
                kind: EdgeKind::Tree,
                from: parent.get(),
                to: Some(row.node_id.get()),
                state_hash: hash,
                label: origin
                    .map(|o| LabelV1::Burst {
                        value: Hex32(*o.2.as_bytes()),
                    })
                    .or_else(|| {
                        a.synth.created_by_burst.map(|b| LabelV1::Burst {
                            value: Hex32(*b.burst.burst_id.as_bytes()),
                        })
                    }),
                batch_seq: origin.map(|k| k.0),
                job_idx: origin.map(|k| k.1),
                saw_unresolved: false,
            });
        }
        nodes.push(GraphNodeV1 {
            id: row.node_id.get(),
            parent: row.parent_node_id.map(|p| p.get()),
            depth: row.depth,
            state_hash: hash,
            snapshot_ref: Some(Hex32(row.snapshot_ref.0)),
            input_log_ref: row.input_log_id.map(|r| Hex32(*r.as_bytes())),
            status: row.status.into(),
            expand_count: row.expand_count,
            attrs,
        });
    }
    for o in scan.input.observations {
        edges.push(GraphEdgeV1 {
            kind: EdgeKind::Duplicate,
            from: o.parent.get(),
            to: o.matched.map(|n| n.get()),
            state_hash: Hex32(o.state_hash.0),
            label: scan
                .duplicate_labels
                .get(&(o.batch_seq, o.job_idx))
                .map(|b| LabelV1::Burst {
                    value: Hex32(*b.as_bytes()),
                }),
            batch_seq: Some(o.batch_seq),
            job_idx: Some(o.job_idx),
            saw_unresolved: o.saw_unresolved,
        });
    }
    let mut graph = ExplorationGraphV1 {
        schema: "exploration-graph".into(),
        schema_version: 1,
        source: GraphSourceV1::Store {
            experiment_id: experiment.into(),
            config_hash: Hex32(*config),
        },
        coverage: (&scan.input.coverage).into(),
        nodes,
        edges,
        selection_log: None,
    };
    graph.canonicalize();
    graph
        .validate()
        .map_err(|e| LoopAnalysisError::Malformed(e.to_string()))?;
    Ok(graph)
}
