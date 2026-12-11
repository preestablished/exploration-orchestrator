# Constructive refinement

The initial combined packet was 102,213 bytes, above the helper's 96 KiB cap. Split by evidence focus, with identical numbered plan and operator requirements in both packets. All seats receive the same bytes within each focus.

| Focus | Packet SHA-256 |
| --- | --- |
| Online evidence and search | `5778b03c0b0ef94e3b00b4ab37fd603715385bd0de9f4ef4a199736872970616` |
| Recovery and local metadata | `771be11c4adb2a0e965df5bc7a6efaa0ec2e149b97ab3ddc065fe5e9f043fd6e` |

The runner was launched in a background shell session with `--timeout 1800` for each focus. The caller waits using bounded periodic polling without a shorter outer deadline.

## Requirement check

| Requirement | Package and evidence |
| --- | --- |
| Online SCC/observed closure without workload data | 01, forward/reverse bounded probe with offline parity and cap tests |
| Distinguish novel states and missed evidence | 01, exact terminal membership and slot classification tests |
| Priority and escalation | 02, exact decrement, genuine score window, one early level and all policy paths |
| Checkpoint determinism | 03, restored prefix, first seal, ordered crash and active pause tests |
| Base parity and required gates | 04, pinned transcript, unchanged and intended divergence checks |
| Design note and dated owner amendment | 03, README and as-built W4.5 links |
| Existing fixtures and recovery caveats | 03–04, existing fake suites and baseline probes |
| No flag and no external wire dependency | 00, 02–03, local constants and local formats |

## First-pass findings and source checks

| Seat and findings | Disposition |
| --- | --- |
| Opus online B1 | Accepted. `candidate_snapshots` has no eviction side effect, so a successful diverting intent should not undo the adjustment. Package 01 retains one confirmed set and tracks a separate provisional set; accepts a bounded tradeoff when another component confirms. |
| Opus online B2 and recovery B4, Sol recovery F4 | Accepted. `StateHash` is 32 bytes. Use sorted indexed checkpoint graph and cap proof in 03; test max-size round trip and actual old bytes. Increased caps while retaining a documented upper bound. |
| Opus online B3 and recovery B1/I1 | Accepted with an explicit Fast boundary. Fast is the default, width two in `SchedulingConfig::default`. A fixed sparse cap is independent of width. A routine in-flight hole cannot take the live signal offline. Only an unrecoverable gap past the existing Fast checkpoint/WAL boundary does so on resume; preserve base scheduling. No skip of unknown batches. A sealed batch with zero observations advances coverage normally. |
| Opus online B4 and recovery B2 | Accept source-local batch disqualification, reject permanently vetoing a parent for a failed action without a known duplicate departure. `experiment.rs:1487–1513` distinguishes abandoned and no-capture jobs. A later fully observed batch can qualify, while first-sealed unresolved duplicate departures remain vetoes. |
| Opus recovery B3, Sol online F2 and recovery F2 | Accepted. `transition_log.rs:439–450` always seals by CAS. `validate_propose_bursts_response` guarantees exact k; use slot facts from adoption plus canonical merged ledger, persist authoritative score and goal inputs, return frozen summary from existing seal, and make immutable inputs explicit. |
| Sol online F1 and recovery F1 | Accepted. Validate durable row identity independently, then sequence/availability, then relevant active graph membership. Aliased or missing logical-prefix membership cannot in itself prove row corruption. |
| Sol recovery F3 | Accepted. 03 defines pre/post-seal and CAS failure states, covers replay skip, and specifies targeted fake crash or acknowledgement checks at existing boundaries. |
| Opus recovery B5 | Accepted. 03 requires active threshold, exact next intent and post-resume positive signal in recovery fixtures; negative gap fixture exercises fail-open. |
| Sol online F3 and Opus recovery I2, online I6 | Accepted. 03 and 04 identify all codec reader families, real V1 bytes and affected tests. The offline analyzer keeps the enriched observation map as its input. |
| Sol F4/F5 event finding and Opus recovery I4 | Accepted. Best-effort threshold event permits replay re-emission keyed by experiment, event type and batch. No persistent event deduplication. |
| Sol online F5 transcript finding | Accepted. Added exact fixture records and a scratch base procedure in 04. |
| Opus online I1/I2 and recovery I5 | Accepted with narrower mapping. A retained existing-hash return qualifies only within the component. `NodeRecord.state_hash` already supplies candidate identity. Retain a fixed decrement in normalized priority units, verify exact score and choose a fixture that proves observable diversion. No SeenMap novelty inference. |
| Opus online I3/I4/I5 and recovery I3 | Accepted in part. One explicit post-seal arbitration, one escalation event, validation in core, one local unavailable diagnostic via tracing. Additional clear events are unnecessary given the defined best-effort contract. |
| Opus online I7/I8 and recovery I6 | Accepted docs/report corrections. Keep the skill's Blocked status until required seats and material confirmation are complete. Shared proto is one possible blocker. |

The retention, Fast coverage and checkpoint/first-seal clarifications change material behavior and require a focused follow-up.

Grok recovery 1–6 concurs on the shared seal, prefix/latch, adoption, caps and runner event boundary corrections. Use requested slots, verified by the existing response validator, because a scorable-only batch could look fully covered when jobs were lost. Preserve first-seal projection atomically in the existing CAS. Decline serial-only sparse rejection because Fast is the default. Historical V1 stores use the stated fresh-run rollout, including offline input. Keep legacy batch counters and emissions at the same logical positions exactly once, shared in the post-seal path. Verify resumed unavailable state remains unavailable while later ordinary batches commit.

Grok online B1–B4 and improvements 1–3. Accept one evidence/score admission sequence and clarify the rejected-score veto; accept dense authoritative slot classification but keep retryable slot loss local and allow a proven live alias return without discovery. Already incorporated capacity and Fast recovery changes. Accept moving the offline oracle to the server test, covering a three-hop cycle and requiring exact priority, raw visits and observable diversion. Keep the baseline-compatible scratch test, since it compiles on the shared existing fake APIs and provides the requested unchanged-trajectory comparison.

## Focused follow-up

Packet SHA-256 is `769787a42d463e4c0180ca161e9c52b3bc68163804dd8d67a03ca1ed1bfeb546`.

- Sol confirmed all changed boundaries. Corrected ambiguous wording about a sequence below the checkpoint bound that has not been applied.
- Opus confirmed recovery, seal and size boundaries. Accepted the remaining SCC retention correction. Package 01 now requires exact set equality to reinforce, clears the old set on growth or a withheld member probe, and explicitly tests SCC absorption by a known state and checkpoint restore before reconfirmation. The invariant matches the semantic restore checks. Clarified canonical hash membership, when provisional evidence resets, and the targeted crash fixtures. UCB zero exploration is valid in `crates/orch-core/src/policy/ucb.rs:91–99`. Fixed transcript branching and separated duplicate counts. Added max-size fake-store round trip.
- Grok confirmed all four revised boundaries. The mode split in the post-seal procedure governs the failure table: the summary applies graph facts once, with frozen score and goal inputs for Deterministic plateau arbitration. Fast retains its existing score and goal behavior.
- Lead verified the exact-membership correction using the probe invariant. A nonmember insertion cannot change a terminal component. A member insertion either leaves the exact terminal set intact or clears its adjustment. Both cases preserve the semantic restore validation. The focused round left no unresolved material findings after these corrections.
