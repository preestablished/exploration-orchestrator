The revised plan is executable. I find no material unresolved blocker in the supplied plan and source excerpts. The overview’s draft **Blocked** status is this panel gate, not an additional readiness defect.

The previously risky boundaries now have concrete corrections and verification:

- **Experiment identity:** Durable keys use `(experiment_id, batch_seq, job_idx)`, with `JobResult.job_idx` rather than arrival position. Run and producer IDs remain attribution. This addresses fast-mode ordering and session-sequence resets.
- **Canonical encoding:** Decode/re-encode equality, raw-size limits, scope checks and bounded indices cover noncanonical representations, trailing bytes and duplicate map keys. The key-length calculation accommodates UTF-8 bytes.
- **Score-response validation:** Count and ordered `node_ref` checks precede `scorer_archive_seq` assignment and commit processing, closing the unchecked zip behavior visible in `experiment.rs:2322–2324`.
- **CAS ambiguity:** The proposed merge protocol avoids `retry_rpc`’s unchanged-generation retries. It rereads after uncertainty, preserves concurrent observations and permits success after an ambiguous write only when a confirming read proves the merge holds.
- **Seal/replay order:** Persistence precedes legacy duplicate effects; sealing follows `replay_commits`. A seal explicitly describes a completed incarnation, permits later replay additions and does not claim checkpoint coverage. Missing and unsealed keys remain visible despite later records.
- **Stored-tree validation:** Root uniqueness, endpoint existence and checked parent-depth relationships reject malformed node trees before hash normalization. Matched hashes are checked; quotienting retains alias-induced self-loops and node provenance.
- **Fake verification:** Scripted scorer results, asserted branch execution, operation-specific store faults and hand-specified graph expectations provide independent checks. The unchanged crash lattice and baseline parity comparison address accidental behavioral changes.

No additional correction is necessary for implementation handoff on this evidence. This conclusion concerns plan completeness; it does not claim implementation tests or a review-gauntlet run have occurred.
