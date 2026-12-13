//! Explicit report DTOs preserve analyzer facts and qualify finite recordings.
use crate::{graph_schema::*, loop_analysis::*};
use serde::Serialize;
#[derive(Debug, Serialize)]
pub struct LoopReportV1 {
    pub schema_version: u32,
    pub source: GraphSourceV1,
    pub vertices: Vec<VertexV1>,
    pub cyclic_sccs: Vec<ComponentV1>,
    pub terminal_sccs: Vec<ComponentV1>,
    pub attractor_candidates: Vec<ComponentV1>,
    pub unresolved_diagnostics: Vec<ObservationV1>,
    pub counts: CountsV1,
    pub coverage: CoverageV1,
    pub interpretation: InterpretationV1,
}
#[derive(Debug, Serialize)]
pub struct VertexV1 {
    pub state_hash: Hex32,
    pub nodes: Vec<NodeV1>,
}
#[derive(Debug, Serialize)]
pub struct NodeV1 {
    pub node_id: u64,
    pub parent: Option<u64>,
    pub state_hash: Hex32,
    pub status: StatusV1,
    pub expand_count: u64,
}
impl From<&GraphNode> for NodeV1 {
    fn from(n: &GraphNode) -> Self {
        Self {
            node_id: n.node_id.get(),
            parent: n.parent.map(|p| p.get()),
            state_hash: Hex32(n.state_hash.0),
            status: n.status.into(),
            expand_count: n.expand_count,
        }
    }
}
#[derive(Debug, Serialize)]
pub struct ComponentV1 {
    pub members: Vec<Hex32>,
    pub witness: Option<Vec<HopV1>>,
    pub has_unresolved_outgoing: bool,
    pub coverage_incomplete: bool,
    pub observed_trace_boundary: bool,
}
#[derive(Debug, Serialize)]
pub struct HopV1 {
    pub from: Hex32,
    pub to: Hex32,
    pub evidence: EvidenceV1,
}
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EvidenceV1 {
    Tree { parent: u64, child: u64 },
    Duplicate { batch_seq: u64, job_idx: u32 },
}
#[derive(Debug, Serialize)]
pub struct ObservationV1 {
    pub batch_seq: u64,
    pub job_idx: u32,
    pub parent: u64,
    pub matched: Option<u64>,
    pub state_hash: Hex32,
    pub saw_unresolved: bool,
}
#[derive(Debug, Serialize)]
pub struct CountsV1 {
    pub unique_job_keys: usize,
    pub resolved_keys: usize,
    pub currently_unresolved_keys: usize,
    pub ever_unresolved_keys: usize,
    pub distinct_traversal_arcs: usize,
}
#[derive(Debug, Serialize)]
pub struct TraceBoundaryV1 {
    pub final_node: u64,
    pub state_hash: Hex32,
}
#[derive(Debug, Serialize)]
pub struct InterpretationV1 {
    pub closure_basis: &'static str,
    pub scan_complete: bool,
    pub possible_input_coverage: &'static str,
    pub trace_boundary: Option<TraceBoundaryV1>,
    pub termination_reason: Option<&'static str>,
    pub collapse_runs: Option<bool>,
}
impl LoopReportV1 {
    pub fn from_graph(graph: &ExplorationGraphV1) -> Result<Self, GraphError> {
        let r = crate::loop_analysis::analyze(&graph.to_graph_input()?);
        let (boundary, collapse_runs, termination_reason) = match &graph.source {
            GraphSourceV1::Trace {
                final_node,
                collapse_runs,
                ..
            } => (
                final_node.map(|id| TraceBoundaryV1 {
                    final_node: id,
                    state_hash: graph
                        .nodes
                        .iter()
                        .find(|n| n.id == id)
                        .expect("validated final node")
                        .state_hash,
                }),
                Some(*collapse_runs),
                Some("end_of_trace"),
            ),
            _ => (None, None, None),
        };
        let components = |list: &[Component]| {
            list.iter()
                .map(|c| ComponentV1 {
                    members: c.members.iter().map(|h| Hex32(h.0)).collect(),
                    witness: c.witness.as_ref().map(|hops| {
                        hops.iter()
                            .map(|h| HopV1 {
                                from: Hex32(h.from.0),
                                to: Hex32(h.to.0),
                                evidence: match h.evidence {
                                    EdgeEvidence::Tree { parent, child } => EvidenceV1::Tree {
                                        parent: parent.get(),
                                        child: child.get(),
                                    },
                                    EdgeEvidence::Duplicate { batch_seq, job_idx } => {
                                        EvidenceV1::Duplicate { batch_seq, job_idx }
                                    }
                                },
                            })
                            .collect()
                    }),
                    has_unresolved_outgoing: c.has_unresolved_outgoing,
                    coverage_incomplete: c.coverage_incomplete,
                    observed_trace_boundary: boundary
                        .as_ref()
                        .is_some_and(|b| c.members.iter().any(|h| h.0 == b.state_hash.0)),
                })
                .collect()
        };
        let c = &r.counts;
        Ok(Self {
            schema_version: 1,
            source: graph.source.clone(),
            vertices: r
                .vertices
                .iter()
                .map(|v| VertexV1 {
                    state_hash: Hex32(v.state_hash.0),
                    nodes: v.nodes.iter().map(NodeV1::from).collect(),
                })
                .collect(),
            cyclic_sccs: components(&r.cyclic_sccs),
            terminal_sccs: components(&r.terminal_sccs),
            attractor_candidates: components(&r.attractor_candidates),
            unresolved_diagnostics: r
                .unresolved_diagnostics
                .iter()
                .map(|o| ObservationV1 {
                    batch_seq: o.batch_seq,
                    job_idx: o.job_idx,
                    parent: o.parent.get(),
                    matched: o.matched.map(|n| n.get()),
                    state_hash: Hex32(o.state_hash.0),
                    saw_unresolved: o.saw_unresolved,
                })
                .collect(),
            counts: CountsV1 {
                unique_job_keys: c.unique_job_keys,
                resolved_keys: c.resolved_keys,
                currently_unresolved_keys: c.currently_unresolved_keys,
                ever_unresolved_keys: c.ever_unresolved_keys,
                distinct_traversal_arcs: c.distinct_traversal_arcs,
            },
            coverage: (&r.coverage).into(),
            interpretation: InterpretationV1 {
                closure_basis: "recorded_transitions",
                scan_complete: !r.coverage.unknown_tail
                    && r.coverage.missing_batches.is_empty()
                    && r.coverage.unsealed_batches.is_empty(),
                possible_input_coverage: "not_established",
                trace_boundary: boundary,
                termination_reason,
                collapse_runs,
            },
        })
    }
    pub fn bytes(&self) -> Result<Vec<u8>, GraphError> {
        let mut b = serde_json::to_vec(self).map_err(|_| error("report serialization"))?;
        b.push(b'\n');
        Ok(b)
    }
}
