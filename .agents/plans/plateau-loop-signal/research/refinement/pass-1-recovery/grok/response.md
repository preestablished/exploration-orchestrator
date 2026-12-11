The commit-boundary design can be executed only after the seal snapshot, coverage classes, and resume cursor are made one authority. As written, a coding agent can freeze the wrong facts, latch the signal on ordinary prunes, or rebuild a different graph after resume.

## Coverage map

Operator outcome: live soft-locks lose priority faster; flat scores with new states do not; ordered replay stays deterministic; Fast may degrade. No flag, no shared-proto change, no hash change.

| Requirement | Plan location | Acceptance | Coverage |
|---|---|---|---|
| Online loop/SCC from tree + duplicate edges, bounded, not a store scan | 01 Inputs, Bounded probe | `cargo test -p orch-core loop_signal`; offline comparison on complete first-seal input | Specified |
| Distinguish closed returns from discovery / slow progress | 01 Recurrence; 02 Threshold | Flat-score new states; scripted novel flat-score run | Specified |
| Unresolved observations vs coverage gaps | 01 Inputs; 03 summary classes | Missing slots, unresolved, mixed batch | **Split.** Latch vs batch-local disqualification is not tied to commit outcomes |
| Priority drop without fake visits; one early ladder step per streak | 02 | Priority, visits, UCB, coincident boundaries | Specified for pure policy; runner must apply it from the sealed snapshot |
| Events: existing stall/escalation semantics; new local loop event; not recovery input | 02 Events; 03 helper order | Event order tests; chaos compares state, not delivery | Specified |
| No new wire config | 02 | Docs only; catalog unchanged | Specified |
| Deterministic checkpoint/resume | 03 Checkpoint; 04 parity | Pause/resume, chaos points, no double apply | **Incomplete.** Cursor, latch stickiness, and discovery source lack oracles |
| First seal independent of later ledger edits | 01 Freeze; 03 First seal | Fast reclassification fixture | **Incomplete.** No immutability criterion once `record` runs after seal |
| Failures and resource limits leave ordinary plateau | 00 Selected design; 01 availability; 03 failures | Pre-seal failure; Fast gap | **Incomplete.** Oversize checkpoint and post-seal crash are unspecified |
| Docs: signal note + dated plateau amendment + loop-detection scope | 03 Documentation | Definition of done | Specified as deliverables, no review oracle |
| Gates, deliberate golden/assertion edits, base parity | 04 | Gate list; three-room transcript `7c8d84a2…` | Specified; first divergence is undefined if expansions change before any loop |
| Local types only; stop if a shared proto is required | 00; 03 | None beyond the stop rule | Satisfied by the cited open event payload and postcard checkpoint |
| No Observatory, live store, private traces, or hash change | 00; 04 | Exclusion only | Specified |

## Findings

### 1. Blocking — first-seal snapshot is not a single classification rule

**Plan location:** 03 “First seal and commit order”; 01 “Inputs and data ownership” and “Recurrence and invalidation”.

**Evidence:** `seal` today only sets `sealed` and returns `()`. `record` can still change a sealed row: `matched` sticks with `or`, while `saw_unresolved` stays set (`transition_log.rs` 401–450). Addenda: the event list is not the canonical observation map, and a sealed row can change on replay. The commit loop `continue`s on adoption before any later per-slot record (`experiment.rs` 1938–1963) and drops prune-drop jobs with no arc (`1982–1987`). Observations are keyed by `job_idx` on the `scorable` zip, not by a dense class list. `MAX_JOBS` is 256.

**Evidence gap:** this packet never shows `merge`’s post-CAS value, which jobs are excluded from `scorable`, or the existing order of `seal` versus the job loop.

**Failure mode:** The agent builds the summary from emitted events or from a pre-loop copy, sorts classes independently of `job_idx`, and treats `saw_unresolved` as unresolved even when `matched` is already set. Adoption’s `continue` omits the retained child, so the sealed slot list disagrees with the tree. Prune-drop, guest hang, regression, or “other” is then implemented as the same incomplete-coverage latch as a missing slot, which clears the graph for the rest of the experiment. A second CAS writes the summary before `sealed`, and a crash leaves a row the V2 rule calls corrupt.

**Correction:** One seal merge writes `sealed` and the first summary together. Inside that closure, classify each `scorable` `job_idx` from the merged observation map plus the retained/adopted id list accumulated before any `continue` or drop:

- `resolved` if `matched` is set, even when `saw_unresolved` is set; store that endpoint id
- `unresolved` if the observation exists and `matched` is absent; mark the parent hash; disqualify the batch only
- `other` for prune-drop, exhausted retain that is not a duplicate, regression, and no-capture; no arc, or a tree arc when a row was retained; disqualify the batch only
- `missing` only for an expected `scorable` slot with no outcome; this is the coverage latch

Expected slots are that `scorable` set, stored as `(job_idx, class)` pairs with endpoint ids only for `resolved`. Later `record` merges may change the occurrence map and must leave the summary bytes unchanged. Replay of an unsealed row finishes the same bookkeeping and then seals; it must not invent a second projection from the tree. Offline decode must still read V1 observation maps and ignore a V2 summary.

### 2. Blocking — resume cursor can admit a different history than the sealed prefix

**Plan location:** 03 “Checkpoint and failures” and the replay skip rule; 01 sequence rules; 04 chaos list.

**Evidence:** `effective_checkpoint_seq` is the queued replay low-water, or `batch_seq` if the queue is empty (`experiment.rs` 2514–2518). Addenda: that value is not a ledger inclusion oracle under Fast, and fresh versus restored Fast histories can already differ. `resume` rebuilds every store node into the tree and `SeenMap` before replay (`765–966`). Checkpoint is specified after completed batches, not mid-commit. WAL entries below `checkpoint.batch_seq` are deleted rather than replayed (`994–1003`).

**Evidence gap:** bootstrap’s initial `batch_seq` is not in the packet. `CrashPoint::AfterCasPut` and `AfterCommitBeforeCheckpoint` are named but not defined relative to seal CAS, in-memory apply, and checkpoint CAS.

**Failure mode:** The agent treats `checkpoint.batch_seq` as “batches already in the graph.” A sealed batch inside the checkpoint horizon is never replayed and never applied, so the next batch is judged on a graph missing that transition. The “effective bound ahead of prefix” check runs only at encode, after a later batch has already raised the ladder. A lower replay sequence is run through the normal “nonqualifying batch clears the streak” path. After a durable seal and a crash before apply, “summary already exists” is treated as already applied, so the threshold batch never counts. The partial-batch sentence is implemented by snapshotting an unsealed commit.

**Correction:** Persist `next_expected` on the loop checkpoint and do not derive it from `effective_checkpoint_seq`. Check order for every commit path: sticky unavailable; `seq < next_expected` returns with no mutation and no loop event; `seq > next_expected` latches incomplete sequence, drops graph and streak, and leaves score plateau running; `seq == next_expected` admits once and then advances `next_expected`. Run that same ahead-check before admitting the next batch and again before encode. Advance the cursor only after seal and in-memory apply both succeed. A sealed, unapplied sequence still in the WAL is applied once from its stored summary. A sealed sequence already inside the checkpoint horizon, with the cursor behind that horizon, latches at the next checkpoint instead of being reconstructed. Unsealed work stays in the WAL. Set bootstrap `next_expected` to the first real batch sequence before the initial checkpoint. Name the chaos brackets: after seal CAS before apply, after apply before checkpoint CAS, and after checkpoint CAS.

### 3. Blocking — resume rebuilds loop facts from the tree the checkpoint is supposed to replace

**Plan location:** 03 “resume restores the graph… without inserting any adopted rows” versus “Validate snapshot hashes against exact matching tree rows”; 01 discovery and endpoint rule.

**Evidence:** Resume inserts post-checkpoint nodes into `SeenMap` and the tree before any replay (`854–906`). Addenda: an exhausted retain can add a row for a hash `SeenMap` already holds, so a new row is not first admission of a canonical hash. Adoption identity is parent, burst, and hash (`1938–1944`). Package 1 vertices and the penalty are canonical hashes; the summary stores node ids. Package 1 sends a resolved endpoint that is not already in the logical graph and not a retained child of this batch down the data-loss path.

**Failure mode:** Discovery is implemented as “hash absent from `SeenMap` / tree.” On replay the novel row is already present, so a discovery batch looks like a closed return and the streak increments. “Exact matching” is implemented as a bijection and rejects a healthy resume that has post-checkpoint nodes. A Fast duplicate whose target is already in the store but outside the loop prefix is treated as corrupt metadata and takes the data-loss path, which removes ordinary plateau as well. Checkpoint membership is stored as node ids, so alias rows that share a hash do not match `with_loop_penalty`.

