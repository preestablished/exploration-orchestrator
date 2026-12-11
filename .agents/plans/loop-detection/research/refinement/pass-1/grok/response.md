The per-batch metadata design can satisfy the request. Keep it. A decision journal on its own does not change commit ownership; the checkpoint key does. The corrections below stay inside this design: one occurrence identity, one CAS merge rule, and one checkpoint-bounded read contract shared by the report.

## Rationale and shared dependencies

The checkpoint is one CAS-overwritten blob, `MetadataKey::checkpoint`, and a generation mismatch is ownership loss (`REASON_CAS_OWNERSHIP_LOST`). WAL deletion then removes `wal_floor..effective_seq`. A cumulative edge log in that blob would rewrite history on every checkpoint and can hit the 16 MiB metadata value cap. Per-batch keys avoid both. A separate journal does not change that ownership protocol. "A decision journal changes commit ownership" is only true if the journal is stored in the checkpoint key. That alternative is already rejected.

Node rows are a tree: `commit.rs` keeps a single parent, and `NodeMeta.parent_node_id` plus `OrchNodeAttrsV1` (decoded by `decode_node_attrs`) supply tree edges and canonical hashes. Those rows cannot represent the discarded duplicate returns. The offline library has to reconstruct the state-hash graph from node rows plus the new transition batches. The event log is the wrong source of record: `EventEmitter::emit` is bounded, drop-oldest, and never fails. Session `seq` and `producer_id` are not stable identity. `experiment_id`, event `run_id`, and `producer_id` stay distinct.

Shared-contract claim: no `determinism-proto` change is required for this design. `events.proto` already has a string event type, payload version, and opaque JSON bytes, and the store trait already takes opaque metadata. Observatory adoption stays out of scope. `MetadataKey`'s definition is not in the packet. If it is a closed shared enum rather than an opaque key, the plan's stop-and-ask rule is the right response. The packet does not show a `postcard` dependency or `StateHash`'s width, so the 64-hex-digit field is an unverified encoding choice.

`effective_checkpoint_seq` is the first queued replay seq, or `batch_seq` when the queue is empty. It is an exclusive dispatch bound, not proof that every lower batch committed. The store trait exposes get, put, and delete by key, not list-by-prefix. The reader can only probe computed keys inside a known bound.

## Coverage map

