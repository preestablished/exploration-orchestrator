Focused final refinement. Review the revised numbered plan embedded below against the user's request and source evidence. Do not implement, use tools, delegate or edit files. Focus on material unresolved defects in pre-seal error/WAL behavior, replay authority, transition CAS, and graph coverage. Check whether a change to the existing fast-mode WAL cutoff is necessary to satisfy the stated observation contract, including normal completion and ordinary failure. A globally capped checkpoint can require replay of sparse later covered commits; weigh that against the request to preserve workload behavior. Check any actual incompatibility with the requested outcomes. Cite source and propose the smallest correct correction. Report blockers and improvements separately. For each blocker give an exact failure sequence and why it breaches the request. If the plan is executable with no material issues, say so. Keep the response under 800 words.

The selected design is an observational ledger, existing node rows, and local offline analysis. The shared proto and runtime decisions remain owned by their existing code. The checkpoint bound is a default metadata scan range, not proof of complete or exhaustive coverage.

---

# Request for refinement

Operator request excerpts, with machine-local references omitted. Procedural constraints are also captured in the shared brief.

> Enable cycle and attractor detection on the exploration state-hash graph, as the first step toward generic workloads while keeping game workloads working.
>
> Commit rule 1 (`orch-core/src/commit.rs`, `if child.duplicate`) discards any child whose hash duplicates an existing state, and only bumps that node's visit count. Each stored node has a single parent, so the graph is a tree, and the transitions that would close loops are lost. The only trace left is a `node-pruned{reason:"duplicate"}` event carrying `node_id` and `reason`.
>
> - Record every duplicate transition as an edge or event that carries the parent node, the matched existing node, and the state hash. It lands in the orchestrator's events and storage, covered by tests on the existing fakes.
> - Add an offline analysis tool (a CLI or library in this workspace) that reads a run's event log or stored graph and reports cycles, attractors and terminal strongly connected components, and the states inside each. It must work on fakes and be workload-agnostic.
> - Update the orchestrator docs. They own the commit rules and event vocabulary, so add a dated amendment.
>
> - Changing `plateau.rs` behavior. Integrating with plateau detection comes next; note it as a follow-up.
> - Observatory UI.
> - Running on the real hypervisor or store (orchestrator M6).
> - Analysis of the real hand-play trace from the private infra host.
> - Changing the scorer's hash definition. Note the caveat that the canonical hash ignores volatile fields, so it can merge states that differ in gameplay.
>
> - has_active_users=false
> - backward_compatibility_required=false
> - Feature-flag policy: not-applicable. Matt said no flag, just ship it.
> - Event and proto changes may break old formats. If shared protos in control-plane / determinism-proto are affected, follow references/cross-repository-requests.md.
>
> - Clean-room rule: use only the project docs, public hardware and toolchain docs, and operator-supplied artifacts.
> - Never put ROM identity, RAM offsets, or private paths in committed files.
>
> A second Codex session will implement this plan on feat/loop-detection and then run $review-gauntlet. Afterwards a PR is opened for Matt to merge. Write the plan so that session can execute it without further questions.

---

# Source checks for selection and refinement

- `crates/orch-core/src/mirror.rs:101` defines `SeenMap`. Its insert preserves the first node for a state hash. Prune-exhausted can insert a second node with an identical hash because prune precedes duplicate. An analyzer of the state-hash graph must quotient by hash, retain node IDs as provenance and preserve resulting self-loops.
- `crates/orch-sched/src/driver.rs:106` gives `JobResult.job_idx: u32`. Use it instead of the loop index for occurrence identity. `crates/orch-sched/src/pipeline.rs:204` returns in arrival order in fast mode. `experiment.rs:1130` replays WAL in dispatch sequence, so fresh replay classification can differ from original arrival-time classification. A persisted observation's validated endpoints should remain authoritative.
- `experiment.rs:1072–1094` treats simulated SIGKILL specially, but checkpoints after ordinary runtime errors. `experiment.rs:2343–2349` computes coverage from queue/dispatch state, which is not proof that each batch has committed. `experiment.rs:1360–1422` builds and dispatches intents. Any solution enumerating per-sequence keys from the checkpoint needs an explicit policy for missing keys and out-of-order completion.
- `experiment.rs:747–807` queries all nodes unfiltered and decodes `OrchNodeAttrsV1` to rebuild. `experiment.rs:2246–2295` writes child hash in node attrs. `crates/orch-driver/src/node_attrs.rs:132` exposes `decode_node_attrs`. These interfaces already give offline analysis nodes, hashes and tree edges from a quiesced store.
- `experiment.rs:248–254` distinguishes store `experiment_id`, event `run_id`, and per-process `producer_id`. Do not conflate them. `crates/orch-clients/src/observatory.rs:41` serializes both run and session identity. `crates/orch-server/tests/support/mod.rs:338` hashes a deterministic event projection. Stable logical observation identity cannot use session event seq.
- `crates/orch-fakes/src/snapshot_store.rs:356–393` supports generic metadata CAS including create-only, get and absence. Snapshot Store API §1.5 documents opaque keys up to 512 bytes and values up to 16 MiB. The fake stores metadata in memory for tests, and runner restarts reuse the same fake.
- The checked-out control-plane revision is `c0de539e708f19348e55e04d77459279bb3b72b5`. Its `crates/determinism-proto/proto/determinism/observatory/v1/events.proto:21–41` defines a string event type, payload version and opaque JSON bytes. A local producer payload does not require shared proto edits. Treat Observatory consumption/adoption as out of scope, with no claim of owner acceptance.
- Exploration Orchestrator ARCHITECTURE §4 and API §6 document the earlier commit rules and event catalog. The as-built docs convention visible in `docs/runtime-terminal-reasons.md` is an in-repo operational contract, with README as the workspace entry point.

