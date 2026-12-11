# Review: loop-detection plan, final refinement

**Verdict:** Not executable as written. There is one blocker: the pre-seal final-checkpoint suppression. Changing the fast-mode WAL cutoff is not necessary and should not be done. Replay authority, transition CAS and graph coverage are sound apart from the improvements listed below.

## Is a WAL cutoff change necessary?

No.

- **Normal completion.** Budget, stop and goal paths drain inflight work (`experiment.rs:1220`). The final checkpoint then sets `effective_checkpoint_seq() = batch_seq` (`experiment.rs:2346–2349`), which is past every dispatched batch. Every batch has committed and sealed, so the default bound `checkpoint.batch_seq` covers all observations.
- **Ordinary failure.** The existing final checkpoint (`experiment.rs:1082–1094`) also uses `batch_seq`. The failed batch and any undrained inflight batches therefore fall inside the default bound and are reported as unsealed or missing. That is an accurate coverage diagnostic. Duplicate slots after the failure point were never committed by rule 1, so the request does not require any record of them.
- **Capped cutoff.** Capping the cutoff at the lowest uncommitted seq would keep WAL entries for sparse, already-sealed later batches. Resume would then replay them through adoption and continue from a different `batch_seq`. That changes workload recovery to fix no observation defect, so the plan is right to leave the cutoff alone.

## Blocker

**B1. Suppressing the final checkpoint on pre-seal errors changes failure/resume behavior and shrinks coverage** (01 §"Write and replay order" step 4).

Failure sequence (fast mode, `max_inflight_batches = 2`):
1. A checkpoint at `C` deletes WAL keys up to `C`. Batches `C`, `C+1` and `C+2` are then dispatched.
2. `C+1` and `C+2` arrive first, commit and seal. No checkpoint fires between them, because cadence is driven by `maybe_checkpoint`.
3. `C`'s commit hits an ordinary store or scorer error before its seal.
4. The plan suppresses the final checkpoint, so the stored checkpoint stays at `C`.

Consequences:
- **Coverage.** The analyzer's default bound is `C`, so the sealed observations in `C+1` and `C+2` are reported as "unknown tail". Today's final checkpoint would bound at `C+3`.
- **Workload behavior.** On resume, `load_wal_entries` (`experiment.rs:1018–1044`) collects `C`, `C+1` and `C+2` and replays all three, re-executing jobs and adopting committed children. The baseline would have truncated them and resumed at `C+3`. So expansion counts, `batch_seq`, and post-resume selection and plateau inputs differ from current behavior.

This breaches the plan's own Outcome that existing runtime and recovery behavior is retained, and the request to keep game workloads working. It also fails at its stated purpose: an earlier fast-mode checkpoint may already have deleted `C`'s intent, which the plan itself concedes.

**Smallest correction:**
- Delete the suppression and the "track failure disposition at the commit call boundary, including drain path" clause.
- `REASON_TRANSITION_LOG_WRITE_FAILED` and other ordinary errors go through the existing `Failed` path plus final checkpoint, unchanged.
- In acceptance, replace the "single-inflight … resume repairs it" test with: after an ordinary error following a persisted observation, the final checkpoint bound covers the failed batch, the analyzer reports it unsealed, and the persisted observation is retained. Keep the crash-point resume tests, since simulated SIGKILL already skips the checkpoint.
- Change the step-4 prose to: "Existing failure checkpointing and WAL truncation are unchanged. Interrupted batches inside the bound are reported unsealed or missing."
- Drop the assertion that "a failed put leaves checkpoint generation … unchanged". It no longer holds on the failure path and was never a request requirement.

## Improvements (non-blocking)

1. **Scope the "no missing sequence" assertion.** Apply it only to uninterrupted fake runs. Resumed fast-mode chaos runs can legitimately lack sequences, because the existing checkpoint deletes inflight WAL (`experiment.rs:2444`). For those runs, assert the missing-batch diagnostic instead.
2. **Report the asymmetry between node rows and the duplicate bound.** Node rows are queried unbounded (`experiment.rs:747–807`), but duplicate records are bounded. Add a counter of node rows whose committing batch seq lies at or beyond the duplicate bound. This needs a batch seq in node attrs; if attrs lack it, state the limitation rather than add a field.
3. **CAS retry wording.** Say explicitly that `retry_rpc` must not blindly re-issue a generation-conditioned put after an uncertain result. Each retry must go through the reread-and-validate merge. Otherwise a committed-but-lost put followed by a stale-generation retry surfaces as a spurious mismatch error.
4. **Replay re-emission and the seed gate.** Re-emitting sealed observations during replay adds envelopes only on resumed runs. State that `seed_gate` compares uninterrupted runs, so this does not perturb the determinism check, and that the documented consumer deduplication key is `(run_id, batch_seq, job_idx)`.
5. **Replay authority.** The design is correct as written: the persisted route is authoritative and parent/hash conflicts fail as data loss. Add one test where the matched node is created by a later-dispatched batch that arrived first, and confirm that replay in seq order still resolves the same route from the rebuilt `SeenMap`.

With B1 corrected, the plan is executable without further questions.