| Requirement | Plan location | Acceptance | Coverage |
| --- | --- | --- | --- |
| Detect cycles, attractors, and terminal SCCs on the state-hash graph | 02 output | Synthetic SCC cases; one fake-runner loop with exact hashes and node ids | Covered. Attractors are defined as observed terminal cyclic SCCs |
| Keep game workloads, tree shape, visits, goals, selection, and plateau behavior | 01 rules; 04 gates | `plateau_ladder`, existing tree/visit checks, full CI | Covered |
| Record every duplicate with parent, matched node, and state hash; unresolved route stores no edge and does not fail the run | 01 `DuplicateObservation` and `duplicate-transition` | Exact ids/hash; missing-route case | Partial. Replay can follow the open-coded `if duplicate` branch, which is not `commit.rs` prune-first order |
| Land in events and storage; exercise existing fakes | 01; `loop_detection.rs` | Stored records and captured envelopes on `FakeWorld` | Covered |
| Offline library (CLI optional) over event log or stored graph | 02, store plus transition batches | Library call on a completed fake graph | Covered. The lossy event log is not an analysis input; the requirement is or |
| Workload-agnostic; no scorer, runner, or hypervisor calls | 02 | Synthetic fixtures without private workload data | Covered |
| Dated commit-rule and event amendment, Dec 10, 2026 | 03 `docs/loop-detection.md`, README link | Trace documented fields to code; run the documented fake invocation | Covered. This checkout has no `.agents/docs/` |
| Do not change `plateau.rs`; defer plateau integration, Observatory UI, M6, and private traces | 01, 03, 04 | Plateau gate left intact; follow-up named | Covered |
| Do not change the scorer hash; document volatile-field aliasing | 02 limitation; 03 | Report and docs state the caveat | Covered |
| No active users, no compatibility migration, no feature flag, fresh runs only | Overview; 01 no backfill; 03 rollout | Pre-feature store is an error | Covered |
| Shared proto edits go through the control-plane request and pin | Design stop rule | No proto edit planned | Covered, with the `MetadataKey` residual above |
| Clean-room; no ROM identity, RAM offsets, or private paths | 01 fixture; 03 | Docs and fixtures stay synthetic | Covered |
| Quotient by hash, keep node ids, preserve alias self-loops | 02 | Hash-alias and self-loop cases | Covered |
| Occurrence identity is `JobResult.job_idx`, not loop index or session seq | 01 keys observations by job index and names `job.job_idx` | "Exact ids" only | Partial. Named field disagrees with the source check |
| Replay may classify a slot differently; the persisted endpoints stay authoritative | 01 step 2–3 | Resume does not increase the occurrence count | Missing. No assertion that `matched` is unchanged when dispatch order differs from arrival order |
| Missing and out-of-order batch keys qualify closure | 01 reader | "A store gap does not hide later records" | Partial. 02's report schema and tests omit bound, missing, unsealed, and checkpoint status |
| Empty sealed record for a completed batch with no duplicates | 01 | Not named in acceptance | Missing |
| Distinguish `experiment_id`, `run_id`, and `producer_id` | 01 envelope; 03 | Not directly asserted | Partial, documentation only |
| Transition puts stay within existing metadata limits | 01, 16 MiB value check | Not named | Partial. 512-byte key limit and oversize disposition are unspecified |
| Lost event does not invalidate a stored observation; sink outage is best-effort | 01 | Sink-outage case | Covered |
| Transition records survive WAL truncation | 01 | Crash after checkpoint | Covered |
| Persist failure must not truncate WAL, so resume can repair | 01 error disposition | "Failure to persist cannot cause WAL truncation" | Partial. Does not name the ordinary-error checkpoint branch |
| Unmatched observations stay visible; dangling matches and hash mismatches have explicit outcomes | 02 | Those cases listed | Covered |
| Sampled closure is not proof of a workload trap | 02; 03 | Text only | Covered |
| One deterministic witness per cyclic SCC; iterative SCC; stable order; deep chain | 02 | Order, shapes, non-recursive chain | Partial. No assertion that the witness is a closed walk in the normalized graph |
| Ancestor return closes a cycle via a stored tree edge plus a duplicate edge; also self and cross-branch returns | 01 fixture; 02 integration | 02 requires one loop | Partial. Self and cross-branch are not SCC assertions |
| Crash, lost response, retry, and resume matrix | 01 | Those cases listed | Partial for create-only `AlreadyExists` versus ownership loss |
| Same-seed event and tree hashes stay deterministic | 01; 04 seed gate | Seed-gate command | Partial until batch encoding and re-emit order are canonical |
| `feat/loop-detection`, Beans after authorization, then `$review-gauntlet` and a PR | 04 | Process, not code | Covered |
| Full fmt, clippy, build, `core_validation`, workspace tests, seed gate, tier2 | 04 command list | Those commands | Covered |

## Findings

### 1. Blocking — checkpoint bound and report coverage

**Plan location:** 01 reader ("scan `0..checkpoint.batch_seq`"); 02 output and acceptance; overview phrase "qualify report closure."

**Evidence:** `effective_checkpoint_seq` is an exclusive bound over queue or dispatch state, then stored as `checkpointed_batch_seq`. The checkpoint struct field list is not in the packet. `SnapshotStoreClient` has no list or prefix scan. 01 requires the reader to report bound, missing batches, unsealed batches, and checkpoint status. 02's report lists occurrence and unmatched counters only.

**Failure mode:** The agent treats `batch_seq` as an inclusive last-committed seq and drops the last return edge, or stops at the first absent key. A completed run with no checkpoint becomes an empty cycle report. Empty batches are omitted, so "absent" means both "no duplicates" and "gap," and closure is either always qualified or silently complete. Fast mode can advance the bound past unfinished work and hide a real gap inside a successful SCC report.

**Correction:** One reader, used by the analyzer. After reading the checkpoint struct, set the end to the same exclusive seq WAL truncation uses. Probe every key in that range; do not stop on absence. A missing checkpoint is a dedicated error, not zero cycles. The documented and tested procedure checkpoints a completed run before analysis. The report always includes the bound, missing seqs, unsealed seqs, and checkpoint status, and still lists SCCs, with closure marked incomplete when any in-bound batch is missing or unsealed. Acceptance: a hole with a later sealed batch still reports that later batch; the last included seq is `bound - 1`; a zero-duplicate batch is a sealed empty record; marker present and checkpoint absent errors. Write the format marker create-only before the first commit on init and resume. Marker absence at analysis time remains the unsupported-input error. Do not backfill.

### 2. Blocking — transition CAS is not checkpoint ownership

**Plan location:** 01 write steps 2–3 ("create-only," "identical content is success," "Preserve existing ownership-loss handling").

**Evidence:** Checkpoint put maps both `FailedPrecondition` and `AlreadyExists` to `REASON_CAS_OWNERSHIP_LOST` and stands down. Transition keys are not that ownership key. `GetMetadataResponse` and `PutMetadataResponse` both return a generation. 01 also requires keeping an already stored route, including an unresolved one, and appending only new slots on an unsealed batch.

