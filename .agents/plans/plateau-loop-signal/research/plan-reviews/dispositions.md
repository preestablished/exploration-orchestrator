# Independent plan reviews

The archived packets in this checkout have trailing whitespace removed to pass
the committed-diff gate. The transport digests refer to the original bytes in
plan commit `ae9e52c`.

Fable and Astra independently reviewed snapshot `5253e22ed4d94168caaf5c8ce04656bd32c371de5b370c990b147fc41b48b842`. Source verification used `36263da`.

| Finding | Decision | Verified source and plan disposition |
| --- | --- | --- |
| Fable F1 | Accepted | `crates/orch-core/src/plateau.rs:366–397` allows repeated advances and increments the version on L4. `crates/orch-server/src/experiment.rs:2280–2297,2754–2775` applies and resets the map. 02 and 03 cap the loop lane at L3 and one spent step per improvement epoch. |
| Fable F2 | Accepted | `crates/orch-core/src/commit.rs:266–273,327–333,374–396` and `crates/orch-core/src/types.rs:380–393` verify defaults and per-node effects. A self-route changes store visits in the duplicate branch of `crates/orch-server/src/experiment.rs:1706–1717`, while core skips that route increment. 02/03 document deltas and add live default-like comparison. |
| Fable F3 | Accepted | `crates/orch-core/src/types.rs:484–490` defaults Fast width two, `crates/orch-server/src/experiment.rs:1188–1234` serializes commit of completed work. 01 defines member-parent scope and neutral outside exploration. |
| Fable F4 | Accepted | `crates/orch-server/tests/loop_parity.rs:15–83` has no intent trace. Public request fields at `crates/orch-clients/src/input_synth.rs:71–79,107–112` and sink in `crates/orch-server/tests/support/mod.rs:320–336` support a common harness. 04 gives paths, tags, copy and commands. |
| Fable F5 | Accepted | `crates/orch-core/src/types.rs:594–598` permits k=1. `docs/loop-detection.md:94–96` limits interpretation. 01 adds a cumulative 16-slot gate and exact boundary cases. |
| Fable F6 | Accepted | `crates/orch-core/src/commit.rs:79–86,337–345`, `crates/orch-server/src/experiment.rs:1559–1563` permit an unresolved sibling after a regression. 01 treats first-sealed unresolved as batch-local, preserves offline observability, and tests later reconfirmation. |
| Fable F7 | Accepted | `crates/orch-server/src/transition_log.rs:34–48` supplies occurrence shape and `crates/orch-core/src/types.rs:62` the hash type. 01 specifies interfaces, enum, bounded traversal and tests. |
| Fable F8 | Accepted | `crates/orch-server/Cargo.toml:1–41` has no tracing dependency. `crates/orch-server/src/events.rs:104–119,271–290` provides emitter and payload pattern. 02/03 choose an explicit event. |
| Fable F9 | Accepted | `crates/orch-core/src/types.rs:350–363` allows a million nodes and unbounded expansions by default. 01 and 03 document lower graph cap motivated by checkpoint bytes, explicit unavailable event and base-equivalent operation after latch. |
| Fable F10 | Partially accepted | Pinned strict Clippy passes with Rust 1.95.0. The new-stable lint sites are `crates/orch-driver/src/input_synth/grpc.rs:1046` and `crates/orch-sched/src/metrics.rs:46`. 04 fixes the local toolchain. Reject cherry-pick and edits because the operator assigned them to PR #1. |
| Fable F11 | Accepted | `crates/orch-server/tests/loop_parity.rs:55–85` prints final nodes before events. 04 specifies a causal event/intent prefix and a negative control. |
| Fable F12 | Accepted | `crates/orch-checkpoint/src/lib.rs:75–116,174–185` verifies Copy and late version discrimination, and `crates/orch-server/src/transition_log.rs:572–573` tests version 2 rejection. 03 specifies sibling field, V2 names and bounded decoder/error checks. |
| Fable F13 | Accepted | `crates/orch-server/src/experiment.rs:2175–2187` recomputes the score input in replay. 03 adds frozen-score and stall-counter coverage. |
| Fable F14 | Accepted | `04-execution-handoff.md` had a prior review stop and `02-plateau-and-selection.md` used max_level coupling. 00/04 use Ready after confirmation, enumerate docs and make the L0 control explicit. |
| Astra F1 | Accepted | `crates/orch-server/src/experiment.rs:1559–1563,1938–1967,2023–2062` uses different fresh/replay duplicate rules. `crates/orch-server/tests/loop_detection.rs:1083–1155` demonstrates unresolved sibling becoming retained after replay. 03 freezes deterministic decisions in one bounded pre-mutation CAS and tests crash between sibling slots. |
| Astra F2 | Accepted | `crates/orch-server/src/experiment.rs:950–965,1034–1066,1150–1168` may replay a higher intent while a lower key is absent. 03 latches before replay admits later evidence. |
| Astra F3 | Accepted | `crates/orch-server/src/experiment.rs:1938–1944,2375–2392` validates by parent/burst/hash, and `crates/orch-sched/src/pipeline.rs:44–55` carries abandoned indices. 03 requires independent retained identity and score source validation at the proper boundaries. |
| Astra F4 | Accepted | `crates/orch-server/tests/loop_parity.rs:55–85` is not chronological and the old 04 shell allowed any diff after seeing a loop event. 04 specifies chronological stream, allowed deltas, and modified-parent negative control. |
| Astra F5 | Accepted | `crates/orch-server/src/experiment.rs:1759–1779,2175–2186,1232–1235` emits again on replay before checkpoint. 04 separates raw attempts from checkpointed prefix plus recovered suffix. |
| Astra F6 | Accepted | `crates/orch-core/src/commit.rs:259–261,337–345` only accepts kept goals and discards regressions. `crates/orch-core/src/plateau.rs:214–234` compares against the old best. 01/03 define admitted discovery, veto raw goal hits for the loop only, and test exact cases. |
| Astra F7 | Accepted | `crates/orch-server/src/experiment.rs:2579–2583,2684–2715` bundles fields, `crates/orch-fakes/src/snapshot_store.rs:356–389` does not enforce size, and `crates/orch-server/src/transition_log.rs:23,56–65` already observes a 16 MiB value cap. 01/03 bound probe allocation and both encoding limits with enforcing fake. |
| Astra F8 | Accepted | `crates/orch-core/src/commit.rs:327–333,384–396` changes visits and frontier before `crates/orch-core/src/policy/mod.rs:205–238` reads them. 02/03 use the same post-commit snapshot and test no selectable member plus coincident second confirmation. |
| Astra F9 | Accepted | `crates/orch-server/src/experiment.rs:433–466,2280–2297,2584–2602,2684–2685` separates map update and CAS acknowledge. `crates/orch-server/tests/loop_detection.rs:842–893` only checks terminal checkpoint. 03 adds explicit reopen and lost-ack oracles while preserving existing failure behavior. |
| Astra F10 | Accepted | `crates/orch-server/src/events.rs:104–119,218–238` keeps run and experiment identity separate. 02/03 add experiment ID and a different-run replay test. |
| Astra F11 | Accepted | Pinned HEAD and source excerpts checked. `Cargo.toml:11–13` resolves sibling control-plane and `.github/workflows/ci.yaml:16–30` uses stable. 00/04 record confirmed plan state, pins and committed diff gate. |

