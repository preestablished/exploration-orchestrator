The bounded SCC approach is sound for the stated definition of observed closure. Keep it. The main corrections concern the boundary between valid stored evidence, admitted online evidence, and replay.

The map below treats acceptance criteria as planned checks, not completed verification.

| Explicit requirement | Plan location | Acceptance criterion and coverage |
|---|---|---|
| Use the named plan, repository, branch, and `36263da` base; planning only under `.agents/plans/plateau-loop-signal/`; no source changes, commits, pushes, PR, or questions | Overview; 04; research/addenda | Scope and starting point are recorded. Planning-only claims are supplied; filesystem and branch evidence are outside this packet. |
| Follow AGENTS.md, CLAUDE.md, and planning conventions; beans read-only | Research/request and addenda | Constraints are recorded. Applicable instruction contents and compliance evidence are missing. |
| Run the full three-seat proposal/refinement process with specified models, `panel.py`, timeout, background polling, host deadline, Grok retry/splitting, and failure policy | Overview; referenced research/decision.md | **Incomplete evidence:** three proposal seats are said to have completed; refinement is pending. Seat identities, commands, outcomes, retries/splits, and exhaustion dispositions are absent. |
| Report status, path, selected design, every seat outcome, and decisions requiring Matt | Overview; 04 | Status and design are present; plan path is identifiable. Full seat report and explicit Matt-decision disposition are absent. |
| Read the specified prior plans, reviews, source, as-built docs, roadmap, reconciliation, and research | Repository anchors; addenda | Some source-backed conclusions are supplied. The full reading record and referenced brief/decision artifacts are missing. |
| Finish independent reviews and focused confirmation before implementation; later implementation runs review-gauntlet; PR targets the specified branch | 04 | Explicit handoff gate and PR targeting are covered; reviews remain pending. |
| Workload-agnostic online loop/SCC evidence using hashes, IDs, tree and duplicate edges | 01 | Canonical graph, bounded probe, adapter validation, and core tests cover this. |
| Distinguish closed recurrence from flat-score discovery | 01 recurrence; 02 precedence; 03 fake checks | Three qualifying return batches; discovery and improvement clear confirmation; novel flat-score fixtures receive no penalty. Covered. |
| Handle unresolved observations, coverage gaps, aliases, prune precedence, exhausted retained rows, and observed-closure limitations | 01; 03 documentation | Covered semantically. Admission and unavailable-state sequencing need correction in F1. |
| Bound online work and memory; avoid offline full-graph work during execution | 01 bounded probe | Exact-fit and over-limit tests, iterative walks, structural caps, and checkpoint cap are specified. |
| Decide defaults and validation; update rejection catalog if adding config | 02 | Local constants avoid wire-config changes; defaults and max-level interaction are documented and tested. Covered. |
| Lower visit priority across policies without changing visits or canonical hashes | 02 | Exact decrement, all policy paths, unchanged UCB exploration, RNG parity, and selectable singleton are specified. Covered. |
| Preserve score-window semantics and existing cumulative L0–L4 effects; accelerate at most once per streak | 02 | Coincident boundaries, improvement/reset, caps, L4 version changes, and returns 4–6 are covered. |
| Define event fields, timestamps, ordering, deduplication, and recovery role | 02 events; 03 commit order | Fields and ordering are covered. Deduplication ownership remains unspecified; see F4. |
| Apply the same evidence contract through fresh and replay commits; preserve dispatched intent inputs | 03 | Shared adapter/helper and intent rules are specified. Authoritative seal inputs require F2. |
| Deterministic ordered replay/resume; explicit Fast guarantees and degradation | 01 availability; 03 checkpoint/failures | Prefix persistence and mode-specific guarantees are covered. F1 and F2 close material gaps. |
| Persist/recompute all required state; reject incompatible local formats clearly; preserve offline analysis | 03 | State inventory and corruption tests are specified. Consumer migration and actual old-payload rejection need F3. |
| Test on existing fakes, including fault boundaries, active resume, seal-response failure, and Fast reclassification | 01–03 acceptance | Fixtures and injection points are enumerated. Add the cross-boundary cases in F1–F3. |
| Run fmt, strict Clippy, build, workspace tests, seed_gate, enabled tier2_chaos, plateau_ladder, and parity/determinism gates | 04 integration gates | Required commands are present, including `TIER2_ENABLE=1`; additional loop suites and `git diff --check` are included. |
| Address the known Clippy baseline without suppressions | 04 stable baseline; addenda | Equivalent maintenance fixes must be verified or incorporated separately. Covered. |
| Compare against the pinned base where behavior is unchanged; identify intentional divergence | 04 parity | Base pin, repeated transcripts, first divergence, and ordered resume comparisons are covered. Transcript completeness needs F5. |
| Deliberately list and justify changed existing assertions/goldens | 03 checkpoint; 04 existing assertions | Checkpoint golden/property fixtures and corridor constraints are named. **Partial:** the final affected-test inventory is deferred rather than supplied. |
| Deliver design note and dated plateau-owner amendment; update loop-detection docs and links | 03 documentation | Paths, content, ownership substitute, dates, and links are specified. Covered. |
| No flag or backward compatibility; shared-proto changes require a blocked upstream request | Overview; 02; 03 | Local constants/types and opaque event payloads fit the supplied evidence. Stop/request criteria are specified. |
| Preserve non-goals and clean-room restrictions | Overview; research/request; 04 | No UI, real infrastructure/private traces, hash changes, workload heuristics, private identifiers, paths, or secrets. Recorded; artifact compliance is not independently evidenced. |

