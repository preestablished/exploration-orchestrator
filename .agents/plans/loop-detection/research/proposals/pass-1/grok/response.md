The duplicate edge already exists in memory. Make that edge durable and analyzable, without changing commit dispositions, scores, frontier membership, or plateau observation.

A duplicate discard in `commit_batch` already resolves `seen[state_hash]` into `ChildCommit.duplicate_route`. Both experiment commit paths then bump the cell, increment visits, and emit `node-pruned` with `node: None`. They do not store the triple `(parent, matched node, state hash)`, and the event ring is drop-oldest, so it cannot be the record of every transition. Persist the triple in orchestrator checkpoint state, emit it as its own event, and add an offline library that builds a state-hash graph and reports cycles, attractors, and terminal strongly connected components (SCCs) as sampled-graph candidates.

## Ownership

| Boundary | Owns | Does not own |
|---|---|---|
| `orch-core` | `DuplicateTransition`, checkpoint-facing transition set, `StoredGraph`, Tarjan report | Events, store RPCs, CLI parsing |
| `orch-server` | Both duplicate sites, event emission, checkpoint encode/decode, resume idempotency | SCC algorithm, control-plane protos |
| New workspace crate `orch-loop` | Event-log and stored-graph adapters, `loop-report` binary | A dependency from `orch-server` (dev-dependency from `orch-server` tests is fine) |
| `orch-clients` | Unchanged `EventEnvelope`, `Payload`, `SnapshotStoreClient` | New RPCs, new metadata-key variants, payload policy |
| Sibling `control-plane/crates/determinism-proto` | Nothing in this change | Any edit |

`orch-clients` already depends on `orch-core` (`FiniteF64` in the observatory module). `orch-core` must not depend on `orch-clients`. `orch-loop` depends on `orch-core` and `orch-clients` only.

Orchestrator-owned commit-rules and events docs get a dated amendment. Publishing the new producer fields into a pinned shared catalog is a control-plane owner request plus a verified contract pin. This design does not edit that pin.

## Proposed types

These names are new. The hash type is the existing `seen` key and `NodePayload.state_hash` type; its concrete name is an evidence gap, so the signatures below call it `StateHash`.

```rust
// orch-core
pub struct DuplicateTransition {
    pub seq: u64,                 // idempotency only; not a graph vertex
    pub parent: NodeId,
    pub matched: Option<NodeId>,  // None when seen has no route
    pub state_hash: StateHash,    // the duplicate child's hash
}

pub struct StoredNode {
    pub node_id: NodeId,
    pub parent: Option<NodeId>,
    pub state_hash: StateHash,
    pub on_frontier: Option<bool>, // None when the export does not know
}

pub struct StoredGraph {
    pub nodes: Vec<StoredNode>,
    pub duplicates: Vec<DuplicateTransition>,
}

pub struct LoopReport {
    pub proves_workload_trap: bool,          // always false
    pub hash_ignores_volatile_fields: bool,  // always true
    pub incomplete_input: bool,
    pub terminal_sccs: Vec<ReportedScc>,
    pub attractors: Vec<ReportedScc>,
    pub cycles: Vec<WitnessCycle>,
    pub unresolved_duplicates: Vec<DuplicateTransition>,
}

pub struct ReportedScc {
    pub members: Vec<MemberState>, // state hash + realizing node ids
    pub attractor: bool,
    pub open_frontier: bool,
    pub witness: Option<WitnessCycle>,
}
```

`analyze(graph: &StoredGraph) -> LoopReport` is a pure function. Vertices are state hashes. A tree edge is `parent.state_hash → child.state_hash`. A duplicate edge is `parent.state_hash → transition.state_hash` only when `matched` is `Some` and that node is in the graph. `matched: None` is stored and reported as unresolved; it does not create a phantom vertex.

Classification, all inside the sampled graph:

- **Terminal SCC:** a component with no edge to another component.
- **Attractor:** a terminal SCC that contains an edge, including a self-loop.
- **Cycle witness:** one deterministic circuit per cyclic SCC (DFS from the least hash in that SCC), not an enumeration of every simple cycle.
- A size-1 terminal SCC with no self-loop stays in `terminal_sccs` with `attractor: false`.
- `proves_workload_trap` is constantly false. A closed SCC in this graph does not prove a workload trap. If any member has `on_frontier == Some(true)`, or frontier membership is unknown, `open_frontier` is true.

`commit_batch`'s outcome already exposes `child_commits` and `parent_evicted`. Add `duplicate_transitions: Vec<DuplicateTransition>` to that outcome. `ChildCommit` stays as it is: `disposition`, `node_id`, `duplicate_route`.

Event shape, built beside the existing payload helpers:

- New event type `duplicate-transition` with `parent_node_id`, `matched_node_id` (omitted when unresolved), and `state_hash`.
- `node-added` gains `state_hash` so an event log can reconstruct member states without the checkpoint.
- `node-pruned` stays byte-for-byte as it is. `node_id` on that event means the discarded child, which duplicates do not create; putting the matched node there would overload it.

