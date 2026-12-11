# Review: commit boundary, first seal, coverage, checkpoint/resume, recovery verification

## Coverage map

| # | Explicit requirement | Plan location | Acceptance criterion | Status |
|---|---|---|---|---|
| R1 | Online, incremental, bounded loop/SCC computation | 01 *Bounded probe* | Cap boundary and one-beyond tests; dense arc-first exhaustion | Covered |
| R2 | Distinguish a loop from slow progress | 01 *Recurrence*; 02 *Threshold* | Flat-score new-state variants; sub-threshold variants | Covered |
| R3 | Handle unresolved observations and coverage gaps | 01 *Inputs*, availability latch | Missing-slot, sequence-jump and unresolved tests | **Partial.** Rules contradict each other and over-latch (B2, B1) |
| R4 | Deterministic under replay and resume | 03 *Checkpoint*, *Fake-backed checks* | Chaos crash points; paired uninterrupted vs resumed runs | **Partial.** Can pass vacuously (B5) |
| R5 | Visit weighting and frontier effect | 02 | Exact decrement; RNG parity | Covered (outside focus) |
| R6 | Thresholds, knobs, config validation, rejection catalog | 02 *Threshold* | Local constants; no wire change | Covered |
| R7 | Ladder, stall events, new event fields | 02 *Events* | Event ordering tests | Covered (outside focus). Dedupe owner unclear (I4) |
| R8 | Checkpoint/resume state to persist or recompute | 03 *Checkpoint*; 01 caps | Golden bump; old-version rejection; corrupt cases | **Partial.** Sequence invariant and size cap undefined (B1, B4) |
| R9 | Workload-agnostic (hashes, ids, tree edges, duplicates only) | 01 `LoopBatch` | Implied by input types | Covered |
| R10 | Gates: fmt, clippy, build, tests, seed_gate, tier2, plateau_ladder | 04 | Command list | Covered |
| R11 | Base parity where unchanged; statement where behavior changes | 04 *Parity* | Transcript diff; first-divergence record | Covered |
| R12 | `docs/plateau-loop-signal.md` | 03 *Documentation* | Content list only | Covered (no review check) |
| R13 | Dated amendment to the plateau-ladder owner | 03 (`docs/plateau-ladder.md`, README, W4.5 link) | Content list | Covered |
| R14 | Existing tests whose expectations change are listed in the plan | 04 *Existing assertions* (deferred to handoff) | None | **Gap** (I2) |
| R15 | Shared-proto change blocks with a cross-repo request | 03 last bullet; 00 | Stop rule | Covered |
| R16 | Non-goals: no Observatory, real infra, hash change, game heuristics | 00 | — | Covered |
| R17 | Clean-room committed content | 00 (implicit) | None for doc examples | Minor gap: say worked examples use synthetic hashes |
| R18 | Tests on existing fakes | 03 *Fake-backed checks* | Named suites | Covered |

## Findings

### B1 (blocking): sequence-advance contract and checkpoint prefix invariant are undefined

**Plan location:** 01 *Inputs* ("higher-than-expected sequence … marks incomplete sequence … latch persists"); 03 *Checkpoint* ("if the base's effective bound is ahead of the loop prefix, mark … unavailable").

**Evidence:**
- `experiment.rs:2514–2518` sets `effective_checkpoint_seq = replay_queue.front().seq` or else `self.batch_seq`, the next dispatch sequence, not the last sealed one.
- `build_checkpoint:2669` writes that value.
- 03 itself says the runner checkpoints "terminal partial batches".

**Evidence gaps:**
- Whether dispatch pipelines a batch before the previous one commits.
- Whether failed, empty or zero-scorable batches consume a sequence without reaching `seal`. Neither failure-path code nor the `seal` call site is in the packet.

**Failure mode:** The implementer compares `loop.next_expected` with `effective_checkpoint_seq`. Any of these then latches the signal off for the rest of the experiment:
- a batch in flight at checkpoint,
- a failed batch,
- an empty batch.

The feature appears to work in unit tests but is dead in real runs, and tier2 chaos makes this near-certain.

**Correction:**
1. Define one runner hook per consumed sequence, called at the point where the runner finalizes that sequence:
   - `apply(seq, summary)` for a sealed batch, or
   - `skip(seq)` for a terminal batch with no evidence. `skip` clears the streak but does not latch.
