# 01 Capture durable duplicate transitions

Instrument exact `Discard(Duplicate)` in `ExperimentRunner::commit_completed` and the existing prune-first duplicate branch in `commit_replayed` in `crates/orch-server/src/experiment.rs`. Use `ChildCommit::duplicate_route` live and `SeenMap::get` on replay. Keep the legacy prune-drop fallback, visits, pruning, tree, scorer archive, goal and plateau decisions. Use `done.seq` as stored and emitted `batch_seq` and `JobResult.job_idx` as the slot. The expansion counter is only the logical event timestamp.

## Storage and validation

Add private `orch_server::transition_log`. Add local `MetadataKey::transition_batch` and `MetadataKey::transition_format` in `crates/orch-clients/src/snapshot_store.rs` for `orch/transitions/v1/{experiment_id}/{batch_seq:020}` and `orch/transitions/v1/{experiment_id}/format`. Retain both through WAL truncation. Use these proposed postcard types and a shared crate-private decoder.

| Type | Fields |
| --- | --- |
| `TransitionFormatV1` | `version: u8`, `experiment_id: String` |
| `TransitionBatchV1` | `version: u8`, `experiment_id: String`, `batch_seq: u64`, `parent: NodeId`, `observations: BTreeMap<u32, DuplicateObservation>`, `sealed: bool` |
| `DuplicateObservation` | `state_hash: StateHash`, `matched: Option<NodeId>`, `saw_unresolved: bool`. Batch and map key supply parent and occurrence identity. |

Set `TRANSITION_FORMAT_VERSION = 1`. Validate raw length before decoding, reject noncanonical round trips including trailing bytes and duplicate map keys, validate expected experiment and sequence, at most 256 entries, every index in `0..256`, and `matched.is_none() => saw_unresolved`. The parent is stored once and compared against the active batch when merging. The offline reader checks it even for an empty seal. Test wrong version, cross-experiment/sequence swaps, malformed bytes, index 256, invalid unresolved state and a 256-entry canonical round trip beside the private decoder without exposing the storage wire layout.

Use local transition limits of 512 UTF-8 bytes per full key and 16 MiB per value, from Snapshot Store API §1.5. The generic DTO and fake do not enforce those limits. The longest key allows a 471-byte experiment ID. Check both keys at the start of `start_with_metrics`, before the first I/O, and reject a longer ID as `InvalidRequest` with `transition-log-write-failed: experiment ID exceeds 471 UTF-8 bytes`. This is a storage boundary check outside the config rejection catalog. Test 512/513-byte generated keys using 235 repetitions of a two-byte UTF-8 character plus one ASCII byte, then 236 repetitions of the same two-byte character. With fixed-width hashes, u64 IDs, at most 256 jobs, a 512-byte experiment field and postcard overhead, budget 1 KiB plus 128 bytes per observation. Assert the largest valid encoded value fits. Keep the raw 16 MiB guard on reads and writes. The existing synth response validator enforces exact `k`, and config bounds `k` to 256.

Use one fresh marker write after root creation and before the initial checkpoint. An identical marker counts as success on a fresh retry. A marker error is a reason-prefixed `start` error before checkpoint with no `RunOutcome`. Resume with a checkpoint skips marker creation and continues recording new batches. The analyzer rejects a markerless store rather than interpreting a mixed-format history. Test a crash at existing `BeforeCheckpointArchive` during initial checkpoint and restart over the same fakes, verifying identical marker reuse.

## Capture, CAS and event order

In `score_batch`, retain the existing assignment of `scorer_archive_seq` from every successful RPC response. Validate echoed `ScoreBatchResponse.client_batch_id`, response count and each ordered `ScoreResult.node_ref` against request `states` before returning results to commit processing. Use `DataLoss` for malformed responses and the existing generic runtime reason. Test short and reordered responses for two scorable jobs and assert no tree, visit or capture mutations, and no response-derived event or seal on either path. Assert ordinary failure checkpointing continues to agree with the fake ScoreOnly archive sequence. Keep the existing guest-instruction accounting for work already performed. On replay an abandoned or captureless slot retains its prior observation without hash reverification.

Load the batch record once at the start of capture or replay. Keep the last acknowledged record and generation local to that commit. Verify recorded parent and every present scorable slot's hash before replay adoption or other per-job decisions.

Record an observation before its legacy visit update and duplicate prune event, after any matched node row exists. Validate identity before persistence even when runtime replay takes a different branch. Keep one put per changed observation plus one changed seal, with a fresh get on conflict/uncertainty.