---

# Loop detection

Status: Blocked

Planning only. Implementation has not occurred. Target branch `feat/loop-detection` at `6f5475345bbd845a1e1f2859fb6dbb2a3730bde5`.

## Application context

```json
{
  "application_context": {
    "has_active_users": false,
    "backward_compatibility_required": false,
    "feature_flags": "not-applicable",
    "confirmation_digest": "ae93eb8571d867fecd875da626dd2cbce0126a5424a0a28829dc855602796d1d",
    "confirmed_at": "2026-12-10T00:00:00-05:00"
  }
}
```

Matt supplied the calendar date. The timestamp uses midnight Eastern to represent that date. Ship directly on fresh runs, with no feature flag or legacy-format migration.

## Outcomes

This change adds durable exploration telemetry and an offline analysis library. The orchestrator records each matched duplicate occurrence with the source node, matched node and canonical state hash in storage and events. The analyzer combines stored parent-child rows and duplicate transitions, identifies cycles, observed attractor candidates and terminal strongly connected components, and reports member states. Forward tree edges and duplicate returns together explain cycles. The existing fake runner and storage exercise the whole path. The documentation amendment dates the commit and event contract changes.

The single-parent tree, scorer hash definition, selection and plateau decisions retain their existing behavior. Defer plateau integration, UI, M6 infrastructure and private trace analysis. Use the existing fake clients and clean-room materials.

## Evidence

`orch-core::commit` already returns `ChildCommit::duplicate_route`. The server's live commit and replay paths each apply duplicate bookkeeping and emit `node-pruned`. A duplicate flag can lack a route. The emitter is lossy, and checkpointing can remove replay intents. The stored node rows already carry parent edges and canonical hashes in their attrs. See the [evidence brief](research/brief.md) and [source checks](research/verified-addenda.md).

## Design and panel

Use an orchestrator-owned, per-batch transition ledger over existing store metadata. Stable occurrence keys preserve repeated edges and make replay idempotent. Project the records to a dedicated event, then combine the durable duplicate observations with stored parent links and state hashes for offline SCC analysis. This design limits writes to the relevant batch, reuses node rows, and avoids putting graph history in every checkpoint. The [decision record](research/decision.md) compares proposals and records adopted ideas.

Incomplete batch coverage and unmatched duplicate observations qualify report closure. Canonical hashes ignore volatile fields, and the graph omits unexplored inputs. A terminal SCC is evidence about recorded states and transitions.

The local typed store boundary already carries opaque metadata and the event envelope already supports string event names and payload bytes. There are no planned changes to `determinism-proto`, external file requests, or shared contract pins. If implementation finds an actual shared schema dependency, stop the affected work and ask the control-plane contract owner for an accepted request and usable pin through the documented cross-repository workflow.

## Work packages

1. [Capture transitions](01-transition-capture.md) defines recording and retention.
2. [Analyze the stored state-hash graph](02-offline-analysis.md) defines report semantics and validation.
3. [Amend the documentation](03-documentation.md) defines the dated contract update.
4. [Execution handoff](04-execution-handoff.md) gives the integration gates and follow-up.

---

# 01 Capture durable duplicate transitions

Capture commit rule 1 outcomes on both server paths. Use `ChildCommit::duplicate_route` in `ExperimentRunner::commit_completed` and the route from `SeenMap` in `commit_replayed`. Filter the live path on the exact `CommitDisposition::Discard(DiscardReason::Duplicate)`. The legacy reason fallback also catches prune-drop. Preserve its existing counters and telemetry, including its attribution, separately from the new typed transition. Preserve prune precedence, duplicate visits, scorer updates, regression, goals, tree structure, selection and plateau observations.

## Owned storage and event formats

Add `crates/orch-server/src/transition_log.rs` (new) and register the module in `crates/orch-server/src/lib.rs`. Use existing `orch-clients` metadata operations, postcard and retry facilities. Add `MetadataKey::transition_batch` (proposed) in `crates/orch-clients/src/snapshot_store.rs`, with key `orch/transitions/v1/{experiment_id}/{batch_seq:020}`. Add a format marker at `orch/transitions/v1/{experiment_id}/format` (proposed) on fresh initialization before the initial checkpoint. Store schema version and experiment ID using create-only CAS with identical-content retries. Reject keys longer than the documented 512-byte UTF-8 limit before bootstrap or dispatch writes. A resumed pre-feature store remains unsupported by the analyzer. Keep the marker and batch records through WAL truncation and resume.

- Proposed `DuplicateObservation` fields are `batch_seq: u64`, `job_idx: u32`, `parent: NodeId`, `matched: Option<NodeId>`, and `state_hash: StateHash`. A missing route preserves a duplicate verdict for diagnostics and contributes no graph edge. Never synthesize a node or fail a valid run on an absent match.
- Proposed `TransitionBatchV1` fields are schema version, batch sequence, parent, observations in a `BTreeMap<u32, DuplicateObservation>` keyed by job index, and a sealed flag. Share a crate-private decoder from `transition_log.rs` with the analyzer. Use the canonical postcard encoding, check key/value identity on read, and reject unsupported versions. Include an empty sealed record for a completed batch without duplicates. Decode and enforce the 16 MiB metadata value limit before issuing writes. `ExperimentConfig::validate` bounds `k_per_expansion` to 256 in `crates/orch-core/src/types.rs`. Allow at most 256 occurrences per value and budget 128 encoded bytes per occurrence plus a 256-byte header, well below the cap. The existing `orch_driver::input_synth::validate_propose_bursts_response` verifies response length equals requested `k` through `guarded_propose`. Test the bound using maximum-index and maximum-ID values.
- In `crates/orch-server/src/events.rs`, add `duplicate_transition_payload` (proposed) for `duplicate-transition`. Include `parent_node_id` and `matched_node_id` as decimal text, `state_hash` as 64 lowercase hex digits, and `batch_seq` plus `job_idx` as unsigned integers. Omit `matched_node_id` for an unresolved observation. The envelope supplies run identity. Preserve the legacy event and its payload. A consumer identifies a logical event by run and occurrence key. Event delivery is best effort through the existing bounded emitter.

