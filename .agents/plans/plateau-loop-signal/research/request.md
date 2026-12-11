# Operator requirements

Use implementation-plan with plan name `plateau-loop-signal` for exploration-orchestrator. The branch feat/plateau-loop-signal is based on feat/loop-detection at 36263da, open as PR #2 and unmerged. Planning only under `.agents/plans/plateau-loop-signal/`. No source changes, commit, push, or PR. No questions. Run the full skill with the three-seat panel, Opus via claude, Sol via codex, Grok via grok, for proposals and refinement using panel.py. Use --timeout 1800 from the start, run long calls in the background and poll with a host deadline beyond the model timeout plus the 30-second auth check. Retry Grok once in a fresh output directory for timeout or internal CLI error, split oversized packets, and block on seat failure except explicit usage exhaustion. Report status, path, design, all seat outcomes including retries/splits, and decisions genuinely requiring Matt.

## Goal
The plateau loop signal (design review item B18, soft-locked states). Feed loop and strongly-connected-component membership derived from the new loop-detection capture (duplicate-transition ledger and offline analysis already on this branch: crates/orch-server/src/transition_log.rs, crates/orch-server/src/loop_analysis.rs, docs/loop-detection.md) into the stall escalation in `crates/orch-core/src/plateau.rs`, so states that are soft-locked but still live (they keep returning into a closed loop / terminal SCC of already-known states) lose visit priority faster. The search must be able to tell "stuck in a loop" apart from "slow progress". It must stay workload-agnostic (no game-specific knowledge; operate only on state hashes, node ids, tree edges and duplicate transitions).

## Deliverables
- An implementation plan that a separate Codex session can execute without questions, package by package, with exact acceptance criteria, tests on the existing fakes, and gates (cargo fmt, clippy -D warnings, build, workspace tests, seed_gate, tier2_chaos with TIER2_ENABLE=1, plateau_ladder, and a parity/determinism check against the base where behavior is supposed to be unchanged, plus a clear statement of where behavior intentionally changes).
- A design note deliverable as part of the implementation (e.g. docs/plateau-loop-signal.md, plus a dated amendment to the orchestrator docs that own the plateau ladder/escalation rules): the signal's definition, its thresholds and defaults, how it is computed online (incrementally during the run, not only offline), and how it interacts with the existing escalation ladder (levels, stall detection, escalation-changed / stall-detected events, frontier/visit weighting).

## Questions the plan must answer (decide them; record rationale)
- Online vs offline: how loop/SCC membership is computed during a run (incremental structure over the live duplicate edges plus tree edges, bounded cost), versus reusing the offline analyzer.
- Signal definition: per-node / per-SCC loop score; what distinguishes a loop (repeated returns into a closed set with no new states) from slow progress (new states still being found, even if score is flat); handling of unresolved duplicate observations and coverage gaps; determinism (identical results under replay/resume).
- Effect on search: how the signal changes visit weighting / frontier selection and stall escalation; thresholds and config knobs with defaults and validation (config-rejection catalog and docs if new config fields are added); interaction with existing ladder levels and events; any new event or event fields.
- Checkpoint/resume: what state must be persisted or recomputed so resume is deterministic.

## Application context (confirmed by Matt, Dec 10, 2026)
- has_active_users=false; backward_compatibility_required=false.
- Feature-flag policy: not-applicable. No flag, just ship it. Behavior change to plateau escalation is intended; existing tests whose expectations change must be updated deliberately and listed in the plan.
- Event/config changes may break old formats. If shared protos in control-plane / determinism-proto would be affected, follow references/cross-repository-requests.md and mark the plan Blocked on that item rather than planning a direct change.

## Non-goals
- Observatory UI.
- Running on the real hypervisor/store (orchestrator M6) or the private hand-play trace.
- Changing the scorer's canonical hash. Note the caveat: the hash ignores volatile fields and may merge states that differ in gameplay, so a loop is evidence about recorded states, not proof of a soft-lock.
- Any game- or ROM-specific heuristic.

## Constraints
- Follow AGENTS.md / CLAUDE.md and the .agents/ conventions. Issue tracking uses beans; do not run bn create/update or touch the hub (read-only bn list/prime is fine).
- Clean-room: only project docs, public docs and operator-supplied artifacts. Never put ROM identity, RAM offsets, private paths, absolute box paths or secrets in committed files.

## Background and handoff
Read the prior loop-detection plan and reviews, its as-built docs, plateau source/tests, plateau_ladder, repository as-built docs, orchestrator roadmap, phase-5-closed-loop.md, review-b-architecture.md, review2-b-architecture.md, RECONCILIATION.md, and research idea 2. Cite portable names and repository-relative paths. After planning, read-only Claude Fable and ChatGPT Astra reviews will be added for disposition and focused panel confirmation. A separate Codex session will implement and run review-gauntlet. Later PR targets feat/loop-detection, retargeting to main after PR #2 merges.
