Perform a focused follow-up on the revised plan below. Confirm whether the changed boundaries now satisfy the user request. Check (1) retained SCC penalty and ladder precedence, (2) authoritative first-seal inputs and immutable projection, (3) ordered checkpoint parity and Fast sparse coverage/gaps, (4) bounded snapshot admission and package tests. Report any unresolved blocking contradiction with exact location and a minimal correction. Distinguish minor implementation detail from design blocker. If none, say No unresolved blockers. Do not implement, invoke tools or skills, modify files, or delegate.

The first pass exposed clearing the penalty after a successful diversion, disabling ordinary Fast reordered completions, global disable on a lost slot, ambiguous first-seal authority, an unproven checkpoint byte bound, and recovery tests that could pass while unavailable. The revised design retains one confirmed and one provisional set, treats job loss as batch-local, records a bounded sparse applied set, freezes first-seal inputs in one CAS, indexes the snapshot, and requires active recovery and exact next-intent assertions.

--- research/request.md ---

# Operator requirements

Use implementation-plan with plan name `plateau-loop-signal` for exploration-orchestrator. The branch feat/plateau-loop-signal is based on feat/loop-detection at 36263da, open as PR #2 and unmerged. Planning only under `.agents/plans/plateau-loop-signal/`. No source changes, commit, push, or PR. No questions. Run the full skill with the three-seat panel, Opus via claude, Sol via codex, Grok via grok, for proposals and refinement using panel.py. Use --timeout 1800 from the start, run long calls in the background and poll with a host deadline beyond the model timeout plus the 30-second auth check. Retry Grok once in a fresh output directory for timeout or internal CLI error, split oversized packets, and block on seat failure except explicit usage exhaustion. Report status, path, design, all seat outcomes including retries/splits, and decisions genuinely requiring Matt.

## Goal
The plateau loop signal (design review item B18, soft-locked states). Feed loop and strongly-connected-component membership derived from the new loop-detection capture (duplicate-transition ledger and offline analysis already on this branch: crates/orch-server/src/transition_log.rs, crates/orch-server/src/loop_analysis.rs, docs/loop-detection.md) into the stall escalation in `crates/orch-core/src/plateau.rs`, so states that are soft-locked but still live (they keep returning into a closed loop / terminal SCC of already-known states) lose visit priority faster. The search must be able to tell "stuck in a loop" apart from "slow progress". It must stay workload-agnostic (no game-specific knowledge; operate only on state hashes, node ids, tree edges and duplicate transitions).

## Deliverables
- An implementation plan that a separate Codex session can execute without questions, package by package, with exact acceptance criteria, tests on the existing fakes, and gates (cargo fmt, clippy -D warnings, build, workspace tests, seed_gate, tier2_chaos with TIER2_ENABLE=1, plateau_ladder, and a parity/determinism check against the base where behavior is supposed to be unchanged, plus a clear statement of where behavior intentionally changes).
- A design note deliverable as part of the implementation (e.g. docs/plateau-loop-signal.md, plus a dated amendment to the orchestrator docs that own the plateau ladder/escalation rules): the signal's definition, its thresholds and defaults, how it is computed online (incrementally during the run, not only offline), and how it interacts with the existing escalation ladder (levels, stall detection, escalation-changed / stall-detected events, frontier/visit weighting).

## Questions the plan must answer (decide them; record rationale)
- Online vs offline: how loop/SCC membership is computed during a run (incremental structure over the live duplicate edges plus tree edges, bounded cost), versus reusing the offline analyzer.
- Signal definition: per-node / per-SCC loop score; what distinguishes a loop (repeated returns into a closed set with no new states) from slow progress (new states still being found, even if score is flat); handling of unresolved duplicate observations and coverage gaps; determinism (identical results under replay/resume).
- Effect on search: how the signal changes visit weighting / frontier selection and stall escalation; thresholds and config knobs with defaults and validation (config-rejection catalog and docs if new config fields are added); interaction with existing ladder levels and events; any new event or event fields.
- Checkpoint/resume: what state must be persisted or recomputed so resume is deterministic.

## Application context (confirmed by Matt, Dec 10, 2026)
- has_active_users=false; backward_compatibility_required=false.
- Feature-flag policy: not-applicable. No flag, just ship it. Behavior change to plateau escalation is intended; existing tests whose expectations change must be updated deliberately and listed in the plan.
- Event/config changes may break old formats. If shared protos in control-plane / determinism-proto would be affected, follow references/cross-repository-requests.md and mark the plan Blocked on that item rather than planning a direct change.

## Non-goals
- Observatory UI.
- Running on the real hypervisor/store (orchestrator M6) or the private hand-play trace.
- Changing the scorer's canonical hash. Note the caveat: the hash ignores volatile fields and may merge states that differ in gameplay, so a loop is evidence about recorded states, not proof of a soft-lock.
- Any game- or ROM-specific heuristic.

## Constraints
- Follow AGENTS.md / CLAUDE.md and the .agents/ conventions. Issue tracking uses beans; do not run bn create/update or touch the hub (read-only bn list/prime is fine).
- Clean-room: only project docs, public docs and operator-supplied artifacts. Never put ROM identity, RAM offsets, private paths, absolute box paths or secrets in committed files.

## Background and handoff
Read the prior loop-detection plan and reviews, its as-built docs, plateau source/tests, plateau_ladder, repository as-built docs, orchestrator roadmap, phase-5-closed-loop.md, review-b-architecture.md, review2-b-architecture.md, RECONCILIATION.md, and research idea 2. Cite portable names and repository-relative paths. After planning, read-only Claude Fable and ChatGPT Astra reviews will be added for disposition and focused panel confirmation. A separate Codex session will implement and run review-gauntlet. Later PR targets feat/loop-detection, retargeting to main after PR #2 merges.

--- 00-overview.md ---

# Plateau loop signal

**Status: Blocked**