## Write and replay order

1. Within the existing owner-checked per-child path, persist the observation once the parent and any matched endpoint exist in the store, before the legacy duplicate visit write and before the new event. Use `done.seq` and `job.job_idx`, where `job` is the `JobResult` in both existing loops. Do not key by edge or arrival position. A store-committed child from an earlier slot already exists when it can be matched by a later slot.
2. Use one merge routine with create-only for a missing key and metadata generation CAS for an existing batch. On an uncertain result, `AlreadyExists` or generation mismatch, reread and validate, then retry only inside the established budget. Use the generation returned by the most recent successful get or put. An identical observation or seal is success. A transition-key mismatch alone is never checkpoint ownership loss. Keep the existing owner check and recheck checkpoint ownership before retrying a conflicting transition write. Reject conflicting parent or hash for the same occurrence as data loss. Load the existing record before replay applies its runtime decisions. For a previously observed job that appears again, verify the parent and child hash at the job boundary even when replay adopts a node or takes a nonduplicate branch. An already-persisted occurrence with the same parent/hash retains its original matched route, including an unresolved route. This protects observation history from changes in replay order. Keep runtime replay bookkeeping driven by the original replay code.
3. After the batch's required store and scorer writes, seal the record before emitting `batch-completed` or returning to callers that may checkpoint. If replay reaches a previously sealed batch, keep the stored observations and seal unchanged. Re-emit durable observations in ascending job-index order for that batch during replay using their original keys, allowing downstream logical deduplication. If replay reaches a partially written batch, load its observations, retain them even when the same slot takes a different branch and append newly classified duplicate slots prior to sealing. Keep telemetry projections separate from runtime duplicate visit updates. No unsealed record is deleted.
4. If journal persistence fails after the retry budget, fail with proposed `REASON_TRANSITION_LOG_WRITE_FAILED` in the existing reason catalog. On errors returned by either commit path before a successful seal, suppress the final checkpoint so it cannot discard any surviving repair intents. Track the failure disposition at the commit call boundary, including commits in the drain path, and preserve the original error reason for non-journal failures. Do not claim that all pre-seal failures can be repaired. The current fast-mode checkpoint can already have advanced the WAL cutoff past dispatched work before it starts committing. Existing WAL repair and replay ordering remain authoritative for workload recovery. Preserve observations regardless of whether a repair intent survives, and leave interrupted batches missing or unsealed. A required storage write failure must never be reported as a completed observation or a completed batch.

The quiesced reader loads the format marker and existing checkpoint and scans all transition keys from zero to the selected exclusive bound. The default bound is `checkpoint.batch_seq`. `ExperimentRunner::run` takes a final checkpoint on normal termination, and the budget/stop paths drain existing work. A missing checkpoint is a distinct input error. The analyzer can take a larger caller-supplied bound for a known tail. Never stop at the first absent key. The report identifies all queried node rows, the duplicate bound, missing/unsealed batches, the checkpoint status and that coverage beyond the scan is unknown. A completed fake run verifies sealed batch count equals expansions and that no sequence is missing, including an empty sealed record at the highest batch seq. Stop on non-absence read errors. Reject stores without the format marker with a dedicated unsupported-input error. A valid zero-expansion run has a marker, root and empty batch interval. Rolling back leaves the separate metadata inert. Use fresh runs on redeployment.

## Acceptance

Add `crates/orch-server/tests/loop_detection.rs` (new) using `FakeWorld`, the existing snapshot store and its sink. Use a controlled scorer/workload fixture if necessary to force ancestor, self and cross-branch returns without private workload data. Inspect stored records and captured envelopes, check exact IDs/hash and simulate two occurrences with identical endpoints. Verify a missing route yields diagnostics. Verify a prune-drop with the legacy duplicate reason produces no transition. Verify the old tree, visits and observable plateau outcomes in the existing regression suite.

Add proposed `CrashPoint::AfterDuplicateObservation` and `CrashPoint::AfterTransitionSeal` in `experiment.rs`, including their string forms and `CrashPoint::ALL`. Exercise both points and the existing checkpoint/WAL truncation points. Resume from the existing fake store and show all durably recorded occurrences remain and no replay copy increases the count. Exercise a write committed with a lost response, a retry failure followed by resume, and a sink outage. Use a single-inflight fixture to show an ordinary non-journal error after persisting an observation does not discard its still-available intent, and resume repairs it. Use a fast-mode fixture with reversed completion order and changed replay classification, including a sealed record and a partial one. Verify persisted parent/hash/route and stable job IDs. Assert that a failed put leaves checkpoint generation and a surviving WAL key unchanged. Test envelope IDs using distinct experiment, run and producer IDs. Exercise a checkpoint bound with a missing sequence before a later sealed record. If a fast-mode fixture shows a pre-existing WAL gap, expect a coverage diagnostic and confirm it does not lose already durable observations.

