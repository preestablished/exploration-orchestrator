The design can satisfy the hard constraints if the online state machine, slot admission, and checkpoint latch are tightened. No replacement architecture is required. The corrections below stay inside the bounded probe, the first-seal freeze, the reversible priority adjustment, and one early ladder step per streak.

## Coverage map

| Requirement | Plan location | Acceptance | Coverage |
|---|---|---|---|
| Terminal cyclic SCC of known hashes lowers visit priority; stored visits stay real | 02 penalty after the L3 bonus; 01 membership | `cargo test -p orch-core policy`; priority decrement and unchanged UCB visits | Specified. Integration check is too weak (improvement 2). Tree-record hash accessor is not named in this packet. |
| Loop versus slow progress: new canonical hashes are not penalized; score improvement wins | Overview selected design; 01 discovery; 02 improvement | Flat-score new-state cases; epsilon equality | **Missing in the evidence state machine.** Package 1 never clears on improvement or goal. |
| Online bounded graph versus offline analyzer | 01 probe; offline report remains `loop_analysis` | Probe caps; compare with offline `analyze` | Comparison is attached to `cargo test -p orch-core loop_signal`, which cannot call the server analyzer (blocking 4). |
| Unresolved observations and coverage gaps | 01 unresolved marks; permanent availability latch | Missing slots, unresolved departure, sequence jumps | Latch is specified, but “missing/abandoned/other” is not tied to real commit outcomes (blocking 2). |
| Three consecutive returns, one early level, penalty `0.25 * (count - 2)` capped at 1.0, streak cap 6 | 02 | 1–2 do not advance; 4–6 penalize without another level; coincident window | Level rule is testable. Streak cap of 6 is not stated in the module that stores the streak. |
| No synthetic visits; all policies see one adjusted priority; L0 suppresses both effects | 02 `with_loop_penalty` | Fixed-seed no-evidence and L0 scores and RNG | Covered. |
| `stall-detected` only on a real score window; one `escalation-changed` per level change; new `loop-stall-detected` | 02 events | Ordering, cap emission, no event on improvement, unavailable evidence, or L0 | Covered if the state machine in blocking 1 is followed. Open JSON event type needs no shared proto (addendum). |
| First-seal freeze; resume deterministic; Fast degrades on a real gap | 03 | Chaos points, pause/resume, Fast reclassification, `loop_parity` | **Latch oracle contradicts the Fast evidence** (blocking 3). |
| Fresh incompatible local checkpoint; old versions rejected | 03 `CHECKPOINT_VERSION` | Old-version and corrupt-state cases | Covered. Encoded 2 MiB cap conflicts with the arc cap (blocking 3). |
| V2 transition summary; offline occurrence map unchanged | 03 | `loop_detection` and `fast_replay` kept | **V1 fixtures and `seal`’s inputs are unspecified** (blocking 2). |
| Design note, plateau amendment, `loop-detection.md` rollout | 03 documentation; 04 done definition | Docs listed as deliverables | Covered. Numeric as-built knobs must be copied from source at implementation time; they are not in this packet. |
| Gates, base parity, intentional divergence, listed expectation changes | 04 | Gate list; `PARITY_NODE` / `PARITY_EVENT`; corridor headroom | Process is covered. The unchanged-behavior transcript cannot be a new test on the `36263da` tree (improvement 3). Concrete assertion diffs are deliberately deferred until that run. |
| No flag, no Observatory, no hash change, no shared-proto edit | Overview; 03 stop rule; 04 | Local types only | Covered. |

## Findings

### 1. Blocking — score and goal never enter the streak machine

**Plan location:** Overview selected design; `01-online-evidence.md` recurrence; `02-plateau-and-selection.md` threshold; `03-runner-recovery-and-docs.md` commit order.

**Evidence:** The selected design counts “three successive fully observed returns … with no new canonical state or score improvement.” Package 1’s eligible batch is only structural: one job, every slot a resolved duplicate into the same terminal set, no new hash. The streak lives in `LoopSignal`. Package 2 separately “clears loop confirmation” on improvement or goal. `EscalationLadder::apply_stall_observation` resets to L0 when `observation.improved`, and `advance_one_stall_window` then adds one level (`plateau.rs` 366–378). Both commit paths already know the goal before `observe_score`, then observe, then handle the goal (`experiment.rs` 1775–1797 and 2182–2204). `observe_score` returns immediately when `Score::new` fails (2237–2238), so that batch currently does not touch the ladder.

**Failure mode:** A topologically qualifying third return that also improves the score, or reaches a goal, still increments the streak. The runner then resets the ladder and calls `advance_one_stall_window`, which climbs back to L1 and emits `loop-stall-detected`. If only the ladder object is cleared, the checkpoint still stores the streak and the next selection keeps the penalty after a real improvement. A non-finite score skips stall handling but can still arm the loop lane if that lane sits outside `observe_score`.

**Correction:** One post-seal transition, in this order:

