# Review: plateau-loop-signal focused packet

The design is close. Graph ownership, first-seal immutability, the bounded probe, the reversible policy-only penalty and the one-step ladder acceleration are all sound. Four issues stop it from meeting the operator's outcome as written:

- **The penalty cancels itself.** It disappears on the batch it causes.
- **The checkpoint size cap contradicts the structural caps.**
- **Normal Fast operation would latch the feature off.**
- **Ordinary slot loss would latch the feature off.** That also makes the chaos gates vacuous for this feature.

Each has a local correction. No change of architecture is needed.

## Coverage map

| Requirement (request.md) | Plan location | Acceptance criterion in plan | Status |
|---|---|---|---|
| Feed loop/SCC membership into plateau escalation | 02 Threshold and effects | Three returns accelerate one level; 1–2 do not | Covered, but see B1 |
| Soft-locked live states lose visit priority faster | 02 Threshold and effects, policy | Exact decrement; all policy paths | **Defeated by B1** |
| Distinguish loop from slow progress | 01 Recurrence; 02 acceptance | Flat-score new-state variants | Covered. The criterion should be stated as "no acceleration, no member penalty in a discovering region" |
| Workload-agnostic (hashes, node ids, tree edges, duplicates) | 01 Inputs | none explicit | Covered by construction. Add a docs check (I8) |
| Online vs offline computation, bounded cost | 01 Bounded probe | Cap boundary ±1 tests | Covered. Cap arithmetic is inconsistent (B2) |
| Unresolved observations and coverage gaps | 01 Inputs, Recurrence | Unresolved, missing-slot and sequence-jump tests | Over-conservative (B4); Fast gap (B3) |
| Determinism under replay/resume | 03 Checkpoint and failures | Paired uninterrupted/resume and chaos points | Covered for ordered runs; Fast semantics contradictory (B3) |
| Effect on visit weighting and frontier selection | 02 policy | No-evidence reproduces RNG and scores | Covered. Scale and mapping gaps (I2) |
| Thresholds and knobs with defaults and validation; rejection catalog | 02 (local constants, no wire config) | Constant tests | Covered by decision. State it in the design note |
| Ladder levels, stall detection, escalation-changed / stall-detected | 02 Events | Ordering tests | Partially covered; sequencing gap (I3) |
| New event or event fields | 02 Events (`loop-stall-detected`) | Ordering, suppression | Covered; observability gap (I5) |
| Checkpoint/resume state | 03 Checkpoint | Golden and property fixtures, old-version rejection | Covered; ownership gap (I4) |
| Design note `docs/plateau-loop-signal.md` | 03 Documentation | none | Covered. No acceptance check (I8) |
| Dated amendment to plateau-owning docs | 03 (`docs/plateau-ladder.md`) | none | Covered. No acceptance check (I8) |
| Package-by-package plan, exact acceptance | 01–04 | various | Some criteria are non-exact (I8) |
| Gates: fmt, clippy, build, workspace tests, seed_gate, tier2_chaos, plateau_ladder | 04 Integration gates | Command list | Covered. tier2 is vacuous for this feature under B4 |
| Parity against base where behavior is unchanged; changed behavior stated | 04 Parity and determinism | Two-run `diff -u` | Partial. The known base SHA is not used as acceptance; PARITY_EVENT content is unknown (I6) |
| Existing tests whose expectations change, listed in the plan | 04 Existing assertions | Deferred to the implementation handoff | **Missing** (I6) |
| Shared-proto impact means Blocked plus cross-repo request | 00, 03 docs, verified-addenda | Local types only | Covered |
| Clean-room, no game heuristics | 00 scope | none | Covered |
| Report seat outcomes, retries/splits and decisions needing Matt | 00 ("all three completed") | none | **Gap.** Evidence missing (I7) |

## Findings

### B1. Blocking: the loop penalty cancels itself on the batch it causes

- **Location:** 01 Recurrence and invalidation ("Every nonqualifying batch clears the count and membership"); 02 Threshold and effects.
- **Evidence:** The penalty applies "starting with the third batch". Any nonqualifying batch clears membership. The only purpose of the penalty is to make selection pick a non-member parent. That batch is nonqualifying by definition: a different parent, possibly with discovery.
- **Failure mode:** The implementer builds what is written.
  - The penalty lasts at most until it first succeeds. Loop members then regain full priority, and the search re-enters the loop.
  - It needs three more consecutive returns to re-penalize. Each re-confirmation also spends one ladder step.
  - Steps 4–6 of the ramp are reachable only when the penalty fails to divert.
  - The stated outcome, "lose visit priority faster", is not met. The ladder climbs every ~4 batches through repeated re-confirmations, which nobody tests or documents.