Run `cargo test -p orch-server --test loop_detection --test fast_replay --test chaos_resume --test seed_gate --test plateau_ladder` after this package. The seed gate compares two runs. Check that new payload values retain same-seed determinism.

---

# 02 Analyze the stored state-hash graph

Add the public module `orch_server::loop_analysis` in `crates/orch-server/src/loop_analysis.rs` and export it from `crates/orch-server/src/lib.rs` (proposed). The analyzer reads a quiesced experiment through the existing `SnapshotStoreClient` and never calls the runner, scorer or hypervisor. Use the durable transition input defined in [capture](01-transition-capture.md). The caller supplies `experiment_id` and the effective configuration hash required by the existing checkpoint decoder, and halts writes before analysis. The existing store interface offers no snapshot transaction spanning queries and metadata.

Use proposed `load_graph<S: SnapshotStoreClient>(store: &S, experiment_id: &str, config_hash: &[u8; 32], end_batch_exclusive: Option<u64>) -> Result<GraphInput, LoopAnalysisError>` and pure `analyze(input: &GraphInput) -> LoopReport`. Use `orch_checkpoint::decode_checkpoint` to validate the checkpoint and derive the default duplicate-range bound. The optional bound can include a known quiesced tail beyond the checkpoint. A smaller bound is invalid. The library reads only and adds no binary, crate or dependency.

## Input and validation

Query all node statuses with `QueryNodesRequest`, as in `ExperimentRunner::resume`. Decode `OrchNodeAttrsV1` via `orch_driver::node_attrs::decode_node_attrs`. Take node identity and parent from `NodeMeta`, and state hash from decoded attrs. Include the root and committed `Pruned` nodes. `ExperimentRunner::bootstrap_fresh` stores the scorer hash through the same attrs envelope for the root. Add each parent-to-child tree edge and every resolved duplicate edge. A discarded regression, prune-drop child or unscored job has no stored child endpoint.

Check experiment scope, root presence, unique node IDs, valid parent references and matched node hash equality. Return a descriptive error for invalid structure, malformed metadata or a failed read. Surface unmatched duplicate observations separately with parent, hash and occurrence key. Only resolved observations contribute duplicate edges. Reject unsupported input versions and expose the incomplete coverage of older artifacts under the capture contract.

Map each state hash to a single vertex containing its sorted node IDs. A tree edge between equal hashes becomes a self-edge. Keep occurrence counts independent from SCC traversal, which needs only one arc per ordered vertex pair. Keep both counts and deterministic witness edges in the report where applicable.

## Output

Use an iterative SCC algorithm with linear graph traversal cost, followed by deterministic ordering by hash and member node IDs. Use sorted adjacency and choose one deterministic directed witness cycle per cyclic component. A cycle is a component of size greater than one or a singleton with a self-edge. The witness must close and each hop must exist in the normalized graph. Avoid exponential enumeration of elementary cycles.

Report stable lists of cyclic SCCs, terminal SCCs and observed attractor candidates, including all member hashes and contributing node IDs in each listed component. Include each node status and store expand count so leaves can be interpreted. Distinguish the scope of all current node rows from the duplicate scan bound, and report missing and unsealed batches and unknown tail coverage. A terminal SCC has no edge to a different component. This includes acyclic terminal singletons. An observed attractor candidate is a terminal cyclic SCC in the observed graph. Include coverage counters for recorded occurrences and unmatched outcomes and the limitation on sampled graph closure. Unexplored schedules, discarded transitions and canonical hash aliasing can all hide workload exits. Discovery stopping on a goal or budget does not establish that the workload is trapped. A reclassified job may leave both an original durable duplicate observation and a tree edge from recovery. The report represents observations across runner incarnations.

## Acceptance

- A fake-store integration test invokes the public library entry point on a completed runner graph. Assert at least one expected loop including the exact member hashes and node IDs. Verify that a retained forward tree edge plus a duplicate return edge together close an ancestor cycle. Assert matching semantics for the self-return and cross-branch fixtures, including a cross-branch edge with no path back.
- Synthetic tests cover an acyclic chain, an expanded leaf with no retained children, a self-loop, a cyclic SCC with an exit, a terminal multi-state cycle, a terminal singleton, repeated observations of one arc, hash aliases and disconnected components. Assert stable ordering under shuffled input and test a deep chain without recursion.
- Read failures, malformed metadata, dangling node endpoints, hash mismatch, a missing checkpoint and a pre-feature store have explicit outcomes. A quiesced input with a post-checkpoint return proves that the report labels the default bound and includes the return when given the larger bound. Unmatched observations are visible in the report.
- Use `cargo test -p orch-server --test loop_detection` for the proposed run-backed integration target. Use the full workspace test gate for pure analyzer tests.

---

# 03 Documentation amendment

After the storage and report contracts stabilize, add a Dec 10, 2026 amendment in the orchestrator-owned documentation in this checkout. Add `docs/loop-detection.md` (new) and link it from `README.md`. The checkout has as-built implementation notes under `.agents/plans/` and `.agents/requests/`, with no `.agents/docs/` directory. Use Exploration Orchestrator ARCHITECTURE §4 and API §6 as reference names. The dated in-repo file is the as-built amendment for those sections. Also add the new terminal reason to `docs/runtime-terminal-reasons.md`.

