**Blocker**

The sealed-batch replay rule conflicts with recording duplicate outcomes on both commit paths. Capture step 3 says a previously sealed record remains unchanged, while step 1 requires persisting replay duplicates.

Exact failure sequence:

1. Fast-mode batch 1 finishes first. A job producing hash H is discarded as regression, so batch 1 receives an empty sealed record.
2. Batch 0, from a different parent, later retains a child with H. Its parent score allows retention.
3. The process crashes before a covering checkpoint; both WAL intents survive.
4. Resume replays batch 0 before batch 1 (`experiment.rs:1130–1133`). Batch 1’s fresh classification now reports H as duplicate. Adoption cannot bypass this job because the stored H node has a different parent (`1877–1901`).
5. Replay reaches the duplicate branch (`1965–1990`), but its sealed ledger has no entry for this occurrence. Keeping that record unchanged loses a matched duplicate transition; rejecting the append instead fails otherwise valid replay.

The supplied source checks explicitly establish that replay classification can differ. Authority belongs to an existing observation, not to the absence of one in a sealed batch.

Smallest correction: permit CAS merges to append previously absent job indices to sealed records while preserving every existing observation and keeping `sealed=true`. Existing parent/hash checks and original-route authority still apply. Document that sealing records successful completion, rather than freezing all future observational additions. Add the sequence above as a fake-backed regression test, checking both storage and event projection.

**Improvements**

- **Keep the existing fast-mode WAL cutoff.** Changing it is unnecessary for the selected observational contract. Transition metadata survives independently of WAL truncation. On normal drained completion, sealing precedes return and the final checkpoint supplies the default scan bound. On ordinary failure, existing observations remain durable, while missing/unsealed records and unknown tail coverage describe the incomplete input. These guarantees do not require exhaustive workload recovery.

  Suppressing the final checkpoint after a pre-seal commit error protects surviving intents, but cannot restore intents removed by an earlier checkpoint: `effective_checkpoint_seq` uses dispatch/replay state (`experiment.rs:2343–2349`), and truncation deletes below that bound (`2435–2455`). The plan correctly acknowledges this limitation. A global cap would retain sparse later completed batches for replay, exposing additional existing replay bookkeeping and classification effects. That is unnecessary scope for preserving observation history and complicates the request to preserve workload behavior.

- Make the CAS lifecycle explicit alongside the correction: observations are append-only; an existing occurrence retains its original route, including `None`; sealing never removes entries or reopens a batch; retries reread and merge using the current generation. This removes ambiguity around “identical seal is success” when the stored record has accumulated additional observations.

- Add one ordinary-failure fixture where an earlier fast-mode checkpoint already removed the failed batch’s intent. Assert that durable observations remain readable and incomplete coverage is reported. Keep the existing surviving-intent repair fixture as the complementary case.

The graph coverage design otherwise matches the selected contract: all node rows supply tree edges, hash quotienting preserves alias-induced self-loops, and missing metadata does not terminate scanning. Qualified terminal SCCs and observed attractor candidates are appropriate without claiming exhaustive workload closure.
