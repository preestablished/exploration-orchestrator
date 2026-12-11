# Exploration Orchestrator ARCHITECTURE §7 amendment

December 11, 2026

The runner observes the best retained score after a completed batch, or the
parent score if the batch kept no child. Bootstrap supplies the first score.
A score strictly above the best plus `epsilon_s` improves the baseline and
resets the level to L0. The default epsilon is 0.001. A flat span completes a
score window every `window_n` observations since improvement, default 200.
A score boundary requests the level corresponding to the number of completed
windows, capped by `max_level` (default 4).

| Level | Cumulative effects and defaults |
| --- | --- |
| L0 | Base synthesis length 120 frames, capped at 600. Selection uses configured weights and temperature. |
| L1 | Multiply the base length by 1.5, truncate to whole frames and apply the length cap. |
| L2 | Multiply softmax selection temperature by 1.75. UCB keeps its configured exploration coefficient. |
| L3 | Set the hot macro override weight to 0.5. Add `1.0 × novelty` at or below the 0.5 quantile of selectable depths. |
| L4 | Multiply feature-map radius by 2.0, increment the map version, reload with scorer re-bin, and reset the selection-side cell mirror. The version survives improvement resets. |

Default priority sums normalized score and 0.5 times cell novelty, then
subtracts 0.3 times the logarithmic visit term and 0.1 times the logarithmic
depth term. Default softmax temperature is 1.0, UCB exploration coefficient
is 1.4, and staged exploration uses a 0.05 regression probability. L3 bonus
and any loop penalty apply to the combined priority with those same visits
and cell counts. Dispatch records the current intent hints, which survive
resume.

The [loop signal](plateau-loop-signal.md) confirms observed cyclic closure
after at least three eligible member batches and 16 return slots. It adds a
member penalty from 0.25 to 1.0 and can spend one early level increase in an
improvement epoch. L0-only disables both effects and suppresses the threshold event. An early step can enter L3.
L4 and its re-bin require a genuine score window. The evidence note gives the
graph, probe and checkpoint limits and examples of confirmation and discovery.

After `batch-completed`, the runner emits `best-score-improved` for a genuine
improvement and `stall-detected` for each new score window, even if the level
already reflects that window. It then emits `loop-stall-detected` when the
confirmation threshold is crossed with an active ladder, or `loop-signal-unavailable` on a first
unavailability transition, followed by one `escalation-changed` if the level
changed. Checkpoint-time unavailability precedes the checkpoint event.
