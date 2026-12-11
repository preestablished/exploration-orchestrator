# Plan review: loop detection (`.agents/plans/loop-detection/`)

Reviewed `00-overview.md` to `04-execution-handoff.md`, `research/brief.md` and `research/verified-addenda.md` against the repo at `6f54753`. This was read-only: nothing was compiled or run, and `research/plan-reviews/` was not opened.

## Claims that check out

These plan and brief citations match the source:

- **Commit rule 1:** `ChildCommit::duplicate_route` exists (`commit.rs:83`), and the live path's `_ =>` fallback also catches prune-drop (`experiment.rs:1664-1667`).
- **Replay route:** `commit_replayed` takes the route from `SeenMap` (`experiment.rs:1969`), and `SeenMap::insert` keeps the first node (`mirror.rs:110-117`).
- **Occurrence key:** `JobResult.job_idx: u32` exists (`orch-sched/src/driver.rs:107`).
- **Bounds:** `k_per_expansion` is limited to `1..=256` (`types.rs:594`), and the response length is checked against `k` (`orch-driver/src/input_synth.rs:318`, via `guarded_propose` at `experiment.rs:1433`).
- **Checkpoint:** `decode_checkpoint(bytes, experiment_id, config_hash)` matches the planned use (`orch-checkpoint/src/lib.rs:174`); `CheckpointV1.batch_seq` is `effective_checkpoint_seq()` (`experiment.rs:2500`).
- **Termination:** the final checkpoint runs on every non-crash, non-ownership-lost exit (`experiment.rs:1082-1094`); budget and stop paths drain (`:1173`, `:1263`).
- **Node rows:** `NodeMeta` carries `expand_count`, `status` and `experiment_id`; attrs carry `synth.state_hash`; the root goes through the same envelope (`experiment.rs:696-727`).
- **Gates:** the handoff command list matches `.github/workflows/ci.yaml:27-41,71-74`, and all five named test targets exist.

## Findings

### F1 — blocker — New crash points must satisfy the existing "no lattice hole" assertion
- **Where:** 01 §Acceptance ("Add proposed `CrashPoint::AfterDuplicateObservation` and `CrashPoint::AfterTransitionSeal` … including … `CrashPoint::ALL`").
- **Evidence:**
  - `chaos_resume.rs:159-166` iterates `CrashPoint::ALL` over two seeds and asserts `crashes > 0` for each point.
  - `CrashOnce` fires only on the *n*-th hit, with `remaining: 1 + (crashes + seed) % 3` (`chaos_resume.rs:86`), so a point must be reached up to three times in one incarnation on `GridWorld::three_room`.
  - `AfterDuplicateObservation` fires only when a duplicate is observed. The plan never establishes that the grid run reaches it often enough, and does not say whether it fires for unresolved observations.
  - `ALL` is typed `[CrashPoint; 12]` (`experiment.rs:106`).
  - `tier2_chaos.rs:111` uses `ALL` for the `full` lattice.
- **Fix:**
  - State that `ALL` becomes `[CrashPoint; 14]`, and add both variants to `as_str`.
  - Specify exact placement: `AfterDuplicateObservation` immediately after each successful observation write, matched or unresolved, on both paths; `AfterTransitionSeal` immediately after the seal write and before `batch-completed`.
  - Add an explicit gate: `cargo test -p orch-server --test chaos_resume` must pass with no lattice hole at either point for seeds `0x5EED` and `0x5EF4`.
  - Give a fallback: if the three-room run produces too few duplicates, fire the crash check on every observation write, including replay re-validation. Do not weaken the assertion.

### F2 — blocker — "Lost response" and "exhausted retry" tests cannot be built with the existing fault injector
- **Where:** 01 §Acceptance ("Exercise a write committed with a lost response, an exhausted retry, and a sink outage. Inject an ordinary error after a successful observation write.").
- **Evidence:**
  - Fake faults are decided before the mutation is applied (`orch-fakes/src/snapshot_store.rs:357`), so there is no apply-then-fail mode.
  - Fault streams are keyed by `(target, operation)`, not by request identity (`fault.rs:404-408, 428-434`). An error rate on `put_metadata` also hits checkpoint and WAL puts.
  - `with_one_shot_error` fires only on the second call of the operation stream (`fault.rs:514`).
