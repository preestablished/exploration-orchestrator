# Review: loop-detection implementation plan

## Rationale validation

| Claim | Verdict | Evidence |
|---|---|---|
| A cumulative checkpoint grows and rewrites history | **Supported** | `checkpoint()` re-encodes and CAS-puts the whole checkpoint value on every cadence (`experiment.rs:2399–2432`). Metadata values are capped at 16 MiB (API §1.5). Unbounded transition history in that value would be rewritten each time and would eventually exceed the cap. |
| A decision journal changes commit ownership | **Unverifiable** | `research/decision.md` is not in the packet. The chosen design keeps writes inside the existing owner-checked commit path (`ensure_checkpoint_owner("node-commit")`, `experiment.rs:1555`, `:1856`), so it does not depend on this claim. |
| Stored node rows supply tree edges and hashes | **Supported for children; root is a gap** | `NodeMeta.parent_node_id` (`snapshot_store.rs:53`), child hash in attrs (`experiment.rs:2246–2295`), `decode_node_attrs` (`node_attrs.rs:132`), unfiltered resume query (`experiment.rs:747–807`). Nothing shows that the root row carries a state hash in attrs. See F6. |
| The offline library reads stored graphs only | **Supported, with a stronger reason than the plan gives** | `node_added_payload` has no `state_hash` (`events.rs:190–214`). The emitter drops the oldest events when its ring is full (`events.rs:117–124`). The event log therefore cannot rebuild the state-hash graph, so reading the store is required, not just preferred. The docs should say this (F8). |
| No shared proto change | **Supported, with caveats** | `events.proto:21–41` defines a string event type with opaque JSON payload bytes, so a new `duplicate-transition` type needs no proto edit. Metadata keys are opaque (API §1.5), and the fake supports create-only, generation CAS and absence (`orch-fakes/src/snapshot_store.rs:356–393`). Caveats: the definition of `MetadataKey` (validation, 512-byte limit) is not in the packet. The real store and Observatory consumption are out of scope and unverified. |

## Coverage map

| # | Requirement | Plan location | Acceptance criterion | Status |
|---|---|---|---|---|
| R1 | Record every duplicate transition with parent, matched node, state hash | 01 "Owned storage and event formats" | `loop_detection.rs`: exact IDs and hash, two identical occurrences, missing route gives diagnostics | Covered. Prune-drop duplicates are excluded because they precede rule 1; 03 documents this. |
| R2 | Lands in events **and** storage | 01 storage key and event payload | Stored records and captured envelopes inspected | Covered |
| R3 | Tests on existing fakes | 01 Acceptance | `FakeWorld` plus the existing store and sink | Covered. Whether `FakeWorld` can force ancestor, self and cross-branch returns is a gap the plan acknowledges. |
| R4 | Offline CLI/library reading event log or stored graph | 02 | Public entry point invoked on a fake runner graph | **Partial**: no crate, module or signature (F2) |
| R5 | Report cycles, attractors, terminal SCCs and member states | 02 Output | Synthetic suite plus run-backed loop | Covered, but the leaf and terminal semantics are misleading (F5) |
| R6 | Works on fakes, workload-agnostic | 02 | Hash-only graph, fake store | Covered |
| R7 | Dated amendment to orchestrator docs (commit rules and event vocabulary) | 03 | Trace fields to code, run documented invocation | **Partial**: target docs ambiguous, terminal-reason catalog omitted (F8) |
| R8 | Keep game workloads working | 01 regressions, 04 gates | Existing suites plus tier2 | Covered; no pinned baseline comparison (F9) |
| R9 | Plateau unchanged; integration noted as follow-up | 01 preserve list, 04 last paragraph | `plateau_ladder` | Covered |
| R10 | Defer UI, M6, private trace | 00, 03, 04 | n/a | Covered |
| R11 | Hash caveat (volatile fields merge states) | 03 Report contract, 00 | Doc trace | Covered |
| R12 | No flag, no backward compatibility, fresh runs | 00 context, 01 format marker, 03 Rollout | Pre-feature store gets an explicit error | Covered; marker semantics thin (F4) |
| R13 | Shared proto changes follow the cross-repo procedure | 00 Design | Stop-and-request rule | Covered (verified above) |
| R14 | No ROM identity, RAM offsets or private paths in committed files | 03 (examples only) | none | **Partial**: not applied to code, fixtures or test data; no gate (F11) |
| R15 | Second session executes on the branch, runs `$review-gauntlet`, opens PR for Matt | 04 | Done definition | **Partial**: the overview's "Blocked" status stops execution (F1) |
| R16 | CI gates | 04 command block | All pass | Covered |

## Findings

