# Plateau loop signal

**Status: Ready**

The independent reviews and focused panel confirmation are complete. The plan is ready for the separate implementation session. Implementation has not started. Target branch is `feat/plateau-loop-signal` at `36263da`, the supplied tip of `feat/loop-detection` (PR #2).

## Application context

```json
{
  "application_context": {
    "has_active_users": false,
    "backward_compatibility_required": false,
    "feature_flags": "not-applicable",
    "confirmation_digest": "1f12df790b20598b853e8a52da443dc72492eecfd97ca73ee29cb55a63f31cf8",
    "confirmed_at": "2026-12-11T06:23:00Z"
  }
}
```

The invocation supplied Matt's December 10 confirmation. Ship without a feature flag. Use fresh experiments for an incompatible local checkpoint format.

## Outcome and scope

Use observed recurrence in closed cyclic components of canonical state hashes to accelerate escape from live loops. Prove that flat scores with continuing discovery receive no loop-specific penalty. Preserve deterministic selection and ladder behavior when running with the same ordered history. Use existing fakes and retain base parity whenever no loop signal applies. Keep the feature local to the orchestrator, with no Observatory UI, real infrastructure, hash changes, workload tuning or private artifacts.

## Repository anchors

`BatchCapture` captures and seals duplicate occurrences. Tree rows record retained children. The offline analyzer supplies a reference for observed closure under complete coverage. `ExperimentRunner` has two commit paths and applies the ladder after a completed batch. The runner passes the ladder snapshot into selection and synthesis and checkpoints it with progress and the scorer archive. See [evidence](research/brief.md) and [verified addenda](research/verified-addenda.md).

## Plan map

- [Online evidence](01-online-evidence.md) defines canonical graph, coverage and recurrence.
- [Plateau and selection](02-plateau-and-selection.md) defines ladder acceleration, events and candidate priority.
- [Runner, recovery and docs](03-runner-recovery-and-docs.md) defines commit and checkpoint boundaries and publication targets.
- [Execution handoff](04-execution-handoff.md) defines implementation order and test gates.
- [Design decision](research/decision.md) records panel comparison and tradeoffs.

## Selected design

After a batch seals, add its recorded tree and duplicate arcs to a bounded graph. A local forward-and-reverse probe identifies a terminal cyclic set around the expanded state. Three qualifying member batches with at least 16 verified return slots lower that set’s priority. Each score-improvement epoch can spend one early step, with L3 as the maximum resulting level. Subsequent ordinary scoring keeps its window rules. Keep recovery's graph prefix in the local checkpoint and persist deterministic slot decisions before writes and freeze the online projection at first seal to prevent tail data from influencing earlier decisions.

This changes core plateau and policy, runner capture and local persisted formats. Fast supports out-of-order completions. Unrecovered checkpoint gaps and resource limits remove the loop adjustment and leave ordinary score-based plateau available. No shared-proto dependency has been identified. Known risks are canonical hash aliasing, incomplete action coverage, and a pre-existing strict Clippy failure with a recorded maintenance fix. See the work packages for release gates.

## Panel verification

All three seats completed the original proposals and refinement. Independent Claude Fable and ChatGPT Astra reviews covered snapshot `5253e22ed4d94168caaf5c8ce04656bd32c371de5b370c990b147fc41b48b842`. All three CLI seats completed focused confirmation of the revised packet `295ba563e603cf2c13f92424432932aa3176994854d10f5b677a6aacd2f8331c` with no retries, splits or substitutions in this confirmation. Local corrections after that packet clarified the L2→L3 guard and release of exhausted provisional sets, completed deterministic replay details, and made the causal parity procedure concrete. See the [independent and focused dispositions](research/plan-reviews/dispositions.md) and [focused transport record](research/plan-reviews/focused/pass-1/transport.json).

At the pinned base, fmt, build, plateau_ladder, seed_gate and a repeated parity transcript passed. Strict Clippy hit a pre-existing stable lint with separate maintenance in PR #1. Strict Clippy passes on the pinned Rust 1.95.0 toolchain. The bounded-reachability identity matched an independent SCC oracle on 262,144 small graph/parent cases. Feature implementation and its gates are future work.

## Decisions for Matt

None. Start the implementation packages in [04](04-execution-handoff.md) in the separate implementation session.