`state_hash` encoding in payloads uses the canonical fixed-width form already used for hashes. If the only existing encoding is `Debug` or display, that is an evidence gap: use `PayloadValue::Bytes` of the hash's fixed bytes, not display text. Floats stay on the existing `FiniteF64` path. The seed-gate hash covers `(ts_logical, event_type, payload)`, so these fields change that hash on purpose.

## Data flow

1. Scoring is unchanged. `duplicate`, sibling-duplicate, prune, and goal flags are unchanged.
2. In the duplicate branch of `commit_batch` (`commit.rs` around the `child.duplicate` block), after `seen.get`, push one `DuplicateTransition` and still return `Discard(Duplicate)` with the same `duplicate_route`. Visit increment stays `existing != parent`. A self-hit (`route == parent`) is still recorded.
3. The batch path (`experiment.rs` around the `duplicate_route` update) and the inline resume path (`experiment.rs` around `if duplicate`) call one helper. The helper inserts the transition into a set keyed by `(seq, parent, state_hash, matched)`, emits `duplicate-transition`, and leaves the existing `node-pruned`, visit update, `discarded_dup` increment, and cell bump in place.
4. Regression, prune-drop, and guest-hang dispositions do not write a loop edge. The inline path records only under its existing `duplicate` flag. The batch path records only the transitions `commit_batch` returned, not every `_` arm that currently labels leftovers as `PruneReason::Duplicate`.
5. `checkpoint()` writes the transition set inside the blob it already CAS-puts at `MetadataKey::checkpoint`, before WAL deletion. WAL replay of an already checkpointed seq does not run again. Replay of a seq that is not yet checkpointed inserts the same key again and is a no-op.
6. Offline, `orch-loop` accepts either input. A stored graph is `StoredGraph` JSON. An event log is envelopes ordered by `seq`; a gap or a non-zero drop count sets `incomplete_input` and the report does not claim a complete edge set. Topology from events uses `node-added` parent links plus `duplicate-transition` targets, then contracts node ids through `state_hash`.

Plateau observation continues to use the batch's best committed score, or the parent score when nothing committed. This change does not write loop results into that input. Game commit, frontier insert, goal marking, and guest-hang prune routing stay on their current branches.

## Exact change points

- `crates/orch-core/src/commit.rs`, duplicate branch at the `seen.get` / `ChildCommit::new(Discard(Duplicate), None, route)` return. Record the transition there. Keep `ChildCommit` fields unchanged.
- The `commit_batch` outcome struct that `experiment.rs` already reads as `outcome.child_commits` and `outcome.parent_evicted`. Add the transition vector. The struct's name is an evidence gap.
- `crates/orch-server/src/experiment.rs`, both duplicate sites: the `duplicate_route` block that emits `node-pruned` with `None`, and the later `if duplicate` block that does the same. Add the shared helper at those sites only.
- `crates/orch-server/src/events.rs`: new `duplicate_transition_payload` next to `node_pruned_payload` (lines 217–228). Extend `node_added_payload` (lines 190–214) with `state_hash`. Leave `node_pruned_payload` unchanged.
- Every current caller of `node_added_payload`. The function is in evidence; the call sites are not in the excerpts, so the compiler is the locator.
- `build_checkpoint` / `encode_checkpoint`, called from `checkpoint()` beside the existing CAS put. Add the transition set to that struct with an empty default on decode. Checkpoint struct definition is an evidence gap.
- New `crates/orch-core/src/loop_detect.rs`, exported from the crate root.
- New `crates/orch-loop` binary `loop-report`, reading a stored-graph file or an event-log file and printing the report as JSON. Exit 0 when analysis completes, including when it finds cycles. Exit 2 on malformed input.
- Dated **2026-12-10** amendment to the orchestrator-owned commit-rules doc and the orchestrator-owned events doc. Filenames are an evidence gap. This checkout has no `.agents/docs` directory; the amendment goes in the local `docs/` sources that already describe commit rules and the v1 event vocabulary. The amendment states the triple, the idempotency key, the SCC definitions, the volatile-hash merge limit, and that a terminal SCC is not proof of a trap. It also states the deferrals: plateau integration, Observatory UI, real hypervisor/store (M6), and hand-play trace analysis.

No new `SnapshotStoreClient` method, no `MetadataKey` variant, no `NodeAttrs` rewrite, no edit under `control-plane/`.

## Dependency-ordered units

