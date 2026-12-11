No unresolved blockers in the supplied revised plan and source excerpts. This is plan confirmation; implementation and its verification gates remain pending.

- **Deterministic preview and replay:** The preview follows prune-before-duplicate precedence (`crates/orch-core/src/commit.rs:305–350`) and preserves sibling flags, including pruned predecessors (`crates/orch-server/src/experiment.rs:1559–1565`). Writing decisions before mutations closes the partial-commit gap. Frozen dispositions and routes replace replay’s current SeenMap classification at `experiment.rs:2026–2028`; matching-row adoption retains the identity checks at `1938–1963`. Explicit handling of empty batches, unresolved routes, contradictory rows and lost acknowledgements covers the relevant failure boundaries.

- **Raw goal veto:** Saving scored goal bits and OR-ing all raw scored hits closes the discarded-duplicate gap. This correctly differs from committed goal reporting, which currently requires `Keep` (`commit.rs:259–260`). Duplicate scores remain excluded from the ordinary retained-or-parent score observation.

- **Member-local evidence:** Three eligible member-parent batches **and** 16 verified slots are required. Outside discovery preserves an existing streak; disqualifying member evidence clears it. Exact terminal-set equality prevents an expanded component from inheriting an earlier component’s confirmation.

- **Epoch and L3 bounds:** Ordinary score-window handling runs first. The persisted spent bit permits only one actual early increase per improvement epoch, survives evidence loss, and resets on genuine improvement. The absolute L3 ceiling prevents loop-driven L4 entry and therefore avoids the feature-map increment performed at `plateau.rs:391–395`. Catch-up windows and repeated confirmations have explicit tests.

- **Fast recovery:** The pre-replay coverage merge addresses the dangerous interval before a higher surviving sequence could confirm a loop. It supplements the existing WAL collection at `experiment.rs:1037–1063`. Missing coverage disables the signal before replay actuation; ordinary completion reordering remains supported. Covered sequences cannot reapply graph evidence or threshold events.

- **Visit bookkeeping:** The plan matches the supplied implementation: one parent visit per batch (`commit.rs:266–273`), plus duplicate-slot visits to nonparent targets (`327–333`). It separately preserves durable duplicate-route touches (`experiment.rs:2033–2046`). Checking selectability after exhaustion closes the false early-step boundary.

- **Toolchain:** Rust 1.95.0 and the control-plane revision are explicitly pinned. Moving-stable Clippy remains a separately recorded integration dependency, with a required rerun after maintenance reaches the target. Base results are correctly distinguished from future feature results.

- **Causal parity:** The shared chronological trace captures actual proposal parents and hints. Comparison requires equality before the threshold, narrowly permits the threshold’s added effects, and validates the subsequent affected intent. Missing-tag, missing-threshold and altered-parent negative controls prevent vacuous success. Recovery comparisons distinguish raw repeated attempts from the reconstructed logical history.

Shared-classifier extraction, overlay representation, bounded decoding, fault injection and comparator coding are implementation details with specified acceptance gates; they do not require further design decisions.