- **Fix:** Prescribe the mechanism. Add a test-local store wrapper in `crates/orch-server/tests/support/mod.rs`:
  - It implements `AsyncStore + SyncStoreAccess + Clone` and delegates to `SyncAdapter<InMemorySnapshotStore>`.
  - It takes a scripted rule matching `MetadataKey::as_str()` prefix `orch/transitions/v1/`, with three modes: fail before apply N times, apply then return `Unavailable` once, and always fail.
  - State whether touching `orch-fakes` is allowed instead, and list the trait methods the wrapper must forward.

### F3 — high — A crate-private decoder conflicts with integration tests that inspect stored records
- **Where:** 01 §Owned storage ("Share a crate-private decoder from `transition_log.rs` with the analyzer") versus 01 §Acceptance ("Inspect stored records … check exact IDs/hash").
- **Evidence:** `crates/orch-server/tests/loop_detection.rs` is an external integration crate and cannot see `pub(crate)` items. `lib.rs:5-10` exposes only `pub mod` entries.
- **Fix:** Make `pub mod transition_log` export `TransitionBatchV1`, `DuplicateObservation`, `TransitionFormatV1`, `decode_transition_batch` and `decode_format_marker`. Alternatively, state that tests inspect records only through public `GraphInput` fields, and list those fields.

### F4 — high — The terminal-reason change is under-specified and guarded by a doc-sync test the plan does not mention
- **Where:** 01 step 4 ("proposed `REASON_TRANSITION_LOG_WRITE_FAILED` in the existing reason catalog"); 03 ("add the new terminal reason to `docs/runtime-terminal-reasons.md`").
- **Evidence:**
  - The catalog lives in `crates/orch-core/src/runtime_reasons.rs`, with a separate `CATALOG` (`:26`) and `FAILED_REASON_PREFIXES` (`:57`).
  - `cataloged_failed_reason` passes a message through only if it starts with a listed prefix (`:71-80`); otherwise it becomes `runtime-error: …`.
  - `orch-core/tests/runtime_reasons.rs:35` asserts the `## FAILED Prefixes` bullet list in the doc equals `FAILED_REASON_PREFIXES` in order.
  - The doc also has a five-column catalog table (`docs/runtime-terminal-reasons.md:17-25`).
  - `experiment.rs:81-84` re-exports the reasons.
- **Fix:** Pin all of the following.
  - The string value, for example `transition-log-write-failed`.
  - Insertion into both arrays, immediately before `REASON_RUNTIME_ERROR`.
  - A matching bullet at the same position and a table row.
  - The error is built as `ClientError::new(kind, format!("{REASON_TRANSITION_LOG_WRITE_FAILED}: …"))`, with the kind named.
  - The re-export from `experiment.rs`.
  - `cargo test -p orch-core --test runtime_reasons` added to package 1 verification, since the doc edit must land with package 1, not package 3.
  - Which reason applies to a decode, version or conflicting-occurrence failure ("reject … as data loss"): the new reason or `runtime-error`.

### F5 — high — The "documented" 512-byte key and 16 MiB value limits are not in this checkout or enforced by the fake
- **Where:** 01 §Owned storage ("Reject keys longer than the documented 512-byte UTF-8 limit before bootstrap or dispatch writes"; "enforce the 16 MiB metadata value limit").
- **Evidence:**
  - The only source is `verified-addenda.md:8`, citing "Snapshot Store API §1.5", which is not in the repo.
  - The only limit in code is `NodeAttrs::MAX_BYTES` for node attrs (`orch-clients/src/snapshot_store.rs:270`).
  - `MetadataKey::new` is unbounded (`:335`).
  - The only `experiment_id` check found is `is_empty` (`service.rs:196`).