| Incoming compared with stored observation | Merge |
| --- | --- |
| Unseen job | Insert it, including into a sealed batch. A replay can classify a former regression as duplicate. |
| Same hash and unresolved | Set `saw_unresolved` and keep any matched node. |
| Same hash and matched, previously unresolved | Set first matched node and retain the diagnostic bit. |
| Same hash and matched, existing match | Retain first verified matched node. |
| Different parent or hash for the occurrence | Return semantic `DataLoss` immediately. |
| No change or seal already set | Succeed without put. Sealing preserves all observations and never clears the seal. |

Use one bounded read–merge–CAS protocol for marker, observations and seals. Create-only on absence, otherwise use the last acknowledged generation. On `FailedPrecondition` or `AlreadyExists`, recheck checkpoint ownership if the runner has a checkpoint generation, then reread. Fresh marker conflicts before the first checkpoint only reread and merge. A transition-key mismatch alone is not ownership loss. Retry transient RPC errors with `RetryPolicy.retry_max` and `backoff(attempt)`, sharing one initial attempt plus the retry budget across conflict/read/put failures. Reread and merge before any retry put. After the last ambiguous put, do one confirming get and succeed only when its contents prove the requested merge already holds. That read is the final operation. Compute pending event projections against the acknowledged state at entry to each observation merge. Freeze those pending projections across retries. On acknowledgment or proof by confirming read, emit each newly confirmed projection once using the authoritative stored endpoint. A confirmed read also supplies the cached generation. Do not wrap the merge or CAS in blind `retry_rpc`. Semantic decode/identity conflicts and invalid input exit outside the retry loop.

Seal immediately after `replay_commits` and before incrementing `expansions` on both paths. A seal says an incarnation completed duplicate capture. Later rebin can fail with a sealed record and a failed checkpoint. Preserve ordinary error checkpointing, WAL cutoff and simulated crash behavior. On runtime transition errors retain the terminal RPC kind, use `DataLoss` for semantic conflicts and corrupt values, and prefix with `REASON_TRANSITION_LOG_WRITE_FAILED = "transition-log-write-failed"`. In `orch-core/src/runtime_reasons.rs` add the constant and a Failed catalog entry plus prefix immediately before runtime-error. Re-export it alongside existing reasons from `experiment.rs`. In the same package add the corresponding table row and ordered FAILED bullet in `docs/runtime-terminal-reasons.md`. Ownership loss keeps its existing reason and checkpoint suppression.

Add proposed `duplicate_transition_payload` in `events.rs`. The `duplicate-transition` payload carries text `experiment_id`, decimal-text `parent_node_id` and optional `matched_node_id`, 64 lowercase hex digits in text `state_hash`, and unsigned `batch_seq` and `job_idx`. Omit `matched_node_id` for unresolved projections. Durable identity is `(experiment_id, batch_seq, job_idx)`. Envelope run and producer IDs remain attribution. Merge projections by OR-ing the diagnostic bit and retaining the sole authoritative nonempty endpoint. Order does not matter because the producer never replaces a resolved endpoint. Conflicting resolved endpoints are corrupt projections. Test distinct experiments sharing a run ID and the same experiment replayed with new run/producer IDs.

| When | New events, all at the current `self.expansions` |
| --- | --- |
| Live newly persisted observation | One projection before legacy `node-pruned`, immediately after persistence and before its existing visit write if any. |
| Replay loaded record | After owner and score/identity validation, before per-job writes, ascending job index. Emit unresolved first if stored diagnostic bit is set, then resolved if a match exists. |
| Replay per-job merge | Emit only newly added projections after confirmed persistence and before the legacy prune event. Identical per-job merges add zero events beyond the one loaded projection pass, unresolved-to-matched adds one resolved event, newly seen unresolved for a previously resolved key adds one unresolved event. |
| Ambiguous put without confirmation | No projection derived from the unconfirmed write. Subsequent analysis reads the bytes actually stored. |

## Fixture and failure gates

Add `crates/orch-server/tests/loop_detection.rs`. Keep integration tests on the public `load_graph` result and captured envelopes. Keep exact wire/merge and synthetic corrupt-metadata tests next to the private codec. Reuse `FakeWorld`, `SharedSink` and the in-memory store. Add a test-local `SnapshotStoreClient` wrapper around `InMemorySnapshotStore` inside `SyncAdapter` to inherit `AsyncStore` and `SyncStoreAccess`. Forward create/update/get node, children/path/query, put/get/delete metadata and prune subtree. Script exact key/operation and call count using shared state, delegating unaffected operations.

Cover fail-before-apply, apply then return `Unavailable`, and failed confirm reads. In the successful-confirmation case assert one projected event even though the reread already contains the observation. For runtime pre-apply exhaustion require failed outcome and missing/unsealed capture. For ambiguous exhaustion accept stored seal/observation if it actually landed, with failed outcome and no unconfirmed event. Separately use the existing checkpoint CAS ownership-loss fixture/gate. Inject a before-seal store error and force a post-seal rebin failure via a scripted scorer rejecting only L4 feature-map reload. Verify capture status and the actual failed checkpoint outcome.