1. **Blocking — 01 “Inputs and data ownership”; 03 shared post-seal adapter: distinguish unavailable topology from corrupt data.**

   **Evidence:** 01 requires every resolved endpoint to belong to an already admitted vertex or a retained child of the current batch. It also releases graph memory permanently after capacity or sequence failure while continuing capture and ordinary plateau behavior. The addenda confirm valid Fast histories can commit out of order.

   **Implementing-agent failure mode:** After releasing the graph, a later valid duplicate cannot satisfy the admitted-vertex check. The adapter may report data loss instead of degrading safely. An out-of-order batch can encounter the same problem before the sequence-gap latch is applied.

   **Correction:** Specify this order:

   - Always validate durable row identity, experiment, parent relationship where applicable, and endpoint hash.
   - Check availability and dispatch sequence before testing online graph membership.
   - Only an active, next-sequence batch undergoes graph-admission validation and probing.
   - An unavailable signal continues ordinary processing without consulting the released graph.

   Define how a valid endpoint outside the active prefix is classified; reserve corruption for contradictory durable facts, rather than lack of online admission.

   **Acceptance:** After crossing each structural cap, process another valid all-duplicate batch successfully with no loop actuation. Add a Fast gap case whose endpoint belongs to a valid unapplied batch; require unavailable evidence, preserved ordinary plateau behavior, and the same result after resume.

2. **Blocking — 03 “First seal and commit order”: complete the authoritative first-seal contract.**

   **Evidence:** The existing transition row stores duplicate observations and `sealed` (`transition_log.rs:34–40`). The proposed summary adds retained IDs, slot classes, and a no-goal bit only at seal, yet must derive its facts from the canonical merged row. The packet does not specify the durable or reconstructible source for retained-slot and goal facts. Meanwhile, score observation still comes from `best_committed` or the parent (`experiment.rs:1773–1779`, `2182–2186`).

   **Implementing-agent failure mode:** Fresh and replay paths can construct different online observations from the same sealed batch—particularly when children were adopted, classifications changed, or a CAS reload enriched duplicate observations. A graph summary can remain immutable while replay supplies a different improvement/goal decision and changes confirmation.

   **Correction:** Define one explicit seal interface returning the authoritative online observation. Specify:

   - How retained children are associated with original slots across interrupted writes.
   - Which facts the CAS retry recomputes from the current merged ledger.
   - Which immutable facts determine score-improvement and goal precedence.
   - That an already sealed row returns its original observation without rebuilding it from replay outcomes.

   Either reconstruct the score/node and goal inputs deterministically from the sealed child identities, with supporting evidence, or persist the minimum additional inputs. Preserve ordinary goal processing separately.

   **Acceptance:** Compare fresh versus resumed results for an adopted improving child, a goal batch, and a sealed batch enriched during replay. Require identical loop streak, penalty, ladder result, and next intent. Exercise a lost seal response and a CAS reload containing a newly resolved occurrence.

