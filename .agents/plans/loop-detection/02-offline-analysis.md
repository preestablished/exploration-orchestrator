# 02 Analyze the stored state-hash graph

Add public `orch_server::loop_analysis` in `crates/orch-server/src/loop_analysis.rs` and export it from `lib.rs`. No new crate, binary or dependency. Proposed entry points are `load_graph<S: SnapshotStoreClient>(store: &S, experiment_id: &str, config_hash: &[u8; 32], end_batch_exclusive: Option<u64>) -> Result<GraphInput, LoopAnalysisError>` and pure `analyze(input: &GraphInput) -> LoopReport`. The caller quiesces writes. The existing store interface offers no snapshot transaction.

## Public report sketch

Use named public fields with `Debug, Clone, PartialEq, Eq` for input/report value types. The loader constructs the validated inputs, and pure test fixtures can construct them directly. Reporting means returning these deterministic structures. The docs example uses debug output with assertions. No custom renderer is required.

| Type | Fields and meaning |
| --- | --- |
| `GraphInput` | `nodes: Vec<GraphNode>`, `observations: Vec<GraphObservation>`, `coverage: ScanCoverage`. Each graph node has node ID, optional parent ID, canonical hash, status and expand count. Its parent supplies the tree edge. |
| `GraphObservation` | Batch seq, job index, parent ID, optional matched ID, canonical child hash, ever-unresolved bit. Exposes validated graph data without exposing wire layout. |
| `ScanCoverage` | Checkpoint status, checkpoint exclusive bound, selected exclusive bound, ordered missing and unsealed seqs, sealed batch count, node row count, and unknown-tail indicator. |
| `LoopReport` | `vertices` (state hashes and sorted node summaries), `cyclic_sccs`, `terminal_sccs`, `attractor_candidates`, `unresolved_diagnostics`, `counts` and `coverage`. |
| `Component` | Sorted member hashes, optional closed witness, `has_unresolved_outgoing`, `coverage_incomplete`. Vertex entries map members back to their realizing node IDs, status and expand counts. |
| `ObservationCounts` | Unique job keys, resolved keys, currently unresolved keys, ever-unresolved keys, and distinct traversal arcs (tree and duplicates combined). |

## Load and validate

Fetch the marker and checkpoint. Use `orch_checkpoint::decode_checkpoint` with the provided experiment ID and effective config hash. Default to `0..checkpoint.batch_seq`. Accept a larger explicit bound for a known tail and reject a smaller one. Scan every key inside the bound. Missing or unsealed keys do not hide later records. Decode all observations within an unsealed batch. Records past the bound are outside this report. Query all current stored nodes by experiment, including root and Pruned rows, and decode `OrchNodeAttrsV1.synth.state_hash`. The root uses the same attrs envelope. The scan includes all current node rows and a bounded duplicate prefix, with unknown coverage beyond its bound. Normal termination checkpoints and drains live work, while replay-phase Stop can pop an intent before control handling and leave a gap. Preserve that behavior. Report its missing/unsealed capture if in range. Otherwise it falls in the unknown tail.

| Condition | Outcome |
| --- | --- |
| Marker absent or version unsupported | `UnsupportedStore`. No legacy analysis or backfill. |
| Checkpoint absent | `MissingCheckpoint`. |
| Explicit bound below checkpoint bound | `BoundBelowCheckpoint`. |
| Read RPC fails other than expected key absence | `Read`. No offline retries. |
| Missing key inside transition scan | Continue and list it as missing. Present unsealed record is listed separately. |
| Invalid bytes, undecodable node attrs, invalid root/depth/parent link, duplicate node IDs or mismatched embedded seq/job key | `Malformed`. |
| Wrong experiment in marker, batch or node response | `Scope`. Checkpoint decoder errors, including identity/config mismatch, are `Malformed`. |
| Absent batch parent or matched endpoint in the validated tree | `DanglingEndpoint`, including batch parent on empty/unresolved batches. |
| Matched row hash differs from the recorded child hash | `HashMismatch`. |

Validate the node-ID tree before hash normalization. Require exactly one `NodeId::ROOT` at depth zero with no parent. Every other row must point to an existing parent with checked depth plus one equal to its own depth. This rules out disconnected parent cycles and extra roots. The pure SCC traversal can process disconnected normalized fixtures.

## Normalize and report

Use the canonical state hash as the vertex. Keep all node IDs at their vertex. Add parent-child arcs and resolved duplicate arcs. A hash-alias tree edge can become a self-edge. Unresolved verdicts supply diagnostics without an invented endpoint. An eventual match still retains the earlier unresolved diagnostic.

Deduplicate arcs for traversal only. Count job keys independently of arcs. One unresolved-then-resolved key gives counts `1, 1, 0, 1` in the named job-count order, and one duplicate observation. A second resolved key on the same arc gives two duplicate observations and one traversal arc when there are no other arcs. Use an iterative SCC algorithm and sort components and vertices by canonical hash. List cycles (multi-member SCC or singleton with self-edge), every terminal SCC (no edge to another component), and terminal cyclic SCCs as observed attractor candidates. Include acyclic terminal singletons only in terminal results. Flag components with currently unresolved outgoing observations and set `coverage_incomplete` on terminal and attractor entries whenever the duplicate scan has missing/unsealed records or unknown coverage past its bound. A missing key just past the bound cannot prove the rest of the tail absent, so keep the unknown-tail indicator when no independent complete-run bound exists. All closure is relative to the recorded graph. Sampled inputs, stop budgets, pruned transitions and canonical hash aliasing can hide workload exits.

Return one closed directed witness per cyclic SCC. Start at its minimum hash. In sorted adjacency choose the first internal successor other than the start for a multi-member component, then a deterministic BFS path back to the start. For each hop reference one original evidence item, preferring the lexicographically smallest tree `(parent NodeId, child NodeId)` and otherwise the smallest duplicate `(batch_seq,job_idx)`. Verify both the closed walk and edge provenance. No elementary cycle enumeration.

## Verification

Put separately named pure tests in the module's `#[cfg(test)] mod tests`: chain, self-loop, cyclic SCC with exit, terminal multi-state cycle, isolated singleton, disconnected components, aliases, repeated arcs, unresolved-to-resolved counters, fixed-seed permutation (same report and witnesses), and an iterative 100,000-vertex chain. Add store-validation fixtures for disconnected parent cycle, second root, empty seal with nonexistent parent, corrupt bytes, wrong experiment, missing checkpoint and pre-feature marker absence. Add a post-checkpoint tail case that includes the return only with an explicit larger bound, and require qualified closure when using the default bound.

In `loop_detection.rs` assert the exact hand-specified self, ancestor and cross-branch fixture outcomes in [capture](01-transition-capture.md). For the small ancestor fixture validate against the known A→B/B→A edges and expected A/B membership, independent of the analyzer. Compare event payload with the loader's validated observation and verify before/after replay projections and counters. Print the asserted ancestor report with `Debug` in the documented test.

```sh
cargo test -p orch-server --lib loop_analysis
cargo test -p orch-server --test loop_detection -- --nocapture
```
