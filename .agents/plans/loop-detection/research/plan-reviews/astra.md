I verified the branch and HEAD named in `00-overview.md`. Every numbered source excerpt in `research/brief.md` matches the checkout. The cited duplicate-route field, replay branch, root hash, checkpoint decoder, 256-burst configuration limit, and complete-result `query_nodes` interface are present. The main issues are in the guarantees the plan builds on those facts. This was a read-only review. I did not run build or test commands.

### F1 · High · The event deduplication key can identify two different observations

**Plan:** `01-transition-capture.md`, “Owned storage and event formats”; `03-documentation.md`, “Events and storage.”

**Evidence:** The ledger is scoped by `experiment_id`, but the proposed consumer key is `(run_id, batch_seq, job_idx)`. The service accepts a caller-supplied `run_id` independently of `experiment_id`. Two experiments can therefore emit the same proposed key. A restarted service can also receive a different `run_id` for the same experiment. The emitter uses the supplied value directly. See `crates/orch-server/src/service.rs:249`, `crates/orch-server/src/experiment.rs:398`, and `crates/orch-server/src/events.rs:105`.

**Fix:** Include `experiment_id` in the new payload and define `(experiment_id, batch_seq, job_idx)` as the durable occurrence identity. Specify that a consumer merges projections monotonically, retaining the first matched endpoint and the fact that an unresolved projection was seen, regardless of delivery order. Test two experiments sharing a run ID and one experiment replayed under a new run and producer ID. The proposed test with three distinct IDs in one envelope would miss both cases.

### F2 · High · A seal has two incompatible completion meanings

**Plan:** `01-transition-capture.md`, “Write and replay order,” step 3.

**Evidence:** The plan says a seal means “an incarnation completed the batch” and places it after required scorer writes but before `batch-completed`. On both commit paths, `batch-completed` precedes plateau observation and the fallible `maybe_rebin()`. Rebin can call `bring_up(...).await?`. A run can therefore fail after the proposed seal while still inside the batch. Moving the legacy event can also invalidate the handoff's baseline event-order check. See `crates/orch-server/src/experiment.rs:1717`, `:1738`, `:2108`, `:2123`, and `:2214`.

**Fix:** Define the seal narrowly as completion of duplicate capture for that incarnation. Place it immediately after `replay_commits` succeeds and before incrementing `expansions` on both paths. Document that a later rebin failure can coexist with a sealed batch and a failed checkpoint status. Test one failure before the seal and one after it. This preserves the existing event order and gives the reader a precise interpretation.

### F3 · High · A short scorer response can silently produce a sealed batch

**Plan:** `01-transition-capture.md`, “Owned storage and event formats” and “Write and replay order.”

**Evidence:** The cited `guarded_propose` check verifies the **synth** response. `score_batch` returns `response.results` without checking its length. Both commit paths pair jobs and score results with `zip`, which silently skips trailing jobs if a result is missing. Replay would also skip the proposed identity check for a previously recorded trailing slot. See `crates/orch-server/src/experiment.rs:1433`, `:1520`, `:1869`, and `:2309`.

**Fix:** Validate score-result cardinality before mutating commit state or writing the ledger, and verify result identity wherever the scorer contract exposes it. Test a two-scorable-job batch with one result on both paths. Require an explicit error, no seal, and no event derived from the malformed response. Separately define replay of an abandoned or captureless slot: preserve its prior observation without claiming that its hash was reverified.

### F4 · High · The retry acceptance criterion cannot distinguish failure from an unacknowledged successful write

**Plan:** `01-transition-capture.md`, “Write and replay order,” steps 2–4, and “Acceptance”; `research/brief.md`, store evidence.

**Evidence:** If a seal put commits and its reply is lost, then confirming reads also fail through the deadline, the runner can observe failure while a quiesced reader later sees a sealed record. The plan requires a missing or unsealed record on exhaustion. The stock fake injects its put fault **before** mutation, so it cannot demonstrate this distinction. The existing retry helper reissues calls and treats non-retryable errors as final; the fake returns `FailedPrecondition` for a create-only collision. See `crates/orch-fakes/src/snapshot_store.rs:356`, `:589`, and `crates/orch-sched/src/retry.rs:110`.

**Fix:** Specify one bounded read–merge–CAS loop for the marker, observation and seal, including a confirming read after an ambiguous last put. Use a key-targeted test adapter that can fail before delegation, fail after successful delegation, or suppress confirming reads. Require missing/unsealed only for a known pre-write failure. For an indeterminate write, require a failed outcome, no unconfirmed event, and a later report reflecting the bytes actually stored. Test separately that genuine checkpoint ownership loss retains its existing reason and skips the final checkpoint (`crates/orch-server/src/experiment.rs:1083`).

### F5 · High · A WAL gap does not establish a transition-ledger gap

**Plan:** `01-transition-capture.md`, “Acceptance,” fast-mode gap and reclassification fixtures.

**Evidence:** Resume reads WAL keys separately from node rows and scans **past** missing WAL keys. Checkpointing deletes WAL keys below the effective sequence. Neither operation establishes whether the corresponding transition record is absent, unsealed or sealed. A checkpoint can also truncate the two intents needed for the proposed reclassification fixture before the injected crash. See `crates/orch-server/src/experiment.rs:985`, `:1018`, `:1215`, `:2346`, and `:2441`. The standard test configuration enables periodic checkpoints (`crates/orch-server/tests/support/mod.rs:150`).

