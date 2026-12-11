# Design selection

Criteria set before proposals, scored 0–3 each after hard constraints pass.

1. Evidence quality. Distinguish closed cyclic recurrence, novel states, known exits and missing observations.
2. Recovery. Use a single logical commit boundary and explain queued WAL and Fast-mode reconciliation.
3. Runtime cost. Bound online work and retained data with deterministic exhaustion behavior.
4. Ownership and footprint. Favor a pure core decision and the smallest coherent capture/runner/checkpoint integration.
5. Behavioral verification. Prove suppression, progress, resume and base parity with existing fakes.

Hard constraints are local-only changes, workload independence, online decisions, deterministic ordered replay, no flag, and no shared proto changes.

## Selection

The packet target still matches HEAD, confirmed context, and the source inventory. All three seats delivered usable proposals on the same packet. They agree on canonical hashes, conservative closure, an online accumulator and local configuration. They differ materially on topology evaluation, persistence and actuation, so a divergence pass adds no design axis.

| Proposal | Evidence | Recovery | Cost | Ownership | Verification | Hard constraint |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Opus, bounded parent probe and virtual visits | 2 | 1 | 3 | 3 | 2 | Needs direct ladder integration |
| Sol, graph snapshot, full SCC and soft factors | 3 | 2 | 1 | 2 | 2 | Needs direct ladder integration |
| Grok, ledger scan, full SCC and stored visit stride | 1 | 0 | 1 | 1 | 1 | Needs repeated confirmation and direct ladder integration |

Choose Opus's parent probe. A terminal SCC is exactly the forward reachable set of any of its members, provided all members can reach back. It avoids full-graph SCC work after every batch and leaves the offline report as an independent oracle. Adopt Sol's checkpoint snapshot and first finalized batch summary, with a smaller bounded representation. This fixes post-checkpoint adoption and mutable sealed ledger projections. Use Sol's repeated, complete-batch confirmation. Use Grok's distinction between live coverage and offline unknown tail. Reject rewriting stored visits because visit totals feed exhaustion and other behavior. Reject multiplying normalized sampling weights because UCB and staged selection also need a well-defined actuator. Use a bounded, reversible penalty in the shared priority computation.

All proposals put the signal alongside the ladder. The selected design adds a single early level on qualified evidence, preserving honest score-window events and gradual one-step escalation. Recovery uses actual committed evidence and keeps a conservative fail-open latch on existing Fast-mode order gaps. Preserve fixed-order determinism and document the base's Fast dispatch/WAL order difference. This is a plan change made by the lead to meet the explicit B18 outcome. Panel refinement reviews it.

## Panel record and closure

| Seat / route | Proposal | Constructive refinement | Focused follow-up |
| --- | --- | --- | --- |
| Opus via Claude CLI | Complete | Online and recovery complete | Complete |
| Sol via Codex CLI | Complete | Online and recovery complete | Complete |
| Grok via Grok CLI | Complete | Online and recovery complete | Complete |

Preflight doctor passed for all three subscription routes. Each invocation used `--timeout 1800` and a background shell with bounded polling. Refinement split the 102,213-byte packet into two shared packets. There were no retries or replacements in any phase. Requested and reported model identities and prompt digests are recorded in the corresponding `transport.json` files. Sol's CLI did not supply an independent reported model identity.

The first refinement pass made the SCC adjustment survive diversion, bounded Fast applied coverage without disabling ordinary completion reorder, clarified first-seal and checkpoint ownership, and narrowed job-slot loss to the affected batch. It required positive recovery tests. The focused follow-up resolved the remaining SCC-growth issue by clearing the old penalty unless a member batch proves the same set. See [dispositions](refinement/dispositions.md). No decision needs Matt.
