Keep the per-batch metadata design. The main blocking gap is checkpoint recovery: preventing checkpointing only after transition-log errors does not protect unfinished batches after other runtime errors.

The embedded evidence supports reusing stored node rows for parent edges and hashes, and generic metadata for duplicate observations. It also supports leaving the shared proto unchanged: the checked-out Observatory contract already carries a string event type and opaque JSON payload. This establishes local representability, not Observatory owner acceptance.

Avoiding cumulative checkpoint history is a sound rationale. The stronger claim that a decision journal necessarily changes commit ownership is not established by the packet. The useful distinction is narrower: this ledger preserves observation history while existing code continues to own runtime decisions.

The coverage map assesses the proposed plan; implementation and runtime verification remain outstanding.

| Explicit requirement or constraint | Plan location | Acceptance criterion and coverage |
|---|---|---|
| Detect cycles and attractors on the state-hash graph, independently of workload | Outcomes; 02 Input and Output | Public library analyzes synthetic graphs and a completed fake-runner graph without calling workload services. Covered. |
| Preserve game workloads and existing commit behavior | 01 opening; 01 Acceptance; 04 gates | Existing tree, visits, selection, scorer, goal, regression and plateau checks pass. Covered, subject to recovery correction F1. |
| Record duplicate occurrences with parent, matched existing node and hash in events and storage | 01 Owned formats; Write order 1–3 | Assert exact endpoints, hash, occurrence identity and event fields; repeated identical transitions remain separate occurrences. Covered. |
| Handle duplicate flags without a matched node | 01 observation schema; 02 validation | Preserve an unresolved diagnostic, emit its documented payload and add no graph edge. Covered. |
| Preserve prune precedence; avoid treating the legacy reason fallback as a duplicate transition | 01 opening; 01 Acceptance | Prune-drop with the legacy duplicate reason creates no typed transition. Covered. |
| Cover live commits and WAL replay without changing runtime decision ownership | 01 Write and replay order | Persisted observation routes survive replay classification changes; runtime bookkeeping remains existing behavior. Design covered; targeted verification gap F3. |
| Use stable occurrence identity, independent of arrival position or session event sequence | 01 schema and Write order 1; event contract | Identity uses batch sequence and `JobResult.job_idx`; session restart cannot create a new logical occurrence. Covered; exercise reverse arrival order under F3. |
| Keep observations durable across crashes, retries, checkpoints and WAL truncation | 01 Write order 2–4; Acceptance | Lost responses, partial batches and restarts retain observations and required repair intents. **Missing coverage: F1.** |
| Keep event delivery best effort without making storage depend on sink availability | 01 event contract; Acceptance | Sink outage or overflow cannot remove durable observations. Covered. |
| Provide a workspace offline CLI **or library**, reading event logs **or stored graphs** | 02 opening | A public library reads the existing store interface. Choosing the stored-graph alternative satisfies the request; event-log ingestion is unnecessary. Covered. |
| Reuse stored tree edges and hashes | 02 Input | Query all statuses, decode existing attrs, include root and committed pruned nodes. Supported by the embedded resume, node-write and decoder evidence. Covered. |
| Analyze hashes rather than node identities; preserve aliases and self-loops | 02 Input and Acceptance | Quotient nodes by hash, retain node IDs as provenance, and preserve equal-hash tree edges as self-loops. Covered. |
| Report cycles, terminal SCCs, attractors and member states | 02 Output | Deterministic component membership and valid closing witness cycles; terminal acyclic singletons are distinguished from terminal cyclic candidates. Covered. |
| Avoid interpreting sampled closure as proof of a workload trap | Design and panel; 02 Output; 03 Report contract | Report sampled-graph limitations, discarded/unexplored transitions, budget stopping and hash aliasing. Covered; scope reporting needs F2. |
| Exercise existing fakes | 01 and 02 Acceptance | Fake-store runner integration checks persisted records, envelopes and analyzer output. Covered. |
| Add a dated amendment to orchestrator-owned commit and event documentation | 03 | Dec. 10, 2026 amendment, README link, exact implemented fields and fake-backed invocation. Covered. |
| Preserve plateau behavior and identify integration as follow-up | Outcomes; 01 Acceptance; 03; 04 | Plateau regression gates pass; integration remains a separate next change. Covered. |
| Defer Observatory UI, real hypervisor/store M6 and private trace analysis | Outcomes; 03 Rollout; 04 | Implementation and examples remain within fake/public/synthetic scope. Covered. |
| Leave scorer hashing unchanged and explain volatile-field aliasing | Outcomes; 02 Output; 03 Report contract | No hash-definition change; documentation explicitly explains possible gameplay-state merging. Covered. |
| No active-user compatibility requirement, migration or feature flag | Application context; 01 reader contract; 03 Rollout | Ship on fresh runs; reject pre-feature stores explicitly; no flag or backfill. Covered. |
| Follow the cross-repository workflow if shared schemas actually change | Design and panel | Stop affected work until an accepted owner request and verified usable pin exist. No such change is currently evidenced. Covered. |
| Respect clean-room restrictions and exclude ROM identity, RAM offsets and private paths | Evidence brief; Outcomes; 03 Rollout | Use permitted sources and public/synthetic fixtures; review committed material for prohibited content. Covered. |
| Respect metadata key/value limits | 01 Owned formats | Encoded records and keys fit the documented limits before mutation. **Bound evidence missing: F4.** |
| Use the target branch and execution tracking | 04 | Verify branch/readiness and follow authorized Beans tracking. Unexplained blocked status needs F5. |
| Run required quality and determinism gates | 01 Acceptance; 04 commands and following paragraph | All listed commands pass; same-seed hashes agree; fast replay, chaos resume, pause/stop and game gates pass. Covered as future verification. |
| Run the supplied review gauntlet, then open a PR for Matt | 04 final paragraph; supplied skill | Meet readiness prerequisites; complete planning, independent correctness and maintainability passes, required verification and push checkpoints; then open PR. Sequencing gap F5. |
| Keep this refinement planning-only, with no tools, delegation, edits or skill execution | Current review | Return packet-grounded corrections only. Satisfied. |

