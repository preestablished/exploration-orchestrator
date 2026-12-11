The central idea is to add a runner-owned graph of recorded canonical transitions and use repeated returns into a closed cyclic SCC as a separate visit-priority penalty. Score stall detection continues to drive the existing escalation ladder. Discovering new canonical states prevents loop confirmation even when scores improve slowly.

This identifies an **observed loop candidate**, not an unwinnable gameplay state: canonical hashes can alias states with different gameplay, and recorded closure does not establish that every possible input remains inside the component.

This is a planning proposal for `feat/plateau-loop-signal` at `36263da`. No tools were used or changes made.

**Evidence and assumptions**

The supplied excerpts establish that:

- Tree edges come from stored child rows; only verified duplicate endpoints contribute duplicate arcs. Unresolved observations remain diagnostic after resolution (`docs/loop-detection.md`, lines 7–19).
- Duplicate observations merge by occurrence key, preserve the first verified endpoint, and retain whether an unresolved projection ever existed (lines 34–39).
- Offline closure already means closure over recorded transitions, with unresolved departures and coverage tracked separately (lines 48–70, 94–96).
- Live and replay commit paths both seal transition capture before observing plateau progress (`experiment.rs`, lines 1755–1780 and 2171–2187).
- Resume adopts all committed store rows, including post-checkpoint rows, before replaying WAL intents (lines 776–906). Those rows must not prematurely become online loop evidence.
- The current ladder advances only on completed score-stall windows and resets on score improvement (`plateau.rs`, lines 366–397).

Assumptions and evidence gaps:

- `AGENTS.md`, `CLAUDE.md`, config validation, checkpoint definitions, policy internals, transition codecs, and existing test bodies were not supplied. Their precise conventions and symbol locations remain unverified.
- Assume transition records and checkpoints are opaque, locally encoded metadata that local crates may extend using the existing store API. If a new shared control-plane or `determinism-proto` field or operation is necessary, that is a **blocking upstream request**.
- Assume serialized commit processing supplies a reproducible application order. Persist that order explicitly rather than assuming dispatch sequence equals completion order.
- Thresholds below are deterministic engineering defaults, not empirically calibrated values.

### 1. Ownership and proposed interfaces

`ExperimentRunner` owns the live graph, the loop detector, and their checkpoint state. The existing transition ledger remains the durable authority for duplicate observations. Event delivery is never an input because its bounded buffer can drop events.

Proposed local types:

| Type | Responsibility |
|---|---|
| `CanonicalGraph` | Pure graph representation and deterministic SCC decomposition, shared with offline analysis |
| `LiveLoopGraph` | Bounded canonical vertices, tree/duplicate arcs, occurrence merging, completeness state |
| `LoopBatchRecord` | Durable, immutable batch outcome summary used to reproduce graph inputs |
| `LoopBatchEvidence` | Completed batch’s discovery, progress, completeness, and internal-return facts |
| `LoopPlateauDetector` | Confirmation counters and penalties for currently eligible components |
| `LoopPriorityView` | Read-only canonical-hash-to-priority-factor view for selection |
| `LoopSignalCheckpoint` | Graph snapshot, occurrence projections, applied-batch identity/order, counters, limits and status |

Proposed interfaces, expressed as signatures rather than implementation code:

- `LiveLoopGraph::apply_batch(record, projections) -> Result<LoopBatchEvidence, LoopSignalError>`
- `LiveLoopGraph::merge_projection(occurrence, projection) -> Result<(), LoopSignalError>`
- `LiveLoopGraph::components() -> &[ComponentEvidence]`
- `LoopPlateauDetector::observe(evidence, score_observation) -> LoopSignalChanges`
- `LoopPriorityView::factor(state_hash) -> f64`
- `PolicyContext::with_loop_priorities(view)`
- `snapshot()` and validated `restore(snapshot)` for both live state owners

The graph uses canonical hashes as vertices. Node IDs remain endpoint-validation and provenance data; they do not create separate vertices for aliased hashes.

### 2. Graph construction, closure, and bounded work

After each completed batch, combine:

1. Parent-child arcs for retained node rows, including exhausted-prune retention.
2. Duplicate arcs whose occurrence has a verified stored endpoint.

Preserve existing prune precedence. Prune-drop, regression, and jobs without captures add no arc. Tree adoption during replay contributes the same tree edge as the original commit.

For duplicate occurrences, retain the existing merge rules exactly:

- Key: `(experiment_id, batch_seq, job_idx)`.
- One authoritative resolved endpoint.
- `ever_unresolved` is an OR across projections.
- A resolved occurrence is no longer *currently* unresolved.
- Conflicting endpoints or endpoint/hash inconsistencies are corruption.

Compute SCCs after every finalized graph update using an iterative deterministic algorithm. Visit vertices and adjacency lists in canonical-hash order. A component qualifies structurally when it is cyclic, has no recorded outgoing arc, and has no currently unresolved departure from any member.

Use these local resource limits:

| Limit | Default |
|---|---:|
| Canonical vertices | 16,384 |
| Distinct arcs | 131,072 |
| Duplicate occurrence keys | 262,144 |
| Sparse applied-batch identities | 262,144 |

Represent completed batches with a contiguous prefix plus a bounded sparse set, so empty batches also have idempotent identities.

The limits bound graph memory and each SCC pass. Check limits before admitting updates. On overflow, permanently disable the loop penalty for that experiment, clear active penalties, and checkpoint the reason. Continue ordinary exploration and full durable transition recording.

Do not evict vertices, sample arcs, or analyze a truncated graph: omitted exits could falsely establish closure. Offline analysis remains uncapped.

Keep three concepts distinct:

| Condition | Meaning and consequence |
|---|---|
| Currently unresolved departure | Known duplicate occurrence without a verified endpoint; vetoes that component |
| Ledger coverage gap | A required batch record is missing or unfinished; prevents claiming a complete live boundary |
| Unexplored or deliberately excluded behavior | Limits what recorded closure means; never evidence of gameplay closure |

Historical `ever_unresolved` does not veto a component after resolution. Offline unknown-tail reporting remains unchanged. The live runner has an explicit applied-batch boundary and need not claim completeness beyond it.

### 3. Confirmation, priority, ladder, and events

A completed batch confirms a loop return only when:

- Its parent belongs to an eligible closed cyclic SCC.
- Every dispatched job has a captured, non-pruned, non-regressing result recorded as a resolved duplicate inside that same SCC.
- At least one such return exists.
- The batch discovers no previously unknown retained canonical hash.
- The existing score observation reports no improvement.
- The batch reaches neither a goal nor a guest-hang outcome.

This deliberately requires stronger evidence for confirmation than for structural SCC membership.

Track confirmations by the component’s exact sorted member set. Other components’ expansions leave its count unchanged. An expansion from that component which fails confirmation resets its count. Component membership changes start a new count. Recorded outgoing edges or unresolved departures immediately invalidate its penalty.

Any newly discovered retained canonical state or genuine score improvement resets all loop confirmation counts. Discovery is measured against the graph’s logical applied history, not the resume-time `SeenMap`, which already contains adopted tail rows.

Apply this factor to every selectable member of the confirmed component:

| Confirmations | Priority factor |
|---|---:|
| 0–1 | 1 |
| 2 | 1/2 |
| 3 | 1/4 |
| 4 | 1/8 |
| 5 or more | 1/16 |

Multiply existing nonnegative candidate weights by this factor immediately before final normalization and sampling, after existing temperature transformations. Apply it to ordinary and backtrack selection paths. Do not change visit counts, duplicate streaks, frontier membership, pruning, or random-draw count.

This provides faster de-prioritization without deleting candidates or claiming a fairness guarantee.

Leave `StallDetector` and `EscalationLadder` semantics unchanged:

- Score windows still emit `stall-detected`.
- Score observations alone advance or reset the ladder.
- Loop evidence creates no synthetic stall window or score improvement.
- New-state discovery resets loop confirmation, but does not reset the existing score ladder.
- Existing `window_n == 0` and ladder-level settings retain their score-path meaning; they do not become loop feature flags.

Consequently, flat scores with continuing state discovery retain baseline score escalation but receive no loop penalty.

Add local events:

- `loop-priority-changed`: sorted members, confirming batch, old/new factor, confirmation count.
- `loop-priority-cleared`: previous members and reset reason.
- `loop-signal-unavailable`: resource-limit reason and counts.

Emit only on factor or availability changes. Event timestamps follow the existing expansion counter. Delivery remains best effort; replay can repeat events, so include batch identity and a deterministic change identity. Existing `duplicate-transition`, `stall-detected`, and `escalation-changed` meanings remain intact.