Planning draft undergoing constructive refinement. Implementation has not started. Target branch is `feat/plateau-loop-signal` at `36263da`, the supplied tip of `feat/loop-detection` (PR #2).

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

After a batch seals, add its recorded tree and duplicate arcs to a bounded graph. A local forward-and-reverse probe identifies a terminal cyclic set around the expanded state. Three successive fully observed returns to the same set with no new canonical state or score improvement lower the priority of that set and can advance the ladder by one level. Subsequent ordinary scoring keeps its window rules. Keep recovery's graph prefix in the local checkpoint and freeze the online batch projection at first seal to prevent tail data from influencing earlier decisions.

This changes core plateau and policy, runner capture and local persisted formats. Fast supports out-of-order completions. Unrecovered checkpoint gaps and resource limits remove the loop adjustment and leave ordinary score-based plateau available. No shared-proto dependency has been identified. Known risks are canonical hash aliasing, incomplete action coverage, and a pre-existing strict Clippy failure with a recorded maintenance fix. See the work packages for release gates.

All three proposal seats completed. Constructive refinement is pending.

--- 01-online-evidence.md ---

# Online loop evidence

Add proposed `orch_core::loop_signal` under `crates/orch-core/src` and export it through `lib.rs`. The pure module owns the graph, applied sequence coverage and confirmation. The runner owns one instance per experiment. The offline analyzer remains the independent oracle and continues to report historical ledger enrichment.

## Admission

A proposed `LoopBatch` carries dispatch sequence, parent canonical hash and one validated outcome per expected job. An outcome is one of these:

| Outcome | Graph evidence | Counts as a return |
| --- | --- | --- |
| Retained child, including exhausted prune or a replay adoption | Parent to child hash. Novelty is absence from the prefix before applying any slot of this batch. | Only if the job verdict is live (`JobVerdict::Ok`), its hash was in the prefix and the arc is inside the eligible set |
| Resolved duplicate | Parent to the verified target hash | Only inside the eligible set |
| Unresolved duplicate at first seal | Parent has an unknown recorded departure | Never |
| Missing, abandoned, no capture, prune-drop, regression | No arc | Never |

A slot in the last row or a retained guest-hang slot prevents confirmation for its batch. These observations define a coverage gap for that attempted action and clear a member's current penalty. They do not poison the whole experiment or permanently veto the source. Interpret closure only over the measured tree and duplicate graph. Retain the unresolved-source mark for first-sealed observed duplicate departures. A match before seal takes precedence over `saw_unresolved`. A later match enriches the durable offline ledger while the already finalized online evidence remains fixed. Goal status and score improvement additionally veto actuation.

Seed the root exactly once. Keep one vertex per canonical hash and one arc per ordered hash pair. Validate durable row scope, retained tree parent, and resolved target/hash identity in the server. Then gate on availability and applied sequence before consulting the logical graph. A verified endpoint absent from the admitted graph and current retained children is incomplete evidence, for example an adopted future Fast row. Clear the active adjustment and persist an unavailable reason. A contradictory row identity is data loss. Once unavailable, accept subsequent valid batches through the ordinary path without consulting the cleared graph.

## Ordered coverage and bounded cost

Track the first sequence not covered by a contiguous applied prefix, plus a sorted set of applied sequences above it. Advance the prefix across any contiguous entries after each admitted batch. A repeated sequence below the prefix or present in the sparse set is already applied. Apply fresh batches in the runner's serialized commit order. The sparse set has a fixed cap of 256. An arbitrarily delayed lower batch can hold the prefix, so the set is not assumed to be bounded by in-flight width. Missing whole-sequence coverage on resume and capacity excess latch unavailable. Graph input continues to be captured independently.

Preflight additions using the batch delta before admitting it. Cap the graph at 32,768 hashes and 131,072 unique arcs. On resource overflow, release graph and confirmation state and use ordinary plateau behavior for the rest of the run. Log the first transition with its reason. Default expansion budget is unbounded and node budget is one million, so some runs can exceed these explicit signal limits. Repeated arrivals on an existing arc do not consume more capacity. Never evict edges or infer closure from a truncated graph.

When every expected job is a resolved or retained return and there is at least one slot, probe from the parent. Run an iterative forward walk, bounded at 1,024 reached hashes and 8,192 inspected arcs. Build a reverse scratch adjacency over those arcs. A reverse walk must reach the whole forward set. Require at least two hashes or a singleton self-edge, and no visited state with an unresolved-departure mark. Require all returns in this batch to land within the resulting sorted member set. A cap exceeded by the probe withholds this batch's evidence. A graph at the exact bound is evaluated. No runtime scan of historical rows or full SCC decomposition is needed.

## Recurrence and invalidation

Confirm when three consecutive qualifying batches have the same exact sorted member set and no new canonical state. Nonqualifying batches clear provisional evidence. Keep at most one confirmed component plus one provisional streak. After confirming, keep its adjustment across expansions from other components, including discovery elsewhere. Another eligible return from a confirmed member increases its count up to six, without another threshold crossing. A nonqualifying batch from a confirmed member clears its adjustment. A new component reaching its own threshold replaces the confirmed component. Genuine score improvement, rejected score, goal, or unavailable state clears both. Additions from a nonmember source cannot open a confirmed terminal set. Extending an existing loop therefore takes new positive evidence from its members.

## Acceptance

Run `cargo test -p orch-core loop_signal`. Exercise self-edge, two-state ancestor return, the three-hop A→B→C→A cycle probed from A, known exit, unresolved first seal, alias rows, mixed and empty batches, flat-score discovery and inhibited closure upstream of a one-way path. A nonmember discovery after confirmation preserves its penalty. An observed exit from a member clears it. An abandoned slot clears its provisional or member evidence and three later fully observed returns can qualify. Permute input arcs and compare sorted snapshots. Compare complete graph classification with the offline oracle in the server fixture in package 3. Test both graph caps, both probe caps and sparse-prefix limits at exact fit and one beyond. Test reordering, duplicate application and valid batches after latching. At structural caps, checkpoint encoding/restore must pass.

--- 02-plateau-and-selection.md ---

# Plateau and selection

Depends on the evidence contract in package 1. In `crates/orch-core/src/plateau.rs`, add a proposed `EscalationLadder::apply_observation_with_loop` that takes the existing score observation and whether a loop threshold was crossed. Preserve `apply_stall_observation` for callers that have score evidence only. In the runner, keep one score observation per completed batch using today's best-committed/parent choice. Genuine improvement (`score > best + epsilon_s`, or first observation) clears loop confirmation and resets the ladder normally. A goal batch or invalid score clears confirmation and cannot accelerate the ladder through loop evidence. Invalid scores preserve the existing absence of a score observation.

## Threshold and effects

The default is three consecutive qualifying batches in the same exact SCC. Cap the streak at six. Starting with the third batch, subtract `0.25 * (count - 2)` from each candidate's total priority if the candidate tree record’s `state_hash` belongs to the active component. The cap is 1.0. Retain it across nonmember expansions as specified in package 1. Clear it on disqualifying member evidence or score improvement. In the default weighting, 0.25 is one quarter of the normalized score term’s full range and about 0.83 units of the logarithmic visit term. Treat it as a bounded bias rather than a guarantee of leaving the loop. In `crates/orch-core/src/policy/mod.rs`, add a proposed `PolicyContext::with_loop_penalty` accepting a borrowed sorted member slice and the capped decrement. Apply it once after the L3 depth bonus in `candidate_snapshots`. Preserve the zero case by skipping arithmetic. Softmax and staged softmax use the adjusted score before temperature. UCB adds the existing exploration term based on real visits. Stage bucketing, candidate ordering rules and RNG draws stay on the existing policy paths. No synthetic visit increments, pruning, eviction, or changed visit counters.

On the threshold crossing, first apply existing score-based ladder logic. If it advanced on that batch, use that one step. Otherwise call `advance_one_stall_window` once. This accelerates one step per confirmed streak and never invents a score-window completion. Later score windows can catch up and continue as usual. `max_level` caps both lanes. Its existing L0-only setting suppresses both loop actuation effects, preserving the no-escalation control. Keep active levels until score improvement, even if loop evidence clears. The ordinary L1 burst length, L2 temperature, L3 macros/backtrack and L4 re-bin remain cumulative and the re-bin version increments only on entering L4. Already dispatched intents retain their scheduling inputs.

Thresholds and bounded resources are local constants covered by tests. The wire config, validation, config hash and config-rejection catalog need no change. Document the existing max-level interaction and defaults.

## Events

Keep `stall-detected` on a genuine score-window boundary and `escalation-changed` exactly once per actual level change. Add a local `loop-stall-detected` payload in `crates/orch-server/src/events.rs` at threshold crossing. Include `batch_seq` (unsigned), `parent_node_id` (decimal text), `scc_states` (unsigned) and `consecutive_returns` (unsigned). Emit after `batch-completed`, any `best-score-improved` and any genuine `stall-detected`, and before the single `escalation-changed` if applicable. Timestamp with post-increment expansion count, like score-stall events. Consumers may deduplicate by experiment, event type and batch sequence. An uncheckpointed threshold batch may re-emit on WAL replay. A covered batch cannot issue another loop event. Add no emitter deduplication state. Treat the event as best effort. Never use it as recovery input. Emit no loop event for a score improvement, unavailable evidence or L0-only configuration. A threshold crossing at the cap still emits the loop event and changes no level. A natural window catching up to a loop-driven level still emits its stall event and no level event.

## Acceptance

Run `cargo test -p orch-core plateau` and `cargo test -p orch-core policy`. Assert unchanged score-only boundaries for flat and improving scores, including epsilon equality. Three returns accelerate ahead of the normal window, 1–2 do not, and returns 4–6 increase the bounded penalty without another early level. Exercise coincident natural and loop boundaries, max level 0 and 4, L4 increment and improvement reset, standalone loop event ordering and natural score-window event ordering. With fixed fixtures and seed, no-evidence and L0-only contexts reproduce existing candidate scores, preferences and RNG sequences. With active evidence, assert the exact priority decrement, unchanged raw visits, unchanged UCB exploration term, and that the adjusted score reaches all policy paths. A one-candidate frontier remains selectable.

--- 03-runner-recovery-and-docs.md ---

# Runner, recovery and documentation

Depends on the online evidence and plateau contracts. Wire one post-seal path into `commit_completed` and `commit_replayed` in `crates/orch-server/src/experiment.rs`. Initialize the root during `bootstrap_fresh` before the initial checkpoint. The bootstrap score observation supplies no batch recurrence evidence. `build_intent` reads the latest committed result and applies it to newly generated intents. Existing journaled intents keep their original hints and parents.

## First seal and commit order

In `transition_log.rs`, add a proposed `BatchCapture::seal(facts) -> ClientResult<SealedLoopBatch>` to the existing seal arguments. Bump marker and batch bytes to V2. The summary has the expected slot count, a dense array in original slot order, score input (observed NodeId and exact score bits) and goal bit. Parent/sequence come from the row header. A slot contains retained child ID and live-verdict bit, resolved target ID and reported hash, unresolved duplicate, or other. A missing/abandoned slot is encoded as other. Derive expected indices from validated `intent.knobs.k` and cover all slots, including unscorable jobs. Verify actual job indices for range and uniqueness. Record retained IDs at fresh create, replay create and replay adoption, using the original slot and the existing verified parent/burst/hash association. Retained wins if a ledger projection also exists for its slot. Otherwise freeze duplicate facts from the authoritative occurrence map for captured jobs, with unresolved becoming resolved if CAS reload confirms a match before first seal. A job without a capture becomes other. Use the existing best-committed-or-parent score and existing batch goal determination as the frozen inputs.

`seal` already writes a row even for zero duplicate occurrences. Add the summary to that same CAS. On each CAS merge attempt construct the first summary from immutable facts plus the latest occurrence map. If the row already has a first summary, keep and return it unchanged. Later `record` calls can enrich offline observations without changing online evidence. Return the authoritative in-memory result of the successful CAS or confirming read, with no new normal RPC. Validate header, slot bounds, scope, resolved target and score on read. Validate retained child parent and immutable hash via the in-memory tree. An unsealed row has no summary. A V2 sealed row always has one. Keep transition keys, event projection and offline report shape. Migrate both codecs, marker readers, `loop_analysis::load_graph`, internal row fixtures and public fake-store tests. Offline analysis ignores the summary and consumes the enriched occurrence map. Check actual V1 marker and row bytes and reject mismatched versions with a documented fresh-run requirement.

Use one shared post-seal helper in both commit paths:

1. Seal after parent bookkeeping and confirmed scorer replay. Validate the returned durable evidence against the live tree before applying it.
2. Increment existing counters and emit `batch-completed` exactly once per ordinary completion, replacing the duplicate blocks at their existing logical positions. Leave all pre-seal duplicate-transition emissions in place. Apply exactly one existing score observation. For Deterministic fresh/replay, use the first seal's score and goal inputs for plateau arbitration. For Fast preserve the ordinary score and goal behavior of the current completion/replay and use frozen graph facts. Existing goal processing stays with the commit path.
3. Apply graph and confirmation with the score improvement, invalid score and goal veto before taking a ladder step. For an already-covered sequence, preserve ordinary score behavior without mutating or clearing loop state or emitting its threshold event.
4. Emit existing score events, then loop threshold event if applicable, then one escalation event from the final level. Call `maybe_rebin` after the applied state is internally consistent, then preserve existing goal processing.

## Checkpoint and failures

Add a proposed `LoopSignalCheckpoint` to `crates/orch-checkpoint/src/lib.rs` within local plateau state. Bump the checkpoint version. Keep existing checkpoint CAS, scorer locking, stall counters, level/version and WAL encoding. Decode the leading postcard version field before fully deserializing so real V1 bytes receive a clear fresh-run instruction. Use a sorted hash vector and sorted arc pairs of u32 vertex indices. Express unresolved sources, confirmed members and provisional members by those same indices. Add sequence prefix, sorted sparse applications, availability and counters. Derive the candidate adjustment from confirmed count. With 32-byte hashes and three-byte maximum postcard index varints, maximum vertices and arcs cost 1,835,008 bytes. Source/member lists, sparse sequence IDs and headers keep the total below 2 MiB. Verify an actual max-size encode with no fallback mismatch. Keep decoding limits explicit. `orch-checkpoint` owns version and plain serialization. Delegate semantic graph, coverage, order and confirmation checks to one core restore validator. Unavailable snapshots have empty graph and recurrence. Confirmed and provisional sets must be valid terminal cycles in the snapshot.

`resume` restores the graph snapshot without pre-admitting adopted tail rows. Read existing node rows only to validate stored identities. Replay admits new graph facts on its own committed batches. In Deterministic mode an active checkpoint must cover exactly up to `checkpoint.batch_seq` and have no sparse set. Either preserve the prior checkpoint for existing unsafe failures or snapshot loop unavailability on a terminal partial checkpoint whose bound moves past the logical prefix. Existing status and failure metadata stay intact. In Fast mode keep applying completions in actual order, track the sparse set, and preserve activity across routine checkpoints with a known in-flight hole. If resume would truncate any unapplied sequence below the Fast checkpoint bound, restore unavailable by construction. The base cannot replay those holes. Log the reason, release the graph, and continue the base policy. For a fully covered Fast checkpoint, restore the exact state. A surviving WAL sequence already covered by the graph is skipped by the graph and loop-event path. Log gaps when the next fresh dispatch after replay would leave an unapplied earlier sequence outside all live work. Compare Fast signal outcomes only for the same applied history. Keep Fast defaults, scheduling and WAL truncation. Deterministic mode promises equivalent uninterrupted/resumed outcomes for the same logical batches.

| Boundary | Recovery contract |
| --- | --- |
| Partial writes before seal | No batch signal. Existing unsafe checkpoint behavior is preserved. If the base writes a failed checkpoint past the batch, persist unavailable evidence. Otherwise WAL completion can supply the first seal. |
| Seal durable but no confirmed response or application | No local loop actuation yet. An existing failure checkpoint may retain the confirmed prefix with unavailable signal. If the intent remains replayable, restore prior graph and apply the sealed summary once. |
| Applied in memory before checkpoint CAS | Old checkpoint and WAL rederive the batch, including the threshold decision once in recovered state. Event delivery may repeat. |
| Applied and re-bin fails | Preserve existing terminal failure behavior and record applied plateau/loop state together; follow the existing scorer lockstep gate. |
| Checkpoint CAS succeeds, including a lost response | Resume uses the durable new graph snapshot and existing archive, without another application for covered sequences. If CAS ownership is lost, follow the existing stop behavior. |

## Fake-backed checks

Add proposed `crates/orch-server/tests/plateau_loop_signal.rs` using `tests/support/loop_fixture.rs` and shared fake world, scorer and store. Compare the online terminal member set with the public offline analyzer in this server suite using the same complete first-seal arcs. Use runner-local cases in `experiment/transition_tests.rs` for private methods, exact parent sequencing and state assertions. Retain A, C as separate branches from a distinct root. Retain B from A, then test three resolved internal-return batches from A/B. Script explicit scores and use a high exhaustion limit. Force the controlled commits, then call `build_intent`: with L0 before confirmation and score window >3, the hint is `min(cap, floor(base * burst_len_factor))` on the next new intent. With UCB exploration zero and the outside candidate's unadjusted priority less than 0.25 below the loop candidate, assert it wins once the penalty applies. Verify both member priorities move by exactly 0.25 and raw visits do not change.

Reuse existing crash points `MidBatchCommit`, `AfterCreateNode`, `AfterCommitBeforeCheckpoint` and `AfterCasPut` with nth-hit targeting. Exercise the threshold and an adopted improving child in separate scenarios. Use fake wrapper tests for a lost seal response, a CAS refresh with a resolving occurrence, and a checkpoint CAS lost acknowledgement. Exercise the post-seal/pre-application and post-application/pre-re-bin boundaries in runner-local tests without growing the public crash lattice. In the ordered threshold fixtures assert each targeted fault fired and both arms reached active membership at count three. Assert one logical early step, equal snapshots and equal subsequent intents. Allow only documented diagnostic re-emission. On the separate improving-child fixture, assert equal score reset and no threshold claim for the improving batch. Cover a goal veto, active pause/resume, a first-seal summary reused unchanged after replay enriches its offline ledger, and a genuine missing covered sequence which leaves ordinary plateau alive.

Force out-of-order Fast completion with the existing transition fixture and an extra scripted positive loop. One checkpoint while a lower sequence is still in flight leaves the uninterrupted runner active. Once the hole completes, require a confirming event and stable order-aware state. A separate crash before the hole completes has a covered-but-unapplied sequence and restores unavailable without false data loss. Exercise valid duplicate commits after each unavailable reason. Run `cargo test -p orch-checkpoint`, the new integration suite and existing `loop_detection`, `fast_replay`, `pause_resume` and `chaos_resume`.

## Documentation deliverables

- Create `docs/plateau-loop-signal.md`. Define canonical graph semantics, cycle/observed closure, evidence coverage, thresholds and defaults, novel-state and unresolved behavior, online work/memory caps, overlap with offline analysis, mode-specific determinism, checkpoint format and scope of behavior changes. Include a worked loop, the same graph with an exit, and flat-score discovery. State the canonical hash caveat, limited coverage of inputs and that historical prune policy can hide exits.
- Add a dated amendment to the plateau owner. Add `docs/plateau-ladder.md` (new) as the in-repository dated amendment to Exploration Orchestrator ARCHITECTURE §7, which is outside this checkout. Link from README and W4.5 in `.agents/plans/phase5-entry-m3-m4-runner-on-fakes/03-m4.md` so the as-built history points to current rules. Include real as-built score threshold, events, L0–L4 effects and re-bin, acceleration and candidate weights. Use the actual implementation date.
- Amend the rollout and scope in `docs/loop-detection.md`. Keep its event and offline output contracts. Explain which capture guarantees the online consumer uses.
- If a previously rejected shared-proto dependency becomes necessary, stop. Record the proposed request for the control-plane maintainer, the proven local consumer, affected package, exact wire acceptance criteria and usable released pin required to resume. The current design confines contracts to local types and opaque progress payloads.

--- 04-execution-handoff.md ---

# Execution handoff

Start from `36263da` on `feat/plateau-loop-signal`. Recheck the base and scope if PR #2 merges during handoff. Complete the subsequent independent reviews and focused panel confirmation before implementation. This is a planning artifact.

1. Implement and test the graph and evidence contract in [01](01-online-evidence.md).
2. Implement the pure plateau and selection behavior in [02](02-plateau-and-selection.md) against that contract. Isolated tests may be written alongside package 1.
3. Wire the fresh/replay paths and checkpoint format in [03](03-runner-recovery-and-docs.md). Run paired uninterrupted/resume fake tests before changing any existing fixture expectation.
4. Finish both documentation surfaces in package 3 and run all integration gates.

## Integration gates

Run from the repository root using the pinned workspace dependencies.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test --workspace --all-features
cargo test -p orch-server --test seed_gate
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
cargo test -p orch-server --test plateau_ladder
cargo test -p orch-server --test loop_detection
cargo test -p orch-server --test loop_parity -- --nocapture
git diff --check
```

## Parity and determinism

Use a detached worktree at `36263da` with the same resolved control-plane dependency and Rust toolchain. Run `cargo test -p orch-server --test loop_parity -- --nocapture` twice on each revision and compare ordered `PARITY_NODE` and `PARITY_EVENT` lines using `diff -u`. Check `PARITY_NEW_EVENTS` separately as the fixture prints only the number of duplicate-transition events. Retain process success and full transcript on both sides. A fixture qualifying for the new signal belongs in the changed-behavior matrix. If the existing three-room fixture qualifies, preserve its pre-divergence prefix and add a slow-progress scripted transcript to both scratch checkouts for full base parity. Pin fake inputs, seed, scheduling, CLI options and checkpoint timing. Compare same-revision runs with the signal active for identical intent/parent order, ladder/map-version sequence, event payloads and final logical node projection. Compare uninterrupted with resumed ordered runs separately, excluding producer/session identity, wall clocks and duplicate ledger event re-emissions. Never filter a logical plateau change out of a parity transcript.

The expected divergence begins when the new evidence first causes earlier escalation or reduces a candidate priority. Subsequent ancestors, action hints and event sequences may then diverge from the base. Record the first divergence and its evidence instead of treating changed search trajectories as regression by themselves.

## Existing assertions

Keep `seed_gate`, Tier-1/Tier-2 chaos and pause/resume equivalence contracts. Keep offline topology tests and the Fast replay capture test. Treat `ladder_unsticks_the_corridor_and_the_control_fails_the_budget` as a behavioral gate. Compare both arms with the pinned base and keep its L0 control, single-step climbing and 15% success headroom. If the active arm changes, update measured comments and state which assertion changes and why. Any change to an existing assertion or golden must be individually justified in the implementation handoff. A failing unrelated fixture is a regression until shown otherwise.

Definition of done includes passing gates, source-backed behavior tests, deterministic recovery, both documentation updates and an explicit changed-behavior record. Leave Observatory, live deployments and private traces for later work. The implementation session will run review-gauntlet. Any later PR targets feat/loop-detection until PR #2 merges.

## Stable Clippy baseline

At the starting commit, Rust 1.100.1 and 1.99.0 report the pre-existing constant-chunk lint in `crates/orch-driver/src/input_synth/grpc.rs`. The project already has maintenance fix `cec91b9` for that lint and the stable atomic update lint. Before branch integration, test that the target contains the equivalent fixes. If absent, incorporate the minimal maintenance fixes in an isolated commit in the later implementation session, or integrate the updated base when available. Run the strict Clippy command against the resulting branch with no lint suppressions. Keep the baseline parity pin at `36263da`.

### Transcript procedure and exact existing changes

Create the detached baseline worktree in the same parent directory as the repository so both manifests resolve `../control-plane` to the same checkout. Use one scratch log directory and the same Rust toolchain.

```sh
set -eu
baseline_checkout=$(mktemp -d ../plateau-loop-base.XXXXXX)
parity_output=$(mktemp -d)
git worktree add --detach "$baseline_checkout" 36263da
for run in 1 2; do
    cargo test --manifest-path "$baseline_checkout/Cargo.toml" -p orch-server --test loop_parity -- --nocapture > "$parity_output/base-$run.log"
    cargo test -p orch-server --test loop_parity -- --nocapture > "$parity_output/branch-$run.log"
    for side in base branch; do
        rg '^PARITY_(NODE|EVENT|NEW_EVENTS)' "$parity_output/$side-$run.log" > "$parity_output/$side-$run.txt"
        test -s "$parity_output/$side-$run.txt"
    done
done
diff -u "$parity_output/base-1.txt" "$parity_output/base-2.txt"
diff -u "$parity_output/branch-1.txt" "$parity_output/branch-2.txt"
diff -u "$parity_output/base-1.txt" "$parity_output/branch-1.txt"
```

The final diff must be empty when no loop threshold event occurs. Use the documented first divergence rule when the legacy fixture qualifies. Separately, the proposed scripted `flat_score_new_states_base_parity` must have full parity. Use base-compatible structures and the same fixture in both scratch revisions. Add tagged logical intent records (sequence, parent, length hint, escalation and overrides), checkpoint feature-map versions and full logical events via existing fake synth requests, matching-revision checkpoint decoders and the event sink. For `confirmed_component_changes_next_intent` and `ordered_resume_replays_loop_threshold_once`, also compare exact candidate priorities from runner-local inspection. Verify the harness detects a changed priority, hint and event field. Remove the detached worktree once evidence is saved and scratch fixture changes are cleared.

| Existing test or fixture | Planned expectation |
| --- | --- |
| `checkpoint_round_trips_and_matches_the_golden_vector` and `checkpoint_round_trips_for_arbitrary_counters` | New V2 bytes and verified loop fields. Preserve the actual V1 byte sample for rejection. |
| `transition_log` codec/unit fixtures and internal `loop_analysis` store fixtures | Read/write V2, test first-seal summary invariant. Keep scope, canonical bytes and endpoint precedence assertions. |
| `ancestor_return_reports_a_two_state_cycle` | Preserve two batches, one resolved duplicate, two arcs and witness provenance. Below the confirmation threshold. |
| `transition_log_fast_reordering_reclassifies_a_sealed_regression_on_replay` | Preserve ledger reclassification assertions. Add first-seal immutability and coverage assertions. |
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

--- research/implementation-excerpts.md ---


### crates/orch-server/src/transition_log.rs (27–50)

```text
    27	#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    28	pub(crate) struct TransitionFormatV1 {
    29	    pub version: u8,
    30	    pub experiment_id: String,
    31	}
    32	
    33	#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    34	pub(crate) struct TransitionBatchV1 {
    35	    pub version: u8,
    36	    pub experiment_id: String,
    37	    pub batch_seq: u64,
    38	    pub parent: NodeId,
    39	    pub observations: BTreeMap<u32, DuplicateObservation>,
    40	    pub sealed: bool,
    41	}
    42	
    43	#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    44	pub(crate) struct DuplicateObservation {
    45	    pub state_hash: StateHash,
    46	    pub matched: Option<NodeId>,
    47	    pub saw_unresolved: bool,
    48	}
    49	
    50	#[derive(Debug, PartialEq, Eq)]
