# Plan confirmation: plateau loop signal

**Verdict: one unresolved material blocker.** It is in the member-local recurrence state machine. The other seven focus areas hold through the cited paths. Their remaining items are implementation details or evidence-recording tasks.

## Blocker 1: a provisional set with no selectable members is never cleared, so it blocks all other tracking

**Plan evidence (01-online-evidence.md):**
- "Keep at most one confirmed component plus one provisional streak."
- "A nonmember batch leaves an existing provisional set alone. Finish, clear, or restart that set before tracking another."
- The provisional set clears only when:
  - a member's batch does not qualify ("A member's nonqualifying batch clears its streak"), or
  - there is genuine improvement, an invalid score, a goal, or unavailability.
- "For K=1, three returns do not qualify and 16 uninterrupted member returns can qualify if still selectable."

**Source evidence:**
- `crates/orch-core/src/commit.rs:376–396` evicts a parent after `exhaust_after_dup_expansions` consecutive all-duplicate expansions (default 8). The parent is marked exhausted and removed from the frontier.
- `commit.rs:367–373` and `384–390` show that eviction only happens during that node's own expansion.

**Concrete dead state:**
1. A K=1 self-loop P produces 8 qualifying batches. That is 8 return slots, which is below the 16-slot gate.
2. P's 8th batch evicts it.
3. The provisional set {P} survives because no rule clears it. No member is selectable again, so no member batch will ever clear it.
4. Under a true plateau there is no score improvement either.
5. Every later qualifying batch from another loop Q is a "nonmember batch" and is ignored.

The result is that the signal stays inert for the rest of the plateau, which is the scenario it exists for. Members can also be evicted by MaxVisits from routed duplicate visits (`commit.rs:329–333`), so K=1 is not the only path.

**Minimal correction:**
- After parent bookkeeping on each admission, clear the provisional set (not the confirmed one) when none of its member hashes maps to a selectable frontier node.
- Use the same predicate package 2 already computes for the early step.
- This is derived state, so the checkpoint needs no new field.
- Add a test: a K=1 self-loop with exhaustion at 3, followed by a separate qualifying loop that must start its own streak and confirm.
- Optionally, record in `research/decision.md` the remaining tradeoff: a stale but still selectable provisional set delays tracking of a currently active loop.

## Focus areas that hold

**1. Deterministic pre-mutation preview, CAS and replay classification.** Holds.
- The overlay rules match `commit.rs:305–361`:
  - Exhausted prune and Keep insert into the seen map and bump the cell.
  - Duplicate bumps the cell only.
  - Drop and regression touch neither.
- The fresh sibling flag (`experiment.rs:1559`) includes pruned predecessors.
- The replay divergence the plan fixes is real. Replay uses `seen.get(hash)` at `experiment.rs:1967`, while fresh uses `result.duplicate || sibling_duplicate`.
- `MidBatchCommit` fires at `index == len/2` (`experiment.rs:1598–1600`). For two jobs that is after slot 0 and before slot 1, so the paired test hits the intended boundary.
- The decisions are written before any child, visit or scorer effect, and a lost acknowledgement is confirmed by read. Together these close the window.

**2. Raw goal veto.** Holds.
- Base records a goal node only for Keep (`commit.rs:259`). The OR of raw goal bits correctly covers discarded duplicates and pruned slots.
- Graph admission still happens under the veto, so coverage stays intact.

**3. Member-local sample gates.** Hold, apart from Blocker 1.
- The thresholds (3 batches, 16 slots, saturating count) are consistent across packages 1 and 2.
- Terminality of a tracked set can only be broken by a member's own arcs, so "nonmember additions cannot open a set" is sound.

**4. Loop epoch and L3 bounds.** Hold.
- `set_level` (`plateau.rs:391–396`) takes the max, so a window catching up cannot lower a loop-raised level.
- `feature_map_version` increments only when crossing into L4. A loop lane capped at L3 can never bump it.

**5. Fast pre-replay gap.** Holds.
- Replay collection starts at `checkpoint.batch_seq` (`experiment.rs:1040`).
- Any unapplied sequence below the bound becomes unavailable at restore.
- The pre-replay walk covers gaps at or above the bound before any replay can actuate.