### 4. Control flow and exact change points

Both commit paths should finish through one shared batch-finalization helper:

1. Complete existing commit decisions and scorer replay.
2. Persist `LoopBatchRecord` in the existing transition metadata record before sealing.
3. Seal the batch.
4. Advance existing expansion bookkeeping.
5. Apply its graph delta and merge authoritative duplicate projections.
6. Produce the existing score observation once.
7. Update loop confirmation using that observation.
8. Emit existing and new events, then run existing rebin handling.
9. Make the resulting priority view available to subsequent selection.

`LoopBatchRecord` contains the retained tree-edge outcomes, per-slot result dispositions, and the score/node observation input. Duplicate endpoint authority stays in the ledger, allowing later resolution of an earlier unresolved occurrence.

Concrete edits:

| Location | Proposed change |
|---|---|
| New `crates/orch-core/src/canonical_graph.rs` | Deterministic pure SCC implementation |
| New `crates/orch-core/src/loop_signal.rs` | Bounded live graph, evidence and priority-view types |
| `crates/orch-core/src/plateau.rs` | Add `LoopPlateauDetector`; preserve existing score detector and ladder |
| `crates/orch-core/src/lib.rs` | Export new modules |
| Policy implementation defining `PolicyContext` | Add the view and apply its factor at every weighted selection path; source path is an evidence gap |
| `crates/orch-server/src/loop_analysis.rs` | Consume shared SCC decomposition; preserve report contract |
| `experiment.rs`, selection at 1336–1363 | Supply `LoopPriorityView` |
| Both finalization blocks at 1755–1780 and 2171–2187 | Use shared finalization and identical loop inputs |
| `observe_score`, 2233–2273 | Return its observation for loop evaluation while preserving current events |
| `record_duplicate`, 2414–2435 | Feed persisted ledger projections into the graph adapter |
| Resume, 765–991 | Restore logical graph state and stage tail evidence until replay application |
| Checkpoint construction, 2638–2717 | Include loop snapshot and applied-batch state |
| Local checkpoint definitions/codecs | Add the snapshot and bump format version; definition path is an evidence gap |
| Local `BatchCapture` codec | Add the durable batch summary; definition path is an evidence gap |
| Local event payload definitions | Add loop events |

No wire configuration additions are proposed. Constants and typed invariants supply the defaults. Document that decision in `docs/config-validation-rejections.md`; retain existing config rejections.

### 5. Checkpoint, failure, and recovery

Checkpoint the graph itself. Reconstructing it from all current node rows would expose post-checkpoint edges too early and could change selection.

The snapshot includes vertices, arcs and provenance, occurrence resolution state, applied-batch identities/order, component confirmations, active factors, resource limits, and availability status. Use sorted serialization.

On resume:

- Restore this snapshot independently of the rebuilt tree.
- Validate snapshot endpoints against stored rows.
- Do not admit adopted tail rows until their batch is logically applied.
- Replay finalized `LoopBatchRecord`s without reinterpreting adopted children as new duplicate outcomes.
- Apply each batch’s confirmation and discovery effects once.
- Allow repeated projections to resolve occurrences, but never count the same batch as another return.
- Before fresh selection, finish required replay and recompute component eligibility.

A durable batch summary is necessary because replay’s adoption branch reports committed children (`experiment.rs`, lines 1938–1962). Counting replay results directly would confuse historical discovery with repeated returns.

Failure behavior:

- Persistence failure uses existing retry/error behavior; no unpersisted loop effect influences selection.
- A crash after seal but before graph application is recovered from the batch summary.
- A crash after graph application but before checkpoint restores the earlier snapshot and reapplies the tail once.
- Conflicting endpoints, invalid snapshot references, or missing/unsealed records claimed by the checkpoint as completed produce `DataLoss`.
- Unfinished replay-tail records remain pending until replay finishes them.
- Resource overflow disables only the new signal and persists that state.
- Pause checkpoints preserve loop state; resume adds no observation merely because the process restarted.

Bump the local checkpoint format and reject older formats explicitly. No migration or compatibility reader is required.

### 6. Dependency-ordered implementation units

