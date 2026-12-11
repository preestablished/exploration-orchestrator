The central idea is to preserve duplicate transitions as directed graph edges, then analyze that observed graph offline with strongly connected components (SCCs). Duplicate edges must survive even though duplicate children are discarded from the search tree. Analysis remains descriptive: it does not change scheduling, pruning, plateau observations, or termination.

Storage should hold the authoritative graph journal. The existing event emitter remains a best-effort projection because its bounded, drop-oldest behavior cannot guarantee a complete event log.

This proposal is based only on the supplied excerpts. No inspection, implementation, or verification has run.

**Ownership and contract boundary**

The orchestrator owns duplicate classification, journal persistence, recovery, offline analysis, tests, and the dated documentation amendment. Observatory owns its event payload contract; control-plane owns any required shared-contract changes.

Use the existing generic metadata operations for graph storage. Do not add a real store adapter or a shared edge RPC. Before introducing shared event vocabulary or extending a closed shared metadata-key type, submit the required control-plane owner request and verify a usable contract pin. The available sibling dependency establishes availability, not approval or pin suitability.

There are two material evidence gaps:

- The excerpts do not show metadata-key construction, complete WAL/checkpoint schemas, or existing recovery helpers. The design requires orchestrator-owned metadata keys and recoverable, stable batch identities.
- A duplicate does not always have a demonstrated match. `ChildCommit::duplicate_route` is optional; ordinary batching marks siblings duplicate before knowing whether an earlier sibling will become a node. A scorer duplicate flag can also lack a shown orchestrator match. A hash alone cannot supply an existing `NodeId`.

The proposed invariant is that every finalized duplicate transition has a real matched search node. Resolve and validate matches before publishing a batch’s effects. An unresolved match produces a recoverable failed-precondition error; it must never become an invented edge or a silently omitted duplicate. Establishing that valid game workloads satisfy this invariant is an implementation gate.

**Proposed types, interfaces, and boundaries**

These are proposed names, not existing APIs.

| Boundary | Proposed interface or type | Responsibility |
|---|---|---|
| `orch-core` commit logic | `DuplicateTransition { parent: NodeId, matched_node: NodeId, state_hash: StateHash }` | Represent a resolved duplicate independently of child disposition. |
| `orch-core` commit result | `ChildCommit { disposition, node_id, duplicate_transition: Option<DuplicateTransition> }` | Preserve prune precedence while exposing duplicate evidence. Replace the narrower route field once callers migrate. |
| New orchestrator journal module | `ObservationId { batch_seq, child_ordinal }` | Identify an observation consistently across retries and resume. Include experiment identity in its storage namespace. |
| Journal schema | `BatchGraphRecord { version, batch_seq, nodes, duplicate_events, decision_digest }` | Persist immutable graph facts and bind them to the batch decision. |
| Journal schema | `GraphNodeRecord { node_id, parent_node_id, state_hash }` | Supply state membership and ordinary parent-to-child edges, including root registration. |
| Journal adapter | `prepare_batch`, `complete_batch`, `read_batches` | Provide idempotent writes, completion tracking, and deterministic enumeration. |
| New `orch-graph` workspace library | `from_events`, `from_store`, `analyze` | Normalize inputs, validate references, construct the graph, and compute SCC reports. |
| New `orch-graph` binary | `orch-graph --events …` or `--graph …` | Read local artifacts and emit deterministic JSON. No service connection is required. |

Use the repository’s existing hash type and serialization convention; their definitions are not supplied. Node IDs in event payloads remain decimal strings, consistent with `events.rs`.

`from_store` should accept the existing `SnapshotStoreClient` boundary, allowing common fakes to exercise stored-graph analysis. The CLI’s `--graph` input is a frozen export of that graph. A production store transport remains deferred.

The graph library should depend on graph records and client/core types, not on the server runner. Server code adapts runtime decisions into those records. A versioned, orchestrator-owned journal codec supplies durable event-log exports and stored-graph exports.

**Data flow and exact change points**

1. **Resolve duplicate evidence in core commit processing.**

   In `crates/orch-core/src/commit.rs`, around the prune branch at lines 261–281 and duplicate branch at 283–295, resolve duplicate observations independently of the eventual disposition.

   Prune retains precedence. A child marked both prune and duplicate can therefore produce a pruned node and a duplicate observation. Preserve cell accounting, frontier behavior, goal handling, regression rules, and visit-count behavior.

   Resolve sibling matches against the sequential batch decision state. Do not treat the precomputed sibling hash set as proof that a node exists. Validate the entire decision before applying externally visible effects.

