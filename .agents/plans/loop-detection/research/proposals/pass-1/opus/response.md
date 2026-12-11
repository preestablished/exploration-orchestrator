# Loop-detection design proposal for `feat/loop-detection`

## Central idea

Every batch will write one append-only **transition ledger record** to metadata, keyed by batch seq. The record lists each child edge: committed, pruned-exhausted, or duplicate. Duplicate edges carry the parent, the matched node and the state hash. The same facts also go into the existing `node-pruned` (reason `duplicate`) event as additive fields.

A new read-only workspace crate, `orch-loops`, builds a state graph from either source. It runs an iterative Tarjan SCC pass and reports:

- cycles (non-trivial SCCs),
- terminal SCCs, and
- attractor candidates,

each with its member states and closure qualifiers.

`commit_batch` logic does not change. Commit decisions, counters, plateau observation and frontier behaviour stay as they are. We only observe what the existing logic already decides.

## Ownership and module boundaries

| Owner | Owns | Change |
|---|---|---|
| `orch-core` | Commit decisions; new `transitions` module (record schema and codec, pure) | Additive module; `commit.rs` logic untouched |
| `orch-server` | Recording edges in both commit paths, the ledger write, event payload builders | Edits in `experiment.rs` and `events.rs` |
| `orch-loops` (new) | Graph building, SCC/closure analysis, report, CLI | New crate; reads only, never writes to the store |
| Orchestrator docs | Commit rules (ARCHITECTURE §4) and event vocabulary (API §6) | Amendments dated 2026-12-10 |
| Control-plane | Envelope, `determinism-proto` | **Untouched.** U0 gates on this; see the tradeoffs section |

## Proposed types

```rust
// orch-core/src/transitions.rs
pub const TRANSITION_RECORD_VERSION: u16 = 1;

pub struct TransitionRecord {
    pub version: u16,
    pub batch_seq: u64,
    pub parent: NodeId,
    pub parent_state_hash: StateHash,  // from tree.get(parent).state_hash
    pub edges: Vec<TransitionEdge>,    // in child_index order
    pub unrecorded_exits: u32,         // Regression + PruneDrop discards
}
pub struct TransitionEdge { pub child_index: u32, pub state_hash: StateHash, pub kind: EdgeKind }
pub enum EdgeKind {
    Committed { node: NodeId },        // includes adoption on replay
    PrunedExhausted { node: NodeId },
    Duplicate { matched: Option<NodeId>, cause: DuplicateCause },
}
pub enum DuplicateCause { Seen, Sibling, ScorerOnly }
pub fn encode(&TransitionRecord) -> Result<Vec<u8>, _>;
pub fn decode(&[u8]) -> Result<TransitionRecord, _>;
```

`DuplicateCause` is computed in orch-server:

- `Sibling` if `sibling_duplicate`,
- otherwise `Seen` if a route exists,
- otherwise `ScorerOnly`.

`matched` can legitimately be `None`. For example, a sibling may duplicate a hash whose first occurrence was discarded as a regression, so `seen` never held it. The record must represent that case rather than invent a match.

```rust
// orch-loops/src/lib.rs
pub enum VertexKey { Hash(StateHash), Node(NodeId) } // Node only when the hash is unknown
pub struct GraphInput { /* tree edges, dup edges, expanded set, unrecorded exits, goal set */ }
pub fn from_events(impl Iterator<Item = EventEnvelope>) -> (GraphInput, SourceSummary);
pub fn from_records(impl Iterator<Item = TransitionRecord>) -> (GraphInput, SourceSummary);
pub fn from_store(&impl SnapshotStoreClient, experiment_id: &str, scan: StoreScan) -> ClientResult<(GraphInput, SourceSummary)>;
pub enum StoreScan { UntilAbsent, Through(u64) }
pub fn analyze(&GraphInput, &AnalyzeOptions) -> LoopReport;

pub struct LoopReport {
    pub source: SourceSummary,  // missing_batches, event_seq_gaps, dup_edges, unmatched_dups, self_loops
    pub cycles: Vec<SccSummary>,        // non-trivial SCCs, sorted deterministically
    pub terminal_sccs: Vec<SccSummary>, // condensation sinks, excluding unexpanded singletons (counted only)
    pub attractors: Vec<Attractor>,     // ClosedObserved terminal SCC + basin
    pub caveats: Vec<String>,
}
pub struct SccSummary {
    pub members: Vec<MemberState>,      // state_hash, node_ids, expanded, goal, dup_inflow
    pub internal_edges: u64,
    pub observed_exits: u64,
    pub unrecorded_exits: u64,
    pub closure: Closure,
    pub witness_cycle: Vec<VertexKey>,
}
pub enum Closure { ClosedObserved, Leaky, HasUnexpanded, Open }
```