**Failure mode:** A lost create-only response is retried, `AlreadyExists` is treated as ownership loss, and the run stands down instead of rereading. The next update CAS uses a stale generation and fails for the rest of the batch. Any byte difference, including a legal append, is rejected as data loss. A partial image is compared with `HashMap` encoding, so the same logical batch does not match itself and the seed-gate hash flaps.

**Correction:** One merge function. Encode `TransitionBatchV1` canonically (version, batch seq, one parent, `BTreeMap` by `job_idx`, sealed). After every successful put or confirming get, keep that generation. `AlreadyExists` or a CAS mismatch on a transition key rereads; it is not ownership loss. Identical bytes succeed. An unsealed remote record keeps stored rows, retains the stored `matched` when parent and hash agree, appends absent job indexes, and then seals. A different parent or hash for the same job index is the cataloged data-loss error. A sealed remote record is left unchanged. A value over 16 MiB, or a key over 512 bytes, is that same persist error before the RPC. Reserve `REASON_CAS_OWNERSHIP_LOST` for the checkpoint key.

### 3. Blocking — one outcome per `JobResult.job_idx`

**Plan location:** 01 "Use `done.seq` and `job.job_idx`"; replay "route from `SeenMap`"; step 3 "retain them even when the same slot takes a different branch" while "runtime replay bookkeeping [follows] the original replay code."

**Evidence:** The source check places `job_idx` on `JobResult` (`driver.rs:106`) and says to use it instead of the loop index. The job struct's fields are not in the packet. `commit.rs` handles prune before duplicate, so a pruned child has `duplicate_route: None`. The replay excerpt computes `prune`, then takes `if duplicate` and `continue`s, and the prune branch is not in the excerpt. `pipeline.rs` arrival order can differ from WAL dispatch order (`experiment.rs:1130`). Adoption of an existing burst row `continue`s before the duplicate branch. `SeenMap` keeps the first node for a hash.

**Failure mode:** The agent keys by enumerate index or by a different `job.job_idx`, so a reordered replay splits or collides occurrences. Hooking replay's `if duplicate` block records a transition for a child the live path would prune, or skips creating the pruned node. A persisted duplicate plus a later insert for that same slot yields a tree edge and a duplicate edge. Chaos resume then sees a different tree, and the analyzer reports a cycle created by recovery.

**Correction:** Occurrence key is `(done.seq, result.job_idx)` from `JobResult` on both loops. Write a `DuplicateObservation` only when the live disposition is `Discard(Duplicate)` or when a shared prune-then-duplicate predicate says so on replay. Do not use the legacy `_` counter branch. First persisted outcome wins: a stored duplicate skips node insertion for that job index; an adopted stored child skips appending a duplicate observation. Append only absent indexes on an unsealed batch. Never overwrite a stored parent, hash, or matched route. Acceptance: dispatch order differing from arrival order keeps the original matched id; a prune-drop child attributed as legacy `Duplicate` writes no observation on both paths; two same-endpoint occurrences stay two rows and one arc; resume does not change the node count for a persisted duplicate.

### 4. Blocking — persist failure still reaches the ordinary-error checkpoint

**Plan location:** 01 "narrowly scoped failure disposition" and "Prevent final checkpoint/WAL truncation."

**Evidence:** `experiment.rs:1072–1094` checkpoints after ordinary runtime errors and treats simulated SIGKILL separately. Checkpoint then deletes WAL up to `effective_checkpoint_seq`. 01 recovery depends on that WAL remaining so resume can seal the tail. Transition records are not inside the checkpoint blob, so a truncated batch is not rebuilt from the checkpoint.

**Failure mode:** The new error is a normal `ClientError`. The existing handler checkpoints, deletes the WAL, and resume never replays the unsealed batch. The tail cannot be repaired, and the report stays incomplete for a failure the plan treats as recoverable.

**Correction:** On the branch that checkpoints ordinary failures, match the transition-log error first and return without `checkpoint()` or WAL deletion. Acceptance must drive that runner path, force a failed transition put, and show `wal_floor` and checkpoint generation unchanged, then resume on the same fake and seal the original occurrences once.

## Plan delta

Apply findings 1–4 as the only contract change. Leave the per-batch keys, the single-parent tree, the legacy `node-pruned` event, plateau behavior, and the no-proto decision in place. Name one exported decoder next to `MetadataKey::transition_batch` so package 02 cannot invent a second schema, and have the public analyzer take the store client plus `experiment_id`. Confirm `StateHash`'s existing encoding before documenting hex width. Assert that each witness is a closed walk in the normalized graph, and that the fake-runner fixture checks the ancestor, self, and cross-branch cases. Do not edit `.agents/plans/` or `.agents/requests/`.