2. **Record both normal and recovery decisions consistently.**

   In `crates/orch-server/src/experiment.rs`:

   - At lines 1519–1551, retain stable child ordinals and distinguish duplicate hints from resolved matches.
   - At lines 1554–1564, retain the ownership check and produce a validated batch decision.
   - Before the per-child store writes beginning at 1566–1589, persist the prepared graph record.
   - At the duplicate handling around 1668–1686, publish the recorded duplicate event through the common helper.
   - In the recovery path around 1877–1902 and 1965–1991, consult the journal before adoption or reclassification. Adoption of an already-created child must not suppress other observations from that batch.

   Both paths must use the same duplicate-recording helper. Recovery must use the original matched node rather than choosing whichever node now occupies the seen-map entry.

   There is an existing asymmetry worth preserving during this change: in-memory visit updates exclude self-matches, while the shown store updates do not. Characterize that behavior in tests; changing visit semantics would be a separate decision.

3. **Persist graph facts without growing node attributes.**

   Add `crates/orch-server/src/graph_journal.rs` and an orchestrator-owned codec module.

   Store root registration, admitted node records, and duplicate observations under versioned metadata keys. Use a manifest or high-water record to enumerate batches because the shown client has no metadata-list operation.

   Persist records per batch rather than appending an ever-growing adjacency list to `NodeAttrs`. Repeated observations remain distinct through `ObservationId`; SCC construction may deduplicate endpoint pairs.

   For the same observation ID, identical content is an idempotent retry. Different content is corruption or nondeterministic replay and must fail visibly.

4. **Add explicit duplicate events.**

   In `crates/orch-server/src/events.rs`, add a builder for a proposed `duplicate-transition-recorded` event containing:

   - Schema version and stable observation ID.
   - Parent node ID.
   - Matched node ID.
   - State hash.
   - Batch sequence and child ordinal.

   Keep existing `node-pruned` events and discard counters. The new event records the transition that pruning currently hides.

   Event-only analysis also needs node/hash registration for roots and admitted nodes. Add a proposed `graph-node-recorded` event rather than assuming the existing `node-added` payload contains a hash—it does not in the excerpt. Both event additions require the owner approval and verified pin described above.

   Persist these logical events in the journal before best-effort emission. A journal export is the complete durable event log; an Observatory capture may be incomplete.

5. **Extend checkpoint coverage.**

   Around `effective_checkpoint_seq()` and WAL deletion at lines 2435–2455, cap checkpoint coverage at the first batch whose graph journal or required commit effects remain incomplete, as well as the existing replay-queue boundary.

   WAL deletion must never remove the material needed to finish a prepared graph record.

6. **Add offline analysis and documentation.**

   Add:

   - `crates/orch-graph/src/lib.rs`
   - `crates/orch-graph/src/main.rs`
   - `crates/orch-graph/tests/loop_analysis.rs`
   - Synthetic fixtures under `crates/orch-graph/tests/fixtures/`
   - `docs/loop-detection-amendment-2026-12-10.md`

   Link the dated amendment from the existing orchestrator-owned commit-rules and events documents. Their exact paths are an evidence gap; the supplied material does not establish them. Do not invent `.agents/docs` paths.

   The amendment should explain duplicate recording, durability, recovery, event fields, and graph-analysis limits. Reference Exploration Orchestrator ARCHITECTURE §4, API §6, and Phase 5 Closed Loop as roadmap references, without treating them as evidence of implemented behavior.

**Offline report semantics**

Construct a directed graph using ordinary parent-to-child edges plus duplicate parent-to-match edges. Compute SCCs with a deterministic iterative algorithm, such as Kosaraju, and sort output independently of ingestion order.

Report:

- Every SCC and its member node IDs and canonical state hashes.
- Cyclic SCCs: multiple members, or a singleton with a self-edge.
- Terminal SCCs: no observed outgoing edge to another SCC.
- Attractor candidates: cyclic terminal SCCs in the observed graph.
- Reachable terminal components for each component.
- One deterministic witness cycle per cyclic SCC.
- Input coverage, dangling references, missing records, sequence gaps, and unresolved observations.

Do not enumerate every elementary cycle; their number can be exponential.

A terminal singleton without a self-edge is a terminal SCC, but not evidence of a loop. Neither a terminal SCC nor an attractor candidate proves a workload trap or soft lock. Sampling can omit exits, and canonical hashing can merge gameplay-distinct states when volatile fields are ignored. Include those limitations in the report itself.

A structurally incomplete input may produce a report marked `incomplete`, with a distinct exit status. It must not produce an unqualified closure claim. Even complete journal coverage means complete recorded observations, not exhaustive exploration.

