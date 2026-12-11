# Request for refinement

Operator request excerpts, with machine-local references omitted. Procedural constraints are also captured in the shared brief.

> Enable cycle and attractor detection on the exploration state-hash graph, as the first step toward generic workloads while keeping game workloads working.
>
> Commit rule 1 (`orch-core/src/commit.rs`, `if child.duplicate`) discards any child whose hash duplicates an existing state, and only bumps that node's visit count. Each stored node has a single parent, so the graph is a tree, and the transitions that would close loops are lost. The only trace left is a `node-pruned{reason:"duplicate"}` event carrying `node_id` and `reason`.
>
> - Record every duplicate transition as an edge or event that carries the parent node, the matched existing node, and the state hash. It lands in the orchestrator's events and storage, covered by tests on the existing fakes.
> - Add an offline analysis tool (a CLI or library in this workspace) that reads a run's event log or stored graph and reports cycles, attractors and terminal strongly connected components, and the states inside each. It must work on fakes and be workload-agnostic.
> - Update the orchestrator docs. They own the commit rules and event vocabulary, so add a dated amendment.
>
> - Changing `plateau.rs` behavior. Integrating with plateau detection comes next; note it as a follow-up.
> - Observatory UI.
> - Running on the real hypervisor or store (orchestrator M6).
> - Analysis of the real hand-play trace from the private infra host.
> - Changing the scorer's hash definition. Note the caveat that the canonical hash ignores volatile fields, so it can merge states that differ in gameplay.
>
> - has_active_users=false
> - backward_compatibility_required=false
> - Feature-flag policy: not-applicable. Matt said no flag, just ship it.
> - Event and proto changes may break old formats. If shared protos in control-plane / determinism-proto are affected, follow references/cross-repository-requests.md.
>
> - Clean-room rule: use only the project docs, public hardware and toolchain docs, and operator-supplied artifacts.
> - Never put ROM identity, RAM offsets, or private paths in committed files.
>
> A second Codex session will implement this plan on feat/loop-detection and then run $review-gauntlet. Afterwards a PR is opened for Matt to merge. Write the plan so that session can execute it without further questions.
