Perform focused implementation-plan confirmation of the revised plan below. Verify whether the external review corrections work through the cited paths and failure boundaries. Pay close attention to the Deterministic pre-mutation preview/CAS and replay classification, raw goal veto, member-local sample gates, loop epoch/L3 bounds, Fast pre-replay gap, visit bookkeeping, pinned toolchain, and causal parity comparator. State unresolved material blockers with exact source evidence and minimal correction. Distinguish implementation details from blockers. If none, say No unresolved blockers. Do not use tools, implement, edit or delegate.

--- 00-overview.md ---

# Plateau loop signal

**Status: Blocked**

Independent review findings have been incorporated. Focused panel confirmation is pending. Implementation has not started. Target branch is `feat/plateau-loop-signal` at `36263da`, the supplied tip of `feat/loop-detection` (PR #2).

## Application context

```json
{
  "application_context": {
    "has_active_users": false,
    "backward_compatibility_required": false,
    "feature_flags": "not-applicable",
    "confirmation_digest": "1f12df790b20598b853e8a52da443dc72492eecfd97ca73ee29cb55a63f31cf8",
    "confirmed_at": "2026-12-11T06:23:00Z"
  }
}
```

The invocation supplied Matt's December 10 confirmation. Ship without a feature flag. Use fresh experiments for an incompatible local checkpoint format.

## Outcome and scope

Use observed recurrence in closed cyclic components of canonical state hashes to accelerate escape from live loops. Prove that flat scores with continuing discovery receive no loop-specific penalty. Preserve deterministic selection and ladder behavior when running with the same ordered history. Use existing fakes and retain base parity whenever no loop signal applies. Keep the feature local to the orchestrator, with no Observatory UI, real infrastructure, hash changes, workload tuning or private artifacts.

## Repository anchors

`BatchCapture` captures and seals duplicate occurrences. Tree rows record retained children. The offline analyzer supplies a reference for observed closure under complete coverage. `ExperimentRunner` has two commit paths and applies the ladder after a completed batch. The runner passes the ladder snapshot into selection and synthesis and checkpoints it with progress and the scorer archive. See [evidence](research/brief.md) and [verified addenda](research/verified-addenda.md).

## Plan map

- [Online evidence](01-online-evidence.md) defines canonical graph, coverage and recurrence.
- [Plateau and selection](02-plateau-and-selection.md) defines ladder acceleration, events and candidate priority.
- [Runner, recovery and docs](03-runner-recovery-and-docs.md) defines commit and checkpoint boundaries and publication targets.
- [Execution handoff](04-execution-handoff.md) defines implementation order and test gates.
- [Design decision](research/decision.md) records panel comparison and tradeoffs.

## Selected design

After a batch seals, add its recorded tree and duplicate arcs to a bounded graph. A local forward-and-reverse probe identifies a terminal cyclic set around the expanded state. Three qualifying member batches with at least 16 verified return slots lower that set’s priority. Each score-improvement epoch can spend one early step, with L3 as the maximum resulting level. Subsequent ordinary scoring keeps its window rules. Keep recovery's graph prefix in the local checkpoint and persist deterministic slot decisions before writes and freeze the online projection at first seal to prevent tail data from influencing earlier decisions.

This changes core plateau and policy, runner capture and local persisted formats. Fast supports out-of-order completions. Unrecovered checkpoint gaps and resource limits remove the loop adjustment and leave ordinary score-based plateau available. No shared-proto dependency has been identified. Known risks are canonical hash aliasing, incomplete action coverage, and a pre-existing strict Clippy failure with a recorded maintenance fix. See the work packages for release gates.

## Panel verification

All three seats completed proposals, both focused parts of the first refinement round, and the focused follow-up. No retries or substitutions were needed. Final shared reviewed packet SHA-256 is `769787a42d463e4c0180ca161e9c52b3bc68163804dd8d67a03ca1ed1bfeb546`. Subsequent local corrections make confirmed membership require the exact same terminal set after a member batch, tighten its tests, clarify recovery terms, and correct the parity script. See [dispositions](research/refinement/dispositions.md).

At the pinned base, fmt, build, plateau_ladder, seed_gate and a repeated parity transcript passed. Strict Clippy hit a pre-existing stable lint with separate maintenance in PR #1. Strict Clippy passes on the pinned Rust 1.95.0 toolchain. The bounded-reachability identity matched an independent SCC oracle on 262,144 small graph/parent cases. Feature implementation and its gates are future work.

## Decisions for Matt

None. See the independent review ledger at [dispositions](research/plan-reviews/dispositions.md).

--- 01-online-evidence.md ---

# Online loop evidence

Add proposed `orch_core::loop_signal` under `crates/orch-core/src` and export it through `lib.rs`. The pure module owns the graph, applied sequence coverage and confirmation. The runner owns one instance per experiment. The offline analyzer remains the independent oracle and continues to report historical ledger enrichment.

## Admission

A proposed `LoopBatch` carries dispatch sequence, parent canonical hash and one validated outcome per expected job. An outcome is one of these:

| Outcome | Graph evidence | Counts as a return |
| --- | --- | --- |
| Retained child, including exhausted prune or a replay adoption | Parent to child hash. Novelty is absence from the prefix before applying any slot of this batch. | Only if the job verdict is live (`JobVerdict::Ok`), its hash was in the prefix and the arc is inside the eligible set |
| Resolved duplicate | Parent to the verified target hash | Only inside the eligible set |
| Unresolved duplicate at first seal | No arc | Never |
| Missing, abandoned, no capture, prune-drop, regression | No arc | Never |

A slot in the last row or a retained guest-hang slot prevents confirmation for its batch. These observations define a coverage gap for that attempted action and clear a member's current penalty. They do not poison the whole experiment or permanently veto the source. Interpret closure only over the measured tree and duplicate graph. The unresolved slot withholds confirmation for that batch. A match before seal takes precedence over `saw_unresolved`. A later match enriches the durable offline ledger. The already finalized online evidence remains fixed. Goal status and score improvement additionally veto actuation.

Seed the root exactly once. Keep one vertex per canonical hash and one arc per ordered hash pair. Validate durable row scope, retained tree parent, and resolved target/hash identity in the server. Then gate on availability and applied sequence before consulting the logical graph. A verified endpoint absent from the admitted graph and current retained children is incomplete evidence, for example an adopted future Fast row. Clear the active adjustment and persist an unavailable reason. A contradictory row identity is data loss. Once unavailable, accept subsequent valid batches through the ordinary path without consulting the cleared graph.

## Ordered coverage and bounded cost

Track the first sequence not covered by a contiguous applied prefix, plus a sorted set of applied sequences above it. Advance the prefix across any contiguous entries after each admitted batch. A repeated sequence below the prefix or present in the sparse set is already applied. Apply fresh batches in the runner's serialized commit order. The sparse set has a fixed cap of 256. An arbitrarily delayed lower batch can hold the prefix, so the set is not assumed to be bounded by in-flight width. Missing whole-sequence coverage on resume and capacity excess latch unavailable. Graph input continues to be captured independently.

Preflight additions using the batch delta before admitting it. Cap the graph at 32,768 hashes and 131,072 unique arcs. On resource overflow, release graph and confirmation state and use ordinary plateau behavior for the rest of the run. Emit the unavailable event from package 2. Default expansion budget is unbounded and node budget is one million, so some runs can exceed these explicit signal limits. Repeated arrivals on an existing arc do not consume more capacity. Never evict edges or infer closure from a truncated graph.

When every expected job is a resolved or retained return and there is at least one slot, probe from the parent. Run an iterative forward walk, bounded at 1,024 reached hashes and 8,192 inspected arcs. Build a reverse scratch adjacency over those arcs. A reverse walk must reach the whole forward set. Require at least two hashes or a singleton self-edge. Require all returns in this batch to land within the resulting sorted member set. A cap exceeded by the probe withholds this batch's evidence. A graph at the exact bound is evaluated. No runtime scan of historical rows or full SCC decomposition is needed.

## Recurrence and invalidation

Apply the member-parent scope and sample threshold below. Keep at most one confirmed component plus one provisional streak. After confirming, keep its adjustment across expansions from other components, including discovery elsewhere. A parent is a confirmed member by canonical hash. A member reinforces the adjustment only when the batch qualifies and the probed set equals the confirmed set exactly. Increase its count up to six without another threshold crossing. Any other batch from a member clears the confirmed adjustment, including a bounded probe that withholds evidence or discovers a different SCC. If the different SCC qualifies and the current parent belongs to the provisional set or there is no provisional set, start its provisional streak at one. A different component reaching its own threshold replaces the confirmed component. After each admission, any retained confirmed set remains terminal and cyclic in the current graph. Genuine score improvement, rejected score, goal, or unavailable state clears both. Additions from a nonmember source cannot open a confirmed terminal set. Extending an existing loop therefore takes new positive evidence from its members.

## Acceptance

Run `cargo +1.95.0 test -p orch-core loop_signal`. Exercise self-edge, two-state ancestor return, the three-hop A→B→C→A cycle probed from A, known exit, unresolved first seal, alias rows, mixed and empty batches, flat-score discovery and inhibited closure upstream of a one-way path. A nonmember discovery after confirmation preserves its penalty. An observed exit or capped probe from a member clears it. If A→C joins C to confirmed {A,B}, with C→A already recorded, clear {A,B} and start {A,B,C} at one. Restore the intervening checkpoint with no stale adjustment. An abandoned slot from a tracked member clears that set. Later fully observed returns can qualify. Permute input arcs and compare sorted snapshots. Compare complete graph classification with the offline oracle in the server fixture in package 3. Test both graph caps, both probe caps and sparse-prefix limits at exact fit and one beyond. Test reordering, duplicate application and valid batches after latching. At structural caps, checkpoint encoding/restore must pass.

## Executable state contract

The eligible set is the probed forward closure when it is cyclic and every reached hash can return to the parent. Inspect outgoing arcs one at a time, count each distinct outgoing arc from the reached set once, and check the 8,192 limit before inserting reverse scratch. Stop before admitting a 1,025th hash or an 8,193rd arc. Test a single high-fan-out vertex with an instrumented iterator. Core offline-oracle comparison stays in the server crate.

Proposed interfaces are `LoopSignal::apply(LoopBatch, LoopVeto) -> Result<LoopOutcome, LoopError>`, `snapshot() -> LoopSnapshot`, and `restore(LoopSnapshot) -> Result<Self, LoopError>`. `LoopBatch` has sequence, parent hash and ordered projected slots. `LoopVeto` contains score-improved, invalid-score and goal flags. `LoopOutcome` carries whether this sequence applied, threshold crossing, confirmed members/count and a first unavailability transition. Durable availability reasons are `vertex_cap`, `arc_cap`, `sparse_cap`, `resume_gap`, `future_endpoint`, `terminal_partial`, and `checkpoint_bytes`. Probe limits withhold this batch's evidence. They do not change availability. Test every reason with a subsequent valid duplicate batch, once directly at the responsible boundary and through a restored snapshot.

Use consecutive **member-parent** observations in actual applied order. With no provisional set, the first qualifying probe starts one. A nonmember batch leaves an existing provisional set alone. Finish, clear, or restart that set before tracking another. A member returning into a different eligible set clears the old set and starts the new one at one. A member's nonqualifying batch clears its streak. A confirming batch needs at least **three eligible member batches and 16 verified return slots** across the streak. Count slots once by batch and slot, saturating at 16. For K=1, three returns do not qualify and 16 uninterrupted member returns can qualify if still selectable. The same-batch-16 case still needs three batches. Persist provisional counters separately. On confirmation set penalty count to three. Increment that count on each later confirmed-member return up to six. An unrelated confirmed set remains until replaced or invalidated. Global score improvement, invalid score and goal clear both sets. Test interleaved outside discovery and member discovery separately.

Discovery denotes a newly **admitted** canonical hash, even for an exhausted retained row. Prune-drop, regression and unresolved duplicate slots withhold that batch's confirmation. Old unresolved records remain in the ledger but do not permanently veto a component. Their unresolved departure cannot prove an exit or a return. This makes a newly captured, discarded exit and its unresolved sibling consistent. A resolved pre-seal match supplies an arc. Confirm again only after new qualifying evidence. A raw goal on any successfully scored slot vetoes the signal for that batch, including a discarded duplicate. The base still reports an experiment goal only for a committed goal. Test the discarded and unresolved sibling case, three later eligible batches with 16 slots total, and a goal-hit duplicate. Epsilon uses the existing best-score baseline across observations. Equality does not reset it, and a later aggregate rise strictly over epsilon does. Scored duplicate values do not enter the retained-or-parent score observation.

--- 02-plateau-and-selection.md ---

# Plateau and selection

Depends on the evidence contract in package 1. In `crates/orch-core/src/plateau.rs`, add a proposed `EscalationLadder::apply_observation_with_loop` that takes the existing score observation and whether a loop threshold was crossed. Preserve `apply_stall_observation` for callers that have score evidence only. In the runner, keep one score observation per completed batch using today's best-committed/parent choice. Genuine improvement (`score > best + epsilon_s`, or first observation) clears loop confirmation and resets the ladder normally. A goal batch or invalid score clears confirmation and cannot accelerate the ladder through loop evidence. Invalid scores preserve the existing absence of a score observation.

## Threshold and effects

Confirm after three consecutive qualifying member batches and at least 16 return slots as described in package 1. At confirmation set the penalty count to three and cap later increments at six. Starting on confirmation, subtract `0.25 * (count - 2)` from each candidate's total priority if the candidate tree record’s `state_hash` belongs to the active component. The cap is 1.0. Retain it across nonmember expansions as specified in package 1. Clear it on disqualifying member evidence or score improvement. In the default weighting, 0.25 is one quarter of the normalized score term’s full range and about 0.83 units of the logarithmic visit term. Treat it as a bounded bias rather than a guarantee of leaving the loop. In `crates/orch-core/src/policy/mod.rs`, add a proposed `PolicyContext::with_loop_penalty` accepting a borrowed sorted member slice and the capped decrement. Apply it once after the L3 depth bonus in `candidate_snapshots`. Preserve the zero case by skipping arithmetic. Softmax and staged softmax use the adjusted score before temperature. UCB adds the existing exploration term based on real visits. Stage bucketing, candidate ordering rules and RNG draws stay on the existing policy paths. No synthetic visit increments, pruning, eviction, or changed visit counters.

Apply the genuine score-window transition first. A threshold may take one additional step only if the score window did not change the level, the resulting level is below L3 and below max_level, at least one confirmed member remains selectable after parent bookkeeping, and the improvement epoch has not yet spent its loop step. Spend the step only on an actual early level increase. Persist the spent bit until genuine score improvement. An early L1 can be followed by a genuine window catching up without changing the level. A second confirmation in that epoch emits a threshold event and cannot step again. A level already at L3 cannot enter L4 via the loop lane, regardless of budget or epoch state. Gap, capacity and confirmation resets preserve the spent bit. L0-only suppresses loop actuation and threshold event. Only ordinary score observations can enter L4. Existing cumulative effects and outstanding intent hints remain as before.

## Existing visit and exhaustion behavior

The parent gains one core visit per completed batch. Each resolved target other than the parent gains one core visit per duplicate slot. The durable store also sees each duplicate-route touch for the parent itself. Core parent exhaustion uses its own visits and consecutive all-duplicate count, with defaults 64 visits and eight expansions. A K=16 batch routing all duplicates to the opposite node adds one parent visit and 16 target visits, distributed across the pair. A self-loop gives only one core parent visit per batch. Near 50 visits the default log term is roughly 1.18 priority units (0.3 × ln(51)), even before new bias. Apply the new bias only to still-selectable candidates after those bookkeeping operations. No selectable member means no early step. A test with exhaustion at three verifies that boundary, separately from a fixture with live members. Compare enabled versus zero-loop contexts against the identical post-commit state, including visits, cell counts, ladder and UCB exploration. Document this as additional pressure ahead of eviction, with no guarantee of earlier escape for every seed.

Thresholds and bounded resources are local constants covered by tests. The wire config, validation, config hash and config-rejection catalog need no change. Document the existing max-level interaction and defaults.

## Events

Keep `stall-detected` on a genuine score-window boundary and `escalation-changed` exactly once per actual level change. Add a local `loop-stall-detected` payload in `crates/orch-server/src/events.rs` at threshold crossing. Include `experiment_id` (text), `batch_seq` (unsigned), `parent_node_id` (decimal text), `scc_states` (unsigned) and `consecutive_returns` (unsigned). Emit after `batch-completed`, any `best-score-improved` and any genuine `stall-detected`, and before the single `escalation-changed` if applicable. Also emit `loop-signal-unavailable` once per active-to-unavailable transition with `experiment_id`, `batch_seq` (the detecting sequence or checkpoint bound), and `reason` from package 1. Emit after ordinary score-window events and before any escalation change. Resume-time unavailability emits before replay and uses the restored logical expansion count. Use the existing emitter. Timestamp threshold events with post-increment expansion count, like score-stall events. Consumers may deduplicate by experiment, event type and batch sequence. An uncheckpointed threshold batch may re-emit on WAL replay. A covered batch cannot issue another loop event. Add no emitter deduplication state. Treat the event as best effort. Never use it as recovery input. Emit no loop event for a score improvement, unavailable evidence or L0-only configuration. A threshold crossing at the cap still emits the loop event and changes no level. A natural window catching up to a loop-driven level still emits its stall event and no level event.

## Acceptance

Run `cargo +1.95.0 test -p orch-core plateau` and `cargo +1.95.0 test -p orch-core policy`. Assert unchanged score-only boundaries for flat and improving scores, including epsilon equality. At least three member batches and 16 return slots can accelerate ahead of the normal window. Test each limit independently and the subsequent penalty ramp. Test reconfirmation plus a coincident catch-up window in the same improvement epoch, and prove the loop lane never increments the map version. Test that genuine improvement renews the one-step budget. Exercise coincident natural and loop boundaries, max level 0 and 4, L4 increment and improvement reset, standalone loop event ordering and natural score-window event ordering. With fixed fixtures and seed, no-evidence and L0-only contexts reproduce existing candidate scores, preferences and RNG sequences. With active evidence, assert the exact priority decrement, unchanged raw visits, unchanged UCB exploration term, and that the adjusted score reaches all policy paths. A one-candidate frontier remains selectable.

--- 03-runner-recovery-and-docs.md ---

# Runner, recovery and documentation

Depends on the online evidence and plateau contracts. Wire one post-seal path into `commit_completed` and `commit_replayed` in `crates/orch-server/src/experiment.rs`. Initialize the root during `bootstrap_fresh` before the initial checkpoint. The bootstrap score observation supplies no batch recurrence evidence. `build_intent` reads the latest committed result and applies it to newly generated intents. Existing journaled intents keep their original hints and parents.

## Deterministic pre-seal recovery

In Deterministic mode only, add an immutable decisions section to the V2 transition row before the first child, visit or scorer-commit mutation. It also covers all-other and empty batches. Write it with the same scoped CAS/confirm helper, before the existing MidBatchCommit hook. Reuse the existing commit classification in `orch-core/src/commit.rs`: extract the pure prune/duplicate/regression/keep decision and use it both in normal apply and in a bounded preview. Preview in original scorable order with the existing sibling flags (including pruned predecessors), the batch parent score, the current NextId, and maps of only touched hash-to-node routes and cell counts. Keep/pruned-retained allocate sequential IDs and update both overlays. Duplicate updates the cell overlay only. Prune-drop/regression update neither. Save each expected slot's disposition, canonical hash, producing burst ID, assigned retained ID or duplicate route (including None), and exact score bits and scored goal bit. Never clone the tree. Check a stable hash of the previewable input fields or compare them directly on replay, using already frozen duplicate flags, classification and scores as authority when current scorer archive membership differs.

Both paths use those decisions. Fresh checks that ordinary apply produces the staged disposition before advancing. Replay adopts matching planned retained rows through the existing parent/burst/hash checks, creates missing retained rows at their staged IDs, and applies frozen discard dispositions rather than branching on the rebuilt SeenMap. Reuse existing adoption bookkeeping so already adopted mirror/seen effects are not applied twice. An unmatched duplicate stays unresolved for that deterministic slot. Before the decision write there are no child effects, so replay can stage normally if the row is absent. A valid write with a lost acknowledgement is confirmed by read before effects proceed. Reject a replay row whose durable child contradicts its decisions. Fast keeps existing replay classification and first seal freeze only.

Add a paired Deterministic test crashing after slot zero (prune-drop) and before slot one (duplicate sibling with unseen hash), with no later batch supplying that hash. Compare first seal, graph, exact score and subsequent intent. The existing Deterministic loop_detection fixture relying on this reclassification must now keep the original unresolved slot. Keep its later unrelated new keep and move the test of replay-based enrichment to the existing Fast case or the transition codec merge test. Preserve event projection for existing observations. Re-run confirmed-prefix failure tests, scope injected metadata failures to preview/duplicate/seal phase intentionally, and count the one extra deterministic batch write.

## First seal and commit order

In `transition_log.rs`, add a proposed `BatchCapture::seal(facts) -> ClientResult<SealedLoopBatch>` to the existing seal arguments. Bump marker and batch bytes to V2. The summary has the expected slot count, a dense array in original slot order, score input (observed NodeId and exact score bits) and goal bit. Parent/sequence come from the row header. A slot contains retained child ID, expected hash, producing burst ID and live-verdict bit, resolved target ID and reported hash, unresolved duplicate, or other. A missing/abandoned slot is encoded as other. Derive expected indices from validated `intent.knobs.k` and cover all slots, including unscorable jobs. Verify actual job indices for range and uniqueness. Record retained IDs at fresh create, replay create and replay adoption, using the original slot and the existing verified parent/burst/hash association. Retained wins if a ledger projection also exists for its slot. Otherwise freeze duplicate facts from the authoritative occurrence map for captured jobs, with unresolved becoming resolved if CAS reload confirms a match before first seal. A job without a capture becomes other. Use the existing best-committed-or-parent score and OR of raw scored goal hits as the frozen inputs for loop arbitration.

`seal` already writes a row even for zero duplicate occurrences. Add the summary to that same CAS. On each CAS merge attempt construct the first summary from immutable facts plus the latest occurrence map. If the row already has a first summary, keep and return it unchanged. Later `record` calls can enrich offline observations without changing online evidence. Return the authoritative in-memory result of the successful CAS or confirming read, with no additional RPC at seal. Validate header, slot bounds, scope, resolved target and score on read. Validate retained child parent and immutable hash via the in-memory tree. An unsealed row has no summary. A V2 sealed row always has one. Keep transition keys, event projection and offline report shape. Migrate both codecs, marker readers, `loop_analysis::load_graph`, internal row fixtures and public fake-store tests. Offline analysis ignores the summary and consumes the enriched occurrence map. Check actual V1 marker and row bytes and reject mismatched versions with a documented fresh-run requirement.

Use one shared post-seal helper in both commit paths:

1. Seal after parent bookkeeping and confirmed scorer replay. Validate the returned durable evidence against the live tree before applying it.
2. Increment existing counters and emit `batch-completed` exactly once per ordinary completion, replacing the duplicate blocks at their existing logical positions. Leave all pre-seal duplicate-transition emissions in place. Apply exactly one existing score observation. For Deterministic fresh/replay, use the first seal's score and goal inputs for plateau arbitration. For Fast preserve the ordinary score and goal behavior of the current completion/replay and use frozen graph facts. Existing goal processing stays with the commit path.
3. Apply graph and confirmation with the score improvement, invalid score and goal veto before taking a ladder step. For an already-covered sequence, preserve ordinary score behavior without mutating or clearing loop state or emitting its threshold event.
4. Emit existing score events, then the loop threshold or unavailability event if applicable, then one escalation event from the final level. Call `maybe_rebin` after the applied state is internally consistent, then preserve existing goal processing.

## Checkpoint and failures

Add a proposed `LoopSignalCheckpoint` sibling to the existing plateau field in `CheckpointV2` in `crates/orch-checkpoint/src/lib.rs`. Keep `PlateauCheckpoint` Copy. Rename the transition DTOs `TransitionFormatV2` and `TransitionBatchV2`. Add the epoch-spent bit and separate provisional counters to the loop snapshot. Bump the checkpoint version. Keep existing checkpoint CAS, scorer locking, stall counters, level/version and WAL encoding. Decode the leading postcard version field before fully deserializing so real V1 bytes receive a clear fresh-run instruction. Return `CheckpointError::Mismatch` with text `unsupported checkpoint version 1; start a fresh run` for actual V1 bytes. Return a transition version error with `unsupported transition format; start a fresh run` for V1 marker or batch bytes. Flip the old unsupported version-two fixture to version three. Use a sorted hash vector and sorted arc pairs of u32 vertex indices. Express confirmed and provisional members by those same indices. Add sequence prefix, sorted sparse applications, availability and counters. Derive the candidate adjustment from confirmed count. With 32-byte hashes and three-byte maximum postcard index varints, maximum vertices and arcs cost 1,835,008 bytes. Source/member lists, sparse sequence IDs and headers keep the total below 2 MiB. Verify an actual max-size encode and round trip through the fake store with no fallback mismatch. Use bounded postcard sequence visitors for the loop-specific section. Reject lengths above the named graph, membership or sparse caps before allocation and reject out-of-range indices before graph reconstruction. Limit the loop section to 2 MiB. The complete metadata value has a separate 16 MiB store limit, already used by transition metadata. If combined bytes exceed 16 MiB, latch `checkpoint_bytes`, encode once with compact unavailable state and emit its diagnostic. If the established fields still exceed the limit, surface the existing checkpoint size failure. Use an enforcing fake wrapper with populated legacy fields to exercise both branches. `orch-checkpoint` owns version and plain serialization. Delegate semantic graph, coverage, order and confirmation checks to one core restore validator. Unavailable snapshots have empty graph and recurrence. Confirmed and provisional sets must be valid terminal cycles in the snapshot.

`resume` restores the graph snapshot without pre-admitting adopted tail rows. Read existing node rows only to validate stored identities. Replay admits new graph facts on its own committed batches. In Deterministic mode an active checkpoint must cover exactly up to the persisted `checkpoint.batch_seq` computed by `effective_checkpoint_seq` and have no sparse set. Either preserve the prior checkpoint for existing unsafe failures or snapshot loop unavailability on a terminal partial checkpoint whose bound moves past the logical prefix. Existing status and failure metadata stay intact. In Fast mode keep applying completions in actual order, track the sparse set, and preserve activity across routine checkpoints with a known in-flight hole. If resume would truncate any unapplied sequence below the Fast checkpoint bound, restore unavailable by construction. The base cannot replay those holes. Emit the unavailable diagnostic, release the graph and continue the base policy. For a fully covered Fast checkpoint, restore the exact state. A surviving WAL sequence already covered by the graph is skipped by the graph and loop-event path. Before replay, walk sorted surviving WAL sequences from the first uncovered sequence through the next dispatch bound, skipping coverage already in the restored sparse set. A missing sequence not covered by the snapshot latches unavailable before any later replay can actuate. Perform this merge on sequence ranges with no linear scan of empty space. Test streak two followed by a missing WAL key and a higher otherwise qualifying sequence. Require ordinary score handling, zero threshold events and no loop-driven level or version change. Compare Fast signal outcomes only for the same applied history. Keep Fast defaults, scheduling and WAL truncation. Deterministic mode promises equivalent uninterrupted/resumed outcomes for the same logical batches.

| Boundary | Recovery contract |
| --- | --- |
| Partial writes before seal | No batch signal. Existing unsafe checkpoint behavior is preserved. If the base writes a failed checkpoint past the batch, persist unavailable evidence. Otherwise WAL completion can supply the first seal. |
| Seal durable but no confirmed response or application | No local loop actuation yet. An existing failure checkpoint may retain the confirmed prefix with unavailable signal. If the intent remains replayable, restore prior graph and apply the sealed summary once. |
| Applied in memory before checkpoint CAS | Old checkpoint and WAL rederive the batch, including the threshold decision once in recovered state. Event delivery may repeat. |
| Applied and re-bin fails | Preserve existing terminal failure behavior and retain the existing Failed checkpoint contract. If the store wrote a version/hash mismatch, reopening either rejects the scripted re-bin again or returns FailedPrecondition with the existing map-hash mismatch once a healthy scorer accepts bring-up. Exercise both outcomes and keep L4 failure recovery outside this feature. |
| Checkpoint CAS succeeds, including a lost response | A test wrapper persists bytes then returns a retryable error. Retrying the old generation must fail ownership and stand down without overwriting that checkpoint. A replacement runner restores the durable snapshot and archive without another application for covered sequences. If CAS ownership is lost, follow the existing stop behavior. |

## Fake-backed checks

Add proposed `crates/orch-server/tests/plateau_loop_signal.rs` using `tests/support/loop_fixture.rs` and shared fake world, scorer and store. Compare the online terminal member set with the public offline analyzer in this server suite using the same complete first-seal arcs. Use runner-local cases in `experiment/transition_tests.rs` for private methods, exact parent sequencing and state assertions. Retain A, C as separate branches from a distinct root. Retain B from A, then test three resolved internal-return batches from A/B with at least 16 verified slots total (use k=6 for 18 slots). Script explicit scores and use a high exhaustion limit. Force the controlled commits, then call `build_intent`: with L0 before confirmation and score window >3, the hint is `min(cap, floor(base * burst_len_factor))` on the next new intent. With UCB exploration zero and the outside candidate's unadjusted priority less than 0.25 below the loop candidate, assert it wins once the penalty applies. Verify both member priorities move by exactly 0.25 and raw visits do not change.

Reuse existing crash points `MidBatchCommit`, `AfterCreateNode`, `AfterCommitBeforeCheckpoint` and `AfterCasPut` with nth-hit targeting. Exercise the threshold and an adopted improving child in separate scenarios. Use a retained child for `AfterCreateNode` and at least two scorable jobs for `MidBatchCommit`. Use fake wrapper tests for a lost seal response, a CAS refresh with a resolving occurrence, and a checkpoint CAS lost acknowledgement. Exercise the post-seal/pre-application and post-application/pre-re-bin boundaries in runner-local tests without growing the public crash lattice. Add an AfterCommitBeforeCheckpoint case whose replayed score inputs differ in duplicate routing metadata while the deterministic frozen score is identical. Compare stall counters exactly. In the ordered threshold fixtures assert each targeted fault fired and both arms reached active membership at penalty count three after at least 16 return slots. Assert one logical early step, equal snapshots and equal subsequent intents. Allow only documented diagnostic re-emission. On the separate improving-child fixture, assert equal score reset and no threshold claim for the improving batch. Cover a goal-hit duplicate veto, epsilon equality followed by a score strictly over the original baseline plus epsilon, active pause/resume, a first-seal summary reused unchanged after replay enriches its offline ledger, and a genuine missing covered sequence which leaves ordinary plateau alive.

Force out-of-order Fast completion with the existing transition fixture and an extra scripted positive loop. One checkpoint while a lower sequence is still in flight leaves the uninterrupted runner active. Once the hole completes, require a confirming event and stable order-aware state. A separate crash before the hole completes has an unapplied sequence below the checkpoint bound and restores unavailable without false data loss. Exercise valid duplicate commits after each unavailable reason. Run `cargo +1.95.0 test -p orch-checkpoint`, the new integration suite and existing `loop_detection`, `fast_replay`, `pause_resume` and `chaos_resume`.

## Documentation deliverables

- Create `docs/plateau-loop-signal.md`. Define canonical graph semantics, cycle/observed closure, evidence coverage, thresholds and defaults, novel-state and unresolved behavior, online work/memory caps, overlap with offline analysis, mode-specific determinism, checkpoint format and scope of behavior changes. Explain default visit/exhaustion arithmetic, the L0-only coupling, the absolute L3 limit for early steps, the one-per-improvement-epoch budget, the 2 MiB loop and 16 MiB combined limits, and the tradeoff that long runs can hit 32,768 hashes well before their node budget. Include a worked loop, the same graph with an exit, and flat-score discovery. State the canonical hash caveat, limited coverage of inputs and that historical prune policy can hide exits.
- Add a dated amendment to the plateau owner. Add `docs/plateau-ladder.md` (new) as the in-repository dated amendment to Exploration Orchestrator ARCHITECTURE §7, which is outside this checkout. Link from README and W4.5 in `.agents/plans/phase5-entry-m3-m4-runner-on-fakes/03-m4.md` so the as-built history points to current rules. Include real as-built score threshold, events, L0–L4 effects and re-bin, acceleration and candidate weights. Use the actual implementation date.
- Amend the rollout and scope in `docs/loop-detection.md`. Keep its event and offline output contracts. Explain which capture guarantees the online consumer uses.
- If a previously rejected shared-proto dependency becomes necessary, stop. Record the proposed request for the control-plane maintainer, the proven local consumer, affected package, exact wire acceptance criteria and usable released pin required to resume. The current design confines contracts to local types and opaque progress payloads.

Add a default-like K=16 fixture with ordinary thresholds (64 visits and eight all-duplicate batches). Use identical post-commit snapshots and scan the fixed seed range 0..255 using the same draws for the base-priority and biased arms. Record both outside-selection counts and require a strict increase before ordinary eviction, with at least one live member and one selectable outside candidate of the same eligible policy stage. Verify the pinned base has the same unadjusted priorities in the common harness. Keep the stronger exact UCB fixture as a separate mechanism check. After induced capacity latch on an unspent run, compare ordinary levels, hints and priorities to the no-signal run. On event replay use different experiment/run identities and require identical logical threshold keys across attempts.

--- 04-execution-handoff.md ---

# Execution handoff

Start from `36263da` on `feat/plateau-loop-signal`. Recheck the base and scope if PR #2 merges during handoff. The overview records the review gate and controls readiness. This session only authorizes planning.

1. Implement and test the graph and evidence contract in [01](01-online-evidence.md).
2. Implement the pure plateau and selection behavior in [02](02-plateau-and-selection.md) against that contract. Isolated tests may be written alongside package 1.
3. Wire the fresh/replay paths and checkpoint format in [03](03-runner-recovery-and-docs.md). Run paired uninterrupted/resume fake tests before changing any existing fixture expectation.
4. Finish the two new notes, loop detection amendment, README and W4.5 links in package 3 and run all integration gates.

## Integration gates

Run from the repository root using the pinned workspace dependencies.

```sh
cargo +1.95.0 fmt --all -- --check
cargo +1.95.0 clippy --workspace --all-targets --all-features -- -D warnings
cargo +1.95.0 build --workspace
cargo +1.95.0 test --workspace --all-features
cargo +1.95.0 test -p orch-server --test seed_gate
TIER2_ENABLE=1 cargo +1.95.0 test -p orchestratord --test tier2_chaos -- --nocapture
cargo +1.95.0 test -p orch-server --test plateau_ladder
cargo +1.95.0 test -p orch-server --test loop_detection
cargo +1.95.0 test -p orch-server --test loop_parity -- --nocapture
git diff --check
git diff --cached --check
git diff --check 36263da...HEAD
```

## Parity and determinism

Build a common fixture at proposed `crates/orch-server/tests/loop_signal_parity.rs` using public APIs already present at `36263da`. Define `flat_score_new_states_base_parity` and `recorded_loop_prefix_parity` there. The latter keeps synthetic A/B from a separate root and drives an eventually qualifying return stream. Use the existing fake grid world, paused clock, scripted scorer wrapper and a forwarding `InputSynthesizerClient` around the existing FakeSynth. Record successful proposals with selected parent `request.node_context.node_id`, requested length, k, deterministic seed and overrides. Assign dispatch ordinal from the proposal call count starting at zero. Assert contiguous ordinal equality with each batch-completed seq in these non-replay, single-inflight fixtures. Obtain level from preceding `escalation-changed` payloads (start at 0). The sink and synth wrapper append to the same mutex-backed trace to preserve logical ordering. Decode the final checkpoint with the corresponding revision's decoder so the file contains no V2 field references. Record stable sorted node rows separately. Branch-only `confirmed_component_changes_next_intent` and `ordered_resume_replays_loop_threshold_once` belong in `crates/orch-server/src/experiment/transition_tests.rs`.

Tag chronological data as `PARITY_INTENT seq parent len k seed level overrides_hex` and `PARITY_EVENT logical_ts type ordered_payload`. Print stable `PARITY_CKPT batch_seq level feature_map_version` and sorted `PARITY_NODE` final rows separately. Use existing sink event types and render payload as ordered key/value pairs. No wrapper changes production runtime. Use byte-identical fixtures on both revisions. Keep legacy transcripts and their original counts as supplemental evidence, with exact event-only equality before the first threshold if they qualify.

Use a proposed comparison script `crates/orch-server/tests/support/compare_loop_parity.py` (Python 3, standard library). For the flat-score case require full ordered equality and absence of loop events. For the qualifying case require baseline and branch trace equality through the threshold batch's completion and ordinary score events. Locate that batch by branch threshold event and its batch_seq and verify earlier intents exactly. At that timestamp allow only the added threshold event and one early `escalation-changed` with expected levels and position, then identify the first affected subsequent intent (it may retain the same parent). Validate its escalation and length hint. Keep final nodes separate and compare all final tags for two runs of the same revision. Negative control: edit a pre-threshold parent in a copied trace and require comparator failure even when a later threshold event remains. Also remove the threshold from a qualifying trace and require failure.

For ordered recovery use two oracles. Inspect raw attempts separately for event order and documented repetition of completion, score, threshold and escalation events. Then join only the checkpointed logical prefix plus the recovered suffix and compare with uninterrupted output. Use `batch-completed` plus logical timestamp and sequence to associate score/threshold/level events with their batch. Compare feature-map version via checkpoint and scorer map load/re-bin trace. Compare one logical observation and action per applicable batch, including crash after threshold emission and before checkpoint. Omit session/producer identity and wall clock. Test diagnostic threshold dedupe by experiment, type and sequence.

## Existing assertions

Keep `seed_gate`, Tier-1/Tier-2 chaos and pause/resume equivalence contracts. Keep offline topology tests and the Fast replay capture test. Treat `ladder_unsticks_the_corridor_and_the_control_fails_the_budget` as a behavioral gate. Compare both arms with the pinned base and keep its L0 control, single-step climbing and 15% success headroom. If the active arm changes, update measured comments and state which assertion changes and why. Any change to an existing assertion or golden must be individually justified in the implementation handoff. A failing unrelated fixture is a regression until shown otherwise.

Definition of done includes passing gates, source-backed behavior tests, deterministic recovery, both documentation updates and an explicit changed-behavior record. Leave Observatory, live deployments and private traces for later work. The implementation session will run review-gauntlet. Any later PR targets feat/loop-detection until PR #2 merges.

## Toolchain and base gates

Use Rust 1.95.0 with clippy and rustfmt for all local gates on this pinned base. It passed strict Clippy at `36263da` during review. The sibling control-plane dependency is pinned for verification at `c0de539e708f19348e55e04d77459279bb3b72b5`. Keep CI's stable declaration intact. The Rust 1.100.1 Clippy failures are separately tracked by PR #1 off main. Do not reproduce those fixes on this feature branch, including as an isolated commit. Stable CI can remain red until the maintenance change reaches the integration base. Report that dependency distinctly and rerun CI's moving-stable gate after it reaches the target. Base parity remains at `36263da`.

### Transcript commands

Run from repository root. A detached sibling worktree resolves the same control-plane directory. The plan expects Python 3 and Git for this gate.

```sh
set -eu
baseline_checkout=$(mktemp -d ../plateau-loop-base.XXXXXX)
parity_output=$(mktemp -d)
git worktree add --detach "$baseline_checkout" 36263da
cp -f crates/orch-server/tests/loop_signal_parity.rs "$baseline_checkout/crates/orch-server/tests/loop_signal_parity.rs"
for run in 1 2; do
    for fixture in flat_score_new_states_base_parity recorded_loop_prefix_parity; do
        cargo +1.95.0 test --manifest-path "$baseline_checkout/Cargo.toml" -p orch-server --test loop_signal_parity "$fixture" -- --exact --nocapture > "$parity_output/base-$run-$fixture.log"
        cargo +1.95.0 test -p orch-server --test loop_signal_parity "$fixture" -- --exact --nocapture > "$parity_output/branch-$run-$fixture.log"
    done
done
python3 crates/orch-server/tests/support/compare_loop_parity.py "$parity_output"
python3 crates/orch-server/tests/support/compare_loop_parity.py "$parity_output" --self-test
```

The comparator fails on absent tags, early divergence or a missing threshold in the qualifying fixture. `--self-test` runs the negative controls. Remove the copied test from the scratch checkout before removing that worktree. Save comparator results with the implementation evidence.

| Existing test or fixture | Planned expectation |
| --- | --- |
| `checkpoint_round_trips_and_matches_the_golden_vector` and `checkpoint_round_trips_for_arbitrary_counters` | New V2 bytes and verified loop fields. Preserve the actual V1 byte sample for rejection. |
| `transition_log` codec/unit fixtures and internal `loop_analysis` store fixtures | Read/write V2, test first-seal summary invariant. Keep scope, canonical bytes and endpoint precedence assertions. |
| `ancestor_return_reports_a_two_state_cycle` | Preserve two batches, one resolved duplicate, two arcs and witness provenance. Below the confirmation threshold. |
| `transition_log_fast_reordering_reclassifies_a_sealed_regression_on_replay` | Preserve Fast ledger reclassification assertions. Add first-seal immutability and coverage assertions. Update the Deterministic sibling fixture to keep preplanned unresolved routes. |
| `replay_resolves_an_unmatched_sibling_only_when_a_match_exists` | Update Deterministic expectations to keep the first preview’s unresolved route on replay. Preserve the later kept child. Assert ledger enrichment separately in Fast or codec tests. |
| `rebin_failure_checkpoints_after_duplicate_batch_completion`, `failed_duplicate_capture_checkpoints_only_the_durable_child_prefix`, `transition_write_outages_preserve_failure_checkpoints_and_confirmed_events` | Preserve status, boundary and capture assertions. Check the snapshot's applied or unavailable state. |
| `ladder_unsticks_the_corridor_and_the_control_fails_the_budget` | Preserve L0 and headroom contracts. Update measured expansion comments if the loop-qualified arm changes. |
| `legacy_transcript`, `same_seed_twice_is_bit_identical_and_different_seeds_differ`, chaos and pause tests | Preserve same-build determinism and legacy assertions outside documented signal divergence. |

Confirm both implementation docs give exact defaults and bounds, the new loop event, unavailable diagnostic, and existing plateau event conditions, examples with synthetic states, and working README and W4.5 links. Distinguish Fast restore gaps from ordinary completion reorder.

--- research/verified-addenda.md ---

# Additional repository verification

- `crates/orch-server/src/transition_log.rs:338–483` exposes canonical observations after seal. The event projection list only contains newly emitted diagnostics. `MAX_JOBS` is 256. A previously sealed row can change during replay.
- `crates/orch-core/src/commit.rs:79–86,304–368` checks prune before duplicate. The exhausted prune action can retain a new row for a known hash. Raw child counts and `SeenMap` representatives therefore differ from first admitted canonical hash discovery.
- `crates/orch-core/src/policy/mod.rs:64–100,175–240` is the common priority path. Softmax and UCB share it, and staged selection delegates to both. `ucb.rs:73–88` also uses raw visits in the exploration denominator. The current visit term uses `log(1 + visits)` scaled by gamma, which can be zero.
- `crates/orch-server/src/experiment.rs:1182–1250` checkpoints after completed batches, with Fast completion able to arrive out of dispatch order. `resume` restores checkpoint plateau state, adopts all stored tree rows, then replays queued intents in WAL order. At line 2514, `effective_checkpoint_seq` considers queued replay, so the checkpoint sequence alone is not a reliable ledger inclusion oracle in Fast mode. The prior replay test `transition_log_fast_reordering_reclassifies_a_sealed_regression_on_replay` proves the same job can become duplicate after reorder. Fresh and restored Fast histories can differ already.
- `crates/orch-checkpoint/src/lib.rs:162–228` uses versioned postcard, separate from WAL and shared protos. The checkpoint carries a diagnostic tree high-water mark, not a complete inclusion oracle when replay has adopted rows.
- `docs/loop-detection.md` is a dated amendment to ARCHITECTURE §4 and API §6. The analogous plateau owner is ARCHITECTURE §7, and the as-built Phase 5 M3–M4 runner plan section W4.5 records runner integration. `.agents/docs` is absent here.
- The prior loop-detection plan and review disposition distinguish a seal from checkpoint consequence, preserve first resolved route, and retain a coverage gap indicator offline. Use those properties when interpreting recorded closure.
- The checked-out shared event contract uses an open event type and JSON payload, as recorded in `.agents/plans/loop-detection/research/verified-addenda.md`. Additional local progress events can fit without modifying shared protos. Config additions to the canonical wire plateau config would cross the boundary.

## Planning probe

At `36263da`, `cargo test -p orch-server --test loop_parity -- --nocapture` passed `legacy_transcript`. Result was GoalReached (the fixture asserts this), with final logical expansion 619 and 4,784 duplicate-transition events. SHA-256 of the newline-terminated ordered `PARITY_NODE` and `PARITY_EVENT` lines was `7c8d84a280eaa9ea81cf664a0237f1fdcc438ba99d3f409e0d2e75e5a230922c`. This run establishes a reference transcript and proves no behavior for the proposed signal.

The strict stable clippy baseline fails on Rust 1.100.1 in `crates/orch-driver/src/input_synth/grpc.rs:1046` (`chunks_exact_to_as_chunks`). Local maintenance commit `cec91b9` addresses that lint and the `crates/orch-sched/src/metrics.rs` atomic-update lint. It is outside the plan base. Verify the strict gate against the eventual integration base and land the maintenance fixes separately if still needed.
The repeated base parity command returned the same tagged transcript. `cargo test -p orch-server --test plateau_ladder --test seed_gate` passed on the pinned base. Rust 1.99.0 also reports the strict chunk lint. These results apply to the base only.

Base `cargo fmt --all -- --check` and `cargo build --workspace` passed. A disposable Python probe enumerated all 65,536 directed graphs on four vertices, allowing self-edges. For all 262,144 graph/parent cases, forward reachability followed by restricted reverse reachability agreed with the cyclic terminal SCC predicate calculated via independent transitive closure. This verifies the proposed membership identity on small graphs. It does not exercise the Rust implementation, caps, ledger or checkpoint.

### crates/orch-core/src/commit.rs (253–398)

```text
   253	    pub fn apply_child(
   254	        &mut self,
   255	        state: &mut CommitState,
   256	        child: ScoredChild,
   257	    ) -> Result<&ChildCommit, CommitError> {
   258	        let commit = commit_child(state, self.parent, self.parent_score, child, self.rules)?;
   259	        if child.goal && commit.disposition == CommitDisposition::Keep && self.goal_node.is_none() {
   260	            self.goal_node = commit.node_id;
   261	        }
   262	        self.child_commits.push(commit);
   263	        Ok(self.child_commits.last().expect("new child commit"))
   264	    }
   265	
   266	    pub fn finish(self, state: &mut CommitState) -> Result<BatchCommitOutcome, CommitError> {
   267	        let parent_visits = state.tree.increment_visits(self.parent)?;
   268	        let all_duplicate = !self.child_commits.is_empty()
   269	            && self.child_commits.iter().all(|commit| {
   270	                commit.disposition == CommitDisposition::Discard(DiscardReason::Duplicate)
   271	            });
   272	        let parent_evicted =
   273	            update_parent_exhaustion(state, self.parent, parent_visits, all_duplicate, self.rules)?;
   274	        Ok(BatchCommitOutcome {
   275	            parent: self.parent,
   276	            parent_visits,
   277	            child_commits: self.child_commits,
   278	            parent_evicted,
   279	            goal_node: self.goal_node,
   280	        })
   281	    }
   282	}
   283	
   284	pub fn commit_batch(
   285	    state: &mut CommitState,
   286	    parent: NodeId,
   287	    children: &[ScoredChild],
   288	    rules: &CommitRules,
   289	) -> Result<BatchCommitOutcome, CommitError> {
   290	    let mut batch = BatchCommit::new(state, parent, rules)?;
   291	    batch.child_commits.reserve(children.len());
   292	    for &child in children {
   293	        batch.apply_child(state, child)?;
   294	    }
   295	    batch.finish(state)
   296	}
   297	
   298	fn commit_child(
   299	    state: &mut CommitState,
   300	    parent: NodeId,
   301	    parent_score: f64,
   302	    child: ScoredChild,
   303	    rules: &CommitRules,
   304	) -> Result<ChildCommit, CommitError> {
   305	    if child.prune {
   306	        return match rules.prune_action {
   307	            PruneAction::Drop => Ok(ChildCommit::new(
   308	                CommitDisposition::Discard(DiscardReason::PruneDrop),
   309	                None,
   310	                None,
   311	            )),
   312	            PruneAction::Exhausted => {
   313	                let child_id = state.tree.insert_child(parent, child.payload)?;
   314	                state.ensure_tracking(child_id);
   315	                state.tree.mark_pruned(child_id)?;
   316	                state.seen.insert(child.payload.state_hash, child_id);
   317	                state.cell_mirror.bump(child.payload.cell);
   318	                Ok(ChildCommit::new(
   319	                    CommitDisposition::PrunedExhausted,
   320	                    Some(child_id),
   321	                    None,
   322	                ))
   323	            }
   324	        };
   325	    }
   326	
   327	    if let Some(commit) = child.duplicate_commit(&state.seen) {
   328	        state.cell_mirror.bump(child.payload.cell);
   329	        if let Some(existing) = commit.duplicate_route {
   330	            if existing != parent {
   331	                state.tree.increment_visits(existing)?;
   332	            }
   333	        }
   334	        return Ok(commit);
   335	    }
   336	
   337	    let worse_than_parent = child.payload.score.get() + rules.epsilon_keep < parent_score;
   338	    let known_cell = state.cell_mirror.count(child.payload.cell) > 0;
   339	    if worse_than_parent && known_cell {
   340	        return Ok(ChildCommit::new(
   341	            CommitDisposition::Discard(DiscardReason::Regression),
   342	            None,
   343	            None,
   344	        ));
   345	    }
   346	
   347	    let child_id = state.tree.insert_child(parent, child.payload)?;
   348	    state.ensure_tracking(child_id);
   349	    state.seen.insert(child.payload.state_hash, child_id);
   350	    state.cell_mirror.bump(child.payload.cell);
   351	    state.frontier.insert(child_id)?;
   352	
   353	    if child.goal {
   354	        state.tree.mark_goal(child_id)?;
   355	    }
   356	
   357	    Ok(ChildCommit::new(
   358	        CommitDisposition::Keep,
   359	        Some(child_id),
   360	        None,
   361	    ))
   362	}
   363	
   364	/// Applies commit rules 4/5 for one expansion of `parent` (visit already
   365	/// incremented). Public for the resume replay path, which recomputes batch
   366	/// effects child-by-child.
   367	pub fn update_parent_exhaustion(
   368	    state: &mut CommitState,
   369	    parent: NodeId,
   370	    parent_visits: u32,
   371	    all_duplicate: bool,
   372	    rules: &CommitRules,
   373	) -> Result<Option<FrontierEvictReason>, CommitError> {
   374	    state.ensure_tracking(parent);
   375	    let parent_index = usize::try_from(parent.get()).expect("node id fits in usize");
   376	    if all_duplicate {
   377	        state.all_duplicate_streaks[parent_index] = state.all_duplicate_streaks[parent_index]
   378	            .checked_add(1)
   379	            .expect("all-duplicate streak overflowed");
   380	    } else {
   381	        state.all_duplicate_streaks[parent_index] = 0;
   382	    }
   383	
   384	    let reason = if parent_visits >= rules.max_visits_per_node {
   385	        Some(FrontierEvictReason::MaxVisits)
   386	    } else if state.all_duplicate_streaks[parent_index] >= rules.exhaust_after_dup_expansions {
   387	        Some(FrontierEvictReason::AllDuplicateExpansions)
   388	    } else {
   389	        None
   390	    };
   391	
   392	    if reason.is_some() {
   393	        state.tree.mark_exhausted(parent)?;
   394	        if state.frontier.contains(parent) {
   395	            state.frontier.remove(parent)?;
   396	        }
   397	    }
   398	
```

### crates/orch-core/src/plateau.rs (362–397)

```text
   362	    pub fn reset_for_improvement(&mut self) {
   363	        self.level = EscalationLevel::L0;
   364	    }
   365	
   366	    pub fn apply_stall_observation(&mut self, observation: StallObservation) -> EscalationSnapshot {
   367	        if observation.improved {
   368	            self.reset_for_improvement();
   369	        } else if observation.completed_new_window {
   370	            self.set_completed_stall_windows(observation.completed_stall_windows);
   371	        }
   372	        self.snapshot()
   373	    }
   374	
   375	    pub fn advance_one_stall_window(&mut self) -> EscalationSnapshot {
   376	        let next = self.level.get().saturating_add(1);
   377	        self.set_level(EscalationLevel::from_capped_u32(next));
   378	        self.snapshot()
   379	    }
   380	
   381	    pub fn set_completed_stall_windows(
   382	        &mut self,
   383	        completed_stall_windows: u64,
   384	    ) -> EscalationSnapshot {
   385	        let capped = completed_stall_windows.min(u64::from(self.knobs.max_level.get()));
   386	        let level = EscalationLevel::from_capped_u32(u32::try_from(capped).unwrap_or(u32::MAX));
   387	        self.set_level(level);
   388	        self.snapshot()
   389	    }
   390	
   391	    fn set_level(&mut self, requested: EscalationLevel) {
   392	        let next = self.level.max(requested.min(self.knobs.max_level));
   393	        if self.level < EscalationLevel::L4 && next >= EscalationLevel::L4 {
   394	            self.feature_map_version = self.feature_map_version.saturating_add(1);
   395	        }
   396	        self.level = next;
   397	    }
```

### crates/orch-server/src/experiment.rs (1029–1068)

```text
  1029	                    tokio::time::sleep(Duration::from_millis(2)).await;
  1030	                    seq += 1;
  1031	                    continue;
  1032	                }
  1033	                Err(error) => return Err(error),
  1034	            }
  1035	        }
  1036	
  1037	        // Collect the replayable window: upward from batch_seq.
  1038	        let inflight = u64::from(self.cfg.config.scheduling.max_inflight_batches.max(1));
  1039	        let mut intents = Vec::new();
  1040	        let mut seq = checkpoint.batch_seq;
  1041	        let mut consecutive_misses = 0u64;
  1042	        while consecutive_misses <= inflight + 1 {
  1043	            let key = MetadataKey::wal(&self.cfg.experiment_id, seq);
  1044	            match store.get_metadata(GetMetadataRequest { key }).await {
  1045	                Ok(response) => {
  1046	                    consecutive_misses = 0;
  1047	                    let intent = decode_intent(&response.value).map_err(|error| {
  1048	                        ClientError::new(ClientErrorKind::DataLoss, error.to_string())
  1049	                    })?;
  1050	                    intents.push(intent);
  1051	                }
  1052	                Err(error) if error.kind() == ClientErrorKind::NotFound => {
  1053	                    consecutive_misses += 1;
  1054	                }
  1055	                Err(error) if is_retryable(&error) => {
  1056	                    tokio::time::sleep(Duration::from_millis(2)).await;
  1057	                    continue;
  1058	                }
  1059	                Err(error) => return Err(error),
  1060	            }
  1061	            seq += 1;
  1062	        }
  1063	        intents.sort_by_key(|intent| intent.seq);
  1064	        Ok(intents)
  1065	    }
  1066	
  1067	    // ── the loop ────────────────────────────────────────────────────────────
  1068	
```

### crates/orch-server/src/experiment.rs (1540–1609)

```text
  1540	        for (job, result) in scorable.iter().zip(&results) {
  1541	            let capture = job.capture.as_ref().expect("scorable");
  1542	            let novelty = Novelty::new(
  1543	                self.commit_state
  1544	                    .cell_mirror
  1545	                    .novelty(result.novelty_detail.cell_key),
  1546	            )
  1547	            .map_err(|error| {
  1548	                ClientError::new(ClientErrorKind::Internal, format!("novelty: {error}"))
  1549	            })?;
  1550	            let payload = NodePayload::new(
  1551	                capture.snapshot,
  1552	                result.progress_score,
  1553	                novelty,
  1554	                result.novelty_detail.cell_key,
  1555	                result.state_hash,
  1556	                result.stage,
  1557	                capture.frame_counter,
  1558	            );
  1559	            let sibling_duplicate = !sibling_hashes.insert(result.state_hash);
  1560	            let mut child = ScoredChild::new(payload);
  1561	            if result.duplicate || sibling_duplicate {
  1562	                child = child.duplicate();
  1563	            }
  1564	            if result.prune || job.verdict == JobVerdict::GuestHang {
  1565	                child = child.prune();
  1566	            }
  1567	            if result.goal_hit {
  1568	                child = child.goal();
  1569	            }
  1570	            children.push(child);
  1571	        }
  1572	
  1573	        self.crash_check(CrashPoint::BeforeCommitOwnerCheck)?;
  1574	        self.ensure_checkpoint_owner("node-commit").await?;
  1575	        let mut transition = BatchCapture::load(
  1576	            &self.store,
  1577	            &self.retry,
  1578	            &self.cfg.experiment_id,
  1579	            done.seq,
  1580	            done.parent,
  1581	            scorable
  1582	                .iter()
  1583	                .zip(&results)
  1584	                .map(|(job, result)| (job.job_idx, result.state_hash)),
  1585	        )
  1586	        .await?;
  1587	
  1588	        let rules = CommitRules::from_config(&self.cfg.config);
  1589	        let mut batch =
  1590	            BatchCommit::new(&self.commit_state, done.parent, &rules).map_err(commit_error)?;
  1591	
  1592	        // Store writes + events per the commit rules.
  1593	        let ts = self.expansions;
  1594	        let mut committed_count = 0u64;
  1595	        let mut discarded_count = 0u64;
  1596	        let mut best_committed: Option<(NodeId, f64)> = None;
  1597	        for (index, (job, child)) in scorable.iter().zip(children).enumerate() {
  1598	            if index > 0 && index == scorable.len() / 2 {
  1599	                self.crash_check(CrashPoint::MidBatchCommit)?;
  1600	            }
  1601	            let result = &results[index];
  1602	            if let Some(duplicate) = child.duplicate_commit(&self.commit_state.seen) {
  1603	                self.record_duplicate(
  1604	                    &mut transition,
  1605	                    &done,
  1606	                    job.job_idx,
  1607	                    result.state_hash,
  1608	                    duplicate.duplicate_route,
  1609	                )
```

### crates/orch-server/src/experiment.rs (1938–2065)

```text
  1938	            // Adoption: this exact child row already exists (same parent,
  1939	            // same producing burst, same state hash).
  1940	            if let Some(&existing) = self.node_bursts.get(&(parent, job.burst.burst.burst_id)) {
  1941	                let adopted = self.commit_state.tree.get(existing).is_some_and(|record| {
  1942	                    record.parent == Some(parent) && record.state_hash == hash
  1943	                });
  1944	                if adopted {
  1945	                    all_duplicate = false;
  1946	                    committed_count += 1;
  1947	                    self.pending_scorer_commits.push(CommittedState {
  1948	                        state_hash: hash,
  1949	                        cell_key: cell,
  1950	                    });
  1951	                    let record = self
  1952	                        .commit_state
  1953	                        .tree
  1954	                        .get(existing)
  1955	                        .expect("adopted node in tree");
  1956	                    if best_committed.is_none_or(|(_, best)| record.score.get() > best) {
  1957	                        best_committed = Some((existing, record.score.get()));
  1958	                    }
  1959	                    if record.goal && goal_node.is_none() {
  1960	                        goal_node = Some(existing);
  1961	                    }
  1962	                    continue;
  1963	                }
  1964	            }
  1965	
  1966	            let prune = result.prune || job.verdict == JobVerdict::GuestHang;
  1967	            let duplicate = self.commit_state.seen.get(hash).is_some();
  1968	            let novelty =
  1969	                Novelty::new(self.commit_state.cell_mirror.novelty(cell)).map_err(|error| {
  1970	                    ClientError::new(ClientErrorKind::Internal, format!("novelty: {error}"))
  1971	                })?;
  1972	            let payload = NodePayload::new(
  1973	                capture.snapshot,
  1974	                result.progress_score,
  1975	                novelty,
  1976	                cell,
  1977	                hash,
  1978	                result.stage,
  1979	                capture.frame_counter,
  1980	            );
  1981	
  1982	            if prune {
  1983	                all_duplicate = false;
  1984	                match rules.prune_action {
  1985	                    orch_core::types::PruneAction::Drop => {
  1986	                        discarded_count += 1;
  1987	                    }
  1988	                    orch_core::types::PruneAction::Exhausted => {
  1989	                        let node_id = self
  1990	                            .commit_state
  1991	                            .tree
  1992	                            .insert_child(parent, payload)
  1993	                            .map_err(|error| {
  1994	                                ClientError::new(
  1995	                                    ClientErrorKind::Internal,
  1996	                                    format!("replay insert failed: {error:?}"),
  1997	                                )
  1998	                            })?;
  1999	                        self.commit_state.ensure_tracking(node_id);
  2000	                        self.commit_state.tree.mark_pruned(node_id).ok();
  2001	                        self.commit_state.seen.insert(hash, node_id);
  2002	                        self.commit_state.cell_mirror.bump(cell);
  2003	                        self.create_child_node(node_id, parent, job, result, NodeStatus::Pruned)
  2004	                            .await?;
  2005	                        self.crash_check(CrashPoint::AfterCreateNode)?;
  2006	                        self.register_committed_child(node_id, job, hash, cell);
  2007	                        committed_count += 1;
  2008	                        self.pending_scorer_commits.push(CommittedState {
  2009	                            state_hash: hash,
  2010	                            cell_key: cell,
  2011	                        });
  2012	                        self.emitter.emit(
  2013	                            ts,
  2014	                            "node-pruned",
  2015	                            events::node_pruned_payload(
  2016	                                parent,
  2017	                                PruneReason::Exhausted,
  2018	                                Some(node_id),
  2019	                            ),
  2020	                        );
  2021	                    }
  2022	                }
  2023	                continue;
  2024	            }
  2025	
  2026	            if duplicate {
  2027	                let route = self.commit_state.seen.get(hash);
  2028	                self.record_duplicate(&mut transition, &done, job.job_idx, hash, route)
  2029	                    .await?;
  2030	                discarded_count += 1;
  2031	                self.discarded_dup += 1;
  2032	                self.commit_state.cell_mirror.bump(cell);
  2033	                if let Some(existing) = route {
  2034	                    if existing != parent {
  2035	                        self.commit_state.tree.increment_visits(existing).ok();
  2036	                    }
  2037	                    self.update_node(NodeUpdate {
  2038	                        node_id: existing,
  2039	                        status: None,
  2040	                        progress_score: None,
  2041	                        novelty_score: None,
  2042	                        visit_count_delta: 1,
  2043	                        expand_count_delta: 0,
  2044	                        touch_visited: true,
  2045	                        attrs: None,
  2046	                    })
  2047	                    .await?;
  2048	                }
  2049	                self.emitter.emit(
  2050	                    ts,
  2051	                    "node-pruned",
  2052	                    events::node_pruned_payload(parent, PruneReason::Duplicate, None),
  2053	                );
  2054	                continue;
  2055	            }
  2056	
  2057	            all_duplicate = false;
  2058	            let worse = payload.score.get() + rules.epsilon_keep < parent_score_value;
  2059	            let known_cell = self.commit_state.cell_mirror.count(cell) > 0;
  2060	            if worse && known_cell {
  2061	                discarded_count += 1;
  2062	                self.discarded_regression += 1;
  2063	                self.emitter.emit(
  2064	                    ts,
  2065	                    "node-pruned",
```

### crates/orch-server/src/experiment.rs (2566–2610)

```text
  2566	        self.crash_check(CrashPoint::AfterCheckpointArchive)?;
  2567	
  2568	        let checkpoint =
  2569	            self.build_checkpoint(&checkpoint_id, &archive.archive_ref, archive.archive_seq)?;
  2570	        let bytes = encode_checkpoint(&checkpoint)
  2571	            .map_err(|error| ClientError::new(ClientErrorKind::Internal, error.to_string()))?;
  2572	
  2573	        self.crash_check(CrashPoint::BeforeCasPut)?;
  2574	        let store = self.store.clone();
  2575	        let expected = match self.ckpt_generation {
  2576	            Some(generation) => MetadataExpectation::generation(generation),
  2577	            None => MetadataExpectation::create_only(),
  2578	        };
  2579	        let put = PutMetadataRequest {
  2580	            key: MetadataKey::checkpoint(&self.cfg.experiment_id),
  2581	            value: bytes,
  2582	            expected_generation: expected,
  2583	        };
  2584	        let response = match retry_rpc(&self.retry, || store.put_metadata(put.clone())).await {
  2585	            Ok(response) => response,
  2586	            Err(error)
  2587	                if matches!(
  2588	                    error.kind(),
  2589	                    ClientErrorKind::FailedPrecondition | ClientErrorKind::AlreadyExists
  2590	                ) =>
  2591	            {
  2592	                // Single-writer CAS: another orchestrator owns the
  2593	                // experiment; stand down.
  2594	                return Err(ClientError::new(
  2595	                    ClientErrorKind::FailedPrecondition,
  2596	                    format!("{REASON_CAS_OWNERSHIP_LOST}: {}", error.message()),
  2597	                ));
  2598	            }
  2599	            Err(error) => return Err(error),
  2600	        };
  2601	        self.ckpt_generation = Some(response.generation);
  2602	        self.crash_check(CrashPoint::AfterCasPut)?;
  2603	
  2604	        // WAL truncation: the checkpoint covers every batch below the
  2605	        // effective seq. While WAL replay is still outstanding (a Pause or
  2606	        // goal checkpoint can fire mid-replay) the effective seq is capped
  2607	        // at the first un-replayed intent, so queued replays are never
  2608	        // truncated and a restart re-loads a batch_seq that still points at
  2609	        // them (review finding).
  2610	        let effective_seq = self.effective_checkpoint_seq();
```

### crates/orch-server/src/experiment.rs (854–907)

```text
   854	        for (meta, attrs) in &decoded {
   855	            let id = meta.node_id;
   856	            // Post-checkpoint nodes: catch the mirrors up from their attrs.
   857	            if !checkpoint_seen.contains(&attrs.synth.state_hash)
   858	                && seen.get(attrs.synth.state_hash).is_none()
   859	            {
   860	                seen.insert(attrs.synth.state_hash, id);
   861	                mirror.bump(attrs.synth.cell_key);
   862	                if id != NodeId::ROOT {
   863	                    post_checkpoint.push(CommittedState {
   864	                        state_hash: attrs.synth.state_hash,
   865	                        cell_key: attrs.synth.cell_key,
   866	                    });
   867	                }
   868	            }
   869	            match meta.status {
   870	                NodeStatus::Frontier => {
   871	                    frontier.insert(id).ok();
   872	                    if let Some(entry) = weights.get(&id) {
   873	                        for _ in 0..entry.visits {
   874	                            tree.increment_visits(id).ok();
   875	                        }
   876	                        streaks.push((id, u32::from(entry.consecutive_all_dup)));
   877	                    }
   878	                    // Post-checkpoint FRONTIER rows keep default weights.
   879	                }
   880	                NodeStatus::Goal => {
   881	                    tree.mark_goal(id).ok();
   882	                    if !self.goal_nodes.contains(&id) {
   883	                        self.goal_nodes.push(id);
   884	                    }
   885	                }
   886	                NodeStatus::Expanded => {
   887	                    tree.mark_expanded(id).ok();
   888	                }
   889	                NodeStatus::Pruned => {
   890	                    tree.mark_pruned(id).ok();
   891	                }
   892	            }
   893	            self.runtimes.insert(
   894	                id,
   895	                NodeRuntime {
   896	                    snapshot: meta.snapshot_ref,
   897	                    class: attrs.determinism_class.clone(),
   898	                },
   899	            );
   900	            if let (Some(parent), Some(burst)) =
   901	                (meta.parent_node_id, attrs.synth.created_by_burst.as_ref())
   902	            {
   903	                self.node_bursts.insert((parent, burst.burst.burst_id), id);
   904	            }
   905	        }
   906	        self.commit_state = CommitState::from_parts(tree, frontier, mirror, seen, &streaks);
   907	        self.goal_nodes.sort_unstable();
```

### crates/orch-clients/src/input_synth.rs (67–120)

```text
    67	    pub mining_in_progress: bool,
    68	}
    69	
    70	#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    71	pub struct ProposeBurstsRequest {
    72	    pub experiment_id: String,
    73	    pub node_context: NodeContext,
    74	    pub k: u32,
    75	    pub length_hint: FrameCount,
    76	    pub seed: u64,
    77	    pub model: ModelKind,
    78	    pub config_overrides_yaml: Vec<u8>,
    79	}
    80	
    81	#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    82	pub struct ProposeBurstsResponse {
    83	    pub bursts: Vec<ProvenancedBurst>,
    84	    pub config_fingerprint: ConfigFingerprint,
    85	    pub synth_version: String,
    86	    pub seed: u64,
    87	    pub degraded: Vec<DegradedGenerator>,
    88	}
    89	
    90	#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    91	pub struct MineMacrosRequest {
    92	    pub experiment_id: String,
    93	    pub paths: Vec<PathSample>,
    94	    pub params: MiningParams,
    95	}
    96	
    97	#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    98	pub struct MineMacrosResponse {
    99	    pub macro_pack_yaml: Vec<u8>,
   100	    pub pack_id: String,
   101	    pub stats: Vec<MinedMacroStats>,
   102	    pub paths_used: u32,
   103	    pub tokens_scanned: u64,
   104	}
   105	
   106	#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
   107	pub struct NodeContext {
   108	    pub node_id: NodeId,
   109	    pub parent_node_id: Option<NodeId>,
   110	    pub snapshot_ref: SnapshotRef,
   111	    pub state_hash: StateHash,
   112	    pub cell_key: CellKey,
   113	    pub stage: Stage,
   114	    pub depth: u32,
   115	    pub frame_counter: FrameCount,
   116	    pub node_score: Score,
   117	    pub novelty: Novelty,
   118	    pub ram_features: BTreeMap<String, FiniteF64>,
   119	    pub frame_embedding: Vec<FiniteF64>,
   120	    pub recent_inputs: Option<Burst>,
```

### crates/orch-server/src/transition_log.rs (395–483)

```text
   395	    }
   396	
   397	    pub fn verify(&self, index: u32, hash: StateHash) -> ClientResult<()> {
   398	        verify_observation(self.observations(), index, hash).map_err(write_error)
   399	    }
   400	
   401	    pub async fn record(
   402	        &mut self,
   403	        store: &impl AsyncStore,
   404	        retry: &RetryPolicy,
   405	        owner: Option<MetadataGeneration>,
   406	        index: u32,
   407	        hash: StateHash,
   408	        matched: Option<NodeId>,
   409	    ) -> ClientResult<Vec<Option<NodeId>>> {
   410	        self.verify(index, hash)?;
   411	        let previous = self.observations().get(&index);
   412	        let emit_unresolved = matched.is_none() && !previous.is_some_and(|obs| obs.saw_unresolved);
   413	        let emit_match = matched.is_some() && previous.and_then(|obs| obs.matched).is_none();
   414	        self.merge(store, retry, owner, |batch| {
   415	            verify_observation(&batch.observations, index, hash)?;
   416	            let observation = batch
   417	                .observations
   418	                .entry(index)
   419	                .or_insert(DuplicateObservation {
   420	                    state_hash: hash,
   421	                    matched,
   422	                    saw_unresolved: matched.is_none(),
   423	                });
   424	            observation.saw_unresolved |= matched.is_none();
   425	            observation.matched = observation.matched.or(matched);
   426	            Ok(())
   427	        })
   428	        .await?;
   429	        let mut projections = Vec::new();
   430	        if emit_unresolved {
   431	            projections.push(None);
   432	        }
   433	        if emit_match {
   434	            projections.push(self.observations()[&index].matched);
   435	        }
   436	        Ok(projections)
   437	    }
   438	
   439	    pub async fn seal(
   440	        &mut self,
   441	        store: &impl AsyncStore,
   442	        retry: &RetryPolicy,
   443	        owner: Option<MetadataGeneration>,
   444	    ) -> ClientResult<()> {
   445	        self.merge(store, retry, owner, |batch| {
   446	            batch.sealed = true;
   447	            Ok(())
   448	        })
   449	        .await
   450	    }
   451	
   452	    async fn merge(
   453	        &mut self,
   454	        store: &impl AsyncStore,
   455	        retry: &RetryPolicy,
   456	        owner: Option<MetadataGeneration>,
   457	        change: impl Fn(&mut TransitionBatchV1) -> ClientResult<()>,
   458	    ) -> ClientResult<()> {
   459	        let ledger = Ledger {
   460	            store,
   461	            retry,
   462	            experiment: &self.empty.experiment_id,
   463	            owner,
   464	        };
   465	        self.stored = Some(
   466	            ledger
   467	                .merge(
   468	                    self.key.clone(),
   469	                    MergeRead::Cached(self.stored.clone()),
   470	                    |bytes| self.decode(bytes),
   471	                    |current| {
   472	                        let mut batch = current.unwrap_or(&self.empty).clone();
   473	                        change(&mut batch)?;
   474	                        Ok(batch)
   475	                    },
   476	                )
   477	                .await
   478	                .map_err(write_error)?,
   479	        );
   480	        Ok(())
   481	    }
   482	}
   483	
```