1. **Blocking — checkpoint coverage must follow durable batch completion.**

   **Plan location:** 01, Write and replay order 3–4; offline checkpoint-bound enumeration; 04 completion criteria.

   **Evidence:** The packet states that ordinary runtime errors trigger checkpointing, while simulated SIGKILL is treated specially. `effective_checkpoint_seq()` derives coverage from replay/dispatch state, which is explicitly not proof that each batch committed. The plan adds a checkpoint exception only for transition-log persistence failures.

   **Implementing-agent failure mode:** An observation is persisted, then a later node update, scorer operation or other required write fails before sealing. The ordinary error path checkpoints and deletes the batch’s WAL intent. The retained unsealed record identifies incomplete coverage, but resume no longer has the intent needed to finish it. Failure before the first observation can instead leave a missing record.

   **Proposed correction:** Make sealing the completion criterion for the existing checkpoint/WAL coverage frontier. Track the oldest dispatched batch that has not completed its required writes and durable seal; cap checkpoint resume coverage and WAL deletion at that frontier on every exit path, including ordinary errors. Keep dispatch allocation separate from this coverage value. This remains a telemetry ledger, not a replacement decision journal.

   **Acceptance:** Inject a non-transition-log failure after an observation write and before sealing. Verify checkpointing cannot discard its repair intent, resume completes it, and later completed batches survive. Also exercise failure before the batch’s first ledger write.