### Analysis semantics

**Vertices.** Vertices are canonical state hashes. A node whose hash is unknown, such as the root in an event-only log, keeps a `Node(id)` vertex until something binds it. Binding is two-pass:

- `node-added.state_hash` binds the node to its hash.
- A duplicate's `(matched_node_id, state_hash)` binds the matched node to that hash.

**Cycles.** A cycle is an SCC with more than one member. Self-loops (duplicate with `matched == parent`) are counted separately and only listed with `--include-self-loops`, because no-op inputs would otherwise flood the output. Each SCC gets one witness cycle: a BFS shortest cycle through its minimum member. Enumerating elementary cycles is exponential, so it is rejected.

**Closure.** A terminal SCC is `ClosedObserved` only when all three hold:

- every member was expanded,
- no member had regression or prune-drop discards, and
- there are no observed exits.

Regression and prune-drop children are provably new hashes, because the duplicate check runs first at `commit.rs:283`. So they are real exits that the graph does not show, and an SCC with any of them is `Leaky`.

**Attractors.** An attractor candidate is a `ClosedObserved` terminal SCC. Its basin is the set of expanded, leak-free vertices whose observed paths in the condensation DAG reach only that SCC.

**Caveats.** The report always includes these as fixed text:

- The graph is sampled: unexplored inputs may exit.
- Canonical hashes ignore volatile fields, so they can merge states that differ in gameplay.
- A closed SCC is a candidate, not proof of a soft lock. This is consistent with idea log #2 and B18, neither of which claims otherwise.

## Data flow

```
scorer result ─► commit_batch (unchanged) ─► ChildCommit{disposition, node_id, duplicate_route}
                       │
experiment.rs ─────────┼─► edges: Vec<TransitionEdge>  (built during the existing per-child loop)
                       ├─► node-added (+state_hash) / node-pruned dup (+fields)  ─► EventEmitter (lossy ring)
                       └─► after loop: put_metadata(transitions(exp, done.seq), unconditional)  (authoritative)

orch-loops: JSONL envelopes | record dump | SnapshotStoreClient ─► GraphInput ─► Tarjan ─► LoopReport (JSON/text)
```

The store ledger is authoritative. Events are best-effort, because the ring drops the oldest events under pressure. The analyzer reports per-producer seq gaps and deduplicates on these keys:

- `(producer_id, seq)` for redelivery,
- `(batch_seq, child_index)` for duplicate edges across restarts,
- `node_id` for `node-added`.

## Exact change points

**`crates/orch-core/src/commit.rs`**

- No logic change. Lines 283–296 already provide the route.
- Add a doc comment stating that `duplicate_route` is the `seen` mapping at commit time and may equal `parent` (self-loop) or be `None`.

**`crates/orch-core/src/transitions.rs`** (new) and `lib.rs` (`pub mod transitions`).

**`crates/orch-server/src/events.rs:190`**

- `node_added_payload` gains a `state_hash` parameter.
- New builder `node_pruned_duplicate_payload(parent, batch_seq, child_index, state_hash, matched: Option<NodeId>, cause)`. It emits `reason = "duplicate"` plus `state_hash`, `batch_seq`, `child_index`, `duplicate_cause`, and `matched_node_id` (omitted when `None`).
- The builder deliberately does **not** reuse the `node_id` field, which already means "pruned node".

**`crates/orch-server/src/experiment.rs`, main path**

- **1567:** declare `edges` and `unrecorded_exits`.
- **1578 `Some(node_id)` arm:** push `Committed` or `PrunedExhausted`, matching on the disposition.
- **1660–1686:** record a `Duplicate` edge **only** for `CommitDisposition::Discard(DiscardReason::Duplicate)`.
  - The current `_ =>` arm may also swallow `PruneDrop`. Lines 1596–1659 are not shown, which is an evidence gap, so match explicitly.
  - Replace the payload at 1685 with the new duplicate builder.
  - Count `Regression` and `PruneDrop` into `unrecorded_exits`.