- **Fix:**
  - Add `MetadataKey::MAX_BYTES = 512` and `MAX_METADATA_VALUE_BYTES = 16 * 1024 * 1024` in `orch-clients`, citing the external section.
  - Name where the check runs (top of `ExperimentRunner::start`, before the first `get_metadata`), the `ClientErrorKind`, and the message.
  - State the resulting `experiment_id` cap: 471 bytes for `orch/transitions/v1/{id}/{seq:020}`.
  - State that this is *not* a config-rejection catalog entry; otherwise `orch-core/tests/config_matrix.rs:280` and `docs/config-validation-rejections.md` must change too.
  - Add an acceptance test; there is none for this today.

### F6 — high — The baseline-versus-branch determinism comparison has no executable procedure
- **Where:** 04 ("compare baseline and branch tree hashes and plateau outputs. Filtering only the new event type from the branch projection should restore the baseline event sequence.").
- **Evidence:**
  - `event_sequence_hash` hashes every event with no filter (`tests/support/mod.rs:338-350`).
  - `seed_gate.rs:80` prints `seed-gate: tree=… events=…` only for same-build runs.
  - No tool captures a baseline; "plateau outputs" is undefined.
- **Fix:** Make it a scripted step.
  1. Before any source edit, run `cargo test -p orch-server --test seed_gate -- --nocapture` at `6f54753` and record the `seed-gate:` line in the PR evidence.
  2. Add `event_sequence_hash_excluding(sink, &["duplicate-transition"])` to `tests/support/mod.rs`, and print `seed-gate-filtered: events=…` from `seed_gate.rs`.
  3. Require the branch `tree=` and filtered `events=` to equal the recorded baseline byte for byte.
  4. Define "plateau outputs" as the `escalation-changed` and `stall-detected` event sequence, which the filtered hash covers, plus `plateau_ladder` passing unchanged.
  5. State that `evidence/phase5-m3-m4/seed-gate.txt` is historical and not to be regenerated.

### F7 — high — Replay re-emission rules are ambiguous
- **Where:** 01 step 3 ("Re-emit the observations loaded at replay start in ascending job-index order, including the unresolved projection when its diagnostic bit is set"; "project newly recorded observations after their successful write").
- **Open questions the implementer cannot resolve:**
  - When loaded observations are emitted: at resume, or when that batch's replay commit runs.
  - Which `ts_logical` they carry.
  - Whether a loaded observation whose job takes the duplicate branch again emits once or twice.
  - Whether an observation with `matched = Some` and `saw_unresolved = true` emits one event or two, and in what order.
  - Whether the live-path event comes before or after the legacy `node-pruned` (`experiment.rs:1682`, `:1986`).
- **Fix:** Add a small rule table.
  - *Live:* emit exactly one event per observation, immediately before the legacy `node-pruned`, with `ts = self.expansions`.
  - *Replay:* at the start of `commit_replayed` for batch `seq`, emit each loaded observation in ascending `job_idx`. Emit the unresolved projection first if `saw_unresolved`, then the resolved one if `matched.is_some()`.
  - A job already present in the loaded record emits nothing more in the per-job loop unless it newly resolves, in which case it emits only the resolved projection.
  - Give the expected event count for each acceptance scenario.

### F8 — high — Run-backed loop assertions have no independent oracle and no named fixture mechanism
- **Where:** 01 §Acceptance ("Use a controlled scorer/workload fixture if necessary to force ancestor, self and cross-branch returns"); 02 §Acceptance bullet 1 ("exact member hashes and node IDs").
- **Evidence:**
  - `FakeScorer` derives the hash from grid state and computes `duplicate` from its own seen set (`orch-fakes/src/scorer.rs:613-615`).
  - Sibling duplicates are flagged only by the runner on the live path (`experiment.rs:1540`); replay has no sibling check (`:1906`).
  - Hashes cannot be chosen through `FakeWorld`. An implementer will be pushed to paste the tool's own output as golden values.