2. Latch only for a truly unexplained gap.
3. Call the hook in the shared post-seal helper strictly before `maybe_checkpoint`.
4. State the decode invariant: Active ⇒ `next_expected == checkpoint.batch_seq`. Unavailable ⇒ empty graph, empty members and streak 0. Otherwise use the DataLoss path.
5. Specify `next_expected` at `bootstrap_fresh` as equal to the initial `batch_seq`.
6. Acceptance: an ordered run with `every_commits=1` and one injected failed batch stays Active through ≥3 checkpoints and a resume.

### B2 (blocking): missing-slot handling contradicts itself and is overly global

**Plan location:** 01 *Inputs*. The text says both "Mark abandoned or missing expected slots as other with incomplete coverage" and "Any … missing/abandoned expected slot makes future topology claims unavailable for the experiment."

**Evidence:** Non-scorable jobs exist; `scorable` is a subset of jobs at `experiment.rs:1904`. Unresolved departures are already modeled per source hash, and are permanent because historical unknowns cannot be cleared.

**Evidence gap:** The packet does not show the "regression" discard path that 01 mentions.

**Failure mode:** The implementer picks either branch. A per-batch "other" can hide a real exit, so a parent with an unobserved departure later qualifies as closed. A global latch kills the signal after one job failure.

**Correction:**
- Treat missing, abandoned and non-scorable slots, and any discard that departs to a state not admitted as a vertex, exactly like an unresolved departure. Each marks the parent hash in `unresolved_sources` and vetoes any SCC containing it.
- Keep the global latch only for capacity excess and unexplained sequence gaps (B1).
- Document prune-drop explicitly, either as a veto or as a documented exception.
- Acceptance: one missing slot from A vetoes {A,B} permanently, and a disjoint loop {C,D} still confirms.

### B3 (blocking): summary persistence for batches without a ledger row

**Plan location:** 03 *First seal* ("V2 requires summary if sealed … No new RPC per live batch").

**Evidence:** `transition_log.rs:391–395` falls back to `self.empty.observations` when `stored` is `None`. This implies rows may be created lazily, only when a duplicate is recorded.

**Evidence gap:** Whether `seal` writes a row for batches with no observations.

**Failure mode:** If rows are lazy, batches with only new or retained children have no persisted summary. Either:
- the implementer adds a CAS write per batch, contradicting "no new RPC", or
- replay rebuilds those batches from a different source than the fresh path, which can diverge under Fast reclassification.

**Correction:** Check the `seal` behavior first.
- If `seal` always writes, state that.
- If not, choose one option explicitly:
  - (a) Always write a sealed V2 row, and drop the "no new RPC" claim.
  - (b) Define "no row at first seal" as a summary with all slots non-duplicate, rebuilt from the WAL intent plus adopted children. A row appearing on replay for such a batch is then a reclassification that latches the signal.
- Add a test for whichever option is chosen.

### B4 (blocking, conditional on hash width): checkpoint size caps are mutually inconsistent

**Plan location:** 01 *Bounded probe* (8,192 vertices, 32,768 arcs, 2 MiB encoded cap); 03 *Checkpoint*.

**Evidence gap:** `StateHash` width. If it is 32 bytes, arcs encoded as hash pairs take 32,768 × 64 = 2 MiB, plus 256 KiB of vertices. That exceeds the cap while still within the structural caps.

**Failure mode:** `encode_checkpoint` fails on a legal graph, which fails the checkpoint and the run. Alternatively, the implementer invents a third latch rule.

**Correction:**
- Encode vertices as a sorted hash list and arcs as sorted `(u32, u32)` index pairs.
- Derive the maximum encoded size from the structural caps.
- Make 2 MiB a decode-only sanity bound that no within-caps graph can reach.
- Acceptance: a maximum-cap graph round-trips through `encode_checkpoint` and `decode_checkpoint`.

### B5 (blocking, verification): recovery equivalence can pass vacuously

**Plan location:** 03 *Fake-backed checks* (crash points, comparison of snapshot, penalties, level and intents).

**Evidence:** Under the B1 and B2 risks, both the uninterrupted and the resumed arms can end Unavailable with an empty graph and still compare equal.

**Failure mode:** The determinism gate passes while the feature never runs after a resume.