### F1 — Blocking — `00-overview` Status and `04` first paragraph
- **Evidence:** The overview says `Status: Blocked` but names no blocker. 04 says "Check the overview status before implementation" and gates Beans on "once the operator authorizes implementation and the corresponding hub writes." The request says a second session will implement "without further questions."
- **Failure mode:** The implementing session reads "Blocked," stops, and asks.
- **Correction:**
  - Set the status to `Ready for implementation`.
  - In 04, state that the operator's handoff authorizes implementation on `feat/loop-detection`.
  - Name the single remaining external action: creating the Beans issue through `bn` (a hub write). Either state that the handoff authorizes it, or tell the session to proceed without it and record the issue at PR time.
  - Keep "Blocked" only as the documented outcome of the cross-repo stop rule.

### F2 — Blocking — `02` "Provide a library entry point in the workspace"
- **Evidence:** No crate, module or signature is named. The analyzer needs `TransitionBatchV1` and the key constructor (01 puts these in `orch-server/src/transition_log.rs` and `orch-clients`), `decode_node_attrs` (`orch-driver`), and a checkpoint decoder. Only `encode_checkpoint` is shown (`experiment.rs:2401`); the decoder's location is a gap. The run-backed test lives in `orch-server/tests/loop_detection.rs`. 04 says fixtures "can proceed alongside package 1 once the read contract is fixed," but nothing fixes it.
- **Failure mode:** The agent creates a new crate that depends on `orch-server` for record types, adding a workspace member and CI surface, or duplicates the record schema.
- **Correction:** Add `crates/orch-server/src/loop_analysis.rs` with two layers:
  - **Pure core:** `analyze(input: &GraphInput) -> LoopReport`, with no I/O, unit-tested in-module.
  - **Store adapter:** `load_graph<S: SnapshotStoreClient>(store: &S, experiment_id: &str) -> Result<GraphInput, LoopAnalysisError>`. It uses only `&self` methods (`query_nodes`, `get_metadata`, `snapshot_store.rs:34,38`).
  - Re-export both from `lib.rs`.
  - Name the existing checkpoint decode function, or add `decode_checkpoint` next to `encode_checkpoint`.
  - A library satisfies "CLI or library," so add no CLI.

### F3 — Blocking — `01` "Write and replay order" ¶4 and offline read paragraph (coverage bound)
- **Evidence:** The reader scans `0..checkpoint.batch_seq`. `effective_checkpoint_seq` comes from queue and dispatch state (`experiment.rs:2346–2350`). The packet shows checkpoints on cadence (`2352–2363`), after runtime errors (`1072–1094`), and on pause or goal (`2436–2440` comment). It does not show a terminal checkpoint on budget completion, which is a gap. Node rows are queried unbounded, so nodes from batches after the bound appear without their duplicate edges.
- **Failure mode:** On a budget-terminated fake run, the last batches' returns are invisible. The run-backed "expected loop" assertion fails, or passes only because the cadence happens to align, and real reports silently under-report closure near the frontier.
- **Correction:**
  1. Have the agent first confirm whether normal budget or stop completion writes a final checkpoint covering every committed batch, and record the answer in the plan.
  2. If it does not, the reader should probe forward from the bound until it finds a run of absent keys at least as long as the configured in-flight batch limit. It should label those records `post_checkpoint` in coverage.
  3. Add an acceptance assertion that, for the fake run, `sealed_batches == expansions` and `missing == 0`.

### F4 — Improvement — `01` steps 1–3 (per-observation CAS merge)
- **Evidence:** The plan writes per child with create-only, then generation CAS, merges partially written batches, "append[s] newly classified duplicate slots," and retains observations "even when the same slot takes a different branch." After a crash, resume rebuilds `seen` from stored rows (`747–807`), and committed siblings are adopted by `(parent, burst_id)` (`1879–1902`). Replay classification therefore matches the original for every slot whose endpoints survived. Where they did not survive, the replayed tree is the new truth.
- **Failure mode:**
  - Read-modify-write bugs in generation tracking.
  - A slot can carry both a stale duplicate observation and a replay-committed child, which produces a spurious edge.
  - Multiple writes per batch.
- **Correction (smaller, same guarantees):**
  - Accumulate observations in memory during the batch and write **one** sealed record per batch, create-only, after the batch's store and scorer writes and before `batch-completed`.
  - On `AlreadyExists` or an uncertain result, reread. Identical content counts as success. A sealed record with different content is a data-loss error.
  - On replay of a batch whose record exists, emit `duplicate-transition` from the stored record and skip re-recording. If it is absent, record from replay classification.
  - This removes the "unsealed/partial" state; the reader sees only *sealed* or *missing*.
  - Format marker: specify its contents (`schema_version`, `experiment_id`). Write it create-only with identical-content-is-success, so a crash before the first checkpoint is retry-safe. On resume of a store without a marker, do not create one; the analyzer then rejects it as pre-feature.

