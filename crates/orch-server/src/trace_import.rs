//! Streaming frame rows to visits. No decoded feature vector enters the graph.
pub use crate::graph_schema::TraceHashBasis;
use crate::graph_schema::*;
use serde::Deserialize;
use std::{collections::BTreeMap, io::BufRead};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    frame: u64,
    proj_hash: Hex32,
    feat_digest: Hex32,
    wram_digest: Hex32,
    stable: BTreeMap<String, Json>,
    volatile: BTreeMap<String, Json>,
}
fn valid_value(v: &Json) -> bool {
    match v {
        Json::Null | Json::I64(_) | Json::U64(_) => true,
        Json::String(s) => s
            .strip_prefix("blake3:")
            .is_some_and(|s| Hex32::parse(s).is_ok()),
        _ => false,
    }
}
pub fn import_trace(
    reader: impl BufRead,
    basis: TraceHashBasis,
    collapse_runs: bool,
) -> Result<ExplorationGraphV1, GraphError> {
    let mut nodes: Vec<GraphNodeV1> = Vec::new();
    let mut edges = Vec::new();
    let mut frames = 0u64;
    for line in reader.lines() {
        let fail = || error(&format!("trace line {}", frames.saturating_add(1)));
        let line = line.map_err(|_| fail())?;
        if !line.trim_start().starts_with('{') {
            return Err(fail());
        }
        let row: Row = parse_strict(line.as_bytes()).map_err(|_| fail())?;
        if row.frame != frames
            || row.stable.keys().any(|k| row.volatile.contains_key(k))
            || row
                .stable
                .values()
                .chain(row.volatile.values())
                .any(|v| !valid_value(v))
        {
            return Err(fail());
        }
        let hash = match basis {
            TraceHashBasis::ProjHash => row.proj_hash,
            TraceHashBasis::FeatDigest => row.feat_digest,
            TraceHashBasis::WramDigest => row.wram_digest,
        };
        if collapse_runs && nodes.last().is_some_and(|n| n.state_hash == hash) {
            let n = nodes.last_mut().ok_or_else(fail)?;
            n.attrs.insert("frame_end".into(), Json::U64(frames));
            let start = n.attrs["frame_start"].as_u64().ok_or_else(fail)?;
            n.attrs.insert(
                "frame_count".into(),
                Json::U64(
                    frames
                        .checked_sub(start)
                        .and_then(|n| n.checked_add(1))
                        .ok_or_else(fail)?,
                ),
            );
        } else {
            let id = u64::try_from(nodes.len()).map_err(|_| fail())?;
            let parent = id.checked_sub(1);
            let attrs = BTreeMap::from([
                ("frame_start".into(), Json::U64(frames)),
                ("frame_end".into(), Json::U64(frames)),
                ("frame_count".into(), Json::U64(1)),
            ]);
            nodes.push(GraphNodeV1 {
                id,
                parent,
                depth: id,
                state_hash: hash,
                snapshot_ref: None,
                input_log_ref: None,
                status: StatusV1::Frontier,
                expand_count: 0,
                attrs,
            });
            if let Some(from) = parent {
                edges.push(GraphEdgeV1 {
                    kind: EdgeKind::Tree,
                    from,
                    to: Some(id),
                    state_hash: hash,
                    label: None,
                    batch_seq: None,
                    job_idx: None,
                    saw_unresolved: false,
                });
            }
        }
        frames = frames.checked_add(1).ok_or_else(fail)?;
    }
    let visits = nodes.len() as u64;
    let graph = ExplorationGraphV1 {
        schema: "exploration-graph".into(),
        schema_version: 1,
        source: GraphSourceV1::Trace {
            hash_basis: basis,
            collapse_runs,
            scan_complete: true,
            frames_read: frames,
            visit_count: visits,
            final_node: visits.checked_sub(1),
        },
        coverage: CoverageV1 {
            checkpoint_status: CheckpointV1::Stopped,
            checkpoint_end_exclusive: 0,
            end_batch_exclusive: 0,
            missing_batches: vec![],
            unsealed_batches: vec![],
            sealed_batch_count: 0,
            node_row_count: visits,
            unknown_tail: false,
        },
        nodes,
        edges,
        selection_log: None,
    };
    graph.validate()?;
    Ok(graph)
}