```

### crates/orch-server/src/transition_log.rs (391–450)

```text
   391	    pub fn observations(&self) -> &BTreeMap<u32, DuplicateObservation> {
   392	        self.stored
   393	            .as_ref()
   394	            .map_or(&self.empty.observations, |(batch, _)| &batch.observations)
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
```

### crates/orch-core/src/policy/mod.rs (64–102)

```text
    64	pub struct PolicyContext<'a> {
    65	    pub tree: &'a Tree,
    66	    pub frontier: &'a Frontier,
    67	    pub mirror: &'a CellMirror,
    68	    pub plateau: &'a PlateauKnobs,
    69	    pub selection: &'a SelectionConfig,
    70	    /// L3 escalation: shallow candidates (depth at or below the configured
    71	    /// quantile of frontier depths) get a `kappa * novelty` priority bonus.
    72	    pub backtrack: Option<BacktrackKnobs>,
    73	}
    74	
    75	impl<'a> PolicyContext<'a> {
    76	    #[must_use]
    77	    pub const fn new(
    78	        tree: &'a Tree,
    79	        frontier: &'a Frontier,
    80	        mirror: &'a CellMirror,
    81	        plateau: &'a PlateauKnobs,
    82	        selection: &'a SelectionConfig,
    83	    ) -> Self {
    84	        Self {
    85	            tree,
    86	            frontier,
    87	            mirror,
    88	            plateau,
    89	            selection,
    90	            backtrack: None,
    91	        }
    92	    }
    93	
    94	    /// Applies the L3 backtrack bonus during candidate scoring.
    95	    #[must_use]
    96	    pub const fn with_backtrack(mut self, backtrack: Option<BacktrackKnobs>) -> Self {
    97	        self.backtrack = backtrack;
    98	        self
    99	    }
   100	
   101	    pub fn candidate_snapshots(&self) -> PolicyResult<Vec<CandidateSnapshot>> {
   102	        candidate_snapshots(self)
```

### crates/orch-core/src/policy/mod.rs (208–241)

```text
   208	            .tree
   209	            .get(id)
   210	            .expect("frontier candidates exist in tree");
   211	        let novelty = context.mirror.novelty(record.cell);
   212	        ensure_finite("candidate.novelty", novelty)?;
   213	
   214	        let terms = PriorityTerms::new(
   215	            normalized_scores[index],
   216	            novelty,
   217	            visit_penalty(record.visits)?,
   218	            depth_penalty(record.depth)?,
   219	        );
   220	        let mut priority = terms.weighted_priority(context.selection)?;
   221	        if let Some((kappa, cutoff_depth)) = backtrack_cutoff {
   222	            if record.depth <= cutoff_depth {
   223	                priority += kappa * novelty;
   224	                ensure_finite("priority.backtrack", priority)?;
   225	            }
   226	        }
   227	        snapshots.push(CandidateSnapshot {
   228	            id,
   229	            parent: record.parent,
   230	            depth: record.depth,
   231	            visits: record.visits,
   232	            children: record.children,
   233	            cell: record.cell,
   234	            stage: record.stage,
   235	            raw_score: raw_scores[index],
   236	            priority,
   237	            priority_terms: terms,
   238	        });
   239	    }
   240	
   241	    Ok(snapshots)
```

### crates/orch-core/src/policy/ucb.rs (73–88)

```text
    73	pub(crate) fn ucb_value(
    74	    candidate: &CandidateSnapshot,
    75	    total_expansions: u64,
    76	    ucb_c: f64,
    77	) -> PolicyResult<f64> {
    78	    validate_ucb_c(ucb_c)?;
    79	    ensure_finite("candidate.priority", candidate.priority)?;
    80	
    81	    let effective_total = total_expansions.max(2) as f64;
    82	    let visit_denominator = u64::from(candidate.visits).saturating_add(1) as f64;
    83	    let exploration = ucb_c * libm::sqrt(libm::log(effective_total) / visit_denominator);
    84	    ensure_finite("ucb.exploration", exploration)?;
    85	
    86	    let value = candidate.priority + exploration;
    87	    ensure_finite("ucb.value", value)?;
    88	    Ok(value)
```

### crates/orch-checkpoint/src/lib.rs (155–200)

```text
   155	            Self::Mismatch(detail) => write!(formatter, "checkpoint mismatch: {detail}"),
   156	        }
   157	    }
   158	}
   159	
   160	impl std::error::Error for CheckpointError {}
   161	
   162	pub fn encode_checkpoint(checkpoint: &CheckpointV1) -> Result<Vec<u8>, CheckpointError> {
   163	    if checkpoint.version != CHECKPOINT_VERSION {
   164	        return Err(CheckpointError::Encode(format!(
   165	            "unsupported checkpoint version {}",
   166	            checkpoint.version
   167	        )));
   168	    }
   169	    validate_sorted(checkpoint).map_err(CheckpointError::Encode)?;
   170	    postcard::to_allocvec(checkpoint).map_err(|error| CheckpointError::Encode(error.to_string()))
   171	}
   172	
   173	/// Decodes and verifies version + experiment id + config hash.
   174	pub fn decode_checkpoint(
   175	    bytes: &[u8],
   176	    expected_experiment_id: &str,
   177	    expected_config_hash: &[u8; 32],
   178	) -> Result<CheckpointV1, CheckpointError> {
   179	    let checkpoint: CheckpointV1 =
   180	        postcard::from_bytes(bytes).map_err(|error| CheckpointError::Decode(error.to_string()))?;
   181	    if checkpoint.version != CHECKPOINT_VERSION {
   182	        return Err(CheckpointError::Mismatch(format!(
   183	            "checkpoint version {} != supported {CHECKPOINT_VERSION}",
   184	            checkpoint.version
   185	        )));
   186	    }
   187	    if checkpoint.experiment_id != expected_experiment_id {
   188	        return Err(CheckpointError::Mismatch(format!(
   189	            "checkpoint experiment '{}' != requested '{expected_experiment_id}'",
   190	            checkpoint.experiment_id
   191	        )));
   192	    }
   193	    if checkpoint.config_hash != *expected_config_hash {
   194	        return Err(CheckpointError::Mismatch(
   195	            "checkpoint config_hash does not match the supplied config".to_owned(),
   196	        ));
   197	    }
   198	    validate_sorted(&checkpoint).map_err(CheckpointError::Decode)?;
   199	    Ok(checkpoint)
   200	}