1. Admit or latch the batch (finding 2). Do not probe and do not update the streak before admission.
2. Run the existing score detector.
3. If the score improved, the score was rejected, or the summary says this batch reached a goal: clear membership and streak, and do not set the loop-advance flag. Goal clears the loop lane even when the score did not improve. Ladder reset still happens only through the existing improvement path.
4. Else if the batch is a structural return to the same sorted member set: increment the stored streak, saturating at 6. The advance flag is true only when the stored streak becomes 3.
5. Else: clear membership and streak. The advance flag is false.
6. Apply score-window ladder logic. Call `advance_one_stall_window` only when the flag is true and this call did not already change level. `apply_observation_with_loop` ignores the flag when `observation.improved`.
7. Emit `best-score-improved`, then `stall-detected` only for a real new score window, then `loop-stall-detected` only when the flag is true and `max_level` is not L0, then at most one `escalation-changed`. Use the same post-increment expansion count as today’s stall event.
8. Derive the later priority decrement from the stored streak only when the streak is at least 3 and `max_level` is not L0: `0.25 * (streak - 2)`, capped at 1.0. Skip the subtraction when the decrement is 0.

Checkpoint the streak after this transition. A qualifying batch is consecutive only if step 3 did not clear it.

### 2. Blocking — slot facts do not come from the duplicate map, and `seal` cannot see them

**Plan location:** `01-online-evidence.md` inputs and availability; `03-runner-recovery-and-docs.md` first seal.

**Evidence:** `TransitionBatchV1.observations` stores duplicate discards only (`transition_log.rs` 33–48, 391–395). The projection returned by `record` contains only newly emitted diagnostics (391–436 and the addendum). Commit rules (`docs/loop-detection.md` 5–19): retained children, including exhausted-prune retentions, are tree edges; prune-drop, regression, and no capture add no edge; an unresolved duplicate adds no arc. `seal` currently only sets `sealed` and takes no summary (`transition_log.rs` 439–449). The plan also says a missing or abandoned slot latches the experiment for good, while prune-drop merely fails to qualify that batch. “Abandoned” is not defined anywhere in the cited runner or ledger. The ancestor cycle is a tree arc A→B plus a duplicate B→A (`docs/loop-detection.md` 72–88). Existing `loop_detection` and `fast_replay` fixtures seal V1 rows; package 4 says to keep those tests.

**Failure mode:** An agent who treats “not in `observations()`” as missing latches the signal on the first ordinary expansion, because novel retained children never appear in that map. An agent who builds the summary inside today’s `seal` omits retained child ids, so the online graph never receives tree arcs and the ancestor cycle cannot qualify. Treating regression or prune-drop as abandoned disables the feature for the experiment. Making the V2 summary optional so old fixtures still compile lets a sealed row look like an empty, fully resolved return.

**Correction:** The runner classifies every expected intent slot from the commit outcome and stages that summary before the CAS. `seal` writes it only while `sealed` flips from false to true, then returns the stored summary. Later enrichment may update the occurrence map only.

| Commit outcome | Graph effect | Streak | Experiment latch |
|---|---|---|---|
| Retained child, new canonical hash | Tree arc; discovery | Clear | No |
| Retained child, hash already admitted (alias or exhausted-prune retention) | Tree arc; not discovery | Clear; not a return slot | No |
| Resolved duplicate whose endpoint hash is already admitted | Resolved arc | Return slot only if every slot is this class and the probe qualifies | No |
| Unresolved duplicate at first seal | No arc; mark source hash | Clear | No |
| Prune-drop, regression, or no capture | No arc | Clear | No |
| Expected slot with no outcome at seal | No arc | Clear | Yes |

`saw_unresolved` does not veto a slot that already has a resolved endpoint at first seal. A post-seal match does not clear the frozen mark and does not add an online arc. V1 marker bytes and V1 batches use the existing fresh-run rejection. Tests that seal must pass the same staged summary; their offline occurrence-map assertions stay. List every edited fixture assertion.

Admit a batch’s arcs before deciding qualification, including batches that will clear the streak. Probe only after admission, and only when every slot is a resolved duplicate and there is no new hash. A non-qualifying batch still updates the graph and then clears the streak, so an exit arc cannot be skipped by the probe optimization.

### 3. Blocking — checkpoint latch uses the wrong inclusion oracle and can fail a legal graph

**Plan location:** `01-online-evidence.md` persistence and caps; `03-runner-recovery-and-docs.md` checkpoint and failures.

**Evidence:** The addendum states that `effective_checkpoint_seq` (`experiment.rs` around 2514) includes queued replay and is not a ledger inclusion oracle, and that Fast completions arrive out of dispatch order (`experiment.rs` 1182–1250). Resume restores plateau state, adopts every stored tree row, then replays queued intents. The same job can become a duplicate only after Fast reorder. The plan latches unavailable when that effective bound is ahead of the loop prefix, and it sends mismatched endpoints down the data-loss path. A canonical hash is 64 hex digits (`docs/loop-detection.md` line 30), so one arc is 64 bytes of hash material. The 32,768-arc admission cap is exactly 2 MiB of hash pairs before postcard overhead, vertex records, or the unresolved set. The checkpoint cap is 2 MiB.