**Fix:** Give the fixture an explicit sequence table showing dispatch order, live commit order, parent, hash, live verdict, WAL presence, ledger state, checkpoint bound, and replay verdict. Disable periodic checkpoints and goal stops for the reclassification case, and assert both intents survive before resuming. For the gap case, independently arrange a missing WAL with a sealed ledger and a missing ledger below the bound followed by a sealed record. Require the reader to report only the latter as missing duplicate coverage.

### F6 · High · Malformed parent rows can manufacture a cycle in the workload report

**Plan:** `02-offline-analysis.md`, “Input and validation” and “Acceptance.”

**Evidence:** Root presence, unique IDs and existing parent references all hold for a store containing the real root plus two disconnected rows pointing to each other. Normalizing those rows produces a convincing false terminal cycle. A second parentless row also passes the stated checks. The store carries `depth`; bootstrap writes `NodeId::ROOT` with no parent, and core explicitly models root ID, parent and depth constraints. See `crates/orch-clients/src/snapshot_store.rs:50`, `crates/orch-server/src/experiment.rs:720`, and `crates/orch-core/src/tree.rs:117`.

**Fix:** Validate the node-ID tree before collapsing hashes. Require exactly one parentless root at depth zero, a parent for every other row, and a checked depth increment of one across every parent link, or perform an equivalent iterative rooted-tree check. Validate the batch parent even for an empty seal or unresolved observation. Add corrupt-store tests for a disconnected parent cycle, a second root, and an empty seal with a nonexistent parent. Keep disconnected graphs as valid inputs to the pure SCC algorithm.

### F7 · Medium · The batch format cannot verify all of its claimed identity and size invariants

**Plan:** `01-transition-capture.md`, “Owned storage and event formats”; `02-offline-analysis.md`, “Input and validation.”

**Evidence:** “Check key/value identity” is underspecified. The proposed batch value omits the experiment ID, while sequence, parent and job index are repeated at different levels. A valid batch copied from another experiment at the same sequence can pass checks when IDs overlap. `MetadataKey::new` accepts arbitrary strings, and `GetMetadataResponse.value` is a raw `Vec<u8>`. The `MAX_BYTES` shown in the brief belongs to `NodeAttrs`. Job indices are assigned by enumeration, so the largest valid slot in a 256-job batch is 255. See `crates/orch-clients/src/snapshot_store.rs:239`, `:269`, `:333`, and `crates/orch-sched/src/driver.rs:487`.

**Fix:** Put experiment identity in the batch value and include its maximum encoded size in the budget. Specify decoder checks for raw byte length before deserialization, version, experiment, sequence, observation count, parent agreement, map-key/index agreement, valid index range, and invalid `matched=None, saw_unresolved=false`. Require canonical round-trip bytes or explicit rejection of duplicate map keys and trailing bytes. Provide tests for swapped experiment values, a full 256-entry value, index 256, and 512/513-byte UTF-8 keys. Put storage fault and format tests beside the crate-private decoder so the integration test need not duplicate its wire layout.

### F8 · Medium · Replay counters and witnesses lack an exact verification oracle

**Plan:** `02-offline-analysis.md`, “Output”; `03-documentation.md`, “Report contract.”

**Evidence:** The plan requests “recorded occurrences and unmatched outcomes” while retaining `saw_unresolved` after later resolution. One unresolved-then-matched job can reasonably yield either zero or one “unmatched outcome.” A repeated arc, or a tree edge and duplicate edge between the same hashes, likewise has one traversal arc but multiple pieces of evidence. The proposed tests ask for “matching semantics” without giving expected counts.

**Fix:** Define separate counts for unique occurrence keys, resolved keys, currently unresolved keys, and keys ever seen unresolved. For one unresolved-then-matched key, assert `1, 1, 0, 1` and one duplicate edge. Add a second matched key on that arc and assert two duplicate observations and one traversal arc. Specify whether each witness hop reports tree node IDs or a duplicate occurrence key and how to break ties. Check the closed witness against the original evidence after shuffling input.

### F9 · Medium · The baseline and crash gates do not prove all the claims in the handoff

**Plan:** `04-execution-handoff.md`, integration gates; `01-transition-capture.md`, “Acceptance.”

**Evidence:** `seed_gate` compares runs of the same build. Its tree hash omits visit counts, expand counts and statuses; its printed event hash includes all events. It cannot produce the requested baseline-versus-filtered-branch or plateau comparison as written (`crates/orch-server/tests/seed_gate.rs:14`, `:51`, `:72`). Tier-2 smoke selects just three old crash points; `CrashPoint::ALL` is used only in full-lattice mode (`bins/orchestratord/tests/tier2_chaos.rs:109`). The in-process lattice requires **each** point to be reached for **each** chosen seed (`crates/orch-server/tests/chaos_resume.rs:159`).

**Fix:** Pin the baseline to `6f5475345bbd845a1e1f2859fb6dbb2a3730bde5` and specify a common comparison harness, fixed config and seed. Compare ordered legacy `(ts_logical, event_type, payload)` tuples, node IDs/parents/hashes/statuses/visit and expand counts, and plateau observations. Assert that the fixture emits at least one new event before filtering. Provide a deterministic duplicate-producing fixture for the crash points and assert each hook fired. If process-level coverage is claimed, add `TIER2_ENABLE=1 TIER2_LATTICE=full cargo test -p orchestratord --test tier2_chaos -- --nocapture` to the handoff.

**Verdict:** Revise before autonomous implementation. The durable-ledger and offline SCC design fits the repository. The most consequential changes are to make occurrence identity stable across restarts, define exactly what a seal proves, and give ambiguous writes and replay gaps separate, testable outcomes.