- **Correction (smaller than redesign):** Split confirmation from retention.
  - Confirmation stays as written: the same set on 3 consecutive applied batches.
  - Once confirmed, membership persists. Only these events clear it:
    1. A batch whose parent is a member and does not qualify. This covers an exit arc, discovery from a member, an unresolved departure from a member, and an incomplete member batch.
    2. Availability loss.
    3. Genuine score improvement.
  - Batches with non-member parents leave membership untouched. They cannot add arcs out of a member, because arcs originate only at batch parents. So no re-probe is needed.
  - The count advances on later qualifying returns into the same set, consecutive or not, up to the cap of 6.
  - There is exactly one ladder advance per confirmation episode.
  - Decide whether to keep a single active set or a small bounded set (e.g. ≤16 sets, ≤1,024 members total). With a single set, the search bounces between distinct dead-end loops. Record the choice.
  - Checkpoint the retained set. It already does.
- **Acceptance to add:** After confirmation, one diverted batch elsewhere, including one with discovery, keeps the decrement on both members. A later member-parent exit clears it. Returns 4–6 increase the decrement even when interleaved with non-member batches. Re-entering a cleared set after three more returns yields one new advance.

### B2. Blocking: the 2 MiB encoded cap is below the structural caps, and capacity latching makes long runs inert

- **Location:** 01 Bounded probe; 03 Checkpoint.
- **Evidence:**
  - Structural caps are 8,192 vertices × 32 B ≈ 256 KiB, plus 32,768 arcs keyed by an ordered hash pair at 64 B each = 2 MiB. Before postcard framing, that already exceeds the 2 MiB encoded cap.
  - Capacity excess "makes future topology claims unavailable for the experiment".
  - Plateaus occur late in a run. The packet does not show the default `max_expansions × k_per_expansion`. The legacy fixture alone reached 619 expansions.
- **Failure mode:**
  - An in-cap graph fails `encode_checkpoint`. That becomes a checkpoint error, i.e. a run failure, not graceful degradation.
  - Separately, any run with more than 8,192 distinct canonical hashes silently loses the feature for its remainder. That is exactly the regime where soft-locks matter.
- **Correction:**
  1. Encode the checkpoint graph as a sorted vertex list plus adjacency by `u32` vertex index. That is ~8 B per arc, roughly 256 KiB + 256 KiB.
  2. Derive the encoded cap from the structural caps by arithmetic, with a test at both maxima.
  3. If encoding would still exceed the cap, latch unavailable before encode. Never error the checkpoint.
  4. Size the structural caps against the validated budget (`1 + max_expansions × k` bounds vertices; arcs ≤ `max_expansions × k` plus tree arcs). Record in the design note the fraction of a default-budget run the signal covers.
  5. If the default budget routinely exceeds the caps, state in the plan that the feature covers only the first N states. Record this as a known limit, not a silent latch.
- **Evidence gap:** Default and typical `max_expansions` and `k_per_expansion`. The store's maximum checkpoint object size.

### B3. Blocking (conditional on evidence): Fast out-of-order completion trips the "incomplete sequence" latch during normal operation

- **Location:** 01 Inputs ("A higher-than-expected sequence without the prefix marks incomplete sequence"); 03 Checkpoint ("if the base's effective bound is ahead of the loop prefix, mark unavailable").
- **Evidence:** verified-addenda says Fast completion can arrive out of dispatch order, and `effective_checkpoint_seq` accounts for queued replay. The plan's "next expected sequence" is dispatch-ordered. Section 03 also claims "deterministic signal for the same applied order". Those two statements conflict.
- **Failure mode:** In any Fast run with more than one intent in flight, the first reordering permanently disables the signal. The implementer satisfies every listed test, because the ordered fixtures are serial, and ships a Fast-inert feature.
- **Correction:**
  - Key admission on apply order. Track a contiguous applied low-water mark plus a bounded set of applied sequences above it (bounded by max in-flight).
  - "Already applied" means ≤ mark or in the set, and is a no-op.
  - "Gap" is evaluated only at checkpoint and resume, against the effective bound. Latch only if a sequence the base treats as covered was never applied to loop state.
  - Persist mark and set in `LoopSignalCheckpoint`.