For deterministic outcomes, wrap the existing fake scorer through `SyncAdapter` with a test-local `StateScorerClient` delegator that scripts score results by `node_ref` for selected slots and delegates archive/bring-up calls. Use chosen 32-byte synthetic hashes, progress and cells. Return scores in request order except in the malformed-order test. Set the scripted live duplicate slots to `duplicate=true, prune=false` except for the deliberately unresolved sibling case. In each matched fixture assert one new observation and event with the intended target, plus no new row for the duplicate slot. Set `k=2` for crash and malformed-response fixtures, recompute effective config hash after fixture changes. Assert the actual script/branches were exercised. Use these minimum cases.

| Case | Independent expectation |
| --- | --- |
| Self | Root hash A, score child A as duplicate. Stored target is root. |
| Ancestor | Keep B from A, then score A from B. Exact SCC is A/B with both stored node IDs. |
| Cross-branch | Keep B and C from root, then score C from B. Duplicate edge is B→C and does not create a cycle alone. |
| Unresolved sibling and prune-drop | Set prune action Drop and prune the first sibling H. Second H is not scorer-duplicate but becomes a live sibling duplicate with no route. First contributes no typed duplicate, second contributes one unresolved projection. |
| Partial crash | Two scorable jobs, slot 0 a matched duplicate. Crash at existing `MidBatchCommit` before slot 1. Inspect persisted observation and no seal with an explicit analyzer bound of crashed seq plus one. Resume and verify no second logical key. |
| Sealed crash | Crash at existing `AfterCommitBeforeCheckpoint` after a fixture batch with a duplicate. Assert hook and stored seal before resuming, using the same explicit bound if the seal lies beyond the checkpoint. Verify retained occurrence through checkpoint/WAL deletion. |

For fast reclassification use `max_inflight_batches=2`, set both periodic checkpoint intervals to `u32::MAX` and use a bounded fixture with `OnGoal::Continue` and no synthetic goals. Zero intervals fail core config validation. Place the ordering fixture in an `experiment.rs` unit module. Prepare distinct stored parents P and Q and create the two intents with those parents and known sequences. Use private `dispatch_intent` with the existing fake-backed pipeline, which writes the real WAL and produces genuine burst IDs and captures. Collect both `BatchResult` values by sequence before calling `commit_completed` in the chosen live order. This controls ordering without changing policy or depending on worker timing. Drop the uncheckpointed runner and resume from the same fake store. Keep the run-backed integration fixture for event order and explicit crash hooks. Assert completion order from events. Crash after both commits and assert both WAL keys and the old checkpoint bound before resume. Verify the stored key sequences match those WAL sequences and the payload sequences match their keys, even when logical timestamps follow completion order.

Test each row pair below with the stated live order. Make H use a known cell and scores that force the regression under Q and allow retention under P.

| Dispatch seq / parent | Live commit order and verdict | WAL/ledger before restart | Replay expectation |
| --- | --- | --- | --- |
| n / P | Second, keep H | WAL present, sealed | Adopt H |
| n+1 / Q | First, discard H as regression | WAL present, empty sealed | Now duplicate H, append one matched observation and emit one resolved projection |

Separately verify an existing unresolved slot gains its first matched projection when replay produces a verified match, and an existing matched slot retains its prior endpoint. Independently arrange a deleted WAL key with a sealed record and a missing transition key below the bound followed by a sealed record. The reader flags only the missing transition key. Exercise an ordinary failure after persisting an observation and verify the final checkpoint and retained unsealed record. On an uninterrupted single-inflight normal run, all keys below the checkpoint bound are sealed, and count equals expansions and bound. Use a dedicated no-duplicate batch to prove an empty seal irrespective of its sequence.

Use a test-local nth-hit `CrashPolicy` following `chaos_resume.rs`’s `CrashOnce` pattern. Set its selected hit to the target fixture batch after preparation and assert the crash hook fired before checking retained keys. For the unit ordering fixture call the two commit entry points in the specified sequence, which avoids a timing-dependent completion gate. Existing crash hooks preserve `CrashPoint::ALL` and the no-hole assertion. Metadata calls can shift operation-keyed fault draws and charged latency. Run the existing soak with defaults and diagnose any shift before changing a test expectation. Historical evidence and evidence scripts stay outside this change.

```sh
cargo test -p orch-core --test runtime_reasons
cargo test -p orch-server --lib transition_log
cargo test -p orch-server --test loop_detection --test fast_replay --test chaos_resume --test cas_ownership_loss --test m5_soak
```