### F5 — Improvement — `02` Output (terminal SCC semantics)
- **Evidence:** The plan counts acyclic terminal singletons as terminal SCCs. In the observed graph, every unexpanded frontier leaf, every `Pruned` (frontier-ineligible) node, and every expanded node whose children were all regression- or prune-drop-discarded has no out-edge. `NodeUpdate.expand_count_delta` (`1704`) suggests an expand count is stored, but whether `NodeMeta` exposes it is a gap (`snapshot_store.rs:50–59` is truncated).
- **Failure mode:** The report lists every leaf as terminal and buries the B18-style signal (an expanded state with no observed exit).
- **Correction:**
  - Annotate each terminal SCC with member status and aggregate expand count.
  - Partition terminal SCCs into `unexpanded` (no member expanded, or all `Pruned`) and `expanded_no_recorded_exit`.
  - Keep `observed attractor candidate` = terminal **cyclic** SCC.
  - Add a synthetic test for "expanded, all children discarded."
  - If `NodeMeta` lacks expand counts, fall back to "has outgoing edge" and say so in the report.

### F6 — Improvement — `02` Input and validation (root hash)
- **Evidence:** Attr hash writes are shown only for children (`experiment.rs:2246–2295`). A duplicate can match the root through `seen`.
- **Failure mode:** If the root row has no decodable hash, "decode attrs for every node" fails on every run, or the root vertex is mis-keyed.
- **Correction:** Have the agent verify in `747–807` how the root's hash enters `seen`. If root attrs lack a hash, specify the rule: key the root by the hash in observations matched to it, otherwise by a distinct root-sentinel vertex. Add a fixture for a return to the root.

### F7 — Improvement — `01` step 4 and Acceptance (crash points, error catalog)
- **Evidence:** The acceptance needs crashes "after an observation write" and "after seal." The existing `CrashPoint` variants (`BeforeCommitOwnerCheck`, `MidBatchCommit`, `AfterCreateNode`, `…Checkpoint…`, `…WalDelete`) do not include these. The "cataloged transition-log error" has no reason constant (compare `REASON_ARCHIVE_SEQ_MISMATCH`, `REASON_CAS_OWNERSHIP_LOST`) and no catalog entry. `docs/runtime-terminal-reasons.md` is the as-built catalog.
- **Failure mode:** The agent invents variant names, misses tier2 enumeration, or omits the doc catalog entry.
- **Correction:**
  - Name `CrashPoint::AfterTransitionWrite` (the single write under F4). Locate the enum before editing; its location is a gap.
  - Add `REASON_TRANSITION_LOG_WRITE_FAILED`. In the `run` error path, skip the error-path checkpoint and WAL truncation for exactly this reason.
  - Add the reason to `docs/runtime-terminal-reasons.md` (referenced from 03).

### F8 — Improvement — `03` scope
- **Evidence:** ARCHITECTURE §4 and API §6 are reference names. The checkout has no `.agents/docs`. 03 says "update any as-built copies … discovered during implementation."
- **Failure mode:** The agent searches outside the repo, edits shared or roadmap docs (outward-facing), or rewrites `.agents/plans` history.
- **Correction:**
  - Limit edits to `docs/loop-detection.md` (new, dated 2026-12-10, stating it amends ARCHITECTURE §4 and API §6 for as-built behavior), `README.md`, and `docs/runtime-terminal-reasons.md`.
  - Do not edit `.agents/plans/**` or anything outside the checkout.
  - State that analysis uses the store because the event log lacks node hashes and is lossy.

### F9 — Improvement — `04` verification (game workloads)
- **Evidence:** The seed gate hashes a deterministic event projection (`tests/support/mod.rs:338`). Whether any test pins a literal hash or allow-lists event types is a gap. The plan "allow[s] the expected new event sequence versus older builds," but the stronger invariant is that tree and visit outcomes do not change at all.
- **Failure mode:** The agent updates a golden blindly, or misses a tree or plateau regression.
- **Correction:**
  - On base `6f54753`, record the seed-gate tree hash and plateau outcomes, then assert they are identical on the branch.
  - The event-sequence hash may change only by inserted `duplicate-transition` events. Verify by filtering that type out and comparing projections.
  - Update a pinned golden or allow-list only after that check.

### F10 — Improvement — `00` Application context
- **Evidence:** The packet supports only "Matt confirmed December 10, 2026." `confirmation_digest` and the midnight-Eastern timestamp have no source.
- **Failure mode:** A downstream gate treats an invented digest as verified provenance.
- **Correction:** Use date-only `confirmed_on: 2026-12-10`, or cite the digest's source. Drop the time-zone assumption.

### F11 — Improvement — `04` (clean-room)
- **Evidence:** The rule covers all committed files. 03 applies it to doc examples only.
- **Failure mode:** Fixture names, comments or test data introduce workload-identifying details.
- **Correction:** Add to the Done criteria that fixtures are synthetic hashes and node IDs only. Before the PR, review the diff for ROM identity, RAM offsets and private paths.