- Commit rules. Preserve prune precedence, duplicate discard, visit and mirror bookkeeping, and single-parent tree storage. Describe the additional duplicate transition, its occurrence key and unresolved-route behavior. Explain which transitions are represented and which outcomes produce no edge.
- Events and storage. List the event name, exact field names, payload types and run identity. Explain replay and event deduplication, and how to get an offline graph from the fake store. State that the emitter is bounded and may drop events, and that legacy node events do not carry every state hash. The store is the analysis input.
- Report contract. Define cycle, terminal SCC and observed attractor. Include a minimal fake-backed example and the exact test invocation. Explain why unobserved transitions, budget limits, prune policy and hash aliasing limit conclusions about the workload. The canonical hash ignores volatile fields and can merge states that differ in gameplay.
- Rollout. Use fresh runs. Record the lack of an old-format migration and the unchanged shared proto dependency. Defer plateau integration, Observatory UI, M6 infrastructure and private trace analysis. Use public or synthetic examples without ROM identity, RAM offsets or private paths.

Acceptance comes from tracing each documented field and guarantee to the implementation and running the documented fake-backed invocation. Where the roadmap's earlier statements differ, the dated amendment describes the as-built behavior.

---

# 04 Execution handoff

Use `feat/loop-detection`. Check the [overview](00-overview.md) status before implementation. In the implementation session, run `bn prime` and locate or create the governing issue through `bn` following that session’s authorization and the repository workflow.

| Order | Package | Verification |
| --- | --- | --- |
| 1 | [Capture transitions](01-transition-capture.md) | Verify the typed storage/event contract and live/replay behavior using the existing server fakes. |
| 2 | [Analyze a run](02-offline-analysis.md) | Verify report semantics on fixtures and a graph produced by the fake runner. Analysis fixtures can proceed alongside package 1 once the read contract is fixed. |
| 3 | [Document the amendment](03-documentation.md) | Confirm the dated amendment matches the implemented event payload, storage coverage, and report. |