1. **Core types and `analyze`.** `StoredGraph`, Tarjan, witness extraction, attractor and terminal classification, unresolved duplicates. Unit fixtures: a 3-cycle; a self-loop; a tree edge out of an otherwise cyclic pair; a singleton with no out-edge; two nodes contracted to one hash.
2. **Commit outcome.** `commit_batch` appends transitions, including self-hits and `matched: None`, without changing dispositions. Cover with the existing `orch-core` commit tests.
3. **Event builders.** New payload plus `state_hash` on `node-added`. Builder unit tests check canonical keys only.
4. **Experiment helper.** Both sites emit and insert. Counters, plateau inputs, and `node-pruned` payloads stay stable.
5. **Checkpoint round-trip.** Encode, decode, CAS put, WAL replay of the same seq is idempotent. Crash before checkpoint loses only the in-memory copy; replay rebuilds it. Crash after CAS and before WAL delete keeps the edges in the blob and replays the untruncated tail once.
6. **Adapters and CLI.** Event-log adapter flags sequence gaps. CLI prints `LoopReport` JSON.
7. **Fake-backed server test.** Drive a duplicate through the existing fakes in `crates/orch-server/tests/support/mod.rs`, read the recorded sink envelopes and the checkpoint blob, build a `StoredGraph`, and assert the triple and the report. Do not add a new fake store or sink.
8. **Docs amendment.** Write it after the payload keys and checkpoint field exist, so the amendment matches the code.

## Migration, failure, and recovery

Active users and backward compatibility are both false, and feature flags are not applicable, so recording is unconditional. No flag, no dual-write.

Decode a missing transition field as an empty set so a checkpoint written by this same binary before the field landed still resumes. Edges from before the upgrade are absent; the report cannot mark those runs complete. Same-version chaos checkpoints always write the field.

Failed CAS still stands down with the existing ownership-lost path. The new field rides in that same blob, so it does not add a second writer. Event sink outage still drops oldest envelopes; the checkpoint set remains the complete copy. A hash that does not match the matched node's stored hash is a diagnostic on the report; the graph keeps the edge on the recorded child hash and does not invent a second vertex.

`loop-report` never stops a run, never prunes, and never writes the store.

## Acceptance checks

- A cross-node duplicate stores and emits the same parent, matched id, and state hash that `duplicate_route` and `seen` already produced.
- A self-duplicate is stored even though visit increment is skipped.
- An unresolved duplicate is stored with `matched` absent, emits no `matched_node_id`, and creates no graph vertex.
- `node-pruned` for that discard still has reason `duplicate` and no `node_id`.
- Replaying the same seq does not insert a second transition.
- After checkpoint, WAL truncation, and resume on the fake store, the transition is still present.
- The 3-cycle fixture yields one terminal attractor whose `members` list all three state hashes and one witness. The singleton with no out-edge is terminal and not an attractor. The cyclic pair with an edge out is not terminal.
- The report's `proves_workload_trap` is false, including on a closed SCC.
- A non-duplicate child is still inserted into the frontier, and plateau observation still sees the same best committed score.
- Seed-gate expected bytes are updated for `state_hash` on `node-added` and for `duplicate-transition` when that run emits one. The hash definition is not weakened to ignore the new fields.

## Verification

No runtime tests have been run for this plan. Run these after implementation, in this order:

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test -p orch-core core_validation
cargo test -p orch-core loop_detect
cargo test -p orch-loop
cargo test -p orch-server --test runner_smoke
cargo test -p orch-server --test fast_replay
cargo test -p orch-server --test chaos_resume
cargo test -p orch-server --test seed_gate
cargo test -p orch-server --test plateau_ladder
cargo test --workspace --all-features
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
```

`core_validation` is an existing filter and may not name the new tests. `loop_detect` is the new filter. The workspace command is what covers the rest. The duplicate-path fake test should live in `crates/orch-server/tests/` so `--workspace` runs it; its module name is part of unit 7, not a new support fake.

## Tradeoff

The transition set lives in the checkpoint blob that is already CAS-written before WAL deletion. That is what makes "every duplicate" true after the ring drops events and after truncated WAL seqs are gone. The cost is checkpoint growth linear in distinct `(seq, parent, state_hash, matched)` keys, and resume now depends on that field decoding.

## Rejected alternative

Treat a terminal SCC as a plateau or prune input and stop the workload. Explora's idea log #2 and architecture review B18 motivate SCC analysis and name soft locks, and both still leave a sampled SCC short of proof. Plateau integration is deferred, and `plateau_ladder` must keep its current observation rule. The offline report is the whole of this milestone.

## Fact that would change this recommendation

Whether `build_checkpoint` restores `commit_state` at all. The excerpts show the blob being CAS-put and WAL prefix deletion; they do not show the checkpoint struct or the loader. If resume rebuilds the tree only from snapshot-store nodes, duplicate edges are not among those nodes and a checkpoint field would never be reloaded. In that case the durable copy should move to a `put_metadata` / `get_metadata` blob written in `checkpoint()` immediately before WAL deletion, using the existing metadata RPC and a new orchestrator-local key, and the fake store test should reload through `get_metadata` rather than through checkpoint decode.

A second fact would narrow delivery, not the storage choice: if the v1 event vocabulary is a pinned shared contract rather than an orchestrator-owned producer doc, land units 1–2 and 5–6 first and hold `duplicate-transition` plus `node-added.state_hash` for a control-plane owner request and a verified pin. The library would then accept stored graphs only until that pin exists. The local comment that payload schemas are observatory's contract, while the docs to amend are orchestrator-owned, is the evidence behind that gate.