**Correction:** For each crash point (`MidBatchCommit`, `AfterCreateNode`, `AfterCommitBeforeCheckpoint`, `AfterCasPut`, seal-acknowledged-before-apply), assert in both arms:
- availability == Active,
- streak ≥ 3 at the threshold batch after resume,
- a non-empty member set,
- an identical `loop-stall-detected` payload, apart from re-emission.

Also add one negative arm that injects a gap and asserts Unavailable with ordinary plateau behavior intact.

### I1 (improvement): Fast mode is effectively disabled but not tested or stated as such

**Plan location:** 03 *Checkpoint* (Fast guarantee).

**Evidence:** `experiment.rs:1182–1250` per the addenda: Fast completes out of dispatch order. Under 01, the first out-of-order completion latches the signal permanently.

**Evidence gap:** Whether Fast is the default or is used by seed_gate or tier2.

**Failure mode:** The signal is silently absent in the mode operators may use most.

**Correction:**
- State plainly in `docs/plateau-loop-signal.md` that Fast is effectively disabled after the first reorder.
- Add a Fast test asserting the latch reason.
- Optional, smaller than a redesign: a bounded reorder buffer of sealed summaries, capped at the maximum in-flight batches, applied in sequence order and persisted in the checkpoint.

### I2 (improvement): changed existing tests and the offline V2 read path are not listed

**Plan location:** 03 *First seal* and *Checkpoint*; 04 *Existing assertions*.

**Evidence:** The operator requires changed expectations to be "listed in the plan". `TransitionBatchV1` (`transition_log.rs:33–41`) is read by `loop_analysis.rs`.

**Evidence gap:** Test names are not in the packet.

**Failure mode:** The implementer bumps to V2 and breaks the offline analyzer and `loop_detection` fixtures without the change being planned.

**Correction:** Enumerate the known candidates:
- the `orch-checkpoint` golden and property fixtures,
- transition-log V1 unit tests,
- `loop_analysis.rs` decoding (it must ignore the summary),
- `loop_detection` fixtures,
- the `plateau_ladder` active arm,
- `loop_parity`, if it qualifies.

Require the handoff to confirm the final list before any fixture is edited.

### I3 (improvement): no observability for latch transitions

**Plan location:** 01 availability enum.

**Failure mode:** Operators cannot tell whether the signal is off or simply has nothing to detect.

**Correction:** On the first transition to Unavailable, emit a best-effort local event or a `tracing::warn` with the reason (capacity, gap, corrupt). Add a test.

### I4 (improvement): event dedupe has no owner

**Plan location:** 02 *Events* ("Dedupe diagnostic re-emissions by experiment and batch sequence").

**Evidence:** The emitter at `experiment.rs:2445` shows no dedupe mechanism.

**Failure mode:** The implementer adds a runner-side dedupe set that must then be persisted, or emits nothing on replay.

**Correction:** State that replay of a sealed batch at or above the checkpoint re-emits, as existing events do, and that consumers key on `(experiment, batch_seq)`. Do not add runner state.

### I5 (improvement): redundant discovery condition

**Plan location:** 01 *Recurrence*.

**Evidence:** "Every expected slot is a resolved duplicate" already rules out retained children. On resume, `SeenMap` contains adopted post-checkpoint rows (`experiment.rs:854–868`).

**Failure mode:** The implementer computes novelty against `SeenMap` and gets fresh vs replay differences in diagnostics.

**Correction:** Define discovery as membership in the loop graph's admitted vertex set before admitting the batch. Note that it is implied by the all-resolved condition.

### I6 (improvement): overview status is ambiguous

**Plan location:** 00 ("Status: Blocked … refinement pending").

**Evidence:** The operator reserves Blocked for a shared-proto dependency, and 00 says none has been identified.

**Correction:** Use a status that says pending review and refinement, and reserve Blocked for the proto rule.

## Evidence missing from this packet

- The `seal` call site and ordering within `commit_completed` and `commit_replayed`.
- Failure, empty and zero-scorable batch paths.
- Whether `seal` writes a row for batches with no observations.
- Whether dispatch pipelines batches, or whether batches can be in flight at `checkpoint()`.
- `StateHash` width.
- Discard paths other than prune and duplicate (the "regression" path).
- Whether Fast is used by the default config, seed_gate or tier2.
- The crash-point enum list.
- How `loop_analysis.rs` decodes transition rows.
- The initial `batch_seq` in `bootstrap_fresh`.
- Names of the checkpoint golden and transition-log tests.