- **Acceptance to add:** An uninterrupted Fast fake run with forced out-of-order completion reaches threshold, and availability stays active.
- **Evidence gap:** Scheduler modes, the default mode, and max in-flight intents. If deterministic and Fast modes are both serial, this downgrades to an improvement.

### B4. Blocking: one abandoned or missing slot disables the feature for the whole experiment

- **Location:** 01 Inputs ("Any … missing/abandoned expected slot makes future topology claims unavailable"); 01 Persist availability.
- **Evidence:** A missing slot inside a sealed batch produces no capture. It therefore creates no retained child and no hidden tree vertex. The graph loses only a potential exit observation, which is the same epistemic status as any unexplored input (docs/loop-detection.md:94–96). Only a missing whole batch can hide retained children.
- **Failure mode:** Worker faults (Tier-2 chaos, `chaos_resume`) latch the signal off. The tier2 gate then exercises nothing of this feature while passing.
- **Correction:**
  - A missing or abandoned slot classifies as `Other`. The batch cannot qualify. For a member parent, B1's clearing rule applies.
  - Reserve the experiment-wide latch for capacity (B2) and batch-sequence gaps (B3).
- **Acceptance to add:** A batch with one abandoned slot clears the streak. A later run of three complete returns still confirms.

### I1. Improvement: returns hidden by classification order may make the signal rarely fire

- **Location:** 01 Inputs and Recurrence ("every expected slot is a resolved duplicate"; "Alias rows do not count").
- **Evidence:**
  - Prune precedes duplicate (`commit.rs:79–86,304–368`).
  - The exhausted prune policy retains a new row for a known hash, which is a tree arc to an existing vertex.
  - Prune-drop slots "cannot qualify".
- **Failure mode:** Under exhausted-prune, loop returns arrive as retained alias rows and never qualify. With other prune policies, one pruned slot per batch blocks qualification. A loop through lower-scoring states may be classified as regression instead of duplicate.
- **Correction:**
  - Define the slot class "return" as either a resolved duplicate or a retained row whose hash is already an admitted vertex. Both are "no new canonical state" by the plan's own discovery definition.
  - Keep prune-drop and regression as `Other`.
  - Have the implementer verify and document the regression-vs-duplicate order in `commit.rs`.
  - Add a fake-run acceptance with the default prune policy and a cycle that includes a lower-scoring member.
- **Evidence gap:** The position of the regression check relative to duplicate discard. The default prune policy.

### I2. Improvement: penalty scale and the hash-to-candidate mapping are unspecified

- **Location:** 02 policy (`with_loop_penalty`, "borrowed sorted member slice", 0.25 steps).
- **Evidence:** `policy/mod.rs:208–238` builds the snapshot from tree record fields `parent`, `depth`, `visits`, `children`, `cell`, `stage` and score. No hash appears in the packet. `weighted_priority`'s range and the default weights are not shown.
- **Failure mode:** The implementer either cannot find a hash on the record or does an ad-hoc lookup. A fixed 0.25 may be negligible or dominant against the real priority spread.
- **Correction:**
  - Have the runner expand the member hash set into a sorted `NodeId` slice covering every tree row with a member hash, including aliases. Pass that slice.
  - Justify 0.25 against the documented range of `weighted_priority` under default weights, or express it in units of an existing weight.
  - Require a fake-run assertion that, under default selection config, the first post-confirmation intent selects a non-member.

### I3. Improvement: the post-seal sequencing contract is under-specified

- **Location:** 02 "On the threshold crossing…"; 03 shared post-seal helper.
- **Evidence:** Today `observe_score` (`experiment.rs:2233–2274`) emits `stall-detected` and `escalation-changed` inline. The plan needs:
  - the loop event between them;
  - improvement to clear confirmation before the streak increments;
  - a single `escalation-changed`.
- **Failure mode:** The probe runs after `observe_score`, or `escalation-changed` fires twice, or improvement and streak race.
- **Correction:** Specify a pure function `LoopSignal::apply(batch, improved, goal) -> LoopOutcome { crossed, members, count }` and fix the order:
  1. Project the summary and probe.
  2. `stall.observe`.
  3. `LoopSignal::apply` with `improved`.
  4. `ladder.apply_observation_with_loop`.
  5. Emit `best-score-improved`, then `stall-detected`, then `loop-stall-detected`, then one `escalation-changed`.
  6. Call `maybe_rebin`.

  Also document a consequence: after a loop-driven L1, the next window emits `stall-detected` with no `escalation-changed`. List any test that pairs the two.