```

### crates/orch-server/tests/plateau_ladder.rs (64–109)

```text
    64	async fn ladder_unsticks_the_corridor_and_the_control_fails_the_budget() {
    65	    let seed = 0x001A_DDE4;
    66	
    67	    // Both arms share the budget; the assertion is the *relative* gap, not
    68	    // a co-tuned cliff (review finding): the ladder run must reach the goal
    69	    // inside the budget the control exhausts, with clear headroom.
    70	    let (control, _) = run_corridor(seed, 0).await;
    71	    assert_ne!(
    72	        control.state,
    73	        ExperimentState::GoalReached,
    74	        "max_level=0 control must fail the budget: {control:?}"
    75	    );
    76	
    77	    let (ladder, sink) = run_corridor(seed, 4).await;
    78	    assert_eq!(
    79	        ladder.state,
    80	        ExperimentState::GoalReached,
    81	        "ladder run must unstick: {ladder:?}"
    82	    );
    83	    // Headroom: the ladder solved with at least 15% of the shared budget
    84	    // unspent, so the pass/fail gap is not a single-expansion cliff (the
    85	    // control side carries the same margin by construction).
    86	    let budget = corridor_config(seed, 4).config.budgets.max_expansions;
    87	    assert!(
    88	        ladder.expansions * 100 <= budget * 85,
    89	        "ladder must clear the budget with headroom: {} of {budget}",
    90	        ladder.expansions
    91	    );
    92	
    93	    // Escalation assertions (review finding: `contains(&1)` alone was
    94	    // weaker than the claimed L0 -> L1 -> ... path). Levels reset to L0 on
    95	    // improvement, so the raw sequence legitimately restarts; within a
    96	    // stall episode each escalation climbs exactly one level.
    97	    let levels: Vec<u64> = {
    98	        let sink = sink.0.lock().expect("sink");
    99	        sink.events_of_type("escalation-changed")
   100	            .iter()
   101	            .map(
   102	                |event| match event.payload.get("level").expect("level field") {
   103	                    orch_clients::observatory::PayloadValue::U64(level) => *level,
   104	                    other => panic!("unexpected level payload: {other:?}"),
   105	                },
   106	            )
   107	            .collect()
   108	    };
   109	    assert!(
```

### crates/orch-server/src/experiment.rs (1733–1798)

```text
  1733	            .get(done.parent)
  1734	            .expect("parent in tree")
  1735	            .status;
  1736	        self.update_node(NodeUpdate {
  1737	            node_id: done.parent,
  1738	            status: Some(parent_status),
  1739	            progress_score: None,
  1740	            novelty_score: None,
  1741	            visit_count_delta: 1,
  1742	            expand_count_delta: 1,
  1743	            touch_visited: true,
  1744	            attrs: None,
  1745	        })
  1746	        .await?;
  1747	        if outcome.parent_evicted.is_some() {
  1748	            self.emitter.emit(
  1749	                ts,
  1750	                "node-pruned",
  1751	                events::node_pruned_payload(done.parent, PruneReason::FrontierEvict, None),
  1752	            );
  1753	        }
  1754	
  1755	        self.replay_pending_commits().await?;
  1756	        transition
  1757	            .seal(&self.store, &self.retry, self.ckpt_generation)
  1758	            .await?;
  1759	
  1760	        self.expansions += 1;
  1761	        self.commits_since_checkpoint += 1;
  1762	        self.emitter.emit(
  1763	            ts,
  1764	            "batch-completed",
  1765	            events::batch_completed_payload(
  1766	                done.seq,
  1767	                done.parent,
  1768	                committed_count,
  1769	                discarded_count,
  1770	            ),
  1771	        );
  1772	
  1773	        // Plateau observation on the batch's best committed score (or the
  1774	        // parent's when nothing committed — still an observation).
  1775	        let observed = best_committed
  1776	            .map(|(_, score)| score)
  1777	            .unwrap_or_else(|| parent_score(&self.commit_state, done.parent));
  1778	        let observed_node = best_committed.map_or(done.parent, |(node, _)| node);
  1779	        self.observe_score(observed_node, observed);
  1780	        self.maybe_rebin().await?;
  1781	
  1782	        if let Some(goal) = outcome.goal_node {
  1783	            if !self.goal_nodes.contains(&goal) {
  1784	                self.goal_nodes.push(goal);
  1785	            }
  1786	            let score = self
  1787	                .commit_state
  1788	                .tree
  1789	                .get(goal)
  1790	                .map(|record| record.score.get())
  1791	                .unwrap_or_default();
  1792	            self.emitter.emit(
  1793	                ts,
  1794	                "goal-reached",
  1795	                events::goal_reached_payload(goal, score),
  1796	            );
  1797	            return Ok(Some(goal));
  1798	        }
```

### crates/orch-server/src/experiment.rs (2158–2205)

```text
  2158	            expand_count_delta: 1,
  2159	            touch_visited: true,
  2160	            attrs: None,
  2161	        })
  2162	        .await?;
  2163	        if evicted.is_some() {
  2164	            self.emitter.emit(
  2165	                ts,
  2166	                "node-pruned",
  2167	                events::node_pruned_payload(parent, PruneReason::FrontierEvict, None),
  2168	            );
  2169	        }
  2170	
  2171	        self.replay_pending_commits().await?;
  2172	        transition
  2173	            .seal(&self.store, &self.retry, self.ckpt_generation)
  2174	            .await?;
  2175	        self.expansions += 1;
  2176	        self.commits_since_checkpoint += 1;
  2177	        self.emitter.emit(
  2178	            ts,
  2179	            "batch-completed",
  2180	            events::batch_completed_payload(done.seq, parent, committed_count, discarded_count),
  2181	        );
  2182	        let observed = best_committed
  2183	            .map(|(_, score)| score)
  2184	            .unwrap_or_else(|| parent_score(&self.commit_state, parent));
  2185	        let observed_node = best_committed.map_or(parent, |(node, _)| node);
  2186	        self.observe_score(observed_node, observed);
  2187	        self.maybe_rebin().await?;
  2188	
  2189	        if let Some(goal) = goal_node {
  2190	            if !self.goal_nodes.contains(&goal) {
  2191	                self.goal_nodes.push(goal);
  2192	            }
  2193	            let score = self
  2194	                .commit_state
  2195	                .tree
  2196	                .get(goal)
  2197	                .map(|record| record.score.get())
  2198	                .unwrap_or_default();
  2199	            self.emitter.emit(
  2200	                ts,
  2201	                "goal-reached",
  2202	                events::goal_reached_payload(goal, score),
  2203	            );
  2204	            return Ok(Some(goal));
  2205	        }