1. **Specify the behavior and baseline fixtures.** Define qualification, limits, priorities, events, and checkpoint invariants. Record unchanged base expectations.
2. **Implement pure graph decomposition.** Cover canonical aliasing, cyclic singletons, outgoing edges, deterministic ordering, and offline report parity.
3. **Implement bounded graph and plateau signal.** Add occurrence merging, completeness checks, confirmation resets, and factors.
4. **Extend local durable formats.** Add batch summaries and checkpoint snapshots, version rejection, and validation.
5. **Integrate both commit paths and recovery.** Share finalization and prevent adopted-tail leakage.
6. **Integrate selection and events.** Apply factors consistently without changing random draws when factors are one.
7. **Complete fake-backed acceptance and documentation.** Run the gates and record limitations.

Deliver a design note at `docs/plateau-loop-signal.md`, a December 11, 2026 plateau-rules amendment, and update `docs/loop-detection.md` to replace its plateau-deferral statement with the implemented behavior. Update existing as-built material in its current location; do not create the absent `.agents/docs` hierarchy.

The amendment should distinguish advisory first-review B18 from the separate Observatory B18. It should state that this work provides recorded-loop evidence, without implementing an unwinnability oracle.

### 7. Acceptance and test expectations

Acceptance requires all of the following:

- An ancestor return forms the same two-state SCC reported offline.
- A self-loop qualifies as cyclic.
- The second qualifying completed batch lowers every selectable member’s factor to `1/2`; subsequent confirmations follow the table exactly.
- Replaying one occurrence repeatedly never supplies additional confirmation.
- New retained hashes prevent loop confirmation despite flat scores.
- Scores within the existing epsilon do not count as improvement; a later score exceeding the existing best-plus-epsilon threshold clears loop confirmation.
- Outgoing arcs, currently unresolved departures, and changed membership invalidate penalties.
- Resolving an occurrence restores eligibility while retaining `ever_unresolved`.
- No-capture, prune-drop, regression, guest-hang, and mixed-result batches cannot confirm a return.
- Coverage gaps cannot produce a positive closure decision.
- Exceeding any cap produces no classification from a partial graph.
- With identical logical ledger inputs, uninterrupted execution and crash/resume produce identical graph state, factors, counters, subsequent selected nodes and intent knobs.
- Tail rows adopted before WAL replay do not affect earlier decisions.

Existing expectation changes and parity:

| Suite | Required treatment |
|---|---|
| `loop_detection` | Preserve existing arc, provenance, sealing and report assertions; add live-factor assertions |
| `loop_parity` | Preserve ledger semantics; intentionally update selection expectations only after qualifying loops |
| `plateau_ladder` | Preserve score-window, ladder, rebin and existing-event expectations |
| `fast_replay`, `chaos_resume`, `pause_resume` | Compare new graph/counter/priority state and selected intents; add crashes around seal/application |
| Checkpoint codec/golden tests | Update format/version expectations and add invalid-snapshot cases |
| Non-loop fixtures | Require base parity for selections, intents, existing events and reports |

Actual assertion names cannot be listed from the supplied excerpts. Treat those suite-level changes as mandatory review targets, not claims about inspected tests.

Use fake-backed fixtures only. Run the unchanged fixtures on `36263da` and the implementation with the same seeds and budgets. Include flat-score discovery, acyclic duplicate returns, and ordinary ladder progression in that comparison.

Proposed new focused commands:

```sh
cargo test -p orch-core --all-features canonical_graph
cargo test -p orch-core --all-features loop_signal
cargo test -p orch-server --test plateau_loop_signal -- --nocapture
cargo test -p orch-server --test loop_detection -- --nocapture
cargo test -p orch-server --test plateau_ladder
```

Required workspace gates:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test --workspace --all-features
cargo test -p orch-server --test seed_gate
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
cargo test -p orch-server --test plateau_ladder
```

No commands or tests have been executed for this proposal.

**Tradeoff and rejected alternative**

The main tradeoff is bounded full SCC recomputation after each batch: it is straightforward to audit and reproduce, but costs linear work in the retained graph and stops supplying the signal after a resource limit. Conservative loss of the optimization is preferable to inventing closure through truncation.

A credible alternative is an incremental SCC index. It could reduce normal batch cost, but complicates component merges, unresolved-departure accounting, checkpoint restoration, and confirmation ownership. Start with bounded recomputation unless measured fake-backed workloads show it dominates batch processing.

The most consequential uncertain fact is whether existing metadata supports the durable batch summary and graph checkpoint entirely through local codecs. If it does not, deterministic replay requires a blocking upstream contract request; an event-derived or resume-time reconstructed approximation would not satisfy this design.