3. **Blocking — 03 local-format changes: name and migrate every reader, including offline analysis.**

   **Evidence:** 03 bumps the transition marker and batch to V2 while retaining offline analysis. The supplied offline contract reads transition metadata (`docs/loop-detection.md:50–65`), but the work package does not explicitly assign its decoder migration. Checkpoint decoding currently deserializes the entire old-shaped structure before checking its version (`orch-checkpoint/src/lib.rs:179–185`).

   **Implementing-agent failure mode:** Capture starts writing V2 while `load_graph` or shared fixtures still expect V1. Separately, a real old checkpoint can fail structural decoding before reaching the promised clear fresh-run version rejection.

   **Correction:** Add an explicit local-format migration task covering transition writers, marker/batch readers, offline loading, fixture builders, and checkpoint decoding. Offline topology must continue using the enriched occurrence map, with the first-seal summary serving only the online consumer. Define rejection of old runs and marker/row version mismatches. Ensure checkpoint version detection produces the fresh-run instruction even when the old payload lacks new fields.

   **Acceptance:** Analyze an actual newly written V2 run offline; retain the existing topology and diagnostic contracts. Test real serialized predecessor checkpoint bytes, old transition formats, and mismatched marker/row versions. A version byte changed on a new-shaped fixture is insufficient.

4. **Improvement — 02 events; 03 replay: assign event-deduplication ownership.**

   **Evidence:** 02 says to deduplicate loop diagnostic re-emissions by experiment and batch sequence, but specifies neither a producer-owned durable record nor a consumer-owned rule. Existing duplicate diagnostics explicitly permit replay re-emission (`docs/loop-detection.md:34–39`).

   **Implementing-agent failure mode:** One agent may add persistence to guarantee producer-side uniqueness; another may suppress retries in memory and claim durable deduplication. Both exceed or misstate the intended best-effort contract.

   **Correction:** State whether loop events may be re-emitted after replay. The smaller contract is to permit re-emission, identify the stable logical key, and assign deduplication to diagnostic consumers. Keep already-covered batch suppression in the runner and event delivery outside recovery state.

   **Acceptance:** Replay an uncheckpointed threshold batch and verify the documented emission behavior and stable key. Recovery state must match regardless of event delivery.

5. **Improvement — 04 parity/determinism: specify the observable transcript, not just comparison instructions.**

   **Evidence:** The proven base fixture emits `PARITY_NODE`, `PARITY_EVENT`, and a duplicate-event count. The plan additionally requires comparisons of intent/parent order, ladder/map versions, priorities, and new event payloads, but does not identify how the harness records those values.

   **Implementing-agent failure mode:** Existing transcript comparison can pass while the new loop event is omitted or changed scheduling inputs and priorities remain unobserved.

   **Correction:** Assign the parity-harness extension explicitly. Define stable records for subsequent intents, ladder/map versions, loop-event payloads, and the candidate priorities needed by the scripted fixture. Apply equivalent instrumentation to the scratch base where appropriate. Name the no-signal fixture, active-signal fixture, and ordered resume comparison.

   **Acceptance:** Demonstrate that the harness detects a changed loop-event payload, priority decrement, and next-intent hint. Preserve all logical plateau changes in comparisons; exclude only the documented session, clock, and duplicate-delivery noise.

The missing panel artifacts, instruction files, full replay/adoption implementation, and parity-harness implementation limit what this packet can establish. They should remain explicit evidence gaps; none justifies replacing the selected architecture.