- **Fix:** Specify the oracle and the fixtures.
  - *Oracle:* the test rebuilds the edge set from `query_nodes` plus decoded transition records and computes SCCs by naive transitive closure. It asserts equality with `LoopReport`, and hand-checks one small case.
  - *Self-return:* a child whose hash equals its parent's, giving `matched == parent`. State whether the grid's canonical hash excludes the frame counter so that a wall bump qualifies.
  - *Ancestor return:* move away and back.
  - *Cross-branch:* two parents reaching one cell.
  - *Missing route:* two same-hash siblings where the first is a regression or prune-drop discard, so `sibling_duplicate` is true and `seen.get` is `None`. This is the only fake-reachable unresolved case, and it is live-path only.
  - *Prune-drop:* requires `PruneAction::Drop` plus a pruning scorer result.
  - If the grid cannot produce a case, name the permitted fallback, for example writing transition records and nodes directly into `InMemorySnapshotStore`.

### F9 — medium — The uninterrupted-run seal assertion is unclear
- **Where:** 01 reader paragraph ("verifies sealed batch count equals expansions and that no sequence is missing, including an empty sealed record at the highest batch seq").
- **Evidence:** The highest batch may contain duplicates, so "an empty sealed record at the highest batch seq" cannot be guaranteed. On an on-goal stop the final batch is the goal batch (`experiment.rs:1216-1223`).
- **Fix:** Reword to the following assertion. For a deterministic run with `max_inflight_batches = 1` that ends normally, every `seq in 0..checkpoint.batch_seq` has a sealed record; the count equals `outcome.expansions` and `checkpoint.batch_seq`; and at least one sealed record has zero observations. If no such batch occurs naturally, assert the empty case with a dedicated fixture.

### F10 — medium — Record invariants and the merge truth table are prose only
- **Where:** 01 §Owned storage and step 2.
- **Evidence:**
  - `matched: Option<NodeId>` and `saw_unresolved: bool` allow the state `matched = None, saw_unresolved = false`, which has no stated meaning.
  - Rules for same key with a different `matched`, a sealed record gaining observations, and a parent mismatch are scattered across three paragraphs.
- **Fix:** Add a table of (existing, incoming) → result for:
  - absent;
  - identical;
  - unresolved → resolved;
  - resolved → different endpoint (keep the original);
  - differing parent or hash (error);
  - seal on sealed (no-op).
  
  State the invariant `matched.is_none() ⇒ saw_unresolved`. Name the schema-version constant and its value, and the exact fields of the format-marker struct.

### F11 — medium — The retry "established budget" cannot use `retry_rpc`, and conflict kinds differ from the plan's wording
- **Where:** 01 step 2 ("retry only inside the established budget"; "On an uncertain result, `AlreadyExists` or generation mismatch").
- **Evidence:**
  - `retry_rpc` blind-retries the same request (`orch-sched/src/retry.rs:12-19`), which the plan forbids for CAS puts.
  - The fake returns `FailedPrecondition` for both create-only and generation conflicts (`orch-fakes/src/snapshot_store.rs:595-609`).
  - `is_retryable` includes `Internal` and `DataLoss` (`retry.rs:71-79`), so a "data loss" rejection raised inside a retried closure would itself be retried.
- **Fix:** Specify a hand-rolled loop using `self.retry.retry_max` and `self.retry.backoff(attempt)`.
  - *Transient* (`is_retryable`): sleep, reread, merge, put.
  - *Conflict* (`FailedPrecondition | AlreadyExists`): call `ensure_checkpoint_owner("transition-log")`, then reread, merge, put.
  - *Semantic conflict:* return immediately, outside any retry.
  - State that attempts are shared across both classes.

