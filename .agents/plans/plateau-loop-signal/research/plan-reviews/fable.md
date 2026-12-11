# Plan review: plateau-loop-signal

**Scope.** I read `00`–`04` and `research/brief.md` (plus `research/verified-addenda.md`, which `00` links as evidence), and checked the citations against the repo by reading source. I did not run any commands, so the plan's base results (fmt, build, parity hash, Clippy failure, the 262,144-case probe) and the existence of commit `cec91b9` are not re-verified. I did not open `research/plan-reviews/`.

## Citations that check out

- **Plateau:** `advance_one_stall_window`, `set_completed_stall_windows`, `set_level` and the L4 version bump are at `crates/orch-core/src/plateau.rs:375-397`; improvement semantics are at `:214-234`.
- **Policy:** the shared priority path and L3 bonus are at `policy/mod.rs:165-242`; softmax divides the adjusted priority by temperature (`softmax.rs:56`); UCB uses raw visits (`ucb.rs:82-86`).
- **Runner:** both commit paths end in the same tail of seal, counters, `batch-completed`, `observe_score`, `maybe_rebin`, goal (`experiment.rs:1755-1799`, `2171-2206`). Score events use the post-increment expansion count (`:1760`, `:2234`). `effective_checkpoint_seq` is at `:2514`.
- **Transition log:** `seal` writes a row even with zero occurrences (`transition_log.rs:439-450`, `224-268`); `MAX_JOBS` is 256.
- **Crash points and verdicts:** the four named crash points exist (`experiment.rs:91-119`); `MidBatchCommit` needs at least two scorable jobs (`:1598`); `JobVerdict::Ok` exists (`orch-sched/src/driver.rs:65-72`).
- **Defaults:** `max_expansions` 0, `max_nodes` 1,000,000, gamma 0.3, alpha 1.0 (`types.rs:359-393`), so "0.83 visit units" and "a quarter of the score range" are right.
- **Size arithmetic:** 32,768 × 32 + 131,072 × 6 = 1,835,008 bytes.
- **Named tests and targets:** every existing test in the `04` table exists under that name; `tier2_chaos` is at `bins/orchestratord/tests/`; W4.5 is at `03-m4.md:137`.

## Findings

### F1 — high — Loop-driven steps can reach the irreversible L4 re-bin in about 12 batches
- **Where:** `02` §Threshold and effects ("accelerates one step per confirmed streak"); `01` §Recurrence (clear and re-confirm, component replacement).
- **Evidence:** each crossing calls `advance_one_stall_window` (`plateau.rs:375`). A confirmed set clears on any non-qualifying member batch and re-confirms after three more; `01`'s own example (`{A,B}` to `{A,B,C}`) is a second crossing. Nothing bounds crossings per stall episode. Entering L4 bumps `feature_map_version` (`plateau.rs:393`), and `coarsened_map` applies one more coarsening pass per version (`experiment.rs:2766`), with a cell-mirror reset (`:2297`). The score lane needs 4 × `window_n` = 800 observations at defaults.
- **Fix:** allow at most one loop-driven step per improvement epoch, or cap the loop lane at L3 so only genuine score windows enter L4. Persist that state in `LoopSignalCheckpoint`. Add tests: a second confirmation in the same epoch changes no level, and the loop lane never increments `feature_map_version`.

### F2 — high — Interaction with existing all-duplicate exhaustion and duplicate-route visits is missing
- **Where:** `02` §Threshold and effects; `03` §Documentation deliverables; `03` §Fake-backed checks ("high exhaustion limit").
- **Evidence:** the base already penalises exactly these batches:
  - Each routed duplicate increments the target's visits (`commit.rs:329-333`).
  - A parent is evicted after `exhaust_after_dup_expansions` (default 8) or at `max_visits_per_node` (default 64) (`commit.rs:384-390`, `types.rs:392-393`).
  - At k=16 a two-state loop adds about 17 visits per batch, so the visit term is already near 0.9–1.2 by batch three and the member is evicted around batches 4–8. The new 0.25–1.0 decrement acts only in that short window.
  - The only planned end-to-end fixture disables exhaustion and zeroes UCB exploration, so nothing shows the signal matters at defaults.
- **Fix:** make this a required section of `docs/plateau-loop-signal.md`, with the arithmetic at defaults. Add an efficacy test on a default-like config (closed region plus one outside candidate) asserting a concrete improvement over the pinned base, with base numbers recorded. If no improvement shows at defaults, the plan must say whether the constants change or the ladder step is the only intended effect.