**Dependency-ordered implementation units**

1. **Establish prerequisites.** Verify shared-contract approval and pin, metadata-key extensibility, stable WAL identities, and whether valid duplicate hints can lack a committed match.
2. **Add core transition results.** Resolve matches and return typed duplicate observations; characterize existing commit effects.
3. **Add the journal and recovery protocol.** Implement immutable batch records, enumeration, completion tracking, and checkpoint coverage.
4. **Wire normal and resume paths.** Persist before external commit effects, then mirror events through the existing emitter.
5. **Add the offline library and CLI.** Normalize both inputs, validate coverage, compute SCCs, and generate deterministic reports.
6. **Exercise fakes and amend documentation.** Complete fault tests and game-workload regressions before considering the feature accepted.

Each unit should have observable checks before the next depends on it.

**Failure, recovery, and migration**

Use this ordering for a batch: validate the decision, reserve its journal position, persist the prepared record, apply existing commit/store effects, mark the record complete, and emit the live projection.

A crash after reservation but before preparation leaves an explicit incomplete position. A crash after preparation reuses the original decision. A crash during node creation resumes through existing adoption behavior while retaining all duplicate observations. Any uncertain write is retried idempotently. Conflicting stored content stops recovery.

Prepared records may reference sibling nodes whose creation is pending. Offline analysis must expose that incompleteness until recovery finishes. This requires sufficient replay material in the WAL or prepared decision; the supplied excerpts do not establish that it exists today.

Journal write failures stop batch finalization. Observatory outages continue to follow existing bounded-emitter behavior; they do not erase durable events.

Active users and compatibility requirements are explicitly absent, so introduce the new journal/checkpoint version directly without feature flags or dual-format operation. Older artifacts cannot reconstruct missing duplicate transitions. Reject them as unsupported or report their coverage as incomplete; do not backfill guessed edges.

No plateau integration is included. Preserve the existing best-committed-score—or parent-score fallback—observation path. Observatory UI, real hypervisor/store work, and real hand-play analysis remain deferred.

**Observable acceptance checks**

The implementation is acceptable when:

- Self-loops, ancestor returns, cross-branch returns, sibling duplicates, and prune-plus-duplicate cases contain the correct parent, matched node, and hash.
- Two separate observations of the same edge remain two durable records; replaying either does not create another logical observation.
- An unresolved match fails explicitly before batch effects are published.
- Crashes before and after journal writes, during node creation, and around checkpoint/WAL deletion converge to the same logical records as uninterrupted execution.
- An overflowing or unavailable event sink leaves the journal complete and event-capture analysis visibly incomplete.
- Event-export and stored-graph analysis produce identical normalized reports.
- Fixtures distinguish acyclic graphs, self-loops, cyclic SCCs with exits, cyclic terminal SCCs, and terminal singletons.
- Existing game fakes and plateau tests retain their expected behavior.

Extend `tests/support/mod.rs` with journal-write fault injection and inspection. Add `crates/orch-server/tests/loop_detection.rs`; exercise the supplied smoke, replay, chaos, seed, and plateau suites.

Exact proposed verification commands, run from the workspace root:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test -p orch-core core_validation
cargo test -p orch-core duplicate_transition
cargo test -p orch-graph --all-features
cargo test -p orch-server --test loop_detection
cargo test -p orch-server --test runner_smoke --test fast_replay --test chaos_resume --test plateau_ladder
cargo test -p orch-server --test seed_gate
cargo test --workspace --all-features
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
cargo run -p orch-graph -- --events crates/orch-graph/tests/fixtures/events.jsonl --format json
cargo run -p orch-graph -- --graph crates/orch-graph/tests/fixtures/stored-graph.json --format json
```

The new test filters and fixture names above are implementation deliverables. Seed-gate event hashes will change when approved events are added; update expected values only after verifying deterministic payloads and explaining the added records.

The main tradeoff is durable write and recovery complexity in exchange for trustworthy duplicate history. SCC computation itself is straightforward; retaining the edges through crashes is the substantial work.

A credible rejected alternative is reconstructing everything from existing Observatory events. It is cheaper, but current duplicate events omit the matched node and state hash, node-added events omit state hashes, and the emitter can drop events.

The uncertain fact most likely to change this recommendation is whether valid duplicate hints can lack an existing orchestrator node. If they can, the proposed matched-search-node invariant is unsuitable: the graph would need separate observation-state vertices and explicit mappings to search nodes, rather than treating those inputs as recoverable failures.
