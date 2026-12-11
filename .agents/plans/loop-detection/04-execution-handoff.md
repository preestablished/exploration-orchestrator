# 04 Execution handoff

Use `feat/loop-detection`. Check the [overview](00-overview.md) status before implementation. In the implementation session, run `bn prime` and locate or create the governing issue through `bn` following that session’s authorization and the repository workflow. Recheck `bn list` before creating a governing issue. If none exists, use `bn create "Capture duplicate transitions and analyze loops"` and claim the returned issue. Run `test -d ../control-plane/crates/determinism-proto && cargo metadata --format-version 1 >/dev/null` before editing source.

| Order | Package | Verification |
| --- | --- | --- |
| 1 | [Capture transitions](01-transition-capture.md) | Verify the typed storage/event contract and live/replay behavior using the existing server fakes. |
| 2 | [Analyze a run](02-offline-analysis.md) | Verify report semantics on fixtures and a graph produced by the fake runner. Analysis fixtures can proceed alongside package 1 once the read contract is fixed. |
| 3 | [Document the amendment](03-documentation.md) | Confirm the dated amendment matches the implemented event payload, storage coverage, and report. |

Run the integration gates from the repository root with the sibling control-plane checkout in place.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test -p orch-core core_validation
cargo test --workspace --all-features
cargo test -p orch-server --test seed_gate
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
git diff --check
```

CI runs seed and full-workspace gates on x86_64 and aarch64. The Tier-2 smoke uses its old reduced lattice. New capture-phase crash coverage comes from the targeted fake fixture with the existing hooks and the unchanged in-process lattice.

## Baseline parity

Create proposed test-only `crates/orch-server/tests/loop_parity.rs` using only pre-existing runner, attrs, and fake APIs so the identical file runs on the pinned base. Model its paused-clock harness on `seed_gate.rs`, with `GridWorld::three_room()`, `runner_config(0x5EED)` and the same sink. Use `FakeWorld::new` with its disabled fault and latency plan, set `checkpoint.every_seconds = u32::MAX` and recompute the config hash on both builds. Leave the commit-count cadence intact. Print stable ordered legacy event tuples `(ts_logical,event_type,payload)` with only `duplicate-transition` removed, and stable ordered node tuples `(id,parent,hash,status,visit_count,expand_count,score,cell)`. Print tagged lines `PARITY_NODE` and `PARITY_EVENT` and a separate `PARITY_NEW_EVENTS` count. Legacy stall and escalation events are part of the compared stream. Keep `plateau_ladder` passing. A dedicated scripted loop fixture separately guarantees at least one new event before filtering.

Create a scratch worktree under the same workspace parent layout as the repo so the relative control-plane dependency resolves. Copy only the test harness to that checkout. Run these commands during implementation, substituting the chosen sibling checkout path in `baseline_dir`.

```sh
baseline_dir=../exploration-orchestrator-loop-baseline
parity_logs=$(mktemp -d)
git worktree add --detach "$baseline_dir" 6f5475345bbd845a1e1f2859fb6dbb2a3730bde5
cp -f crates/orch-server/tests/loop_parity.rs "$baseline_dir/crates/orch-server/tests/loop_parity.rs"
cargo test --manifest-path "$baseline_dir/Cargo.toml" -p orch-server --test loop_parity -- --nocapture > "$parity_logs/loop-parity-base.log"
cargo test -p orch-server --test loop_parity -- --nocapture > "$parity_logs/loop-parity-branch.log"
rg '^PARITY_(NODE|EVENT) ' "$parity_logs/loop-parity-base.log" > "$parity_logs/loop-parity-base.txt"
rg '^PARITY_(NODE|EVENT) ' "$parity_logs/loop-parity-branch.log" > "$parity_logs/loop-parity-branch.txt"
diff -u "$parity_logs/loop-parity-base.txt" "$parity_logs/loop-parity-branch.txt"
cargo test -p orch-server --test plateau_ladder
```

Require nonempty transcripts and equality. The seed gate compares runs of the current build and has no pinned event hash. Use the historical seed-gate evidence for context only. Record new gate output in the PR evidence and clean up the scratch checkout following verification with `rm -f "$baseline_dir/crates/orch-server/tests/loop_parity.rs"` and `git worktree remove "$baseline_dir"`.

Done means the fake-backed runner records a recoverable occurrence for each matched duplicate in scope and emits its documented transition event, the offline reader reports the expected state membership and closure, and all integration gates pass. Review `git diff origin/main...HEAD` in full before publication, including fixtures, for ROM identity, RAM offsets, private paths and secrets. Use synthetic hashes and IDs. In the implementation session, commit the verified changes on the feature branch, confirm a clean worktree and a nonempty base-to-HEAD diff, then invoke `$review-gauntlet`. If the skill is unavailable, preserve the verified commit and report the missing review gate to Matt. After both gauntlet checkpoints pass, open the PR for Matt. Link the fake-backed evidence and follow the issue and Session Completion steps in `AGENTS.md` in that session.

Track plateau integration as the next separate change. Observatory UI, M6 infrastructure and private trace analysis remain deferred.