2. **Improvement — describe the reader’s actual graph scope and unknown tail explicitly.**

   **Plan location:** 01 offline-reading paragraph; 02 Input and Output.

   **Evidence:** The reader queries all stored nodes but reads duplicate records only below `checkpoint.batch_seq`. The packet supplies no demonstrated node-to-batch field for filtering node rows to that bound. Quiescing writes prevents concurrent changes; it does not remove already-persisted post-checkpoint rows or observations.

   **Implementing-agent failure mode:** A report includes a post-checkpoint forward edge while omitting its persisted duplicate return, yet appears fully covered because every batch below the checkpoint bound is sealed. “Checkpoint status” alone has no defined evidence source proving the run has no tail.

   **Proposed correction:** Define this as an observed graph containing all queried node rows plus the specified duplicate-record prefix. Expose the node scope, duplicate sequence bound, missing/unsealed batches and whether tail completeness is known. Do not infer a complete run from an internally complete prefix. A true checkpoint snapshot would require additional provenance not established here.

   **Acceptance:** Analyze a quiesced store containing post-checkpoint nodes and observations. Assert the scope and unknown tail are explicit even when the scanned interval contains no gaps.

3. **Improvement — directly test replay-order changes and authoritative observations.**

   **Plan location:** 01 Write and replay order 2–3; 01 Acceptance.

   **Evidence:** Fast mode returns jobs in arrival order, whereas WAL replay uses dispatch order. The source checks explicitly warn that classification can differ. Current acceptance cases require crashes and idempotent counts but do not require this ordering difference.

   **Implementing-agent failure mode:** An implementation passes ordinary replay tests while substituting a newly resolved route, resolving a historically unresolved observation, or silently appending observations to a sealed batch.

   **Proposed correction:** Add controlled fast-mode fixtures that force completion order to differ from replay order and demonstrate changed classification. Cover partially written and sealed records separately. Validate existing occurrences against their parent/hash identity even when replay takes an adoption or nonduplicate branch; preserve their recorded matched endpoint, including `None`.

   **Acceptance:** Assert unchanged occurrence keys and stored endpoints, correct use of `job_idx`, immutable sealed contents, and replay events projected from the retained records.

4. **Improvement — prove the per-batch representation fits supported batches.**

   **Plan location:** 01, `TransitionBatchV1` size constraint and write protocol.

   **Evidence gap:** The store limit is 16 MiB. “Bounded by job count” establishes finite growth but supplies no supported job-count or encoded-size bound. Rewriting an accumulating batch record can reach the limit after earlier observations have already been stored.

   **Implementing-agent failure mode:** A supported batch repeatedly exceeds the value limit at the same occurrence; retaining WAL makes the failure recoverable in principle but cannot make that batch encodable.

   **Proposed correction:** Establish the maximum encoded size from supported configuration and validate the bound before dispatch or commit mutation. If supported batches can exceed one value, use bounded records within the same per-batch namespace and define sealing over those records. Validate the generated key length as well.

   **Acceptance:** Boundary tests cover the largest supported batch and deterministic handling of an oversized configuration without leaving partially applied work.

5. **Improvement — make the implementation-to-gauntlet handoff executable.**

   **Plan location:** Overview status; 04 Execution handoff.

   **Evidence:** The overview says “Blocked” without identifying a blocker or clearance condition. The supplied gauntlet requires a clean index/worktree and a nonempty committed `BASE...HEAD` diff. The handoff currently jumps from implementation and gates to invoking the skill.

   **Implementing-agent failure mode:** The second session either stops at an unexplained status or invokes the gauntlet with uncommitted implementation changes and fails its readiness gate.

   **Proposed correction:** State the concrete blockers and their clearance criteria. After implementation verification, instruct the session to inspect and commit the implementation on `feat/loop-detection`, confirm a clean worktree and nonempty branch diff, then invoke the gauntlet. Leave its panel selection, two passes, checkpoint pushes and failure handling to the supplied skill. Open the PR only after successful completion.

   **Acceptance:** The handoff names a reachable ready state, and gauntlet entry satisfies its documented prerequisites without requiring another operator decision.