### I4. Improvement: checkpoint type ownership and validation location

- **Location:** 03 Checkpoint (`LoopSignalCheckpoint` in `orch-checkpoint`, with validation of "graph endpoints, membership, streak" on decode).
- **Evidence gap:** The packet does not show whether `orch-checkpoint` depends on `orch-core`.
- **Failure mode:** A dependency cycle, or the graph invariants duplicated in two crates and drifting apart.
- **Correction:**
  - Make `orch-checkpoint` hold a plain-data DTO and validate only version, sort order and length there.
  - Put semantic validation (endpoints, membership, streak, availability) in `orch_core::loop_signal::LoopSignal::restore`. It returns an error that the runner maps to the existing data-loss path.

### I5. Improvement: silent latching and clearing hurt observability

- **Location:** 02 Events.
- **Failure mode:** An operator cannot tell "no loops" apart from "feature latched off by capacity or gap", or see when a penalty clears.
- **Correction:**
  - Add a local `loop-signal-unavailable` event with a reason enum. Emit it once, on latch.
  - Add a `penalty` field to `loop-stall-detected`.
  - Optionally add `loop-penalty-cleared`, carrying the reason, per B1.
  - All are best-effort, never used as recovery input, and covered by an ordering test.

### I6. Improvement (explicit requirement gap): list changed tests, and make base parity exact

- **Location:** 04 Existing assertions and Parity.
- **Evidence:** request.md requires that changed expectations be "listed in the plan". The plan defers the list to the handoff. Verified-addenda records the base SHA `7c8d84a2…a230922c` for `legacy_transcript`.
- **Correction:**
  - Enumerate now the changes that are certain:
    - checkpoint golden and property fixtures (`CHECKPOINT_VERSION`);
    - transition-log V1-format unit tests and the format marker;
    - `loop_analysis` decode of V2 and `loop_detection` fixtures.
  - Enumerate the conditional ones: `plateau_ladder` level sequence and expansions comment, and `legacy_transcript` if it fires.
  - Acceptance: if no `loop-stall-detected` occurs in `legacy_transcript`, the SHA must equal the recorded base value. If it does occur, record the first divergent line.
- **Evidence gap:** Whether `PARITY_EVENT` lines include all event types. If they do, a loop event alone diverges the transcript even without a trajectory change. Also missing: `seed_gate`'s content, and whether it has a golden transcript.

### I7. Improvement: status and report gaps

- **Location:** 00 Status.
- **Evidence:**
  - The status says "Blocked" with no shared-proto blocker; 03 says none is required.
  - The operator wants all seat outcomes including retries/splits. The packet only says "All three proposal seats completed".
  - `research/decision.md` is not in this packet.
- **Correction:**
  - Use a draft or pending-refinement status, and reserve Blocked for a real cross-repository dependency.
  - Record per-seat outcome, retry and split counts in decision.md.
  - Add a "Decisions for Matt" section. It is "none" if B1–B4 are adopted as written. It becomes a decision only if B2's budget evidence shows default runs exceed the caps.

### I8. Improvement: non-exact acceptance criteria and docs

- **Location:** 03 Fake-backed checks; 03 Documentation.
- **Corrections:**
  - Replace "the first new intent's changed hint or selection" with an exact assertion. The selected node is a non-member, or the hint equals the L1 burst length.
  - `docs/loop-detection.md` must also update Events and Storage, and Rollout, for transition format V2: V1 stores now need a fresh run. Remove "Plateau integration … deferred".
  - Add doc acceptance: both docs exist; they state constants, caps, the event schema and the canonical-hash caveat; they contain no ROM, path or workload terms; README links resolve.
- **Evidence gap:** Whether `.agents` conventions permit editing the closed plan file `phase5-entry-m3-m4-runner-on-fakes/03-m4.md`. If not, link only from README and the new amendment.

## Evidence missing from this packet

- `research/decision.md` and `research/brief.md`: seat outcomes, retries, splits.
- Scheduler modes, the default mode and max in-flight intents (B3).
- The default budget and `k_per_expansion`, plus the store's checkpoint size limit (B2).
- `commit.rs` regression-vs-duplicate ordering and the default prune policy (I1).
- Tree record fields, i.e. hash availability, and `weighted_priority` range and default weights (I2).
- `orch-checkpoint`'s dependency direction (I4).
- `PARITY_EVENT` line content, and `seed_gate` golden contents (I6).
- How often unresolved duplicates occur in practice. They permanently veto their states under the first-seal freeze.