### F12 — medium — Format-marker failures happen inside `start()`, not `run()`
- **Where:** 01 §Owned storage (marker written "on fresh initialization before the initial checkpoint") and step 4 ("fails the run with … reason").
- **Evidence:** `bootstrap_fresh` is called from `ExperimentRunner::start`, and its errors return `Err` with no `RunOutcome` or `failure_reason` (`experiment.rs:650-742`; `chaos_resume.rs:102-111` treats start errors separately).
- **Fix:** State that a marker write failure surfaces as a `start()` error with the reason-prefixed message and no checkpoint. Also state:
  - the exact position: after root `create_node`, before `self.checkpoint()`;
  - that a re-bootstrap after a pre-checkpoint crash must accept an identical existing marker;
  - that resuming a store with a checkpoint but no marker continues to run and writes batch records without creating a marker, so the analyzer rejects it.
  
  Add a test for the crash between marker and initial checkpoint.

### F13 — medium — Extra store calls shift fault draws in existing soak tests
- **Where:** 01 (write order) and 04 (gates).
- **Evidence:** Fault draws are salted by a per-operation attempt counter (`fault.rs:422-434`). `m5_soak.rs:69-72` uses `with_one_shot_error(operation, …)`, which fires on the second call of that stream, and asserts fault and latency stats (`m5_soak.rs:75-106`). The new marker, observation and seal calls to `put_metadata` and `get_metadata` change which request absorbs each fault and add charged latency.
- **Fix:** Warn the implementer and name `cargo test -p orch-server --test m5_soak` explicitly in package 1 verification; note any `#[ignore]` or env gates it has. If a soak expectation changes, only threshold constants may be updated, with a note in the PR. State that the one-shot `put_metadata` fault may now land on the initial checkpoint or a transition put, and both must tolerate it.

### F14 — medium — The `LoopReport` and `GraphInput` shapes are undefined
- **Where:** 02 §Output and §Acceptance.
- **Evidence:** Only function signatures are given. Tests must assert "stable lists", "coverage counters", "witness cycle", "checkpoint status" and "missing/unsealed batches" without field names. Synthetic tests need to construct `GraphInput` directly. The brief asked for a "CLI or library that … reports", and no rendering is defined.
- **Fix:** Add a struct sketch.
  - `GraphInput { nodes, tree_edges, observations, scan: ScanCoverage }`, with public fields or a public constructor.
  - `LoopReport { vertices, cyclic_sccs, terminal_sccs, attractor_candidates, unresolved, coverage }`.
  - A `Component { hashes, node_ids, witness_cycle, is_terminal, is_cyclic }`.
  - The `LoopAnalysisError` variants: `MissingCheckpoint`, `UnsupportedStore`, `BoundBelowCheckpoint`, `Read`, `Malformed`, `DanglingEndpoint`, `HashMismatch`, `Scope`.
  
  State the required derives (`Debug, Clone, PartialEq, Eq`), and whether a deterministic `Display` or JSON rendering is in scope. Recommend `Display`, exercised by the documented example.

### F15 — medium — Analyzer validation rules contradict each other or leave edge cases open
- **Where:** 02 §Input and validation.
- **Evidence:**
  - "Reject unsupported input versions and expose the incomplete coverage of older artifacts" conflicts with 01's "Reject stores without the format marker".
  - It is unspecified whether an observation's `parent` must exist as a node row.
  - It is unspecified whether a record beyond the scan bound, or a record whose embedded `batch_seq` or parent disagrees with its key, is an error.
  - It is unspecified whether analyzer reads retry on transient errors; the trait is sync and has no retry (`orch-clients/src/snapshot_store.rs:17-47`).
  - It is unspecified how terminal SCCs treat unresolved observations. An unresolved duplicate from a vertex is an unobserved exit, so the vertex is arguably not a confirmed attractor.
- **Fix:** Enumerate each as accept, error or flag. In particular:
  - Drop the "older artifacts" clause.
  - A missing parent node is `DanglingEndpoint`.
  - No retries; the first non-`NotFound` error aborts.
  - Each component carries `has_unresolved_outgoing: bool`, and attractor candidates with it set are labelled qualified.