## Focused confirmation

Shared packet SHA-256 `295ba563e603cf2c13f92424432932aa3176994854d10f5b677a6aacd2f8331c`.

- Sol reported no unresolved blockers.
- Opus blocker 1 accepted. `crates/orch-core/src/commit.rs:376–396` removes the parent only on its own expansion. 01 clears a provisional set with no selectable members after parent bookkeeping and tests an exhausted first loop followed by a confirming second loop.
- Opus details 1–4 accepted. `crates/orch-server/src/experiment.rs:1540–1565,854–867,1938–1969` separates fresh payload sampling, preadoption catch-up and replay. `crates/orch-core/src/commit.rs:268–271,313–318` and `crates/orch-core/src/mirror.rs:105–112` confirm nonempty duplicate counting and route overwrite. 03 freezes novelty, defines missing-preview inputs and staged ID checks, and reconciles adopted mirror counts exactly once.
- Opus details 5–8 accepted or clarified. `crates/orch-core/src/plateau.rs:375–397` permits L2→L3 without a map version change. 01 defines the ramp's unit as a batch. `crates/orch-driver/src/input_synth.rs:305–326` already requires k returned bursts, so expected-slot construction stands. `crates/orch-server/src/experiment.rs:955–965,2514–2518,2610–2624` supplies replay and checkpoint bounds. 03 names the next dispatch bound explicitly.
- Opus details 9–11 partially accepted. `crates/orch-server/src/events.rs:104–139` forwards through the sink, and `experiment.rs:539–547` initializes the sequence to zero. 04 pins the sibling and specifies same-version support, volatile field exclusions and scratch cleanup. A full base gate run is not needed to plan implementation. Recorded successful pinned Rust 1.95.0 probes separately from the feature gates.
- Grok's L3 ceiling blocker is accepted and resolved by the same pre-step correction as Opus detail 5. `crates/orch-core/src/plateau.rs:375–397` increments the requested level and only bumps the feature-map version on L4 entry. 02 checks the post-window level against `min(L3, max_level)` and tests L2→L3 and refused L3→L4. The spent bit changes only on a real early step.
- Grok implementation details accepted. 01 clears provisional state on confirmation and 02 uses the crossing flag after veto. 04 separates qualifying cross-revision checkpoint/level differences from same-revision equality and calls for cleanup of the copied fixture. `crates/orch-server/src/experiment.rs:2237–2240,2684–2706` confirms score acceptance and persisted level/version inputs.
- All three requested seats returned complete results on the same packet. No retry, split or substitution was needed in this confirmation. No material finding remains open after the documented corrections.

Review totals: Fable 13 accepted and 1 partially accepted. Astra 11 accepted. No rejected or deferred findings.
