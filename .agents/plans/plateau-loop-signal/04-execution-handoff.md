# Execution handoff

Start from `36263da` on `feat/plateau-loop-signal`. Recheck the base and scope if PR #2 merges during handoff. The independent reviews and focused confirmation are complete. Begin package 01 in the separate implementation session.

1. Implement and test the graph and evidence contract in [01](01-online-evidence.md).
2. Implement the pure plateau and selection behavior in [02](02-plateau-and-selection.md) against that contract. Isolated tests may be written alongside package 1.
3. Wire the fresh/replay paths and checkpoint format in [03](03-runner-recovery-and-docs.md). Run paired uninterrupted/resume fake tests before changing any existing fixture expectation.
4. Finish the two new notes, loop detection amendment, README and W4.5 links in package 3 and run all integration gates.

## Integration gates

Run from the repository root using the pinned workspace dependencies.

```sh
cargo +1.95.0 fmt --all -- --check
cargo +1.95.0 clippy --workspace --all-targets --all-features -- -D warnings
cargo +1.95.0 build --workspace
cargo +1.95.0 test --workspace --all-features
cargo +1.95.0 test -p orch-server --test seed_gate
TIER2_ENABLE=1 cargo +1.95.0 test -p orchestratord --test tier2_chaos -- --nocapture
cargo +1.95.0 test -p orch-server --test plateau_ladder
cargo +1.95.0 test -p orch-server --test plateau_loop_signal
cargo +1.95.0 test -p orch-server --test loop_detection
cargo +1.95.0 test -p orch-server --test loop_parity -- --nocapture
git diff --check
git diff --cached --check
git diff --check 36263da...HEAD
```

## Parity and determinism

Build a common fixture at proposed `crates/orch-server/tests/loop_signal_parity.rs` using public APIs already present at `36263da`. Define `flat_score_new_states_base_parity` and `recorded_loop_prefix_parity` there. Use deterministic scheduling, k=16, maximum expansions six, paused time and a high wall-clock checkpoint cadence. Keep the ordinary commit checkpoint cadence. The qualifying case uses a singleton loop so selection is reproducible on both revisions: bootstrap root score 0, then retain A score 1 from root with the other 15 slots resolved to root. Set UCB c=0 and beta/gamma/delta=0. The next parent is A under both revisions. All remaining slots return A. Use window_n=10, max_level=4, default length factor and enough visits/exhaustion headroom through the fixture. The threshold is seq 3 and the next new intent seq 4 has length 180 on the branch, 120 on base. The flat-score case keeps a distinct hash in every captured slot, with no loop event. Script all fixtures' root and slot outcomes and use a disjoint hash range for each experiment. Use the existing fake grid world, paused clock, scripted scorer wrapper and a forwarding `InputSynthClient` around `FakeSynth`, passed through `SyncAdapter` so the existing `SynthBringupPort` blanket implementation applies. Record successful proposals with selected parent `request.node_context.node_id`, requested length, k, deterministic seed and overrides. Assign dispatch ordinal from the proposal call count starting at zero. Assert contiguous ordinal equality with each batch-completed seq in these non-replay, single-inflight fixtures. Obtain level from preceding `escalation-changed` payloads (start at 0). The sink and synth wrapper append to the same mutex-backed trace to preserve logical ordering. Decode the final checkpoint with the corresponding revision's decoder so the file contains no V2 field references. Record stable sorted node rows separately. Branch-only `confirmed_component_changes_next_intent` and `ordered_resume_replays_loop_threshold_once` belong in `crates/orch-server/src/experiment/transition_tests.rs`.

Tag chronological data as `PARITY_INTENT seq parent len k seed level overrides_hex` and `PARITY_EVENT logical_ts type ordered_payload`. Print stable `PARITY_CKPT batch_seq level feature_map_version` and sorted `PARITY_NODE` final rows separately. Use existing sink event types and render payload as ordered key/value pairs. No wrapper changes production runtime. Use byte-identical fixtures on both revisions. Keep legacy transcripts and their original counts as supplemental evidence, with exact event-only equality before the first threshold if they qualify.

Use a proposed comparison script `crates/orch-server/tests/support/compare_loop_parity.py` (Python 3, standard library). For the flat-score case require full ordered equality and absence of loop events. For the qualifying case require baseline and branch trace equality through the threshold batch's completion and ordinary score events. Locate that batch by branch threshold event and its batch_seq and verify earlier intents exactly. At that timestamp allow only the added threshold event and one early `escalation-changed` with expected levels and position, then identify the first affected subsequent intent (it may retain the same parent). Validate its escalation and length hint. Keep final nodes separate and compare all final tags for two runs of the same revision. Negative control: edit a pre-threshold parent in a copied trace and require comparator failure even when a later threshold event remains. Also remove the threshold from a qualifying trace and require failure.

For ordered recovery use two oracles. Inspect raw attempts separately for event order and documented repetition of completion, score, threshold and escalation events. Then join only the checkpointed logical prefix plus the recovered suffix and compare with uninterrupted output. Use `batch-completed` plus logical timestamp and sequence to associate score/threshold/level events with their batch. Compare feature-map version via checkpoint and scorer map load/re-bin trace. Compare one logical observation and action per applicable batch, including crash after threshold emission and before checkpoint. Omit session/producer identity and wall clock. Test diagnostic threshold dedupe by experiment, type and sequence.