### F16 — medium — Package 2's verification command does not isolate the analyzer unit tests
- **Where:** 02 §Acceptance last bullet ("Use the full workspace test gate for pure analyzer tests").
- **Fix:** Name the location (`#[cfg(test)] mod tests` in `loop_analysis.rs`) and the command `cargo test -p orch-server --lib loop_analysis`. Require each listed synthetic case to be a separately named test so a reviewer can map the acceptance list one to one. Set the "deep chain" size to at least 100,000 vertices and the shuffle to a fixed-seed permutation.

### F17 — medium — The documentation acceptance is not checkable
- **Where:** 03 ("Acceptance comes from tracing each documented field and guarantee to the implementation and running the documented fake-backed invocation").
- **Evidence:** There is no mechanical check. `README.md` has no existing `docs/` links to follow as a pattern.
- **Fix:**
  - Add a doc-sync test in the style of `orch-core/tests/runtime_reasons.rs`: the payload field names listed in `docs/loop-detection.md` must equal the keys produced by `duplicate_transition_payload`.
  - Give required section headings and the exact documented command: `cargo test -p orch-server --test loop_detection -- --nocapture`.
  - Give a grep gate for sensitive strings over `git diff main...HEAD`, with a pattern list.
  - Name the README section that receives the link.

### F18 — low — Stale crash-point counts in evidence scripts
- **Evidence:** `scripts/evidence-tier2.sh:28` and `evidence/phase5-tier2-chaos/run-manifest.md:7` say "all 11 CrashPoints"; the count is already 12 and becomes 14.
- **Fix:** Either update the script string or state explicitly that scripts and evidence are out of scope.

### F19 — low — A replay-phase Stop drops the popped intent
- **Where:** 01 reader paragraph ("the budget/stop paths drain existing work").
- **Evidence:** In `run_phases`, `replay_queue.pop_front()` runs before `handle_control`, and a Stop returns without replaying that intent (`experiment.rs:1134-1137`). The default bound can then sit below or beside an uncommitted batch.
- **Fix:** Note this as a known pre-existing case that the report shows as a missing or unsealed batch. State that it must not be fixed in this change.

### F20 — low — Handoff relies on tooling and paths not verifiable from the repo
- **Where:** 04 (`$review-gauntlet`, "sibling control-plane checkout in place", "locate or create the governing issue").
- **Evidence:** `Cargo.toml:12` needs `../control-plane/crates/determinism-proto`. The brief says `bn list` returned no issues.
- **Fix:**
  - Add a preflight: `test -d ../control-plane/crates/determinism-proto && cargo metadata --format-version 1 >/dev/null`.
  - Say "create the issue with `bn create …`", since none exists.
  - Say what to do if the `review-gauntlet` skill is unavailable.
  - Add the `CLAUDE.md` session-close push sequence by reference.
  - Fix the per-package commit granularity: one commit per package, each with its gate run.

### F21 — low — Per-observation write cost and in-memory state are unspecified
- **Where:** 01 steps 1–2.
- **Fix:** State that the runner keeps the current batch record and its last generation in memory, giving one put per observation plus one seal put, with a reread only on conflict or uncertainty. State that the record is loaded once per replayed batch. Without this an implementer may do a get and a put per duplicate, up to 256 per batch.

## Verdict

**Not yet executable unattended.** The design is sound and its code citations are accurate, but an implementer who cannot ask questions will stall or guess in four places:

- F1: the new crash points against the existing lattice-hole assertion.
- F2: no way to inject lost-response or key-targeted store faults.
- F3: a private decoder that integration tests must read.
- F4 and F5: reason-catalog and limit details guarded by doc-sync tests or absent from the checkout.

Verification is weakest where the plan relies on prose instead of commands or oracles (F6, F8, F16, F17). Resolve F1–F8, and tighten F9–F15 with the proposed tables and struct sketches, and the plan becomes implementable and reviewable as written.