### F3 — high — "Three consecutive qualifying batches" has no defined scope
- **Where:** `01` §Recurrence ("Nonqualifying batches clear provisional evidence"); `02` §Threshold.
- **Evidence:** the text reads as globally consecutive in applied order. The default is Fast with two in-flight batches (`types.rs:488-489`), so any interleaved batch from a healthy frontier node resets the streak. After confirmation the rule flips and non-member batches are neutral. Any improvement anywhere also clears everything. An implementer cannot tell whether the asymmetry is intended, and under global consecutiveness the signal rarely fires unless the whole frontier is the loop.
- **Fix:** state the rule explicitly. I recommend that only batches whose parent hash is in the provisional set advance or clear the streak, and that non-member batches are neutral, matching the confirmed phase. Add two tests: interleaved non-member discovery does not reset the provisional streak, and a member batch with a novel child does.

### F4 — high — The base-parity harness in `04` cannot be built as written
- **Where:** `04` §Transcript procedure, the paragraph after the script.
- **Evidence:** it names three tests (`flat_score_new_states_base_parity`, `confirmed_component_changes_next_intent`, `ordered_resume_replays_loop_threshold_once`) without saying which file they live in. It asks for "tagged logical intent records" and "checkpoint feature-map versions" with no tag names, no format, and no command. It requires the same fixture in the base worktree without saying how it gets there, and the shell script only handles `legacy_transcript`.
- **Fix:** name the file (for example `crates/orch-server/tests/loop_signal_parity.rs`, restricted to APIs that exist at `36263da`). Define the tags (`PARITY_INTENT seq parent hint level overrides`, `PARITY_CKPT feature_map_version`). Add the `cp` into the base worktree and the extra run and `diff -u` lines to the script. Say which of the three tests are branch-only (runner-local in `experiment/transition_tests.rs`) and which run on both revisions.

### F5 — medium — Three batches can mean three samples
- **Where:** `01` §Ordered coverage ("at least one slot"); `02` §Threshold.
- **Evidence:** `k_per_expansion` may be 1 (`types.rs:594`). With k=1, three no-op bursts from a leaf with no retained children confirm a singleton self-loop, apply the penalty and step the ladder. That is slow progress misclassified as a loop, compounded by the hash-aliasing caveat in `docs/loop-detection.md:94-96`.
- **Fix:** add a workload-agnostic minimum on return observations across the streak (for example at least 16 return slots as well as three batches), persist the counter, and test k=1 (no confirmation at three batches) and k=16.

### F6 — medium — Unresolved marks are permanent while regressions are forgiven
- **Where:** `01` §Admission ("Retain the unresolved-source mark"; "do not … permanently veto the source").
- **Evidence:** a regression discard records nothing (`commit.rs:337-345`), so it is a one-batch gap. If the same discarded hash appears twice in one batch, the second sibling is flagged duplicate (`experiment.rs:1559-1562`) with no route (`commit.rs:79-86`), which is an unresolved duplicate. That marks the parent forever, and the probe rejects any set containing a marked state. The same underlying fact therefore gives two different outcomes depending on k and ordering.
- **Fix:** either treat a first-seal unresolved slot as a per-batch coverage gap like the other row, or define when the mark clears (for example when the stored unresolved hash is later admitted with an arc from that source). Add a test for the regression-plus-sibling-duplicate case followed by three clean batches.

### F7 — medium — Contract vocabulary an implementer must guess
- **Where:** `01` §Admission table and §Ordered coverage; `03` §Fake-backed checks.
- **Evidence:**
  - "The eligible set" is used twice in the table and never defined.
  - "Each unavailable reason" is to be exercised, but the reasons are not enumerated.
  - No signatures are given for `loop_signal`, `LoopBatch` or `SealedLoopBatch`.
  - The probe caps do not say whether they count the reachable closure or traversal steps.
- **Fix:**
  - Define the eligible set as the probed forward set from the parent.
  - List the unavailable enum: vertex cap, arc cap, sparse cap, resume coverage gap, future endpoint, terminal partial checkpoint.
  - Give a signature sketch for admit, restore and snapshot, including the admit result (threshold crossed, member set, count).
  - Define the caps as "reachable set larger than 1,024 hashes, or more than 8,192 total out-arcs", so the result is order-independent.

### F8 — medium — "Log" has no mechanism in `orch-server`
- **Where:** `01` §Ordered coverage ("Log the first transition"); `03` §Checkpoint ("Log the reason", "Log gaps"); `04` ("unavailable diagnostic").
- **Evidence:** `tracing` is a dependency of `bins/orchestratord` only; I found no logging in `crates/orch-server/src` or its manifest.
- **Fix:** pick one. I recommend a best-effort `loop-signal-unavailable` event carrying `reason` and `batch_seq`, emitted once, with its ordering stated relative to the other events and a test asserting it. If instead `tracing` is added to `orch-server`, say so.

