# Focused follow-up: plateau-loop-signal (revised)

**Verdict:** one unresolved blocking contradiction, in check 1. The changes to checks 2–4 meet the request. There are also a few minor implementation details, listed at the end.

## 1. Retained SCC penalty and ladder precedence: **one blocker**

These boundaries are now correct:
- Losing a job only affects its own batch.
- Discovery in another component keeps the confirmed penalty.
- Exits observed from a member clear it.
- Improvement, an invalid score, a goal or the unavailable state clear both sets.
- The ladder takes at most one step per batch.
- A natural score window that catches up emits a stall event but no level event.
- `max_level` caps both lanes, and L0-only suppresses both effects.

This matches `set_level`'s max/cap semantics in `plateau.rs:391–397`.

**Blocker: the confirmed set can stop being terminal while it stays confirmed.**

- **Location:** `01-online-evidence.md` § Recurrence and invalidation ("Another eligible return from a confirmed member increases its count…" and "A new component reaching its own threshold replaces the confirmed component"), against `03-runner-recovery-and-docs.md` § Checkpoint and failures ("Confirmed and provisional sets must be valid terminal cycles in the snapshot").
- **Case:** S = {A, B} is confirmed. A later batch from A resolves to a known C, and C already has an arc back into S.
  - The probe from A returns the terminal set {A, B, C}.
  - The batch qualifies: no new state, all returns land inside the set.
  - The batch is not "nonqualifying", so the clearing rule does not fire.
  - Under the replacement rule, S stays confirmed while {A, B, C} only starts a provisional streak.
  - S now has an exit arc A→C, so it is no longer terminal.
- **Second path to the same state:** a probe that exceeds its cap from a confirmed member "withholds this batch's evidence". The plan does not say whether withholding clears the confirmation. Exceeding the cap means the reach from S has grown past S, so S is again non-terminal.
- **Consequence:** the uninterrupted run keeps penalising S. The restore validator rejects or degrades the same snapshot. That breaks the Deterministic promise that uninterrupted and resumed runs reach equivalent outcomes, and it can fail resume.
- **Minimal correction (in 01):**
  1. A batch whose parent hash is in the confirmed set reinforces the set only if it qualifies **and** its probed member set equals the confirmed set exactly.
  2. Any other batch from a confirmed member clears the confirmation. That covers nonqualifying batches, probe-cap withholding, and qualifying batches with a different set.
  3. A qualifying batch with a different set starts the provisional streak at 1.
  4. State the invariant once: after every admission, the confirmed set is a terminal cyclic set of the current graph. The restore validator checks that same invariant.

## 2. Authoritative first-seal inputs and immutable projection: **resolved**

- A single CAS writes `sealed` together with the first summary.
- If a summary already exists it is kept unchanged on every merge attempt, including a lost-response retry.
- A match on reload before the seal takes precedence. Later `record` calls only enrich the offline ledger.
- Retained slots win over ledger projections.
- Expected slots come from the validated `k`, which `validate_propose_bursts_response` enforces.
- Deterministic plateau arbitration uses the frozen score and goal. Fast uses live score with frozen graph facts.
- The covered-sequence carve-out does not mutate loop state.

Taken together these remove the earlier ambiguity about which first-seal inputs are authoritative.

## 3. Ordered checkpoint parity and Fast sparse coverage/gaps: **resolved**

- The sparse set is capped at 256 and is not tied to the in-flight width. Exceeding it latches unavailable.
- An in-flight hole always lies below the Fast checkpoint bound. A crash before the hole completes therefore restores unavailable, which the plan states and tests.
- Ordinary reordered completions stay active in an uninterrupted run.
- A Deterministic checkpoint requires an empty sparse set with the prefix equal to the bound.
- Behaviour before the first threshold event is identical to base, because no effect exists before confirmation. That is consistent with the empty-diff rule.

## 4. Bounded snapshot admission and package tests: **resolved**

The byte bound holds:

| Component | Bytes |
| --- | --- |
| 32,768 hashes × 32 bytes | 1,048,576 |
| 131,072 arcs × 2 indices × 3 bytes | 786,432 |
| Worst-case unresolved-source list (32,768 × 3) | 98,304 |
| Two member lists of ≤1,024 entries | ~6,144 |
| 256 sparse sequence numbers | ≤2,560 |
| **Total** | **≈1.94 MB, under 2 MiB** |

Even if each hash carried a 1-byte length prefix, the total stays under 2 MiB.

The tests can no longer pass while the signal is unavailable:
- Preflight runs before admission, with an exact-bound fit tested.
- Recovery tests assert that each fault fired and that both arms reach active membership at count 3.
- They also assert the exact next-intent hint and an exact 0.25 priority change.

## Minor (implementation detail, not design blockers)

1. **Crash-point mapping** (`03` § Fake-backed checks). The threshold batches contain only duplicates, so `AfterCreateNode`, and possibly `MidBatchCommit`, may never fire on them. Assign `AfterCreateNode` to the improving-child scenario or to a setup batch. The fired-assertion will catch a mismatch, so this is not vacuous.
2. **"UCB exploration zero".** If `validate_ucb_c` rejects 0, give both candidates equal raw visits so the exploration terms cancel.
3. **Defining "member batch".** Define it by the parent's canonical hash, not its node id, so aliased rows are classified consistently. Also state whether a reinforcing batch from the confirmed set breaks a provisional streak.
4. **Deterministic coverage check.** State that the prefix must equal the persisted checkpoint sequence as computed by `effective_checkpoint_seq`.
5. **Parity script** (`04`).
   - The `rg` pattern includes `PARITY_NEW_EVENTS`, but the text says to check it separately.
   - The planning reference hash covers only NODE and EVENT lines.
   - Under `set -eu`, the final `diff` aborts the script in the case where the legacy fixture qualifies for the signal. Branch on that case explicitly.
6. **Max-size checkpoint test.** Also run the max-size checkpoint through the fake store's put/get path, not only through encode.
7. **Status line** (`00-overview.md`). It still says "Status: Blocked" and "Constructive refinement is pending", but names no blocking item. The request reserves Blocked for shared-proto dependencies. Update the status to the actual review-pending state. This is a publication fix, not a design issue.