```

### crates/orch-server/src/experiment.rs (2514–2549)

```text
  2514	    fn effective_checkpoint_seq(&self) -> u64 {
  2515	        self.replay_queue
  2516	            .front()
  2517	            .map_or(self.batch_seq, |intent| intent.seq)
  2518	    }
  2519	
  2520	    async fn maybe_checkpoint(&mut self) -> ClientResult<()> {
  2521	        let cadence = &self.cfg.config.checkpoint;
  2522	        let due_commits =
  2523	            cadence.every_commits > 0 && self.commits_since_checkpoint >= cadence.every_commits;
  2524	        let due_time = cadence.every_seconds > 0
  2525	            && self.last_checkpoint_at.elapsed()
  2526	                >= Duration::from_secs(u64::from(cadence.every_seconds));
  2527	        if due_commits || due_time {
  2528	            self.checkpoint().await?;
  2529	        }
  2530	        Ok(())
  2531	    }
  2532	
  2533	    async fn checkpoint(&mut self) -> ClientResult<()> {
  2534	        // Lockstep: the C stage scores serially in this task, so there are
  2535	        // no in-flight ScoreBatch calls here by construction (drain happened
  2536	        // upstream for pause/stop paths).
  2537	        let checkpoint_id = format!("ckpt-{}", self.expansions);
  2538	        self.crash_check(CrashPoint::BeforeCheckpointArchive)?;
  2539	        self.replay_pending_commits().await?;
  2540	        let scorer = self.scorer.clone();
  2541	        let archive_request = CheckpointArchiveRequest {
  2542	            experiment_id: self.cfg.experiment_id.clone(),
  2543	            checkpoint_id: checkpoint_id.clone(),
  2544	        };
  2545	        let mut archive = retry_rpc(&self.retry, || {
  2546	            scorer.checkpoint_archive(archive_request.clone())
  2547	        })
  2548	        .await?;
  2549	        if archive.archive_seq != self.scorer_archive_seq {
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

### crates/orch-core/src/types.rs (473–498)

```text
   473	
   474	#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
   475	pub struct SchedulingConfig {
   476	    pub mode: SchedMode,
   477	    pub max_inflight_batches: u32,
   478	    pub job_timeout_s: u32,
   479	    pub retry_max: u32,
   480	    pub retry_backoff_ms: u32,
   481	    pub hypervisor_endpoints: Vec<String>,
   482	    pub allow_class_mismatch: bool,
   483	}
   484	
   485	impl Default for SchedulingConfig {
   486	    fn default() -> Self {
   487	        Self {
   488	            mode: SchedMode::Fast,
   489	            max_inflight_batches: 2,
   490	            job_timeout_s: 120,
   491	            retry_max: 3,
   492	            retry_backoff_ms: 250,
   493	            hypervisor_endpoints: Vec::new(),
   494	            allow_class_mismatch: false,
   495	        }
   496	    }
   497	}
   498	
```

### crates/orch-driver/src/input_synth.rs (305–327)

```text
   305	pub fn validate_propose_bursts_response(
   306	    request: &ProposeBurstsRequest,
   307	    response: &ProposeBurstsResponse,
   308	) -> ClientResult<()> {
   309	    if response.seed != request.seed {
   310	        return Err(ClientError::new(
   311	            ClientErrorKind::DataLoss,
   312	            format!(
   313	                "input synthesizer response seed {} did not echo request seed {}",
   314	                response.seed, request.seed
   315	            ),
   316	        ));
   317	    }
   318	    if response.bursts.len() != request.k as usize {
   319	        return Err(ClientError::new(
   320	            ClientErrorKind::DataLoss,
   321	            format!(
   322	                "input synthesizer returned {} bursts for k={}",
   323	                response.bursts.len(),
   324	                request.k
   325	            ),
   326	        ));
   327	    }
```