### F9 — medium — The graph cap silently disables the signal on long runs
- **Where:** `01` §Ordered coverage (32,768 hashes, permanent latch).
- **Evidence:** the default node budget is 1,000,000 (`types.rs:359`), so default runs lose the signal for good after about 3% of that. The plan acknowledges the overflow but treats it only as a log line.
- **Fix:** document this prominently as a scope limit, surface it through the F8 event, and record the trade-off behind the constant (checkpoint bytes versus coverage). Add one integration test that a latched run reproduces base escalation exactly.

### F10 — medium — The strict Clippy gate fails at base and the remedy is conditional
- **Where:** `04` §Integration gates and §Stable Clippy baseline.
- **Evidence:** the plan itself says `cargo clippy … -D warnings` fails at `36263da`, and that `cec91b9` is "outside the plan base". The implementer cannot ask what to do if that commit is unreachable.
- **Fix:** give a deterministic rule: run `git cat-file -e cec91b9` and cherry-pick it as the first isolated commit if present. If absent, apply the two named lint fixes by hand (`input_synth/grpc.rs` `chunks_exact`, `orch-sched/src/metrics.rs` atomic update) in an isolated commit. State that parity still pins `36263da`.

### F11 — medium — The parity script does not check the pre-divergence prefix
- **Where:** `04` script, `if rg -q … loop-stall-detected` branch.
- **Evidence:** when the legacy fixture qualifies, the script saves a diff and passes; the "preserve its pre-divergence prefix" rule is left manual. `PARITY_NODE` lines are final state (`loop_parity.rs:55-70`), so only `PARITY_EVENT` lines have a comparable prefix. The script also assumes `rg` is installed.
- **Fix:** in that branch, cut both event transcripts at the line before the first `loop-stall-detected` and `diff -u` the prefixes as a hard failure. Use `grep -E` or state the `rg` prerequisite.

### F12 — low — Format-migration details
- **Where:** `03` §First seal and §Checkpoint.
- **Evidence:**
  - `PlateauCheckpoint` derives `Copy` (`orch-checkpoint/src/lib.rs:75`); adding vectors inside it will not compile.
  - The plan does not say whether `CheckpointV1` and `TransitionBatchV1` are renamed.
  - The V1-rejection error kind and message are unspecified, so tests cannot assert them.
  - `transition_log.rs:572-573` currently asserts that version 2 is rejected and must flip.
  - No checkpoint size limit exists in the repo, and `seen` is already unbounded, so "below 2 MiB" and "decoding limits explicit" have no stated basis.
- **Fix:** make the loop snapshot a sibling field on the checkpoint (or drop `Copy`). Name the V2 types. Specify `CheckpointError::Mismatch` with fixed text containing "fresh run" and the matching transition-log error. Define the decode limits as named constants equal to the graph caps.

### F13 — low — Deterministic replay changes the score-lane input without a test
- **Where:** `03` §First seal step 2 ("use the first seal's score and goal inputs").
- **Evidence:** base replay recomputes `best_committed` (`experiment.rs:2182-2186`). Frozen inputs are a sound choice but change what the score lane sees on replay of a sealed, uncheckpointed batch.
- **Fix:** add a runner-local test: a sealed batch replayed after `AfterCommitBeforeCheckpoint` feeds the frozen score bits and yields stall counters identical to the uninterrupted arm.

### F14 — low — Readiness and wording
- **Where:** `00` status; `04` first paragraph; `04` step 4 and last paragraph.
- **Evidence:** `00` says "Ready" while `04` says to complete reviews and panel confirmation before implementation, which a literal implementer could read as a stop. "Both documentation surfaces" does not match the five targets in `03` (two new docs, the `loop-detection.md` amendment, README, W4.5). `02` ties the selection penalty to `max_level = 0` without flagging it as a documented behaviour.
- **Fix:** after disposition, set the status to "Approved for implementation" and delete the pre-implementation sentence. Replace "both" with the enumerated list. Add the `max_level = 0` coupling to the design-note checklist.

## Verdict

**Not ready to hand off as written; revise, then go.** The repo citations are accurate and the evidence, seal and recovery design is careful. Four things block an implementer who cannot ask questions:

- **F1:** unbounded loop-driven climbing into the one-way re-bin.
- **F2:** no account of the existing exhaustion and visit mechanisms, which is the core of the required design note.
- **F3:** the undefined streak scope.
- **F4:** a parity harness that cannot be built from the text.

F5 and F6 are the main false-positive and false-negative risks and need a decision plus tests. F7–F11 are specification gaps that are cheap to close.