Run the integration gates from the repository root with the sibling control-plane checkout in place.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test -p orch-core core_validation
cargo test --workspace --all-features
cargo test -p orch-server --test seed_gate
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
git diff --check
```

CI runs seed and full-workspace gates on x86_64 and aarch64. Confirm repeated same-seed runs agree on the event-sequence hash and tree hash, allowing the expected new event sequence versus older builds. For the same deterministic fake seed and configuration, compare baseline and branch tree hashes and plateau outputs. Filtering only the new event type from the branch projection should restore the baseline event sequence. Preserve fast-replay and chaos-resume tree invariants, pause/stop behavior, and game-workload plateau gates.

Done means the fake-backed runner records a recoverable occurrence for each matched duplicate in scope and emits its documented transition event, the offline reader reports the expected state membership and closure, and all integration gates pass. Scan the complete PR diff, including code, documentation and fixtures, for ROM identity, RAM offsets and private paths. Use synthetic hashes and IDs. In the implementation session, commit the verified changes on the feature branch, confirm a clean worktree and a nonempty base-to-HEAD diff, then invoke `$review-gauntlet`. After its two checkpoints pass, open the PR for Matt. Link the fake-backed evidence and follow the repo's issue and session close instructions in that session.

Track plateau integration as the next separate change. Observatory UI, M6 infrastructure and private trace analysis remain deferred.

## crates/orch-core/src/commit.rs

```text
257     parent_score: f64,
258     child: ScoredChild,
259     rules: &CommitRules,
260 ) -> Result<ChildCommit, CommitError> {
261     if child.prune {
262         return match rules.prune_action {
263             PruneAction::Drop => Ok(ChildCommit::new(
264                 CommitDisposition::Discard(DiscardReason::PruneDrop),
265                 None,
266                 None,
267             )),
268             PruneAction::Exhausted => {
269                 let child_id = state.tree.insert_child(parent, child.payload)?;
270                 state.ensure_tracking(child_id);
271                 state.tree.mark_pruned(child_id)?;
272                 state.seen.insert(child.payload.state_hash, child_id);
273                 state.cell_mirror.bump(child.payload.cell);
274                 Ok(ChildCommit::new(
275                     CommitDisposition::PrunedExhausted,
276                     Some(child_id),
277                     None,
278                 ))
279             }
280         };
281     }
282 
283     if child.duplicate {
284         state.cell_mirror.bump(child.payload.cell);
285         let route = state.seen.get(child.payload.state_hash);
286         if let Some(existing) = route {
287             if existing != parent {
288                 state.tree.increment_visits(existing)?;
289             }
290         }
291         return Ok(ChildCommit::new(
292             CommitDisposition::Discard(DiscardReason::Duplicate),
293             None,
294             route,
295         ));
296     }
297 
298     let worse_than_parent = child.payload.score.get() + rules.epsilon_keep < parent_score;
299     let known_cell = state.cell_mirror.count(child.payload.cell) > 0;
300     if worse_than_parent && known_cell {
301         return Ok(ChildCommit::new(
```

## crates/orch-server/src/experiment.rs

```text
985     async fn load_wal_entries(
986         &mut self,
987         checkpoint: &CheckpointV1,
988     ) -> ClientResult<Vec<ExpansionIntent>> {
989         let store = self.store.clone();
990 
991         // Finish any interrupted truncation: downward from batch_seq - 1.
992         let mut seq = checkpoint.batch_seq;
993         while seq > 0 {
994             seq -= 1;
995             let key = MetadataKey::wal(&self.cfg.experiment_id, seq);
996             match store.get_metadata(GetMetadataRequest { key }).await {
997                 Ok(_) => {
998                     let delete = DeleteMetadataRequest {
999                         key: MetadataKey::wal(&self.cfg.experiment_id, seq),
1000                         expected_generation: MetadataExpectation::unconditional(),
1001                     };
1002                     match retry_rpc(&self.retry, || store.delete_metadata(delete.clone())).await {
1003                         Ok(_) => {}
1004                         Err(error) if error.kind() == ClientErrorKind::NotFound => {}
1005                         Err(error) => return Err(error),
1006                     }
1007                 }
1008                 Err(error) if error.kind() == ClientErrorKind::NotFound => break,
1009                 Err(error) if is_retryable(&error) => {
1010                     tokio::time::sleep(Duration::from_millis(2)).await;
1011                     seq += 1;
1012                     continue;
1013                 }
1014                 Err(error) => return Err(error),
1015             }
1016         }
1017 
1018         // Collect the replayable window: upward from batch_seq.
1019         let inflight = u64::from(self.cfg.config.scheduling.max_inflight_batches.max(1));
1020         let mut intents = Vec::new();
1021         let mut seq = checkpoint.batch_seq;
1022         let mut consecutive_misses = 0u64;
1023         while consecutive_misses <= inflight + 1 {
1024             let key = MetadataKey::wal(&self.cfg.experiment_id, seq);
1025             match store.get_metadata(GetMetadataRequest { key }).await {
1026                 Ok(response) => {
1027                     consecutive_misses = 0;
1028                     let intent = decode_intent(&response.value).map_err(|error| {
1029                         ClientError::new(ClientErrorKind::DataLoss, error.to_string())
1030                     })?;
1031                     intents.push(intent);
1032                 }
1033                 Err(error) if error.kind() == ClientErrorKind::NotFound => {
1034                     consecutive_misses += 1;
1035                 }
1036                 Err(error) if is_retryable(&error) => {
1037                     tokio::time::sleep(Duration::from_millis(2)).await;
1038                     continue;
1039                 }
1040                 Err(error) => return Err(error),
1041             }
1042             seq += 1;
1043         }
1044         intents.sort_by_key(|intent| intent.seq);
1045         Ok(intents)
1046     }
1069         match result {
1070             Ok(()) => {}
1071             Err(error) if error.message().starts_with(CRASHED_MARKER) => {
1072                 // Simulated SIGKILL: no final checkpoint, no status change —
1073                 // the process is gone.
1074                 return Err(error);
1075             }
1076             Err(error) => {
1077                 self.status = ExperimentState::Failed;
1078                 self.failure_reason = Some(cataloged_failed_reason(error.message()));
1079             }
1080         }
1081 
1082         // Final checkpoint (stop / budgets / goal / failure all land here).
1083         let ownership_lost = self
1084             .failure_reason
1085             .as_deref()
1086             .is_some_and(|reason| reason.starts_with(REASON_CAS_OWNERSHIP_LOST));
1087         if !ownership_lost {
1088             if let Err(error) = self.checkpoint().await {
1089                 if self.failure_reason.is_none() {
1090                     self.status = ExperimentState::Failed;
1091                     self.failure_reason = Some(cataloged_failed_reason(error.message()));
1092                 }
1093             }
1094         }
1095         self.publish_status();
1096         Ok(RunOutcome {
1097             state: self.status,
1098             expansions: self.expansions,
1099             nodes: self.commit_state.tree.len() as u64,
1100             best_score: self.best_score,
1101             goal_nodes: self.goal_nodes.clone(),
1130         // WAL replay phase: strictly sequential and identical in fast and
1131         // deterministic mode (§8.2 step 2). Each surviving intent re-runs
1132         // its pure jobs and re-commits with adoption of already-committed
1133         // children, reproducing the original run's effects exactly.
1134         while let Some(intent) = self.replay_queue.pop_front() {
1135             if !self.handle_control(pipeline, inflight).await? {
1136                 return Ok(());
1137             }
1138             self.dispatch_replay(pipeline, &intent).await?;
1139             let done = pipeline.next_completed().await?.ok_or_else(|| {
1140                 ClientError::new(ClientErrorKind::Internal, "pipeline ended during replay")
1141             })?;
1142             let commit_started = tokio::time::Instant::now();
1143             let goal = self.commit_replayed(done, &intent).await?;
1144             self.metrics
1145                 .observe_batch_latency(BatchLatencyStage::Commit, commit_started.elapsed());
1146             self.publish_status();
1147             self.crash_check(CrashPoint::AfterCommitBeforeCheckpoint)?;
1148             if let Some(goal_node) = goal {
1149                 self.checkpoint().await?;
1150                 if self.cfg.config.on_goal == OnGoal::Stop {
1151                     self.status = ExperimentState::GoalReached;
1152                     let _ = goal_node;
1153                     return Ok(());
1154                 }
1155             } else {
1156                 self.maybe_checkpoint().await?;
1157             }
1158         }
1159 
1160         self.run_loop(pipeline, inflight).await
1161     }
1201 
1202             // C. SCORE + COMMIT the next completed batch.
1203             let Some(done) = pipeline.next_completed().await? else {
1204                 return Ok(());
1205             };
1206             let intent = inflight.remove(&done.seq).ok_or_else(|| {
1207                 ClientError::new(ClientErrorKind::Internal, "completed unknown batch")
1208             })?;
1209             let commit_started = tokio::time::Instant::now();
1210             let goal = self.commit_completed(done, &intent).await?;
1211             self.metrics
1212                 .observe_batch_latency(BatchLatencyStage::Commit, commit_started.elapsed());
1213             self.publish_status();
1214 
1215             self.crash_check(CrashPoint::AfterCommitBeforeCheckpoint)?;
1216             if let Some(goal_node) = goal {
1217                 // Checkpoint on goal (ARCHITECTURE.md §8 cadence list).
1218                 self.checkpoint().await?;
1219                 if self.cfg.config.on_goal == OnGoal::Stop {
1220                     self.drain_inflight(pipeline, inflight).await?;
1221                     self.status = ExperimentState::GoalReached;
1222                     let _ = goal_node;
1223                     return Ok(());
1224                 }
1225             } else {
1226                 self.maybe_checkpoint().await?;
1227             }
1228         }
1229     }
1230 
1392             .map_err(|error| ClientError::new(ClientErrorKind::Internal, error.to_string()))?;
1393         let store = self.store.clone();
1394         // Unconditional: a replayed intent's WAL entry already exists (same
1395         // seq => bitwise-identical intent), and fresh seqs never collide
1396         // because resume advances batch_seq past every surviving entry.
1397         let put = PutMetadataRequest {
1398             key: MetadataKey::wal(&self.cfg.experiment_id, intent.seq),
1399             value: wal_bytes,
1400             expected_generation: MetadataExpectation::unconditional(),
1401         };
1402         retry_rpc(&self.retry, || store.put_metadata(put.clone())).await?;
1403         self.crash_check(CrashPoint::AfterWalWrite)?;
1404 
1405         let runtime = self.runtimes.get(&intent.node).ok_or_else(|| {
1406             ClientError::new(
1407                 ClientErrorKind::Internal,
1408                 format!("no runtime for node {}", intent.node.get()),
1409             )
1410         })?;
1411         pipeline
1412             .submit(Batch {
1413                 seq: intent.seq,
1414                 parent: intent.node,
1415                 parent_snapshot: runtime.snapshot,
1416                 required_class: Some(runtime.class.clone()),
1417                 bursts: response.bursts,
1418             })
1419             .await?;
1420         self.crash_check(CrashPoint::AfterDispatch)?;
1421         self.batch_seq = self.batch_seq.max(intent.seq + 1);
1422         inflight.insert(intent.seq, intent);
1423         Ok(())
1424     }
1670                         self.update_node(NodeUpdate {
1671                             node_id: existing,
1672                             status: None,
1673                             progress_score: None,
1674                             novelty_score: None,
1675                             visit_count_delta: 1,
1676                             expand_count_delta: 0,
1677                             touch_visited: true,
1678                             attrs: None,
1679                         })
1680                         .await?;
1681                     }
1682                     self.emitter.emit(
1683                         ts,
1684                         "node-pruned",
1685                         events::node_pruned_payload(done.parent, reason, None),
1686                     );
1687                 }
1688             }
1689         }
1690 
1691         // Parent bookkeeping (rules 4/5).
1692         let parent_status = self
1693             .commit_state
1694             .tree
1695             .get(done.parent)
1696             .expect("parent in tree")
1697             .status;
1698         self.update_node(NodeUpdate {
1699             node_id: done.parent,
1700             status: Some(parent_status),
1701             progress_score: None,
1702             novelty_score: None,
1703             visit_count_delta: 1,
1704             expand_count_delta: 1,
1705             touch_visited: true,
1706             attrs: None,
1707         })
1708         .await?;
1709         if outcome.parent_evicted.is_some() {
1710             self.emitter.emit(
1711                 ts,
1712                 "node-pruned",
1713                 events::node_pruned_payload(done.parent, PruneReason::FrontierEvict, None),
1714             );
1715         }
1716 
1717         self.replay_commits(committed_states).await?;
1718 
1719         self.expansions += 1;
1720         self.commits_since_checkpoint += 1;
1721         self.emitter.emit(
1722             ts,
1723             "batch-completed",
1724             events::batch_completed_payload(
1725                 done.seq,
1726                 done.parent,
1874             let hash = result.state_hash;
1875             let cell = result.novelty_detail.cell_key;
1876 
1877             // Adoption: this exact child row already exists (same parent,
1878             // same producing burst, same state hash).
1879             if let Some(&existing) = self.node_bursts.get(&(parent, job.burst.burst.burst_id)) {
1880                 let adopted = self.commit_state.tree.get(existing).is_some_and(|record| {
1881                     record.parent == Some(parent) && record.state_hash == hash
1882                 });
1883                 if adopted {
1884                     all_duplicate = false;
1885                     committed_count += 1;
1886                     committed_states.push(CommittedState {
1887                         state_hash: hash,
1888                         cell_key: cell,
1889                     });
1890                     let record = self
1891                         .commit_state
1892                         .tree
1893                         .get(existing)
1894                         .expect("adopted node in tree");
1895                     if best_committed.is_none_or(|(_, best)| record.score.get() > best) {
1896                         best_committed = Some((existing, record.score.get()));
1897                     }
1898                     if record.goal && goal_node.is_none() {
1899                         goal_node = Some(existing);
1900                     }
1901                     continue;
1902                 }
1903             }
1904 
1916                 hash,
1917                 result.stage,
1918                 capture.frame_counter,
1919             );
1920 
1921             if prune {
1922                 all_duplicate = false;
1923                 match rules.prune_action {
1924                     orch_core::types::PruneAction::Drop => {
1925                         discarded_count += 1;
1926                     }
1927                     orch_core::types::PruneAction::Exhausted => {
1928                         let node_id = self
1929                             .commit_state
1930                             .tree
1931                             .insert_child(parent, payload)
1932                             .map_err(|error| {
1933                                 ClientError::new(
1934                                     ClientErrorKind::Internal,
1935                                     format!("replay insert failed: {error:?}"),
1936                                 )
1937                             })?;
1938                         self.commit_state.ensure_tracking(node_id);
1939                         self.commit_state.tree.mark_pruned(node_id).ok();
1940                         self.commit_state.seen.insert(hash, node_id);
1941                         self.commit_state.cell_mirror.bump(cell);
1942                         self.create_child_node(node_id, parent, job, result, NodeStatus::Pruned)
1943                             .await?;
1944                         self.crash_check(CrashPoint::AfterCreateNode)?;
1945                         self.register_committed_child(node_id, job, hash, cell);
1946                         committed_count += 1;
1947                         committed_states.push(CommittedState {
1948                             state_hash: hash,
1949                             cell_key: cell,
1950                         });
1951                         self.emitter.emit(
1952                             ts,
1953                             "node-pruned",
1954                             events::node_pruned_payload(
1955                                 parent,
1956                                 PruneReason::Exhausted,
1957                                 Some(node_id),
1958                             ),
1959                         );
1960                     }
1961                 }
1962                 continue;
1963             }
1964 
1965             if duplicate {
1966                 discarded_count += 1;
1967                 self.discarded_dup += 1;
1968                 self.commit_state.cell_mirror.bump(cell);
1969                 let route = self.commit_state.seen.get(hash);
1970                 if let Some(existing) = route {
1971                     if existing != parent {
1972                         self.commit_state.tree.increment_visits(existing).ok();
1973                     }
1974                     self.update_node(NodeUpdate {
1975                         node_id: existing,
1976                         status: None,
1977                         progress_score: None,
1978                         novelty_score: None,
1979                         visit_count_delta: 1,
1980                         expand_count_delta: 0,
1981                         touch_visited: true,
1982                         attrs: None,
1983                     })
1984                     .await?;
1985                 }
1986                 self.emitter.emit(
1987                     ts,
1988                     "node-pruned",
1989                     events::node_pruned_payload(parent, PruneReason::Duplicate, None),
1990                 );
1991                 continue;
1992             }
1993 
1994             all_duplicate = false;
1995             let worse = payload.score.get() + rules.epsilon_keep < parent_score_value;
1996             let known_cell = self.commit_state.cell_mirror.count(cell) > 0;
2343     /// The seq a checkpoint may claim as fully covered: everything below
2344     /// the first still-queued replay intent (or batch_seq once the replay
2345     /// queue has drained).
2346     fn effective_checkpoint_seq(&self) -> u64 {
2347         self.replay_queue
2348             .front()
2349             .map_or(self.batch_seq, |intent| intent.seq)
2350     }
2435         // WAL truncation: the checkpoint covers every batch below the
2436         // effective seq. While WAL replay is still outstanding (a Pause or
2437         // goal checkpoint can fire mid-replay) the effective seq is capped
2438         // at the first un-replayed intent, so queued replays are never
2439         // truncated and a restart re-loads a batch_seq that still points at
2440         // them (review finding).
2441         let effective_seq = self.effective_checkpoint_seq();
2442         self.crash_check(CrashPoint::BeforeWalDelete)?;
2443         let store = self.store.clone();
2444         for seq in self.wal_floor..effective_seq {
2445             let delete = DeleteMetadataRequest {
2446                 key: MetadataKey::wal(&self.cfg.experiment_id, seq),
2447                 expected_generation: MetadataExpectation::unconditional(),
2448             };
2449             match retry_rpc(&self.retry, || store.delete_metadata(delete.clone())).await {
2450                 Ok(_) => {}
2451                 Err(error) if error.kind() == ClientErrorKind::NotFound => {}
2452                 Err(error) => return Err(error),
2453             }
2454         }
2455         self.wal_floor = effective_seq;
2456         self.crash_check(CrashPoint::AfterWalDelete)?;
2457 
2458         self.checkpointed_batch_seq = effective_seq;
```

## crates/orch-clients/src/snapshot_store.rs

```text
215 }
216 
217 #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
218 pub struct QueryNodesResponse {
219     pub nodes: Vec<NodeMeta>,
220 }
221 
222 #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
223 pub struct PutMetadataRequest {
224     pub key: MetadataKey,
225     pub value: Vec<u8>,
226     pub expected_generation: MetadataExpectation,
227 }
228 
229 #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
230 pub struct PutMetadataResponse {
231     pub generation: MetadataGeneration,
232 }
233 
234 #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
235 pub struct GetMetadataRequest {
236     pub key: MetadataKey,
237 }
238 
239 #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
240 pub struct GetMetadataResponse {
241     pub value: Vec<u8>,
242     pub generation: MetadataGeneration,
243 }
244 
245 #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
246 pub struct DeleteMetadataRequest {
247     pub key: MetadataKey,
248     pub expected_generation: MetadataExpectation,
249 }
250 
251 #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
252 pub struct DeleteMetadataResponse;
253 
254 #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
255 pub struct PruneSubtreeRequest {
256     pub experiment_id: String,
257     pub node_id: NodeId,
258     pub allow_root: bool,
259 }
260 
261 #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
262 pub struct PruneSubtreeResponse {
263     pub nodes_pruned: u64,
264 }
265 
266 #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
267 pub struct NodeAttrs(pub Vec<u8>);
268 
269 impl NodeAttrs {
270     pub const MAX_BYTES: usize = 16 * 1024 * 1024;
271 
272     pub fn new(bytes: Vec<u8>) -> ClientResult<Self> {
273         if bytes.len() > Self::MAX_BYTES {
274             return Err(ClientError::new(
275                 ClientErrorKind::InvalidRequest,
```