- **Retain `sibling_duplicate` per child** at 1540, which is needed for the cause.
- **Between 1689 and 1691:** add `crash_check(CrashPoint::BeforeTransitionRecord)`, then the `put_metadata` with `MetadataExpectation::unconditional()` via `retry_rpc`, then `crash_check(CrashPoint::AfterTransitionRecord)`.
- Write a record even when `edges` is empty, so that seqs stay contiguous for `StoreScan::UntilAbsent`.

**`crates/orch-server/src/experiment.rs`, replay path**

- Adoption branch (1879–1902): push `Committed { node: existing }`.
- Duplicate branch (1965–1991): push a `Duplicate` edge with `route`, and swap in the new event builder.
- Regression branch (1997+) and the commit branch after 2001 (not shown): push the corresponding edges and counts.
- Same record write before parent bookkeeping.

**`CrashPoint` enum:** add the two variants.

**`MetadataKey`:** add `MetadataKey::transitions(experiment_id, seq)`. This is local only if U0 confirms the type is orchestrator-owned.

**`crates/orch-server/tests/support/mod.rs`**

- Prefer an existing fake configuration that already yields duplicates.
- If none returns to an ancestor hash, add a minimal knob, e.g. `state_hash = f(parent_hash, input) mod N`, to force cycles.

**New files**

- `crates/orch-server/tests/loop_detection.rs`
- `crates/orch-loops/{Cargo.toml, src/lib.rs, src/graph.rs, src/scc.rs, src/report.rs, src/bin/orch-loops.rs, tests/fixtures/*.jsonl}`
- Root `Cargo.toml` members, unless the workspace already globs `crates/*`.
- The CLI uses hand-rolled argument parsing (`--events PATH | --records PATH`, `--format json|text`, `--include-self-loops`, `--min-scc-size N`), so it adds no new dependencies.

**Docs:** dated "Amendment 2026-12-10: duplicate transition recording" entries.

- Commit rules: duplicates now produce a ledger edge; there is no decision change.
- Events: the new fields; `node-added.state_hash`; the dedup keys; and a note that events are lossy and the ledger is authoritative.
- Exact `docs/` paths are not verified (evidence gap).

## Dependency-ordered units

**U0 — Fact check (no code).** Find out:

- where `MetadataKey`, `StateHash`, `CrashPoint` and the checkpoint codec live;
- whether `seed_gate` compares against a golden hash or does run-vs-run;
- whether `chaos_resume` iterates every `CrashPoint`;
- workspace membership style, `serde_json` availability, and doc paths.

If `MetadataKey` or the payload shape is shared, file the control-plane owner request and block U3/U4's store part on a verified pin.

**U1 — `orch-core::transitions`.** Types, codec, round-trip and version-reject tests.

**U2 — `events.rs` builders and call sites.** Update the seed-gate golden here if U0 finds one; backward compatibility is false, so this is allowed.

**U3 — Main-path recording, ledger write and crash points.**

**U4 — Replay-path recording and ledger write.**

**U5 — Fake knob (if needed), `loop_detection.rs`, and chaos assertions on ledger idempotence.**