**Failure mode:** The first Fast checkpoint that still has queued work latches the signal off even though the applied prefix has no hole. Replay then correctly skips loop updates, so Fast never keeps a deterministic signal across a normal checkpoint. A resolved endpoint that is already an adopted tree row, but whose creating batch has not yet been folded into the loop prefix, is treated as corrupt and takes the data-loss path. A graph that passes the structural preflight still cannot be encoded under 2 MiB, so checkpointing a successful batch fails the run.

**Correction:** Keep degradation, but trigger it only on a real prefix hole. Latch `incomplete sequence` when a sealed sequence less than or equal to the last applied loop sequence has no first-seal summary, or when resume adopts a tree row that no remaining WAL intent will seal and whose hash is absent from the restored graph. Sequences above `next_expected` stay out of the graph until their own seal; they do not latch. Do not compare against `effective_checkpoint_seq`. An endpoint whose id and hash disagree with the stored node remains corrupt. An endpoint that is in the adopted tree but not yet in the loop prefix is simply not admitted yet. Preflight the encoded loop payload with the vertex and arc caps. Over the 2 MiB cap, or over the structural caps, set `capacity exceeded`, persist that latch without a graph body, and let the existing checkpoint succeed. Decode of an oversize or unordered payload remains corrupt.

### 4. Blocking — offline comparison is assigned to the wrong crate

**Plan location:** `01-online-evidence.md` acceptance.

**Evidence:** The pure module is `orch_core::loop_signal`. The reference analyzer is `orch_server::loop_analysis::{load_graph, analyze}` (`docs/loop-detection.md` 76–84). Server code already consumes `orch_core` types (`experiment.rs` imports and `plateau.rs`), so the dependency runs from server to core.

**Failure mode:** The orch-core test takes a dev-dependency on orch-server and the workspace cycle fails the build gate, or the test reimplements SCC membership and never calls `analyze`.

**Correction:** `cargo test -p orch-core loop_signal` asserts probe fixtures only. Put the comparison in `crates/orch-server/tests/plateau_loop_signal.rs`: same admitted arcs and complete first-seal evidence, and the parent’s sorted terminal member set equals that parent’s terminal cyclic component from `analyze`. Do not require the online probe to emit the full offline report or its witnesses.

## Improvements

### 1. Improvement — multi-hop return is not locked by tests

**Plan location:** `01-online-evidence.md` bounded probe and acceptance.

**Evidence:** A cyclic SCC is mutual reachability, including a walk longer than one edge (`docs/loop-detection.md` 59–62). The listed probe tests are a self-edge and a two-state return. “Walk those bounded reverse arcs once” can be implemented as a one-hop filter and still pass.

**Failure mode:** A three-state soft-lock never qualifies, so the signal misses the closed sets the offline definition counts.

**Correction:** Qualify when one iterative reverse search from the parent, over arcs collected inside the forward set, reaches every forward-reachable vertex, the set has two or more vertices or a self-edge, and no visited vertex has a frozen unresolved departure. Add A→B, B→C, C→A, probed from A, expecting sorted `{A,B,C}`.

### 2. Improvement — the end-to-end selection check can pass without a priority change

**Plan location:** `03-runner-recovery-and-docs.md` fake-backed checks.

**Evidence:** The third return must show a “changed hint or selection.” `build_intent` already changes `length_hint_frames` when the ladder leaves L0 (`experiment.rs` 1366–1382). Package 2’s unit test checks the decrement, but this is the test that the penalty actually moves the frontier.

**Failure mode:** The new event and one earlier level satisfy the fake while the next selected node is still inside the SCC.

**Correction:** Keep a selectable root-side candidate outside `{A,B}`. Assert the next selection is that outside candidate, both SCC members’ priorities drop by exactly 0.25, and their visit fields are unchanged. Assert a seventh qualifying return emits no further level change and the penalty stays 1.0.

### 3. Improvement — unchanged-behavior parity is aimed at a test the base commit does not have

**Plan location:** `04-execution-handoff.md` parity and existing assertions.

**Evidence:** At `36263da`, `loop_parity` `legacy_transcript` already passes and is the base transcript. Package 4 also says to add a slow-progress transcript to both scratch checkouts and to keep `seed_gate`, chaos, and pause/resume.

**Failure mode:** The agent compiles a new test into the detached base worktree, or retunes the streak rules until `seed_gate` and `plateau_ladder` keep their old trajectories.

**Correction:** Compare the existing `loop_parity` lines to the base and record the first divergence caused by an earlier level or a reduced priority. Prove “discovery stays unpenalized” with a feature-branch fake that expects no `loop-stall-detected` and no priority delta. Do not add that test to the `36263da` tree. Keep recovery suites mandatory for gaps, latch, and no-signal paths. If an existing scenario newly qualifies, put that assertion in the changed-behavior list instead of weakening the signal.