**Correction:** The checkpoint graph, unresolved-source set, member set, and streak are the only loop state. Member keys are canonical hashes. Project a sealed summary by looking up only its retained and endpoint ids; add those arcs into `LoopSignal`. Do not scan the rebuilt tree for extra arcs and do not use `SeenMap` for discovery. Decode-time checks are order, caps, streak bounds, members ⊆ graph, and `next_expected`. After tree rebuild, every graph hash must equal some node `state_hash`; extra tree nodes are expected; a missing hash or a hash/id mismatch is data-loss. An endpoint that exists in the tree but outside the loop prefix is an incomplete prefix: latch unavailable and keep score-based plateau. It is not data-loss.

### 4. Blocking — capacity and a stuck latch do not fail closed into ordinary plateau

**Plan location:** 01 availability and the 2 MiB cap; 03 encode path; 00 “resource limits remove the loop adjustment”.

**Evidence:** Checkpoint encode failure returns through `checkpoint().await?` (`2527–2528`). Preflight allows 8,192 vertices and 32,768 arcs, which can encode past 2 MiB. Unavailable state is required to survive resume, but replay is also specified as the route that inserts facts.

**Failure mode:** The agent fails the run when the loop blob exceeds 2 MiB, or drops the blob and encodes `active` with an empty graph. Resume then treats replayed batches as a fresh graph. A latched experiment is reactivated because only `seq < next_expected` is special-cased, not `availability != active`.

**Correction:** Before encode, if the loop blob would exceed 2 MiB or the structural preflight fails, set availability to capacity exceeded, clear streak and graph, and checkpoint that latch. Decode of a latch restores it and the shared helper returns before admission, events, and penalty. Penalty stays derived from the streak and is applied only while availability is active. Ladder level is left where the last successful observation put it.

### 5. Blocking — the post-seal helper can move or duplicate score and expansion side effects

**Plan location:** 03 helper order; 02 “score and goal take precedence” and event timestamps; 04 parity.

**Evidence:** Duplicate events are emitted from the pre-seal load/record path with the current `expansions` value (`1911–1917`, `2438–2456`). The base parity transcript is GoalReached at expansion 619 with 4,784 duplicate-transition events. Score improvement and goal must suppress loop acceleration even when the topology is a return (02).

**Evidence gap:** the packet does not show the current call sites of the expansion increment, `batch-completed`, `apply_stall_observation`, or `maybe_checkpoint`.

**Failure mode:** The new helper increments expansions a second time and emits `duplicate-transition` again, so parity diverges on batch 1. Loop confirmation is updated before the score observation, so a return that also improves the score still emits `loop-stall-detected` and can step the ladder before the reset. The probe runs on the pre-admission graph, so the first intent after the third return still has the old priority.

**Correction:** Keep the existing expansion increment, `batch-completed`, and duplicate-transition emissions at their current sites. Make the helper the only plateau observation site for both commit paths: project the sealed summary, admit it under finding 2, apply today’s score observation, and only if this batch is not a goal and not an improvement, update the streak and maybe step once. Probe the graph after admission. `build_intent` then reads that committed penalty. Parity’s first allowed divergence is the first earlier escalation or priority change, not the expansion count or the duplicate-transition count.

### 6. Improvement — recovery tests do not state the Fast and crash oracles

**Plan location:** 03 “Fake-backed checks”; 04 “Fast replay may produce a different history”.

**Evidence:** The existing Fast fixture reclassifies a sealed regression on ordered replay. Addenda already records that fresh and restored Fast histories differ. Package 3 names the crash points and “no double application” without the expected prefix after each point.

**Failure mode:** The agent buffers Fast commits to force a contiguous SCC, or asserts full fresh-versus-resume equality and “fixes” base scheduling. Crash injections pass while apply sits outside the window they are meant to cover.

**Correction:** For the existing Fast fixture, assert prefix-only or latched-unavailable behavior, no double apply, and no data-loss. Do not require the resumed trajectory to match uninterrupted Fast. For each named crash point, assert one of: no signal yet and ordinary failure metadata, exactly one apply from the stored summary, or checkpoint state reused with `seq < next_expected` ignored. Add one resume case that starts from a latched checkpoint and shows the following batches do not restore a penalty.

No second architecture is required. These corrections keep the sealed snapshot, the bounded graph, and the score ladder, and they make resume a replay of that snapshot.
