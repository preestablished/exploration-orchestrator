# Constructive refinement dispositions

Round 1 reviewed packet SHA-256 `db71aab9c5194db4c19840b6f5e591ed1e7e1afde58d2160d573a65ce0028792`. The packet status was a drafting gate pending panel completion. Use the overview for execution status.

| Finding | Disposition and evidence |
| --- | --- |
| Opus F1, Sol F5 | Accepted for handoff. The implementation session enters the gauntlet with a clean worktree and committed feature diff, after authorized Beans tracking and local gates. The current planning-only request supplies no authorization for implementation or hub writes. |
| Opus F2 | Accepted in 02. Public `orch_server::loop_analysis`, pure report function, sync-store adapter and existing checkpoint decoder. `orch-checkpoint/src/lib.rs:174` requires the effective config hash. |
| Opus F3, Sol F2 | Accepted in 01–02. `experiment.rs:1069–1097` checkpoints on normal exit. The terminal work paths drain in-flight batches. Read an explicit duplicate prefix and describe the node scope and unknown tail, allow a larger caller-supplied bound, and verify terminal fake runs cover every batch. |
| Opus F4 | Accepted format-marker details. Rejected a single end-of-batch write. A mid-batch crash plus reordered replay can replace an original matched duplicate branch with a different classification. Persist the occurrence at the observation boundary, preserve the recorded route and distinguish partial batches. |
| Opus F5 | Accepted status and expand-count annotations in 02. Kept the complete terminal SCC set as requested, with cyclic terminal candidates separately reported. `snapshot_store.rs` exposes both fields on `NodeMeta`. |
| Opus F6 | Verified root attrs in `experiment.rs:689–733`: same state hash envelope. No sentinel needed. Add a return-to-root test. |
| Opus F7 | Accepted new crash points and exact terminal reason in 01 and 03. `experiment.rs:90–147` supplies the enum, list and parsing/display integration. |
| Opus F8, F11 | Accepted in 03–04. Anchor the amendment in this repository and apply the clean-room rule to the complete PR diff. |
| Opus F9 | Accepted in 04. Compare deterministic baseline tree, plateau outputs and event sequence with only the new event type filtered. `seed_gate.rs` already compares repeated runs, with no pinned event hash. |
| Opus F10 | Rejected date-only structure. The skill requires RFC3339 and the digest. The overview labels midnight Eastern as the representation of the confirmed calendar date. |
| Sol F1 | Accepted preservation of surviving WAL intents for any pre-seal commit error, including on drain, in 01. Rejected a global change to checkpoint coverage frontier. `experiment.rs:1421` advances dispatch seq and `effective_checkpoint_seq` uses it in fast mode. Capping at a lower unfinished sequence without tracking sparse checkpoint-covered commits would replay later covered effects. The graph guarantee covers durably observed occurrences and explicit coverage gaps. The plan neither relies on nor extends the existing fast-mode WAL recovery guarantee. Verify both recoverable and already-truncated cases on fakes. |
| Sol F3 | Accepted in 01. Verify persisted identity across both adoption and reclassification, fast arrival versus replay order and partial versus sealed records. |
| Sol F4 | Accepted in 01. `orch-core/src/types.rs:594` bounds configured jobs to 256. Add explicit key/encoded value bounds and validate actual synth count before mutation. |
| Grok F1 | Accepted in 01–02. Absolute exclusive bound, finite full key scan, empty seal, explicit absence and incomplete coverage. Rejected bootstrapping a marker during legacy resume because it would imply schema presence for a legacy prefix. |
| Grok F2 | Accepted in 01. Canonical ordered merge, current generation, bounded retry, and checkpoint ownership distinguished from transition CAS. Verify key bound and create-only lost response. |
| Grok F3 | Accepted stable job keys and explicit prune-first coverage using both commit paths. `orch-sched/src/driver.rs:106` defines `JobResult.job_idx` accessed as `job.job_idx`. `experiment.rs:1921–1966` implements prune with an unconditional continue. Rejected suppressing replay node insertion based on telemetry, which changes runtime recovery behavior. Retain the observation and explain the graph's provenance across attempts. |
| Grok F4 | Accepted the explicit ordinary-error branch and fake verification of unchanged generation and surviving WAL key. See Sol F1 for the separate pre-existing fast-mode gap. |

## Focused follow-up

All three seats received packet SHA-256 `01ca21c7e1ec651217c26ddbce2cb2416f2bffa7897766fad99aebefdae344e7`.

| Finding | Disposition and evidence |
| --- | --- |
| Opus B1, Sol WAL improvement | Accepted in 01. Preserve ordinary-error final checkpoints and the existing fast-mode cutoff. A checkpoint skip can cause later batches with durable observations and runtime effects to replay and change workload state. Verify retained observations and the incomplete diagnostic after ordinary errors, plus the existing crash/replay path separately. This removes a proposed capture-side lifecycle change. |
| Opus improvements | Accepted uninterrupted-run coverage, explicit node-vs-duplicate scope, reread-based CAS retry and downstream event identity. Use fake fixtures that vary completion order, including a target node created by the batch that arrives first. Node attrs carry hash and input provenance, with no required dispatch-sequence index. |
| Sol sealed-batch blocker | Accepted in 01. `commit_replayed` classifies against the rebuilt `SeenMap`; a job is not necessarily adopted when the same hash exists under another parent. A seal proves prior completion. Previously absent job indices can still gain a durable observation through replay, and existing occurrence contents and the seal stay intact. Added the empty-sealed-then-new-duplicate regression fixture and assertion for both outputs. |
| Grok follow-up | No material blocker. Accepted explicit WAL-gap fixture. The reviewer preferred the earlier suppression of final checkpoint and immutable seals. Resolved those two differences using the concrete failure sequences from Opus and Sol above. |
| Lead closure check | Applied Sol's replay rule to an observation that previously carried only an unresolved verdict. A prior sibling can be labeled duplicate while its earlier same-hash sibling was dropped. If a later batch stores that hash, replay can take the matched duplicate branch. Preserve the unresolved diagnostic and attach the first verified matched endpoint to the same occurrence. Existing resolved endpoints stay immutable. Added a fake-backed acceptance check for both projections and the resulting graph edge. |

No material findings remain. Verified source contracts and plan links locally. Runtime tests are implementation gates, not results of this planning session.
