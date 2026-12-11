# Selection criteria

Hard constraints are per-occurrence duplicate retention with both endpoints and hash in storage and events, offline fake-backed cycle/attractor/terminal SCC analysis, and a dated documentation amendment. Preserve exploration and plateau behavior. No real infrastructure, UI, hash changes, flag, or legacy migration requirement.

Score each viable proposal 0–2 on each criterion.

1. Complete observed graph and explicit SCC semantics.
2. Durable and idempotent storage through live commit, fast replay and checkpoint truncation.
3. Minimal ownership seams and shared contract impact.
4. Deterministic, workload-neutral fake-backed verification.
5. Bounded cost and clear failure/partial-run behavior.

## Selection

The source baseline and Matt's context still matched at selection. See [source checks](verified-addenda.md). All three independent proposals are usable. The proposals converged on durable duplicate facts and SCC analysis. Their storage strategies materially differ in write and recovery ownership, so no divergence round was needed.

| Seat | Approach | Graph | Durability | Boundaries | Verification | Cost/failure | Total |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [Opus](proposals/pass-1/opus/response.md) | Independent per-batch ledger of observed commit outcomes | 1 | 1 | 2 | 2 | 1 | 7 |
| [Sol](proposals/pass-1/sol/response.md) | Prepared/complete batch journal controlling recovery of commit decisions | 2 | 2 | 0 | 2 | 0 | 6 |
| [Grok](proposals/pass-1/grok/response.md) | Cumulative checkpoint transition set | 2 | 0 | 1 | 2 | 0 | 5 |

Opus has the smallest coherent write boundary and explicitly models unmatched duplicate flags. Correct its unconditional overwrite, first-absent scan, and assumptions about discarded edges. Prune runs before duplicate classification. A regression or prune drop supplies no verified graph edge. Include self-loops and all terminal singletons by default. Use existing store node rows for tree edges and omit event-log ingestion, CLI and basins.

Sol's decision reapplication would change core commit and replay responsibilities. Its proposed failure on unmatched flags and capture of prune-plus-duplicate children depart from rule precedence and game-workload preservation. Adopt validated idempotency, stable replay identity, explicit completion and conservative coverage reporting. Use `job_idx` with dispatch sequence. The index within the scorable array is not stable across fast and replay paths.

Grok's cumulative checkpoint updates rewrite the entire history at each checkpoint. Its key collapses two distinct sibling observations of the same edge, and its in-memory edges could be lost when fast replay classifies the same job differently. Adopt the separate event, hash vertices with realizing node IDs, self-loop witnesses, and terminal-vs-cyclic classification.

The selected ledger is append-only at the observation level. Per-batch keys and CAS updates bound each individual value by batch size without a global manifest or changes to the core, WAL codec, checkpoint codec, or shared proto. A small explicit batch seal supports gap detection. Use the checkpoint dispatch sequence only as a finite scan bound. The ledger preserves any already-recorded original observation through replay classification differences. See [capture](../01-transition-capture.md) for the failure behavior.
