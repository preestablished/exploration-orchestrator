Improve this selected implementation design while preserving the operator's outcome and constraints. Trace it as a coding agent would. Identify concrete corrections to ownership, interfaces, sequencing, compatibility, error/recovery, observability, or verification. Prefer a smaller coherent correction. Propose another architecture only if evidence shows this one cannot satisfy a hard constraint. Do not implement, use tools, delegate, invoke skills, or edit files. All evidence is in this packet; identify gaps instead of inventing facts.

Map every explicit requirement to a plan location and acceptance criterion; flag missing coverage. Return findings with priority (blocking/improvement), plan location, supporting source evidence or evidence gap, implementing-agent failure mode, and proposed correction. Omit style-only preferences. If no material findings exist, say No material findings after the coverage map.

## Selected-design rationale

A terminal SCC equals the parent's forward set if all reachable states can return to the parent. The bounded probe avoids repeated full-graph analysis. A checkpoint snapshot and immutable first-seal summary keep the online decision independent of post-checkpoint rows and mutable diagnostic projections. A bounded reversible priority adjustment preserves stored visit semantics and reaches all policies. Early advancement is limited to one level per qualified streak to distinguish loop evidence from genuine score-window boundaries.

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

Planning draft pending independent proposal selection and constructive refinement. Implementation has not started. Target branch is `feat/plateau-loop-signal` at `36263da`, the supplied tip of `feat/loop-detection` (PR #2).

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

This changes core plateau and policy, runner capture and local persisted formats. Fast order gaps and resource limits remove the loop adjustment and leave ordinary score-based plateau available. No shared-proto dependency has been identified. Known risks are canonical hash aliasing, incomplete action coverage, and a pre-existing strict Clippy failure with a recorded maintenance fix. See the work packages for release gates.

All three proposal seats completed. Constructive refinement is pending.

--- 01-online-evidence.md ---

# Online loop evidence

Add a proposed `orch_core::loop_signal` module under `crates/orch-core/src`, exported by `lib.rs`. It owns a pure bounded graph, deterministic probe and confirmation state. The runner owns one instance per experiment. The offline report continues to read a quiesced store through `orch-server/src/loop_analysis.rs`. Compare its components in tests. Runtime needs only the current parent's terminal membership, so it can finish without scanning the store or producing all SCCs and witnesses.

## Inputs and data ownership

Proposed `LoopBatch` contains dispatch sequence, parent canonical hash, unique sorted arcs to retained children, and one canonical sorted slot outcome per requested job. Each outcome says resolved return, unresolved departure, or other. Resolved outcomes carry the endpoint hash. Unresolved outcomes carry no traversable endpoint. Tree arcs include retained exhausted rows and adopted rows. Use node IDs in the server adapter to validate parent and `matched` row identity, same experiment, and target hash. Multiple node rows with the same canonical hash are one vertex. Verify a resolved endpoint belongs to a vertex already admitted by the logical graph or a retained child in this batch. Keep one arc per ordered hash pair across both evidence sources. Prune-drop, regressions and no capture create no arc and cannot qualify a batch. Mark abandoned or missing expected slots as other with incomplete coverage. The adapter in package 3 specifies how sealed inputs survive replay.

A proposed `LoopSignal` owns adjacency keyed by canonical hash, a set of source hashes with confirmed unresolved departures, and the active repeated-return streak. Seed the authoritative root hash at bootstrap. After an admitted batch, add its tree vertices and arcs, then its resolved arcs and unresolved source marks. Discovery means accepting at least one previously absent canonical hash via a retained row. Alias rows do not count. Freeze each batch's online projection at first seal. A later ledger resolution can contribute to the offline report. It cannot retroactively clear a historical online unknown departure or count as a new return. If this conservatism hides later loops, ordinary plateau logic still applies. Resolving an occurrence before first seal counts as resolved and `saw_unresolved` alone never vetoes.

Persist an availability enum: active, capacity exceeded, or incomplete sequence. Any structural capacity excess or missing/abandoned expected slot makes future topology claims unavailable for the experiment. Clear the active streak and release graph memory. Continue ledger capture and ordinary plateau logic. A persisted checkpoint prefix is authoritative. A lower already-applied replay sequence is a no-op for loop evidence. A higher-than-expected sequence without the prefix marks incomplete sequence, and the latch persists across checkpoint/resume. Corrupt local metadata or mismatched endpoints use the existing data-loss path. Unexplored inputs, discarded captures and budget limits constrain interpretation of observed closure. They are documented limits of observation.

## Bounded probe

Use ordered collections and iterative walks. Inspect at most 1,024 reachable vertices and 8,192 arcs, with those limits applying to the forward walk. During the forward walk collect reverse arcs in scratch for that reachable set. Then walk those bounded reverse arcs once. The parent qualifies only if every reachable vertex returns to it, the group contains at least two vertices or a self-edge, and no visited state has a current unresolved departure. Return the sorted members. Crossing either bound produces no evidence for this batch. An exact-fit graph is evaluated normally. No recursion. Preflight structural totals of 8,192 vertices and 32,768 distinct arcs before admitting the batch. Cap encoded online checkpoint state at 2 MiB and validate count and order before use. Never analyze a partially admitted graph. Parents need probing only when the local batch condition below can qualify.

## Recurrence and invalidation

A return batch has at least one job, every expected slot is a resolved duplicate into the same eligible terminal cyclic SCC, and the batch adds no new canonical hash. Score improvement and goal take precedence in package 2. For consecutive eligible batches over the same exact member set, increment a saturating count. A new set restarts at one. Every nonqualifying batch clears the count and membership. This deliberately uses consecutive expansion observations, so alternating exploration and isolated returns preserve exploration. Only one component has a penalty at a time. No stale membership remains after an observed exit, discovery, unresolved return or incompatible coverage.

## Acceptance

Run `cargo test -p orch-core loop_signal`. Exercise self-edge, two-state ancestor return, known exit, unresolved departure, alias rows, a mixed batch, empty batch, and flat-score new states. A one-way chain into a cycle cannot qualify from the upstream parent. Permute arc and projection input order and compare sorted snapshots and outcome. Check each cap at the boundary and one beyond, including a dense graph that exhausts the arc budget before the vertex budget. Check missing slots, sequence jumps and already-covered replay. Compare eligible results with the existing offline report for equivalent graph input with complete first-seal evidence.

--- 02-plateau-and-selection.md ---

# Plateau and selection

Depends on the evidence contract in package 1. In `crates/orch-core/src/plateau.rs`, add a proposed `EscalationLadder::apply_observation_with_loop` that takes the existing score observation and whether a loop threshold was crossed. Preserve `apply_stall_observation` for callers that have score evidence only. In the runner, keep one score observation per completed batch using today's best-committed/parent choice. Genuine improvement (`score > best + epsilon_s`, or first observation) clears loop confirmation and resets the ladder normally. A goal batch clears confirmation and cannot accelerate the ladder through loop evidence.

## Threshold and effects

The default is three consecutive qualifying batches in the same exact SCC. Cap the streak at six. Starting with the third batch, subtract `0.25 * (count - 2)` from each candidate's total priority if its canonical hash belongs to the active component. The cap is 1.0. Clear the adjustment immediately on evidence loss or score improvement. In `crates/orch-core/src/policy/mod.rs`, add a proposed `PolicyContext::with_loop_penalty` accepting a borrowed sorted member slice and the capped decrement. Apply it once after the L3 depth bonus in `candidate_snapshots`. Preserve the zero case by skipping arithmetic. Softmax and staged softmax use the adjusted score before temperature. UCB adds the existing exploration term based on real visits. Stage bucketing, candidate ordering rules and RNG draws stay on the existing policy paths. No synthetic visit increments, pruning, eviction, or changed visit counters.

On the threshold crossing, first apply existing score-based ladder logic. If it advanced on that batch, use that one step. Otherwise call `advance_one_stall_window` once. This accelerates one step per confirmed streak and never invents a score-window completion. Later score windows can catch up and continue as usual. `max_level` caps both lanes. Its existing L0-only setting suppresses both loop actuation effects, preserving the no-escalation control. Keep active levels until score improvement, even if loop evidence clears. The ordinary L1 burst length, L2 temperature, L3 macros/backtrack and L4 re-bin remain cumulative and the re-bin version increments only on entering L4. Already dispatched intents retain their scheduling inputs.

Thresholds and bounded resources are local constants covered by tests. The wire config, validation, config hash and config-rejection catalog need no change. Document the existing max-level interaction and defaults.

## Events

Keep `stall-detected` on a genuine score-window boundary and `escalation-changed` exactly once per actual level change. Add a local `loop-stall-detected` payload in `crates/orch-server/src/events.rs` at threshold crossing. Include `batch_seq` (unsigned), `parent_node_id` (decimal text), `scc_states` (unsigned) and `consecutive_returns` (unsigned). Emit after score/batch events and before the single `escalation-changed` if applicable. Timestamp with post-increment expansion count, like score-stall events. Dedupe diagnostic re-emissions by experiment and batch sequence. Treat the event as best effort. Never use it as recovery input. Emit no loop event for a score improvement, unavailable evidence or L0-only configuration. A threshold crossing at the cap still emits the loop event and changes no level.

## Acceptance

Run `cargo test -p orch-core plateau` and `cargo test -p orch-core policy`. Assert unchanged score-only boundaries for flat and improving scores, including epsilon equality. Three returns accelerate ahead of the normal window, 1–2 do not, and returns 4–6 increase the bounded penalty without another early level. Exercise coincident natural and loop boundaries, max level 0 and 4, L4 increment and improvement reset, standalone loop event ordering and natural score-window event ordering. With fixed fixtures and seed, no-evidence and L0-only contexts reproduce existing candidate scores, preferences and RNG sequences. With active evidence, assert the exact priority decrement, unchanged raw visits, unchanged UCB exploration term, and that the adjusted score reaches all policy paths. A one-candidate frontier remains selectable.

--- 03-runner-recovery-and-docs.md ---

# Runner, recovery and documentation

Depends on the online evidence and plateau contracts. Wire one post-seal path into `commit_completed` and `commit_replayed` in `crates/orch-server/src/experiment.rs`. Initialize the root during `bootstrap_fresh` before the initial checkpoint. The bootstrap score observation supplies no batch recurrence evidence. `build_intent` reads the latest committed result and applies it to newly generated intents. Existing journaled intents keep their original hints and parents.

## First seal and commit order

In `transition_log.rs`, add a proposed first-seal summary as part of the existing CAS row and bump the local transition format and batch type to V2. A summary contains the sorted retained child IDs, expected slot count from the validated intent, sorted per-slot class (resolved, unresolved, other, missing), immutable endpoint IDs for resolved slots, and a no-goal bit. Parent and sequence come from the row header. Keep the duplicate occurrence map and offline projection rules intact. Verify V2 requires summary if sealed and forbids it before seal. Under CAS reload, preserve the first summary just as the ledger preserves the first resolved route. Later duplicate enrichment updates only the existing occurrence map. The summary takes its required facts from the same canonical merged row on first seal, not from the transient list of emitted events. Reject malformed lists, misplaced identities, out-of-range slots and missing or mismatched node/hash pairs as corrupt. Existing marker/key scope stays the same. No new RPC per live batch.

Record retained rows as they are created or adopted, with original job slots as needed to assemble observations. Build the summary with both commit paths using the same adapter, after parent bookkeeping and scorer replay. Fresh and replay paths call a shared post-seal helper. Retrieve the authoritative stored summary from successful `seal`, validate and project it, increment existing expansion counters and emit `batch-completed`, update score/evidence and emit plateau events, then call `maybe_rebin`. Preserve existing goal processing. A sealed row reloaded for replay uses its first summary even if the ledger gained duplicate observations during replay. Before first seal after an interrupted write, decide from the completed replay's canonical ledger and matching adopted children. Offline analysis reads the enriched observations as before. For a replayed intent below the snapshot's applied sequence, skip all loop mutations and loop events while preserving the existing replay behavior. Probe before updating the policy, once per applied batch.

## Checkpoint and failures

In `crates/orch-checkpoint/src/lib.rs` add proposed `LoopSignalCheckpoint` in the local plateau checkpoint and bump `CHECKPOINT_VERSION`. Store the next expected sequence, availability, graph and unresolved sources in strict sort order, and the active sorted member set and streak count. Derive the penalty from the streak. Preserve existing stall counters, level, feature-map version and WAL codec. Store the graph snapshot under the existing checkpoint CAS rather than inferring it from adopted rows or scanning mutable ledger records. Decode old versions with a clear fresh-run requirement. Validate caps, strict ordering, graph endpoints, membership, streak and sanity of the tracked sequence on decode. Change the golden and property fixture deliberately and add old-version rejection and corrupt-state cases.

`resume` restores the graph from the checkpoint after rebuilding the tree, without inserting any adopted rows. During replay, the corresponding batch is the only route by which its new facts enter the graph. Validate snapshot hashes against exact matching tree rows without deriving new facts from them. Persist same-sequence state at the scorer/checkpoint lockstep boundary. At checkpoint, if the base's effective bound is ahead of the loop prefix, mark the loop state unavailable before encoding and suppress its penalty thereafter. This covers terminal partial batches which the existing runner checkpoints. Preserve the existing confirmed-prefix checkpoint and failure reason behavior. Failure before successful seal/application can never create a positive signal. A failure in later L4 re-bin still checkpoints the completed batch along with its loop state, according to existing behavior. Ownership loss retains existing protections.

Deterministic scheduling must reproduce post-checkpoint loop evidence, level, subsequent intent and priority for the same ordered history. Fast can commit out of order and the base may reclassify an occurrence on ordered replay. The signal works on a contiguous observed prefix and latches unavailable on a detected gap. The guarantee for Fast is deterministic signal for the same applied order/coverage, no reapplication of an already-covered batch, and safe degradation. Fast replay may produce a different history from uninterrupted Fast. Do not change base scheduling to mask that behavior.

## Fake-backed checks

Add proposed `crates/orch-server/tests/plateau_loop_signal.rs` using `tests/support/loop_fixture.rs` and the shared fake world, scorer and store, and runner-local cases in `experiment/transition_tests.rs` where precise parent sequencing or fault injection is needed. For a minimal scripted ordered run, retain B from A, then exercise B→A and returns within {A,B} until the threshold. Retain a separate selectable branch on a root path outside the SCC, using a root distinct from A. Verify the third return's event, one earlier ladder step, adjusted priority for both canonical members, and the first new intent's changed hint or selection. Add sub-threshold, continuously novel flat-score, known-exit, unresolved, alias and mixed-batch variants. For the existing offline ancestor example only two batches are required and no confirmation event is expected.

Extend `chaos_resume`/runner-local recovery tests at `MidBatchCommit`, `AfterCreateNode`, `AfterCommitBeforeCheckpoint` and `AfterCasPut`. Inject after a real return and at the threshold, and include a novel adopted row in a different scenario. Compare snapshot data, penalties, level and subsequent intents, rather than event delivery retries. Add a pause/resume round trip with active membership, and verify no double application after checkpoint CAS. Exercise a seal response failure and Fast out-of-order reclassification using the existing transition fixtures. Confirm pre-seal failures keep ordinary failure metadata and never infer a loop from a partial batch. Run `cargo test -p orch-checkpoint` and the new fake suite plus `loop_detection`, `fast_replay`, `pause_resume` and `chaos_resume`.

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

--- research/brief.md ---

# B18 plateau loop signal

Planning target is feat/plateau-loop-signal at 36263da, the requested base of feat/loop-detection (PR #2 pending per operator). Initial index and worktree were clean, including untracked inventory (empty). Planning only. No source changes, tracker writes, commits, pushes or PR. No questions. Matt confirmed on December 10, 2026 that there are no active users, compatibility is not required, and flags are not applicable. Ship the behavior. Keep any changes to local crates; if a shared control-plane/determinism-proto contract is required, flag a blocking upstream request. Clean-room, workload-agnostic. Source uses canonical hashes which can alias states with different gameplay. An observed loop is evidence about recorded states. No Observatory, real hypervisor/store or private traces, and no hash changes.

The runner should identify live soft locks returning into a closed cyclic SCC over known canonical states and lower their visit priority faster. Contrast slow score progress with discovery of new states. Decide graph ownership, bounded online SCC computation from tree and live duplicate edges, distinction between unresolved and resolved ledger observations and coverage gaps, deterministic thresholds/defaults, priority and ladder/event semantics, config validation if necessary, and deterministic checkpoint/resume. Set exact acceptance, list existing test expectation changes, and include base parity where unchanged. Implementation delivers a design note and dated amendment to plateau rules.

Repository conventions are in AGENTS.md and CLAUDE.md. Beans is read-only in planning. The canonical repository docs are docs/loop-detection.md, docs/config-validation-rejections.md, and the as-built plan material. The requested .agents/docs directory is absent in this checkout. The roadmap ARCHITECTURE.md and phase-5-closed-loop.md provide background and yield to as-built behavior. review-b-architecture.md B18 describes unwinnable-but-alive states; review2-b-architecture.md B18 is a separate Observatory note. RECONCILIATION.md accepts first-review B18 as advisory. Research idea 2 proposes cycle/attractor evidence feeding plateau.rs.

Workspace gates from CI: cargo fmt --all -- --check; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo build --workspace; cargo test --workspace --all-features; cargo test -p orch-server --test seed_gate; TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture; cargo test -p orch-server --test plateau_ladder. Existing loop_parity, loop_detection, fast_replay, chaos_resume and pause_resume suites are useful fakes. Shared wire config is converted in orch-server/src/config.rs; favor local defaults if appropriate.

## Numbered source evidence

### docs/loop-detection.md (1–110)

```text
     1	# Loop detection
     2	
     3	Dec 10, 2026 amendment to Exploration Orchestrator ARCHITECTURE §4 and API §6.
     4	
     5	## Commit Rules
     6	
     7	Pruning takes precedence over duplicate discard. The runner keeps its existing
     8	visit and cell-mirror bookkeeping, scorer archive updates, and single-parent
     9	tree. Kept children and children retained by the exhausted prune policy get
    10	parent-child edges from their stored node rows. A prune-drop, regression, or
    11	job without a capture adds no edge.
    12	
    13	A duplicate discard also records an observation from the expanded parent to
    14	the existing node with the same canonical child hash. Each occurrence has the
    15	key `(experiment_id, batch_seq, job_idx)`, using the dispatch sequence and
    16	original job slot. A duplicate with no verified route records the child hash
    17	and an unresolved diagnostic. It contributes no traversal arc until replay
    18	actually matches it to a stored node. The first verified endpoint remains
    19	authoritative and a later match preserves the earlier unresolved diagnostic.
    20	
    21	## Events and Storage
    22	
    23	The `duplicate-transition` event carries these payload fields.
    24	
    25	| Field | Payload type | Meaning |
    26	| --- | --- | --- |
    27	| `experiment_id` | Text | Durable experiment identity |
    28	| `parent_node_id` | Decimal text | Node from which the burst was run |
    29	| `matched_node_id` | Decimal text, optional | Verified target node, omitted for an unresolved projection |
    30	| `state_hash` | Text | Canonical child hash as 64 lowercase hexadecimal digits |
    31	| `batch_seq` | Unsigned integer | Dispatch sequence |
    32	| `job_idx` | Unsigned integer | Original job slot |
    33	
    34	The envelope's run and producer IDs attribute an emission to its session.
    35	The logical timestamp follows the expansion counter. Replay can emit an
    36	occurrence again, including both the unresolved and resolved projections for
    37	the same key. Deduplicate by the occurrence key, retain the sole resolved
    38	endpoint, and OR the presence of unresolved projections. Conflicting resolved
    39	endpoints indicate corrupt projections. Merge order has no effect.
    40	
    41	The event emitter has a bounded buffer and may drop events. Legacy node events
    42	carry only part of the state information. Offline analysis reads snapshot-store
    43	node rows and the orchestrator's transition metadata. Per-batch records and
    44	the experiment's format marker survive WAL truncation. A seal means one
    45	incarnation finished duplicate capture for that batch. Replay can append
    46	observations to an already sealed batch.
    47	
    48	## Report Contract
    49	
    50	`load_graph` takes a quiesced store, the experiment ID, the effective config
    51	hash, and an optional exclusive batch bound. It reads all current node rows and
    52	scans duplicate batches from zero to the checkpoint bound by default. A larger
    53	explicit bound includes a known post-checkpoint tail. Missing keys and present
    54	unsealed records are reported separately, and either can precede other
    55	records included in the scan. The report retains an unknown-tail indicator
    56	because the store provides no independent complete-run bound.
    57	
    58	`analyze` groups node rows by canonical hash and combines tree arcs with
    59	resolved duplicate arcs. A cyclic strongly connected component (SCC) has
    60	multiple mutually reachable hashes or a singleton with a self-edge. A
    61	terminal SCC has no recorded arc to another component. A terminal cyclic SCC
    62	is an observed attractor candidate. Currently unresolved departures flag
    63	their components separately from scan coverage. A cycle witness is a closed
    64	directed walk with evidence for every hop, preferring the smallest tree edge
    65	by node IDs and then the smallest duplicate occurrence key.
    66	
    67	The report counts unique job keys, resolved keys, currently unresolved keys,
    68	and keys that were ever unresolved. A key that gains a match still counts as
    69	ever unresolved. Traversal arcs are counted separately because several job
    70	keys, or a tree edge and a duplicate observation, can share an arc.
    71	
    72	In the fake-backed ancestor fixture, the runner keeps B from A and later
    73	records B→A. Once the runner has stopped, inspect the shared fake store with
    74	the experiment ID and effective config hash saved before starting it.
    75	
    76	```rust
    77	use orch_server::loop_analysis::{analyze, load_graph};
    78	
    79	let store = world.store.service();
    80	let store = store.lock().await;
    81	let input = load_graph(&*store, &experiment_id, &config_hash, None)?;
    82	let report = analyze(&input);
    83	println!("{report:#?}");
    84	```
    85	
    86	The `ancestor_return_reports_a_two_state_cycle` test asserts two sealed
    87	batches, one resolved duplicate, and two distinct arcs. It checks both members,
    88	their node IDs, and the provenance of A→B and B→A before printing the report.
    89	
    90	```sh
    91	cargo test -p orch-server --test loop_detection -- --nocapture
    92	```
    93	
    94	Closure describes recorded transitions. Unexplored inputs, budget limits and
    95	prune policy can hide exits. The canonical hash ignores volatile fields and
    96	can group states that differ in gameplay.
    97	
    98	## Rollout
    99	
   100	Use fresh runs. Stores without the transition format marker require a new
   101	run for offline analysis. This release includes no migration and uses the
   102	existing shared proto dependency. Plateau integration, Observatory UI, M6
   103	infrastructure, and private trace analysis remain deferred.
```

### crates/orch-core/src/plateau.rs (124–255)

```text
   124	pub struct StallObservation {
   125	    pub observation_index: u64,
   126	    pub score: Score,
   127	    pub best_score: Score,
   128	    pub improved: bool,
   129	    pub observations_since_improvement: u64,
   130	    pub completed_stall_windows: u64,
   131	    pub stalled: bool,
   132	    pub completed_new_window: bool,
   133	}
   134	
   135	#[derive(Clone, Debug, PartialEq)]
   136	pub struct StallDetector {
   137	    window_n: u32,
   138	    epsilon_s: f64,
   139	    observations: u64,
   140	    best_score: Option<Score>,
   141	    observations_since_improvement: u64,
   142	    completed_stall_windows: u64,
   143	}
   144	
   145	impl StallDetector {
   146	    #[must_use]
   147	    pub const fn new(window_n: u32, epsilon_s: f64) -> Self {
   148	        Self {
   149	            window_n,
   150	            epsilon_s,
   151	            observations: 0,
   152	            best_score: None,
   153	            observations_since_improvement: 0,
   154	            completed_stall_windows: 0,
   155	        }
   156	    }
   157	
   158	    #[must_use]
   159	    pub const fn from_knobs(knobs: &PlateauKnobs) -> Self {
   160	        Self::new(knobs.window_n, knobs.epsilon_s)
   161	    }
   162	
   163	    #[must_use]
   164	    pub const fn observations(&self) -> u64 {
   165	        self.observations
   166	    }
   167	
   168	    #[must_use]
   169	    pub const fn best_score(&self) -> Option<Score> {
   170	        self.best_score
   171	    }
   172	
   173	    #[must_use]
   174	    pub const fn observations_since_improvement(&self) -> u64 {
   175	        self.observations_since_improvement
   176	    }
   177	
   178	    #[must_use]
   179	    pub const fn completed_stall_windows(&self) -> u64 {
   180	        self.completed_stall_windows
   181	    }
   182	
   183	    pub fn reset(&mut self) {
   184	        self.observations = 0;
   185	        self.best_score = None;
   186	        self.observations_since_improvement = 0;
   187	        self.completed_stall_windows = 0;
   188	    }
   189	
   190	    /// Reconstructs a detector from checkpointed counters (resume path).
   191	    #[must_use]
   192	    pub const fn restore(
   193	        knobs: &PlateauKnobs,
   194	        observations: u64,
   195	        best_score: Option<Score>,
   196	        observations_since_improvement: u64,
   197	        completed_stall_windows: u64,
   198	    ) -> Self {
   199	        Self {
   200	            window_n: knobs.window_n,
   201	            epsilon_s: knobs.epsilon_s,
   202	            observations,
   203	            best_score,
   204	            observations_since_improvement,
   205	            completed_stall_windows,
   206	        }
   207	    }
   208	
   209	    pub fn observe(&mut self, score: Score) -> StallObservation {
   210	        self.observations = self.observations.saturating_add(1);
   211	        let observation_index = self.observations - 1;
   212	        let mut improved = false;
   213	
   214	        match self.best_score {
   215	            Some(best_score) if score.get() > best_score.get() + self.epsilon_s => {
   216	                self.best_score = Some(score);
   217	                self.observations_since_improvement = 0;
   218	                self.completed_stall_windows = 0;
   219	                improved = true;
   220	            }
   221	            Some(_) => {
   222	                self.observations_since_improvement =
   223	                    self.observations_since_improvement.saturating_add(1);
   224	                self.completed_stall_windows = if self.window_n == 0 {
   225	                    0
   226	                } else {
   227	                    self.observations_since_improvement / u64::from(self.window_n)
   228	                };
   229	            }
   230	            None => {
   231	                self.best_score = Some(score);
   232	                improved = true;
   233	            }
   234	        }
   235	
   236	        let completed_new_window = !improved
   237	            && self.window_n > 0
   238	            && self.observations_since_improvement > 0
   239	            && self
   240	                .observations_since_improvement
   241	                .is_multiple_of(u64::from(self.window_n));
   242	        let best_score = self.best_score.expect("best score is set after observe");
   243	
   244	        StallObservation {
   245	            observation_index,
   246	            score,
   247	            best_score,
   248	            improved,
   249	            observations_since_improvement: self.observations_since_improvement,
   250	            completed_stall_windows: self.completed_stall_windows,
   251	            stalled: self.completed_stall_windows > 0,
   252	            completed_new_window,
   253	        }
   254	    }
   255	}
```

### crates/orch-core/src/plateau.rs (276–400)

```text
   276	pub struct EscalationSnapshot {
   277	    pub level: EscalationLevel,
   278	    pub burst_len_factor: f64,
   279	    pub temp_factor: f64,
   280	    pub l3_override: Option<L3Override>,
   281	    pub l4_rebin: Option<L4Rebin>,
   282	}
   283	
   284	#[derive(Clone, Debug, PartialEq)]
   285	pub struct EscalationLadder {
   286	    knobs: EscalationKnobs,
   287	    level: EscalationLevel,
   288	    feature_map_version: u32,
   289	}
   290	
   291	impl EscalationLadder {
   292	    #[must_use]
   293	    pub const fn new(knobs: EscalationKnobs) -> Self {
   294	        Self {
   295	            knobs,
   296	            level: EscalationLevel::L0,
   297	            feature_map_version: 0,
   298	        }
   299	    }
   300	
   301	    #[must_use]
   302	    pub const fn from_knobs(knobs: &PlateauKnobs) -> Self {
   303	        Self::new(knobs.ladder)
   304	    }
   305	
   306	    /// Reconstructs a ladder from a checkpointed level and feature-map
   307	    /// version (resume path).
   308	    #[must_use]
   309	    pub const fn restore(
   310	        knobs: EscalationKnobs,
   311	        level: EscalationLevel,
   312	        feature_map_version: u32,
   313	    ) -> Self {
   314	        Self {
   315	            knobs,
   316	            level,
   317	            feature_map_version,
   318	        }
   319	    }
   320	
   321	    #[must_use]
   322	    pub const fn level(&self) -> EscalationLevel {
   323	        self.level
   324	    }
   325	
   326	    #[must_use]
   327	    pub const fn feature_map_version(&self) -> u32 {
   328	        self.feature_map_version
   329	    }
   330	
   331	    #[must_use]
   332	    pub fn snapshot(&self) -> EscalationSnapshot {
   333	        EscalationSnapshot {
   334	            level: self.level,
   335	            burst_len_factor: if self.level.includes(EscalationLevel::L1) {
   336	                self.knobs.burst_len_factor
   337	            } else {
   338	                1.0
   339	            },
   340	            temp_factor: if self.level.includes(EscalationLevel::L2) {
   341	                self.knobs.temp_factor
   342	            } else {
   343	                1.0
   344	            },
   345	            l3_override: self
   346	                .level
   347	                .includes(EscalationLevel::L3)
   348	                .then_some(L3Override {
   349	                    macro_weight_hot: self.knobs.macro_weight_hot,
   350	                    backtrack: BacktrackKnobs {
   351	                        kappa: self.knobs.backtrack_kappa,
   352	                        depth_quantile: self.knobs.backtrack_depth_quantile,
   353	                    },
   354	                }),
   355	            l4_rebin: self.level.includes(EscalationLevel::L4).then_some(L4Rebin {
   356	                feature_map_version: self.feature_map_version,
   357	                radius_factor: self.knobs.radius_factor,
   358	            }),
   359	        }
   360	    }
   361	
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
   398	}
   399	
   400	#[cfg(test)]
```

### crates/orch-server/src/experiment.rs (765–1003)

```text
   765	    async fn resume(
   766	        &mut self,
   767	        checkpoint: CheckpointV1,
   768	        generation: MetadataGeneration,
   769	    ) -> ClientResult<()> {
   770	        self.ckpt_generation = Some(generation);
   771	        self.checkpointed_batch_seq = checkpoint.batch_seq;
   772	
   773	        // Step 2: replay the WAL.
   774	        let intents = self.load_wal_entries(&checkpoint).await?;
   775	
   776	        // Step 3: rebuild the tree from QueryNodes (adopt ALL committed
   777	        // nodes; ids are dense, CREATED_AT order == id order) and recompute
   778	        // the id counter from the store.
   779	        let store = self.store.clone();
   780	        let query = QueryNodesRequest {
   781	            experiment_id: self.cfg.experiment_id.clone(),
   782	            statuses: Vec::new(),
   783	            min_progress: None,
   784	            max_progress: None,
   785	            min_novelty: None,
   786	            min_depth: None,
   787	            max_depth: None,
   788	            created_after: None,
   789	            updated_after: None,
   790	            order_by: OrderBy::CreatedAt,
   791	            limit: None,
   792	        };
   793	        let mut nodes = retry_rpc(&self.retry, || store.query_nodes(query.clone()))
   794	            .await?
   795	            .nodes;
   796	        nodes.sort_by_key(|node| node.node_id);
   797	        if nodes.is_empty() || nodes[0].node_id != NodeId::ROOT {
   798	            return Err(ClientError::new(
   799	                ClientErrorKind::DataLoss,
   800	                "checkpoint exists but the store has no root node",
   801	            ));
   802	        }
   803	
   804	        let mut decoded: Vec<(NodeMeta, OrchNodeAttrsV1)> = Vec::with_capacity(nodes.len());
   805	        for node in nodes {
   806	            let attrs = decode_node_attrs(&node.attrs)?;
   807	            decoded.push((node, attrs));
   808	        }
   809	
   810	        let weights: BTreeMap<NodeId, FrontierEntry> = checkpoint
   811	            .frontier
   812	            .iter()
   813	            .map(|entry| (entry.node, *entry))
   814	            .collect();
   815	
   816	        // Tree rebuild with dense id verification.
   817	        let root_payload = payload_from_store(&decoded[0].0, &decoded[0].1);
   818	        let mut tree = Tree::from_root(root_payload);
   819	        for (meta, attrs) in decoded.iter().skip(1) {
   820	            let parent = meta.parent_node_id.ok_or_else(|| {
   821	                ClientError::new(ClientErrorKind::DataLoss, "non-root node without parent")
   822	            })?;
   823	            let assigned = tree
   824	                .insert_child(parent, payload_from_store(meta, attrs))
   825	                .map_err(|error| {
   826	                    ClientError::new(
   827	                        ClientErrorKind::DataLoss,
   828	                        format!("tree rebuild failed: {error:?}"),
   829	                    )
   830	                })?;
   831	            if assigned != meta.node_id {
   832	                return Err(ClientError::new(
   833	                    ClientErrorKind::DataLoss,
   834	                    format!(
   835	                        "store node ids are not dense: expected {} got {}",
   836	                        meta.node_id.get(),
   837	                        assigned.get()
   838	                    ),
   839	                ));
   840	            }
   841	        }
   842	
   843	        // Statuses, weights, mirrors, frontier membership.
   844	        let mut frontier = Frontier::new();
   845	        let mut mirror = CellMirror::from_sorted_counts(checkpoint.cell_mirror.clone());
   846	        let mut seen = SeenMap::new();
   847	        for (hash, node) in &checkpoint.seen {
   848	            seen.insert(*hash, *node);
   849	        }
   850	        let checkpoint_seen: BTreeSet<_> = checkpoint.seen.iter().map(|(hash, _)| *hash).collect();
   851	        let mut post_checkpoint = Vec::new();
   852	        let mut streaks = Vec::new();
   853	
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
   908	        for goal in &checkpoint.goal_nodes {
   909	            if !self.goal_nodes.contains(goal) {
   910	                self.goal_nodes.push(*goal);
   911	            }
   912	        }
   913	        self.goal_nodes.sort_unstable();
   914	
   915	        // Step 5: RestoreArchive + seq assert + ReplayCommits over the
   916	        // post-checkpoint committed nodes.
   917	        let scorer = self.scorer.clone();
   918	        let restore_request = RestoreArchiveRequest {
   919	            experiment_id: self.cfg.experiment_id.clone(),
   920	            checkpoint_id: checkpoint.scorer_checkpoint_id.clone(),
   921	            archive_ref: checkpoint.scorer_archive_ref.clone(),
   922	        };
   923	        let restored = retry_rpc(&self.retry, || {
   924	            scorer.restore_archive(restore_request.clone())
   925	        })
   926	        .await?;
   927	        if restored.archive_seq != checkpoint.scorer_archive_seq {
   928	            return Err(ClientError::new(
   929	                ClientErrorKind::FailedPrecondition,
   930	                format!(
   931	                    "{REASON_ARCHIVE_SEQ_MISMATCH}: restore returned {} expected {}",
   932	                    restored.archive_seq, checkpoint.scorer_archive_seq
   933	                ),
   934	            ));
   935	        }
   936	        self.scorer_archive_seq = restored.archive_seq;
   937	        // Post-checkpoint states may be replayed again when their WAL batch
   938	        // re-commits below; ReplayCommits is idempotent (seen-set inserts),
   939	        // which the scorer contract guarantees and the fakes implement.
   940	        self.pending_scorer_commits = post_checkpoint;
   941	        self.replay_pending_commits().await?;
   942	
   943	        // Step 6: synth fingerprint assert (bring-up already ran).
   944	        if checkpoint.synth_config_fingerprint != [0u8; 32] {
   945	            self.fingerprint = Some(ConfigFingerprint::new(checkpoint.synth_config_fingerprint));
   946	        }
   947	
   948	        // Step 7: queue WAL replays; batch_seq advances past the checkpoint
   949	        // and every replayed seq (fresh batches never reuse a replayed
   950	        // client_batch_id).
   951	        // load_wal_entries already finished any interrupted truncation, so
   952	        // every loaded intent is at or above checkpoint.batch_seq and
   953	        // replayable.
   954	        debug_assert!(intents
   955	            .iter()
   956	            .all(|intent| intent.seq >= checkpoint.batch_seq));
   957	        let mut next_seq = checkpoint.batch_seq;
   958	        for intent in &intents {
   959	            next_seq = next_seq.max(intent.seq + 1);
   960	        }
   961	        self.batch_seq = next_seq;
   962	        self.wal_floor = intents
   963	            .first()
   964	            .map_or(checkpoint.batch_seq, |intent| intent.seq);
   965	        self.replay_queue = intents.into();
   966	
   967	        self.expansions = checkpoint.expansions;
   968	        self.guest_instructions_used = checkpoint.budgets_used.guest_instructions;
   969	        self.best_score = checkpoint.plateau.best_score;
   970	        let knobs = PlateauKnobs::from_plateau_config(&self.cfg.config.plateau);
   971	        self.stall = StallDetector::restore(
   972	            &knobs,
   973	            checkpoint.plateau.observations,
   974	            checkpoint
   975	                .plateau
   976	                .best_score
   977	                .and_then(|value| Score::new(value).ok()),
   978	            checkpoint.plateau.observations_since_improvement,
   979	            checkpoint.plateau.completed_stall_windows,
   980	        );
   981	        self.ladder = EscalationLadder::restore(
   982	            knobs.ladder,
   983	            EscalationLevel::from_capped_u32(checkpoint.plateau.level),
   984	            checkpoint.feature_map_version,
   985	        );
   986	        // Durable PAUSED survives the restart: the loop parks until Resume.
   987	        self.status = match checkpoint.status {
   988	            ExperimentState::Paused => ExperimentState::Paused,
   989	            _ => ExperimentState::Running,
   990	        };
   991	        Ok(())
   992	    }
   993	
   994	    /// Loads surviving WAL entries.
   995	    ///
   996	    /// Entries at or above `checkpoint.batch_seq` are the replayable window
   997	    /// (contiguous: dispatch writes them in seq order and only checkpoints
   998	    /// truncate). Entries *below* it are covered by the checkpoint; a crash
   999	    /// inside the ascending truncation loop leaves them as one contiguous
  1000	    /// segment ending at `batch_seq - 1`, so scanning downward from there
  1001	    /// until the first miss finds and deletes every stale survivor — no
  1002	    /// matter where in the (up to `every_commits`-wide) window the crash
  1003	    /// landed.
```

### crates/orch-server/src/experiment.rs (1336–1388)

```text
  1336	    fn build_intent(&mut self) -> ClientResult<Option<ExpansionIntent>> {
  1337	        let snapshot = self.ladder.snapshot();
  1338	        let knobs = PlateauKnobs::from_plateau_config(&self.cfg.config.plateau);
  1339	        let mut selection = self.cfg.config.selection.clone();
  1340	        selection.temperature *= snapshot.temp_factor;
  1341	        let backtrack = snapshot.l3_override.map(|l3| l3.backtrack);
  1342	
  1343	        let mut rng = DeterministicRng::selection(self.cfg.config.seed, self.batch_seq);
  1344	        self.policy.set_total_expansions(self.expansions);
  1345	        let choice = {
  1346	            let context = PolicyContext::new(
  1347	                &self.commit_state.tree,
  1348	                &self.commit_state.frontier,
  1349	                &self.commit_state.cell_mirror,
  1350	                &knobs,
  1351	                &selection,
  1352	            )
  1353	            .with_backtrack(backtrack);
  1354	            match self.policy.select(&context, &mut rng) {
  1355	                Ok(choice) => choice,
  1356	                Err(PolicyError::EmptyCandidateSet) => return Ok(None),
  1357	                Err(error) => {
  1358	                    return Err(ClientError::new(
  1359	                        ClientErrorKind::Internal,
  1360	                        format!("selection failed: {error}"),
  1361	                    ))
  1362	                }
  1363	            }
  1364	        };
  1365	
  1366	        let base_len = f64::from(self.cfg.config.burst.base_burst_len_frames);
  1367	        let length_hint = (base_len * snapshot.burst_len_factor)
  1368	            .min(f64::from(self.cfg.config.burst.max_burst_len_frames.max(1)))
  1369	            .max(1.0) as u32;
  1370	        let overrides = snapshot
  1371	            .l3_override
  1372	            .map(|l3| format!("generator_mix:\n  macro: {}\n", l3.macro_weight_hot).into_bytes())
  1373	            .unwrap_or_default();
  1374	
  1375	        Ok(Some(ExpansionIntent {
  1376	            seq: self.batch_seq,
  1377	            node: choice.selected,
  1378	            burst_seed: derive_synth_request_seed(self.cfg.config.seed, self.batch_seq),
  1379	            knobs: IntentKnobs {
  1380	                k: self.cfg.config.burst.k_per_expansion,
  1381	                length_hint_frames: length_hint,
  1382	                escalation_level: snapshot.level.get(),
  1383	                config_overrides_yaml: overrides,
  1384	            },
  1385	            client_batch_id: format!("b{}", self.batch_seq),
  1386	        }))
  1387	    }
  1388	
```

### crates/orch-server/src/experiment.rs (1750–1802)

```text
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
  1799	        Ok(None)
  1800	    }
  1801	
  1802	    /// Re-dispatches a surviving WAL intent. The WAL entry already exists;
```

### crates/orch-server/src/experiment.rs (1888–2000)

```text
  1888	                            fb_meta: None,
  1889	                        }
  1890	                    })
  1891	                    .collect(),
  1892	            )
  1893	            .await?
  1894	        };
  1895	
  1896	        self.crash_check(CrashPoint::BeforeCommitOwnerCheck)?;
  1897	        self.ensure_checkpoint_owner("node-commit").await?;
  1898	        let mut transition = BatchCapture::load(
  1899	            &self.store,
  1900	            &self.retry,
  1901	            &self.cfg.experiment_id,
  1902	            done.seq,
  1903	            done.parent,
  1904	            scorable
  1905	                .iter()
  1906	                .zip(&results)
  1907	                .map(|(job, result)| (job.job_idx, result.state_hash)),
  1908	        )
  1909	        .await?;
  1910	
  1911	        for (&index, observation) in transition.observations() {
  1912	            if observation.saw_unresolved {
  1913	                self.emit_duplicate_transition(&done, index, observation.state_hash, None);
  1914	            }
  1915	            if let Some(matched) = observation.matched {
  1916	                self.emit_duplicate_transition(&done, index, observation.state_hash, Some(matched));
  1917	            }
  1918	        }
  1919	
  1920	        let rules = CommitRules::from_config(&self.cfg.config);
  1921	        let parent = done.parent;
  1922	        let parent_score_value = parent_score(&self.commit_state, parent);
  1923	        let ts = self.expansions;
  1924	        let mut committed_count = 0u64;
  1925	        let mut discarded_count = 0u64;
  1926	        let mut best_committed: Option<(NodeId, f64)> = None;
  1927	        let mut goal_node: Option<NodeId> = None;
  1928	        let mut all_duplicate = !scorable.is_empty();
  1929	
  1930	        for (index, (job, result)) in scorable.iter().zip(&results).enumerate() {
  1931	            if index > 0 && index == scorable.len() / 2 {
  1932	                self.crash_check(CrashPoint::MidBatchCommit)?;
  1933	            }
  1934	            let capture = job.capture.as_ref().expect("scorable");
  1935	            let hash = result.state_hash;
  1936	            let cell = result.novelty_detail.cell_key;
  1937	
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
```

### crates/orch-server/src/experiment.rs (2166–2280)

```text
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
  2206	        Ok(None)
  2207	    }
  2208	
  2209	    fn register_committed_child(
  2210	        &mut self,
  2211	        node_id: NodeId,
  2212	        job: &JobResult,
  2213	        _hash: orch_core::types::StateHash,
  2214	        _cell: orch_core::types::CellKey,
  2215	    ) {
  2216	        let capture = job.capture.as_ref().expect("scorable");
  2217	        self.runtimes.insert(
  2218	            node_id,
  2219	            NodeRuntime {
  2220	                snapshot: capture.snapshot,
  2221	                class: capture.determinism_class.clone(),
  2222	            },
  2223	        );
  2224	        // register_committed_child parent context: the tree row itself.
  2225	        if let Some(record) = self.commit_state.tree.get(node_id) {
  2226	            if let Some(parent) = record.parent {
  2227	                self.node_bursts
  2228	                    .insert((parent, job.burst.burst.burst_id), node_id);
  2229	            }
  2230	        }
  2231	    }
  2232	
  2233	    fn observe_score(&mut self, node: NodeId, score_value: f64) {
  2234	        let ts = self.expansions;
  2235	        let previous_best = self.best_score;
  2236	        let previous_level = self.ladder.level();
  2237	        let Ok(score) = Score::new(score_value) else {
  2238	            return;
  2239	        };
  2240	        let observation = self.stall.observe(score);
  2241	        if observation.improved
  2242	            && previous_best.is_none_or(|best| observation.best_score.get() > best)
  2243	        {
  2244	            self.best_node = Some(node);
  2245	            self.emitter.emit(
  2246	                ts,
  2247	                "best-score-improved",
  2248	                events::best_score_improved_payload(
  2249	                    node,
  2250	                    observation.best_score.get(),
  2251	                    previous_best.unwrap_or(0.0),
  2252	                ),
  2253	            );
  2254	        }
  2255	        self.best_score = Some(observation.best_score.get());
  2256	        if observation.completed_new_window {
  2257	            self.emitter.emit(
  2258	                ts,
  2259	                "stall-detected",
  2260	                events::stall_detected_payload(
  2261	                    observation.observations_since_improvement,
  2262	                    self.cfg.config.plateau.window_n,
  2263	                ),
  2264	            );
  2265	        }
  2266	        let snapshot = self.ladder.apply_stall_observation(observation);
  2267	        if snapshot.level != previous_level {
  2268	            self.emitter.emit(
  2269	                ts,
  2270	                "escalation-changed",
  2271	                events::escalation_changed_payload(snapshot.level.get(), previous_level.get()),
  2272	            );
  2273	        }
  2274	    }
  2275	
  2276	    /// L4 re-bin: recompile the coarsened map, reload it on the scorer with
  2277	    /// `rebin = true`, and reset the selection-side cell mirror. One-way
  2278	    /// within an experiment; SeenMap persists; the version rides the
  2279	    /// checkpoint.
  2280	    async fn maybe_rebin(&mut self) -> ClientResult<()> {
```

### crates/orch-server/src/experiment.rs (2414–2458)

```text
  2414	    async fn record_duplicate(
  2415	        &mut self,
  2416	        transition: &mut BatchCapture,
  2417	        done: &BatchResult,
  2418	        index: u32,
  2419	        hash: orch_core::types::StateHash,
  2420	        route: Option<NodeId>,
  2421	    ) -> ClientResult<()> {
  2422	        for matched in transition
  2423	            .record(
  2424	                &self.store,
  2425	                &self.retry,
  2426	                self.ckpt_generation,
  2427	                index,
  2428	                hash,
  2429	                route,
  2430	            )
  2431	            .await?
  2432	        {
  2433	            self.emit_duplicate_transition(done, index, hash, matched);
  2434	        }
  2435	        Ok(())
  2436	    }
  2437	
  2438	    fn emit_duplicate_transition(
  2439	        &mut self,
  2440	        done: &BatchResult,
  2441	        job_idx: u32,
  2442	        hash: orch_core::types::StateHash,
  2443	        matched: Option<NodeId>,
  2444	    ) {
  2445	        self.emitter.emit(
  2446	            self.expansions,
  2447	            "duplicate-transition",
  2448	            events::duplicate_transition_payload(
  2449	                &self.cfg.experiment_id,
  2450	                done.parent,
  2451	                matched,
  2452	                hash,
  2453	                done.seq,
  2454	                job_idx,
  2455	            ),
  2456	        );
  2457	    }
  2458	
```

### crates/orch-server/src/experiment.rs (2514–2552)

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
  2550	            // A straggler landed: re-issue with the same id (idempotent by
  2551	            // overwrite).
  2552	            archive = retry_rpc(&self.retry, || {
```

### crates/orch-server/src/experiment.rs (2638–2721)

```text
  2638	    fn build_checkpoint(
  2639	        &self,
  2640	        checkpoint_id: &str,
  2641	        archive_ref: &str,
  2642	        archive_seq: u64,
  2643	    ) -> ClientResult<CheckpointV1> {
  2644	        let mut frontier_entries = Vec::new();
  2645	        for id in self.commit_state.frontier.deterministic_entries() {
  2646	            let record = self.commit_state.tree.get(id).ok_or_else(|| {
  2647	                ClientError::new(ClientErrorKind::Internal, "frontier node missing from tree")
  2648	            })?;
  2649	            frontier_entries.push(FrontierEntry {
  2650	                node: id,
  2651	                visits: record.visits,
  2652	                exhausted: record.exhausted,
  2653	                consecutive_all_dup: u16::try_from(
  2654	                    self.commit_state.all_duplicate_streak(id).unwrap_or(0),
  2655	                )
  2656	                .unwrap_or(u16::MAX),
  2657	            });
  2658	        }
  2659	        let seen = self.commit_state.seen.sorted_entries();
  2660	
  2661	        let knobs = PlateauKnobs::from_plateau_config(&self.cfg.config.plateau);
  2662	        Ok(CheckpointV1 {
  2663	            version: orch_checkpoint::CHECKPOINT_VERSION,
  2664	            experiment_id: self.cfg.experiment_id.clone(),
  2665	            config_hash: self.cfg.config_hash,
  2666	            last_committed_node: NodeId::new(
  2667	                self.commit_state.tree.next_id().get().saturating_sub(1),
  2668	            ),
  2669	            batch_seq: self.effective_checkpoint_seq(),
  2670	            expansions: self.expansions,
  2671	            budgets_used: BudgetsUsed {
  2672	                nodes: self.commit_state.tree.len() as u64,
  2673	                wall_clock_s: self.started_at.elapsed().as_secs(),
  2674	                guest_instructions: self.guest_instructions_used,
  2675	                expansions: self.expansions,
  2676	            },
  2677	            rng: RngCheckpoint {
  2678	                seed: self.cfg.config.seed,
  2679	            },
  2680	            frontier: frontier_entries,
  2681	            scorer_archive_ref: archive_ref.to_owned(),
  2682	            scorer_archive_seq: archive_seq,
  2683	            scorer_checkpoint_id: checkpoint_id.to_owned(),
  2684	            feature_map_version: self.ladder.feature_map_version(),
  2685	            feature_map_hash: self.bringup.feature_map_hash,
  2686	            scoring_program_hash: self.bringup.scoring_program_hash,
  2687	            synth_config_fingerprint: self
  2688	                .fingerprint
  2689	                .map_or([0u8; 32], ConfigFingerprint::into_bytes),
  2690	            cell_mirror: self.commit_state.cell_mirror.sorted_counts(),
  2691	            seen,
  2692	            // knobs_in_effect is deliberately write-only: resume re-derives
  2693	            // knobs from the config (pinned by config_hash), and the copy in
  2694	            // the checkpoint exists for forensics — a checkpoint must be
  2695	            // interpretable without the config document (review suggestion,
  2696	            // documented rather than dropped to keep the golden format).
  2697	            plateau: PlateauCheckpoint {
  2698	                best_score: self.best_score,
  2699	                observations: self.stall.observations(),
  2700	                observations_since_improvement: self.stall.observations_since_improvement(),
  2701	                completed_stall_windows: self.stall.completed_stall_windows(),
  2702	                level: self.ladder.level().get(),
  2703	                knobs_in_effect: PlateauKnobsInEffect {
  2704	                    window_n: knobs.window_n,
  2705	                    epsilon_s: knobs.epsilon_s,
  2706	                    burst_len_factor: knobs.ladder.burst_len_factor,
  2707	                    temp_factor: knobs.ladder.temp_factor,
  2708	                    macro_weight_hot: knobs.ladder.macro_weight_hot,
  2709	                    backtrack_kappa: knobs.ladder.backtrack_kappa,
  2710	                    backtrack_depth_quantile: knobs.ladder.backtrack_depth_quantile,
  2711	                    radius_factor: knobs.ladder.radius_factor,
  2712	                    max_level: knobs.ladder.max_level.get(),
  2713	                },
  2714	            },
  2715	            goal_nodes: self.goal_nodes.clone(),
  2716	            status: self.status,
  2717	        })
  2718	    }
  2719	}
  2720	
  2721	// ── helpers ─────────────────────────────────────────────────────────────────
```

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