## Existing assertions

Keep `seed_gate`, Tier-1/Tier-2 chaos and pause/resume equivalence contracts. Keep offline topology tests and the Fast replay capture test. Treat `ladder_unsticks_the_corridor_and_the_control_fails_the_budget` as a behavioral gate. Compare both arms with the pinned base and keep its L0 control, single-step climbing and 15% success headroom. If the active arm changes, update measured comments and state which assertion changes and why. Any change to an existing assertion or golden must be individually justified in the implementation handoff. A failing unrelated fixture is a regression until shown otherwise.

Definition of done includes passing gates, source-backed behavior tests, deterministic recovery, both documentation updates and an explicit changed-behavior record. Leave Observatory, live deployments and private traces for later work. The implementation session will run review-gauntlet. Any later PR targets feat/loop-detection until PR #2 merges.

## Toolchain and base gates

Use Rust 1.95.0 with clippy and rustfmt for all local gates on this pinned base. It passed strict Clippy at `36263da` during review. The sibling control-plane dependency is pinned for verification at `c0de539e708f19348e55e04d77459279bb3b72b5`. Keep CI's stable declaration intact. The Rust 1.100.1 Clippy failures are separately tracked by PR #1 off main. Do not reproduce those fixes on this feature branch, including as an isolated commit. Stable CI can remain red until the maintenance change reaches the integration base. Report that dependency distinctly and rerun CI's moving-stable gate after it reaches the target. Base parity remains at `36263da`.

### Transcript commands

Run from repository root. A detached sibling worktree resolves the same control-plane directory. The plan expects Python 3 and Git for this gate. Support modules referenced by the copied fixture must be identical at the pin. The emitter sends directly through the test sink. Exclude metadata generations from trace tags.

```sh
set -eu
test "$(git -C ../control-plane rev-parse HEAD)" = c0de539e708f19348e55e04d77459279bb3b72b5
baseline_checkout=$(mktemp -d ../plateau-loop-base.XXXXXX)
parity_output=$(mktemp -d)
git worktree add --detach "$baseline_checkout" 36263da
cp -f crates/orch-server/tests/loop_signal_parity.rs "$baseline_checkout/crates/orch-server/tests/loop_signal_parity.rs"
for run in 1 2; do
    for fixture in flat_score_new_states_base_parity recorded_loop_prefix_parity; do
        cargo +1.95.0 test --manifest-path "$baseline_checkout/Cargo.toml" -p orch-server --test loop_signal_parity "$fixture" -- --exact --nocapture > "$parity_output/base-$run-$fixture.log"
        cargo +1.95.0 test -p orch-server --test loop_signal_parity "$fixture" -- --exact --nocapture > "$parity_output/branch-$run-$fixture.log"
    done
done
python3 crates/orch-server/tests/support/compare_loop_parity.py "$parity_output"
python3 crates/orch-server/tests/support/compare_loop_parity.py "$parity_output" --self-test
```

The comparator fails on absent tags, early divergence or a missing threshold in the qualifying fixture. `--self-test` runs the negative controls. Remove the copied test from the scratch checkout before removing that worktree. Save comparator results with the implementation evidence.

| Existing test or fixture | Planned expectation |
| --- | --- |
| `checkpoint_round_trips_and_matches_the_golden_vector` and `checkpoint_round_trips_for_arbitrary_counters` | New V2 bytes and verified loop fields. Preserve the actual V1 byte sample for rejection. |
| `transition_log` codec/unit fixtures and internal `loop_analysis` store fixtures | Read/write V2, test first-seal summary invariant. Keep scope, canonical bytes and endpoint precedence assertions. |
| `ancestor_return_reports_a_two_state_cycle` | Preserve two batches, one resolved duplicate, two arcs and witness provenance. Below the confirmation threshold. |
| `transition_log_fast_reordering_reclassifies_a_sealed_regression_on_replay` | Preserve Fast ledger reclassification assertions. Add first-seal immutability and coverage assertions. Update the Deterministic sibling fixture to keep preplanned unresolved routes. |
| `replay_resolves_an_unmatched_sibling_only_when_a_match_exists` | Update Deterministic expectations to keep the first preview’s unresolved route on replay. Preserve the later kept child. Assert ledger enrichment separately in Fast or codec tests. |
| `rebin_failure_checkpoints_after_duplicate_batch_completion`, `failed_duplicate_capture_checkpoints_only_the_durable_child_prefix`, `transition_write_outages_preserve_failure_checkpoints_and_confirmed_events` | Preserve status, boundary and capture assertions. Check the snapshot's applied or unavailable state. |
| `ladder_unsticks_the_corridor_and_the_control_fails_the_budget` | Preserve L0 and headroom contracts. Update measured expansion comments if the loop-qualified arm changes. |
| `legacy_transcript`, `same_seed_twice_is_bit_identical_and_different_seeds_differ`, chaos and pause tests | Preserve same-build determinism and legacy assertions outside documented signal divergence. |

Confirm both implementation docs give exact defaults and bounds, the new loop event, unavailable diagnostic, and existing plateau event conditions, examples with synthetic states, and working README and W4.5 links. Distinguish Fast restore gaps from ordinary completion reorder.