**6. Visit bookkeeping.** Holds.
- The figures match the code:
  - one parent visit per batch (`commit.rs:267`)
  - target visits only when the target is not the parent (`commit.rs:329–333`, `experiment.rs:2033–2036`)
  - a durable touch including the parent (`experiment.rs:2037–2047`)
- The arithmetic checks out: 0.3·ln 51 ≈ 1.18, and 0.25/0.3 ≈ 0.83.

**7. Pinned toolchain.** Acceptable as a process decision; see the evidence item below.

**8. Causal parity comparator.** Holds.
- The trace fields exist on `ProposeBurstsRequest` (`crates/orch-clients/src/input_synth.rs:71–79`).
- The negative controls cover both an early divergence and a missing threshold.

## Implementation details (not blockers)

1. **Replay staging when the decisions row is absent.** Use the fresh inputs: the scorer `duplicate` bit plus sibling flags. Do not use the seen-map test at `experiment.rs:1967`, or the unseen-hash sibling case reappears.

2. **Seen-map semantics in the overlay.** An exhausted prune of a known hash calls `seen.insert` (`commit.rs:316`). The overlay must copy `SeenMap::insert` exactly (overwrite versus first-wins), so a later duplicate slot routes the same way.

3. **`all_duplicate` on replay.** Derive it from the frozen dispositions using the predicate at `commit.rs:268–271`, which requires a non-empty batch where every slot is Duplicate. Do not use the replay path's flag. Also assert that each staged ID equals the tree's next ID before inserting.

4. **Pre-existing novelty divergence.**
   - Fresh computes every payload's novelty from the mirror before the batch (`experiment.rs:1540–1549`).
   - Replay recomputes it per slot after earlier bumps (`experiment.rs:1968`), and resume has already caught the mirror up with tail rows (`experiment.rs:857–861`).
   - So rows created on replay can differ from fresh rows.
   - Either freeze novelty bits in the decisions section, or keep the "equal subsequent intents" crash fixtures cell-disjoint and record the base divergence.

5. **Wording of the L3 bound.** Package 2's "the resulting level is below L3" reads as a post-step cap at L2, which contradicts the overview's "L3 as the maximum resulting level". Rewrite it as "the post-window level is below min(L3, max_level)" and add an explicit L2→L3 early-step test.

6. **Penalty ramp unit.** "Increment that count on each later confirmed-member return" should say per qualifying member batch, not per slot. Otherwise one K=16 batch jumps the count to 6.

7. **Expected slots.** Slots come from `intent.knobs.k`. If the synthesizer can return fewer bursts than `k` (`ProposeBurstsResponse.degraded`), every such batch has an "other" slot and can never confirm. Check this, or derive expected slots from the bursts actually dispatched.

8. **Fast gap bound.** Define where "next dispatch bound" comes from on resume. Also confirm that `effective_checkpoint_seq` (`experiment.rs:2514`, not in the packet) moves past in-flight sequences. If it does not, the "unapplied below bound" crash test cannot be set up and should assert an active restore instead.

9. **Comparator setup.**
   - The trace orders intents by when escalation-changed events reach the sink. Confirm that the emitter delivers synchronously to the test sink, or associate each intent with its batch by logical timestamp.
   - `loop_signal_parity.rs` may only use `tests/support` modules that are identical at `36263da`.
   - Exclude store generations from events and tags, because the extra deterministic write shifts them.
   - Check that `batch_seq` really starts at 0, since dispatch ordinals do.

10. **Transcript script.** Add a check of the sibling control-plane HEAD against `c0de539…`. Add a `trap` that removes the copied test and the worktree.

11. **Toolchain evidence.**
    - `research/verified-addenda.md` records only unpinned base runs and the 1.99.0 and 1.100.1 Clippy failures.
    - The claim that strict Clippy, fmt, build and parity pass on 1.95.0 at `36263da` appears in `00-overview.md` and `04-execution-handoff.md`, but with no transcript.
    - Run and save the full base gate set under `+1.95.0` before step 1.
