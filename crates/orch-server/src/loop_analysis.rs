//! Offline analysis of a quiescent experiment's recorded state-hash graph.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use orch_checkpoint::{decode_checkpoint, ExperimentState};
use orch_clients::{
    snapshot_store::{
        GetMetadataRequest, MetadataKey, NodeMeta, OrderBy, QueryNodesRequest, SnapshotStoreClient,
    },
    ClientError, ClientErrorKind,
};
use orch_core::types::{NodeId, NodeStatus, StateHash};
use orch_driver::node_attrs::decode_node_attrs;

use crate::transition_log::{decode_batch, decode_format, DecodeError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphInput {
    pub nodes: Vec<GraphNode>,
    pub observations: Vec<GraphObservation>,
    pub coverage: ScanCoverage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphNode {
    pub node_id: NodeId,
    pub parent: Option<NodeId>,
    pub state_hash: StateHash,
    pub status: NodeStatus,
    pub expand_count: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphObservation {
    pub batch_seq: u64,
    pub job_idx: u32,
    pub parent: NodeId,
    pub matched: Option<NodeId>,
    pub state_hash: StateHash,
    pub saw_unresolved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanCoverage {
    pub checkpoint_status: ExperimentState,
    pub checkpoint_end_exclusive: u64,
    pub end_batch_exclusive: u64,
    pub missing_batches: Vec<u64>,
    pub unsealed_batches: Vec<u64>,
    pub sealed_batch_count: u64,
    pub node_row_count: usize,
    pub unknown_tail: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoopReport {
    pub vertices: Vec<Vertex>,
    pub cyclic_sccs: Vec<Component>,
    pub terminal_sccs: Vec<Component>,
    pub attractor_candidates: Vec<Component>,
    pub unresolved_diagnostics: Vec<GraphObservation>,
    pub counts: ObservationCounts,
    pub coverage: ScanCoverage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vertex {
    pub state_hash: StateHash,
    pub nodes: Vec<GraphNode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    pub members: Vec<StateHash>,
    pub witness: Option<Vec<WitnessHop>>,
    pub has_unresolved_outgoing: bool,
    /// Qualifies closure for a terminal component when the scan is incomplete.
    pub coverage_incomplete: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WitnessHop {
    pub from: StateHash,
    pub to: StateHash,
    pub evidence: EdgeEvidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EdgeEvidence {
    Tree { parent: NodeId, child: NodeId },
    Duplicate { batch_seq: u64, job_idx: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservationCounts {
    pub unique_job_keys: usize,
    pub resolved_keys: usize,
    pub currently_unresolved_keys: usize,
    pub ever_unresolved_keys: usize,
    pub distinct_traversal_arcs: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoopAnalysisError {
    UnsupportedStore,
    MissingCheckpoint,
    BoundBelowCheckpoint {
        requested: u64,
        checkpoint: u64,
    },
    Read(ClientError),
    Malformed(String),
    Scope,
    DanglingEndpoint(NodeId),
    HashMismatch {
        batch_seq: u64,
        job_idx: u32,
        matched: NodeId,
    },
}

impl std::fmt::Display for LoopAnalysisError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedStore => {
                f.write_str("missing or unsupported transition format; start a fresh run")
            }
            Self::MissingCheckpoint => f.write_str("missing experiment checkpoint"),
            Self::BoundBelowCheckpoint {
                requested,
                checkpoint,
            } => write!(
                f,
                "scan bound {requested} is below checkpoint bound {checkpoint}"
            ),
            Self::Read(error) => write!(f, "store read failed: {error}"),
            Self::Malformed(message) => write!(f, "malformed stored data: {message}"),
            Self::Scope => f.write_str("stored experiment does not match requested experiment"),
            Self::DanglingEndpoint(node) => {
                write!(f, "transition references missing node {}", node.get())
            }
            Self::HashMismatch {
                batch_seq,
                job_idx,
                matched,
            } => write!(
                f,
                "batch {batch_seq} job {job_idx} hash differs from node {}",
                matched.get()
            ),
        }
    }
}

impl std::error::Error for LoopAnalysisError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read(error) => Some(error),
            _ => None,
        }
    }
}

fn read_metadata(
    store: &impl SnapshotStoreClient,
    key: MetadataKey,
) -> Result<Option<Vec<u8>>, LoopAnalysisError> {
    match store.get_metadata(GetMetadataRequest { key }) {
        Ok(row) => Ok(Some(row.value)),
        Err(error) if error.kind() == ClientErrorKind::NotFound => Ok(None),
        Err(error) => Err(LoopAnalysisError::Read(error)),
    }
}

fn decode_error(error: DecodeError) -> LoopAnalysisError {
    match error {
        DecodeError::Malformed(message) => LoopAnalysisError::Malformed(message.into()),
        DecodeError::Scope => LoopAnalysisError::Scope,
        DecodeError::Version => LoopAnalysisError::UnsupportedStore,
    }
}

/// Load a checkpoint-bounded duplicate prefix alongside all current node rows.
/// The caller must quiesce writes for the duration of the scan.
pub fn load_graph<S: SnapshotStoreClient>(
    store: &S,
    experiment_id: &str,
    config_hash: &[u8; 32],
    end_batch_exclusive: Option<u64>,
) -> Result<GraphInput, LoopAnalysisError> {
    Ok(scan_store(store, experiment_id, config_hash, end_batch_exclusive)?.input)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TreeOrigin {
    pub batch_seq: u64,
    pub job_idx: u32,
    pub burst: orch_clients::input_synth::BurstId,
}
struct ValidatedRows {
    nodes: BTreeMap<NodeId, GraphNode>,
    attrs: BTreeMap<NodeId, orch_driver::node_attrs::OrchNodeAttrsV1>,
}
pub(crate) struct StoreScan {
    pub input: GraphInput,
    pub rows: Vec<NodeMeta>,
    pub origins: BTreeMap<NodeId, TreeOrigin>,
    pub attrs: BTreeMap<NodeId, orch_driver::node_attrs::OrchNodeAttrsV1>,
    pub provenance_conflict: bool,
    pub duplicate_labels: BTreeMap<(u64, u32), orch_clients::input_synth::BurstId>,
}

pub(crate) fn scan_store<S: SnapshotStoreClient>(
    store: &S,
    experiment_id: &str,
    config_hash: &[u8; 32],
    end_batch_exclusive: Option<u64>,
) -> Result<StoreScan, LoopAnalysisError> {
    let marker = read_metadata(store, MetadataKey::transition_format(experiment_id))?
        .ok_or(LoopAnalysisError::UnsupportedStore)?;
    decode_format(&marker, experiment_id).map_err(decode_error)?;
    let bytes = read_metadata(store, MetadataKey::checkpoint(experiment_id))?
        .ok_or(LoopAnalysisError::MissingCheckpoint)?;
    let checkpoint = decode_checkpoint(&bytes, experiment_id, config_hash)
        .map_err(|error| LoopAnalysisError::Malformed(error.to_string()))?;
    let end = end_batch_exclusive.unwrap_or(checkpoint.batch_seq);
    if end < checkpoint.batch_seq {
        return Err(LoopAnalysisError::BoundBelowCheckpoint {
            requested: end,
            checkpoint: checkpoint.batch_seq,
        });
    }

    let query = QueryNodesRequest {
        experiment_id: experiment_id.to_owned(),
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
    };
    let rows = store
        .query_nodes(query)
        .map_err(LoopAnalysisError::Read)?
        .nodes;
    let ValidatedRows { nodes, attrs } = validate_rows(experiment_id, &rows)?;
    let mut coverage = ScanCoverage {
        checkpoint_status: checkpoint.status,
        checkpoint_end_exclusive: checkpoint.batch_seq,
        end_batch_exclusive: end,
        missing_batches: Vec::new(),
        unsealed_batches: Vec::new(),
        sealed_batch_count: 0,
        node_row_count: nodes.len(),
        unknown_tail: true,
    };
    let mut observations = Vec::new();
    let mut origins = BTreeMap::new();
    let mut provenance_conflict = false;
    let mut duplicate_labels = BTreeMap::new();
    for seq in 0..end {
        let Some(bytes) = read_metadata(store, MetadataKey::transition_batch(experiment_id, seq))?
        else {
            coverage.missing_batches.push(seq);
            continue;
        };
        let batch = decode_batch(&bytes, experiment_id, seq).map_err(|error| match error {
            DecodeError::Scope => LoopAnalysisError::Scope,
            DecodeError::Malformed(message) => {
                LoopAnalysisError::Malformed(format!("batch {seq}: {message}"))
            }
            DecodeError::Version => LoopAnalysisError::Malformed(format!(
                "batch {seq}: unsupported transition format; start a fresh run"
            )),
        })?;
        if !nodes.contains_key(&batch.parent) {
            return Err(LoopAnalysisError::DanglingEndpoint(batch.parent));
        }
        if batch.summary.is_some() {
            coverage.sealed_batch_count += 1;
        } else {
            coverage.unsealed_batches.push(seq);
        }
        let mut record_origin = |node: NodeId,
                                 hash: StateHash,
                                 burst: orch_clients::input_synth::BurstId,
                                 job: u32,
                                 sealed: bool| {
            if let Some(row) = nodes.get(&node) {
                let attrs = &attrs[&node];
                if row.parent != Some(batch.parent)
                    || attrs.synth.state_hash != hash
                    || attrs
                        .synth
                        .created_by_burst
                        .as_ref()
                        .is_some_and(|b| b.burst.burst_id != burst)
                {
                    provenance_conflict = true;
                    return;
                }
                let origin = TreeOrigin {
                    batch_seq: seq,
                    job_idx: job,
                    burst,
                };
                if origins
                    .insert(node, origin)
                    .is_some_and(|old| old != origin)
                {
                    provenance_conflict = true;
                }
            } else if sealed {
                provenance_conflict = true;
            }
        };
        if let Some(decisions) = &batch.decisions {
            for (job, decision) in decisions.iter().enumerate() {
                if let Some(d) = decision {
                    if let Some(node) = d.commit.node_id {
                        record_origin(node, d.hash, d.burst, job as u32, false);
                    }
                    if batch.observations.contains_key(&(job as u32)) {
                        duplicate_labels.insert((seq, job as u32), d.burst);
                    }
                }
            }
        }
        if let Some(summary) = &batch.summary {
            for (job, slot) in summary.slots.iter().enumerate() {
                if let crate::transition_log::SealedSlot::Retained(r) = slot {
                    record_origin(r.node, r.hash, r.burst, job as u32, true);
                }
            }
        }
        for (job_idx, observation) in batch.observations {
            if let Some(matched) = observation.matched {
                let target = nodes
                    .get(&matched)
                    .ok_or(LoopAnalysisError::DanglingEndpoint(matched))?;
                if target.state_hash != observation.state_hash {
                    return Err(LoopAnalysisError::HashMismatch {
                        batch_seq: seq,
                        job_idx,
                        matched,
                    });
                }
            }
            observations.push(GraphObservation {
                batch_seq: seq,
                job_idx,
                parent: batch.parent,
                matched: observation.matched,
                state_hash: observation.state_hash,
                saw_unresolved: observation.saw_unresolved,
            });
        }
    }
    Ok(StoreScan {
        input: GraphInput {
            nodes: nodes.into_values().collect(),
            observations,
            coverage,
        },
        rows,
        attrs,
        origins,
        provenance_conflict,
        duplicate_labels,
    })
}

fn validate_rows(experiment: &str, rows: &[NodeMeta]) -> Result<ValidatedRows, LoopAnalysisError> {
    let malformed = |message: &str| LoopAnalysisError::Malformed(message.to_owned());
    let mut depths = BTreeMap::new();
    for row in rows {
        if row.experiment_id != experiment {
            return Err(LoopAnalysisError::Scope);
        }
        if depths.insert(row.node_id, row.depth).is_some() {
            return Err(malformed("duplicate node ID"));
        }
    }
    if depths.get(&NodeId::ROOT) != Some(&0) {
        return Err(malformed("missing root or invalid root depth"));
    }
    let mut attrs = BTreeMap::new();
    let nodes = rows
        .iter()
        .map(|row| {
            let valid = if row.node_id.is_root() {
                row.parent_node_id.is_none()
            } else {
                row.parent_node_id
                    .and_then(|id| depths.get(&id))
                    .and_then(|depth| depth.checked_add(1))
                    == Some(row.depth)
            };
            if !valid {
                return Err(malformed("invalid node parent or depth"));
            }
            let decoded = decode_node_attrs(&row.attrs)
                .map_err(|error| LoopAnalysisError::Malformed(error.to_string()))?;
            let hash = decoded.synth.state_hash;
            attrs.insert(row.node_id, decoded);
            Ok((
                row.node_id,
                GraphNode {
                    node_id: row.node_id,
                    parent: row.parent_node_id,
                    state_hash: hash,
                    status: row.status,
                    expand_count: row.expand_count,
                },
            ))
        })
        .collect::<Result<BTreeMap<_, _>, LoopAnalysisError>>()?;
    Ok(ValidatedRows { nodes, attrs })
}

/// Analyze loader-validated inputs or equivalent in-memory fixtures.
/// Every node ID and observation key must be unique and all endpoints must exist.
pub fn analyze(input: &GraphInput) -> LoopReport {
    let mut grouped = BTreeMap::<_, Vec<_>>::new();
    for node in &input.nodes {
        grouped.entry(node.state_hash).or_default().push(*node);
    }
    let vertices: Vec<_> = grouped
        .into_iter()
        .map(|(state_hash, mut nodes)| {
            nodes.sort_unstable_by_key(|node| node.node_id);
            Vertex { state_hash, nodes }
        })
        .collect();
    let ids: BTreeMap<_, _> = vertices
        .iter()
        .enumerate()
        .flat_map(|(index, vertex)| vertex.nodes.iter().map(move |node| (node.node_id, index)))
        .collect();

    let mut edges = vec![BTreeMap::new(); vertices.len()];
    let mut insert_edge = |from: NodeId, to: NodeId, evidence: EdgeEvidence| {
        edges[ids[&from]]
            .entry(ids[&to])
            .and_modify(|prior: &mut EdgeEvidence| *prior = (*prior).min(evidence))
            .or_insert(evidence);
    };
    for node in &input.nodes {
        if let Some(parent) = node.parent {
            insert_edge(
                parent,
                node.node_id,
                EdgeEvidence::Tree {
                    parent,
                    child: node.node_id,
                },
            );
        }
    }

    let mut unresolved = BTreeSet::new();
    let mut unresolved_diagnostics = Vec::new();
    let mut resolved = 0;
    for observation in &input.observations {
        if let Some(matched) = observation.matched {
            resolved += 1;
            insert_edge(
                observation.parent,
                matched,
                EdgeEvidence::Duplicate {
                    batch_seq: observation.batch_seq,
                    job_idx: observation.job_idx,
                },
            );
        } else {
            unresolved.insert(ids[&observation.parent]);
        }
        if observation.saw_unresolved {
            unresolved_diagnostics.push(*observation);
        }
    }
    unresolved_diagnostics.sort_unstable_by_key(|obs| (obs.batch_seq, obs.job_idx));

    let (components, membership) = strongly_connected(&edges);
    let mut cyclic_sccs = Vec::new();
    let mut terminal_sccs = Vec::new();
    let mut attractor_candidates = Vec::new();
    let incomplete = input.coverage.unknown_tail
        || !input.coverage.missing_batches.is_empty()
        || !input.coverage.unsealed_batches.is_empty();
    for members in components {
        let first = members[0];
        let cyclic = members.len() > 1 || edges[first].contains_key(&first);
        let terminal = members.iter().all(|&from| {
            edges[from]
                .keys()
                .all(|&to| membership[from] == membership[to])
        });
        if !cyclic && !terminal {
            continue;
        }
        let component = Component {
            members: members.iter().map(|&id| vertices[id].state_hash).collect(),
            witness: cyclic.then(|| witness(first, members.len(), &edges, &membership, &vertices)),
            has_unresolved_outgoing: members.iter().any(|id| unresolved.contains(id)),
            coverage_incomplete: terminal && incomplete,
        };
        if cyclic {
            cyclic_sccs.push(component.clone());
        }
        if terminal {
            if cyclic {
                attractor_candidates.push(component.clone());
            }
            terminal_sccs.push(component);
        }
    }

    LoopReport {
        vertices,
        cyclic_sccs,
        terminal_sccs,
        attractor_candidates,
        counts: ObservationCounts {
            unique_job_keys: input.observations.len(),
            resolved_keys: resolved,
            currently_unresolved_keys: input.observations.len() - resolved,
            ever_unresolved_keys: unresolved_diagnostics.len(),
            distinct_traversal_arcs: edges.iter().map(BTreeMap::len).sum(),
        },
        unresolved_diagnostics,
        coverage: input.coverage.clone(),
    }
}

type Edges = [BTreeMap<usize, EdgeEvidence>];

fn strongly_connected(edges: &Edges) -> (Vec<Vec<usize>>, Vec<usize>) {
    let mut incoming = vec![Vec::new(); edges.len()];
    for (from, adjacent) in edges.iter().enumerate() {
        for &to in adjacent.keys() {
            incoming[to].push(from);
        }
    }

    // Finishing order from an explicit DFS stack avoids recursion on long runs.
    let mut visited = vec![false; edges.len()];
    let mut finished = Vec::with_capacity(edges.len());
    let mut dfs = Vec::new();
    for root in 0..edges.len() {
        if visited[root] {
            continue;
        }
        visited[root] = true;
        dfs.push((root, edges[root].keys()));
        while let Some((from, next)) = dfs.last_mut() {
            if let Some(&to) = next.next() {
                if !visited[to] {
                    visited[to] = true;
                    dfs.push((to, edges[to].keys()));
                }
            } else {
                finished.push(*from);
                dfs.pop();
            }
        }
    }

    let mut membership = vec![usize::MAX; edges.len()];
    let mut components = Vec::new();
    let mut pending = Vec::new();
    for root in finished.into_iter().rev() {
        if membership[root] != usize::MAX {
            continue;
        }
        let component = components.len();
        membership[root] = component;
        pending.push(root);
        let mut members = Vec::new();
        while let Some(to) = pending.pop() {
            members.push(to);
            for &from in &incoming[to] {
                if membership[from] == usize::MAX {
                    membership[from] = component;
                    pending.push(from);
                }
            }
        }
        members.sort_unstable();
        components.push(members);
    }
    components.sort_unstable_by_key(|members| members[0]);
    for (index, members) in components.iter().enumerate() {
        for &vertex in members {
            membership[vertex] = index;
        }
    }
    (components, membership)
}

fn witness(
    start: usize,
    size: usize,
    edges: &Edges,
    membership: &[usize],
    vertices: &[Vertex],
) -> Vec<WitnessHop> {
    let hop = |from: usize, to: usize| WitnessHop {
        from: vertices[from].state_hash,
        to: vertices[to].state_hash,
        evidence: edges[from][&to],
    };
    if size == 1 {
        return vec![hop(start, start)];
    }
    let internal = |id: usize| membership[start] == membership[id];
    let successor = *edges[start]
        .keys()
        .find(|&&to| to != start && internal(to))
        .expect("a multi-member SCC has an internal non-self successor");

    let mut previous = BTreeMap::from([(successor, start)]);
    let mut queue = VecDeque::from([successor]);
    'search: while let Some(from) = queue.pop_front() {
        for &to in edges[from].keys().filter(|&&to| internal(to)) {
            if let std::collections::btree_map::Entry::Vacant(entry) = previous.entry(to) {
                entry.insert(from);
                if to == start {
                    break 'search;
                }
                queue.push_back(to);
            }
        }
    }
    let mut path = Vec::new();
    let mut to = start;
    loop {
        let from = previous[&to];
        path.push(hop(from, to));
        if from == start {
            break;
        }
        to = from;
    }
    path.reverse();
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash(id: u64) -> StateHash {
        let mut bytes = [0; 32];
        bytes[..8].copy_from_slice(&id.to_be_bytes());
        StateHash::new(bytes)
    }

    fn node(id: u64, parent: Option<u64>) -> GraphNode {
        GraphNode {
            node_id: NodeId::new(id),
            parent: parent.map(NodeId::new),
            state_hash: hash(id),
            status: NodeStatus::Frontier,
            expand_count: 0,
        }
    }

    fn observation(
        seq: u64,
        parent: u64,
        target: Option<u64>,
        saw_unresolved: bool,
    ) -> GraphObservation {
        GraphObservation {
            batch_seq: seq,
            job_idx: 0,
            parent: NodeId::new(parent),
            matched: target.map(NodeId::new),
            state_hash: hash(target.unwrap_or(99)),
            saw_unresolved,
        }
    }

    fn graph(nodes: Vec<GraphNode>, observations: Vec<GraphObservation>) -> GraphInput {
        GraphInput {
            coverage: ScanCoverage {
                checkpoint_status: ExperimentState::Stopped,
                checkpoint_end_exclusive: 0,
                end_batch_exclusive: 0,
                missing_batches: Vec::new(),
                unsealed_batches: Vec::new(),
                sealed_batch_count: 0,
                node_row_count: nodes.len(),
                unknown_tail: false,
            },
            nodes,
            observations,
        }
    }

    fn verify_witnesses(input: &GraphInput, report: &LoopReport) {
        let hashes: BTreeMap<_, _> = input
            .nodes
            .iter()
            .map(|node| (node.node_id, node.state_hash))
            .collect();
        for component in &report.cyclic_sccs {
            let witness = component.witness.as_ref().unwrap();
            assert_eq!(witness[0].from, component.members[0]);
            assert_eq!(witness.last().unwrap().to, witness[0].from);
            for pair in witness.windows(2) {
                assert_eq!(pair[0].to, pair[1].from);
            }
            for hop in witness {
                assert!(component.members.contains(&hop.from));
                assert!(component.members.contains(&hop.to));
                let actual = match hop.evidence {
                    EdgeEvidence::Tree { parent, child } => {
                        assert!(input
                            .nodes
                            .iter()
                            .any(|n| n.node_id == child && n.parent == Some(parent)));
                        (hashes[&parent], hashes[&child])
                    }
                    EdgeEvidence::Duplicate { batch_seq, job_idx } => {
                        let item = input
                            .observations
                            .iter()
                            .find(|o| o.batch_seq == batch_seq && o.job_idx == job_idx)
                            .unwrap();
                        (hashes[&item.parent], hashes[&item.matched.unwrap()])
                    }
                };
                assert_eq!((hop.from, hop.to), actual);
            }
        }
    }

    #[test]
    fn chain_has_only_the_leaf_as_terminal() {
        let report = analyze(&graph(
            vec![node(0, None), node(1, Some(0)), node(2, Some(1))],
            vec![],
        ));
        assert!(report.cyclic_sccs.is_empty());
        assert!(report.attractor_candidates.is_empty());
        assert_eq!(report.terminal_sccs.len(), 1);
        assert_eq!(report.terminal_sccs[0].members, [hash(2)]);
        assert_eq!(report.counts.distinct_traversal_arcs, 2);
    }

    #[test]
    fn self_loop_has_a_one_hop_witness() {
        let input = graph(vec![node(0, None)], vec![observation(0, 0, Some(0), false)]);
        let report = analyze(&input);
        assert_eq!(report.cyclic_sccs[0].members, [hash(0)]);
        assert_eq!(report.cyclic_sccs[0].witness.as_ref().unwrap().len(), 1);
        assert_eq!(report.attractor_candidates, report.cyclic_sccs);
        verify_witnesses(&input, &report);
    }

    #[test]
    fn cyclic_component_with_exit_is_not_an_attractor() {
        let input = graph(
            vec![node(0, None), node(1, Some(0)), node(2, Some(1))],
            vec![observation(0, 1, Some(0), false)],
        );
        let report = analyze(&input);
        assert_eq!(report.cyclic_sccs[0].members, [hash(0), hash(1)]);
        assert_eq!(report.terminal_sccs[0].members, [hash(2)]);
        assert!(report.attractor_candidates.is_empty());
        verify_witnesses(&input, &report);
    }

    #[test]
    fn terminal_multi_state_cycle_has_qualified_closure() {
        let mut input = graph(
            vec![node(0, None), node(1, Some(0)), node(2, Some(1))],
            vec![
                observation(0, 2, Some(0), false),
                observation(1, 2, None, true),
            ],
        );
        input.coverage.unsealed_batches.push(1);
        let report = analyze(&input);
        assert_eq!(report.attractor_candidates.len(), 1);
        let candidate = &report.attractor_candidates[0];
        assert_eq!(candidate.members, [hash(0), hash(1), hash(2)]);
        assert!(candidate.coverage_incomplete);
        assert!(candidate.has_unresolved_outgoing);
        verify_witnesses(&input, &report);
    }

    #[test]
    fn witness_chooses_first_successor_and_first_shortest_return() {
        let input = graph(
            vec![
                node(0, None),
                node(1, Some(0)),
                node(2, Some(1)),
                node(3, Some(1)),
                node(4, Some(0)),
            ],
            vec![
                observation(1, 2, Some(0), false),
                observation(2, 3, Some(0), false),
                observation(3, 4, Some(0), false),
            ],
        );
        let report = analyze(&input);
        assert_eq!(report.cyclic_sccs.len(), 1);
        let hops: Vec<_> = report.cyclic_sccs[0]
            .witness
            .as_ref()
            .unwrap()
            .iter()
            .map(|hop| (hop.from, hop.to))
            .collect();
        assert_eq!(
            hops,
            [(hash(0), hash(1)), (hash(1), hash(2)), (hash(2), hash(0))]
        );
        verify_witnesses(&input, &report);
    }

    #[test]
    fn isolated_singleton_is_terminal_and_acyclic() {
        let report = analyze(&graph(vec![node(2, None)], vec![]));
        assert_eq!(report.terminal_sccs[0].members, [hash(2)]);
        assert_eq!(report.terminal_sccs[0].witness, None);
        assert!(report.cyclic_sccs.is_empty());
    }

    #[test]
    fn disconnected_components_are_all_scanned() {
        let report = analyze(&graph(
            vec![node(0, None), node(1, None), node(2, Some(1))],
            vec![observation(0, 2, Some(1), false)],
        ));
        assert_eq!(report.terminal_sccs.len(), 2);
        assert_eq!(report.terminal_sccs[0].members, [hash(0)]);
        assert_eq!(report.terminal_sccs[1].members, [hash(1), hash(2)]);
    }

    #[test]
    fn aliases_preserve_rows_and_prefer_tree_provenance() {
        let alias = GraphNode {
            state_hash: hash(0),
            ..node(1, Some(0))
        };
        let input = graph(
            vec![alias, node(0, None)],
            vec![observation(0, 1, Some(0), false)],
        );
        let report = analyze(&input);
        assert_eq!(report.vertices[0].nodes, [node(0, None), alias]);
        assert_eq!(report.counts.distinct_traversal_arcs, 1);
        assert_eq!(
            report.cyclic_sccs[0].witness.as_ref().unwrap()[0].evidence,
            EdgeEvidence::Tree {
                parent: NodeId::ROOT,
                child: NodeId::new(1)
            }
        );
        verify_witnesses(&input, &report);
    }

    #[test]
    fn repeated_arcs_count_occurrences_separately() {
        let input = graph(
            vec![node(0, None)],
            vec![
                observation(7, 0, Some(0), false),
                observation(3, 0, Some(0), false),
            ],
        );
        let report = analyze(&input);
        assert_eq!(report.counts.unique_job_keys, 2);
        assert_eq!(report.counts.distinct_traversal_arcs, 1);
        assert_eq!(
            report.cyclic_sccs[0].witness.as_ref().unwrap()[0].evidence,
            EdgeEvidence::Duplicate {
                batch_seq: 3,
                job_idx: 0
            }
        );
        verify_witnesses(&input, &report);
    }

    #[test]
    fn resolved_history_retains_its_diagnostic_without_an_unresolved_exit() {
        let item = observation(0, 0, Some(0), true);
        let report = analyze(&graph(vec![node(0, None)], vec![item]));
        assert_eq!(report.unresolved_diagnostics, [item]);
        assert_eq!(
            report.counts,
            ObservationCounts {
                unique_job_keys: 1,
                resolved_keys: 1,
                currently_unresolved_keys: 0,
                ever_unresolved_keys: 1,
                distinct_traversal_arcs: 1,
            }
        );
        assert!(!report.attractor_candidates[0].has_unresolved_outgoing);
    }

    #[test]
    fn fixed_seed_permutations_keep_the_complete_report_and_witnesses() {
        let mut input = graph(
            (0u64..12).map(|id| node(id, id.checked_sub(1))).collect(),
            (1..12)
                .map(|id| observation(id, id, Some(id / 2), id % 2 == 0))
                .collect(),
        );
        let expected = analyze(&input);
        let mut seed = 23u64;
        fn permute<T>(values: &mut [T], seed: &mut u64) {
            for index in (1..values.len()).rev() {
                *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                values.swap(index, (*seed >> 32) as usize % (index + 1));
            }
        }
        for _ in 0..12 {
            permute(&mut input.nodes, &mut seed);
            permute(&mut input.observations, &mut seed);
            assert_eq!(analyze(&input), expected);
            verify_witnesses(&input, &expected);
        }
    }

    #[test]
    fn iterative_chain_handles_one_hundred_thousand_vertices() {
        let nodes = (0u64..100_000)
            .map(|id| node(id, id.checked_sub(1)))
            .collect();
        let report = analyze(&graph(nodes, Vec::new()));
        assert_eq!(report.vertices.len(), 100_000);
        assert_eq!(report.terminal_sccs[0].members, [hash(99_999)]);
        assert!(report.cyclic_sccs.is_empty());
    }
}

#[cfg(test)]
#[path = "loop_analysis/store_tests.rs"]
mod store_tests;