**U6 — `orch-loops`** (depends on U1 and U2's field names; can run in parallel with U3–U5). Iterative Tarjan, so deep trees cannot overflow the stack. Unit tests and the CLI with a fixture generated from fakes.

**U7 — Doc amendments.**

## Migration and failure/recovery

**Migration.** None. There are no active users and no backward compatibility, and no feature flag applies. Experiments created before this change have no ledger, so the loader reports every batch as missing.

**Ledger write failure.** The write goes through the same `retry_rpc` and error path as `update_node`. After retries are exhausted, the batch fails as it does today and resume replays it. Overwriting the same key is idempotent, so no new failure class appears.

**Crash before or after the ledger write.** WAL replay re-runs the batch through the replay path and rewrites the record. Duplicate events may be emitted twice; the analyzer deduplicates them on `(batch_seq, child_index)`.

**Known divergence (pre-existing, not fixed).** The main path flags sibling duplicates even when the first sibling was discarded. The replay path uses only `seen`, so after a crash the same child may be classified as a regression instead. The post-crash ledger then shows the replay classification.

Fixing this would change discard counters and `all_duplicate`, which risks plateau and count behaviour. So it is documented in the amendment and a chaos test pins the observed behaviour. The existing `update_node` +1 on `existing == parent` (core skips `increment_visits` in that case) is likewise left as-is.

**Ownership loss.** The existing `ensure_checkpoint_owner("node-commit")` runs before every commit-phase write, including the new one.

**Growth.** One small record per batch, never truncated by checkpoint (unlike the WAL). This is acceptable for now; compaction or rollup is deferred.

**Plateau and game workloads.** `commit_batch`, the scorer interfaces, the counters, `ts_logical` and the plateau observation inputs are all unchanged.

## Acceptance checks

1. **Duplicate event fields.** Every duplicate discard emits exactly one `node-pruned` with `reason = "duplicate"` and `state_hash`, `batch_seq`, `child_index` and `duplicate_cause`. `matched_node_id` is present if and only if a route existed.
2. **Ledger matches events.** The ledger record for `done.seq` holds the matching `Duplicate` edge. In a run with no ring drops:
   - ledger duplicate edges equal `discarded_dup`, and
   - ledger duplicate edges equal the number of duplicate events.
3. **Cycle detection.** On the fake cycle configuration, the store-sourced and event-sourced reports agree on every SCC and member list (source summaries aside). At least one non-trivial SCC contains the configured hashes and has a valid witness cycle.
4. **Crash recovery.** After a crash at every `CrashPoint` (including the new ones) and resume, the store-sourced report equals the uncrashed one for a configuration without discarded-sibling duplicates.
5. **Analyzer unit cases:**
   - 2-cycle → `cycles`;
   - self-loop counted but hidden by default;
   - member with a regression exit → `Leaky`;
   - unexpanded leaf excluded from `terminal_sccs`;
   - hash binding of the root through a duplicate;
   - 100k-node chain completes;
   - output is byte-identical across runs.
6. **Existing tests.** `runner_smoke`, `fast_replay`, `chaos_resume`, `plateau_ladder` and `seed_gate` pass. `seed_gate` stays deterministic run-to-run because every added field is deterministic.
7. **Caveats.** Every report includes the three caveats.

## Verification commands

```bash
# U0 fact checks
rg -n "pub (struct|enum) MetadataKey|fn wal\(|enum CrashPoint|StateHash" crates ../control-plane/crates/determinism-proto
rg -n "golden|expected|hash" crates/orch-server/tests/seed_gate.rs
rg -n "CrashPoint::" crates/orch-server/tests/chaos_resume.rs
rg -n "node-pruned|§6|commit rule" docs .agents/plans .agents/requests

# CI and new checks
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test -p orch-core core_validation
cargo test -p orch-core transitions
cargo test -p orch-loops
cargo test -p orch-server --test loop_detection
cargo test -p orch-server --test runner_smoke --test fast_replay --test chaos_resume --test plateau_ladder
cargo test -p orch-server --test seed_gate
cargo test --workspace --all-features
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
cargo run -p orch-loops -- --events crates/orch-loops/tests/fixtures/fake_cycle.events.jsonl --format json
git status --porcelain
```

No runtime tests have run during planning.

## Main tradeoff

The design adds one store write per batch and a new metadata key family. In return it gets an authoritative edge ledger that is:

- crash-idempotent,
- independent of the checkpoint, and
- independent of the `NodeMeta` schema, whose `state_hash` field is not visible (evidence gap).

Without it, analysis would depend on a lossy, drop-oldest event stream.

## Rejected alternative

Materialize each duplicate as a store node row, e.g. an alias status pointing at the matched node, so that `get_children` and `query_nodes` traverse the full graph natively. I rejected this because it:

- changes tree semantics, node counts, frontier eligibility and `query_nodes` consumers;
- probably requires a new `NodeStatus` value in a shared contract; and
- puts plateau behaviour at risk.

## Uncertain fact that would change the recommendation

**Is `MetadataKey` (and its key namespace) orchestrator-local, or defined in `determinism-proto` or by the store owner?**

If it is shared, I would not add a key family without a control-plane request. Instead I would embed a cumulative transition ledger in the orchestrator-encoded checkpoint value, plus per-batch edges in the WAL intents. That accepts checkpoint growth and a more complex loader.

A secondary gap: `observatory.rs` says payload schemas are observatory's contract. If the owner treats additive `node-pruned`/`node-added` fields as a shared change, U2 waits for that request and pin. U1, U3–U4's ledger and U6 still deliver the analysis from storage alone.
