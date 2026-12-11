# Plateau loop signal

The orchestrator uses repeated returns to an observed closed cycle to bias parent
selection and, at most once per score-improvement epoch, advance the
[plateau ladder](plateau-ladder.md) early. Fresh and replayed completions share
the same post-seal path.

## Evidence and closure

Each vertex represents a canonical state hash. Each retained child, including
an exhausted prune or an adopted child, adds a parent-to-child arc. A resolved
duplicate adds an arc to the verified target hash. Repeated arcs occupy one
graph entry. Novelty means a canonical hash was absent before the batch.
Discarded regressions and prune drops add no graph evidence.

The online consumer reads the first seal, which covers every expected slot.
A qualifying batch is nonempty and consists entirely of verified returns
inside one terminal cyclic component. A live retained child can contribute a
return if its hash was already admitted. Missing, abandoned or uncaptured
slots, unresolved duplicates, and retained guest hangs withhold confirmation
for that batch. Later ledger matches can improve the [offline
report](loop-detection.md). The first seal stays immutable.

A bounded forward traversal from the expanded parent finds everything reachable
in the measured graph. A reverse walk requires every reached hash to return to
that parent. A singleton requires a self-edge. These checks establish a
terminal strongly connected component in the observed graph. Canonical hashes
can alias concrete states, and unattempted inputs or historical prune policy can
hide exits.

## Confirmation and actuation

Confirmation requires three qualifying member-parent batches and at least
16 verified return slots across that streak. One batch with 16 slots still
needs two further qualifying batches. With one slot per batch, the streak needs
16 batches and enough visit and exhaustion headroom to remain selectable.
The default eight-batch all-duplicate limit evicts a K=1 self-loop first. An unrelated expansion preserves a still-selectable provisional
component and a confirmed component. A conflicting member observation clears
the corresponding component, and a changed eligible member set starts a fresh
streak. An unselectable provisional component is released. A score improvement,
invalid observation, or raw scored goal clears both components.

At confirmation the batch penalty count starts at three and increases through
six on later qualifying member observations. Every selectable row with a
confirmed member hash loses `0.25 × (count − 2)` priority after the existing L3
depth bonus. The bias ranges from 0.25 to 1.0. Softmax uses the adjusted score
before temperature, staged selection retains its stage rules, and UCB still
uses real visits for its exploration bonus. Each completed batch adds one core
visit to its parent. Each resolved duplicate whose target differs from its
parent adds a core visit to its target. The store also records self-route
touches. Ordinary exhaustion still defaults to 64 visits or eight consecutive
all-duplicate batches. A default K=16 batch routed to the opposite member
adds one visit to the parent, sixteen to the opposite member, and one
all-duplicate expansion to the parent's streak. Three such qualifying
batches supply 48 return slots. A singleton self-loop adds one core visit per
batch, so three batches can confirm with three visits and three
all-duplicate expansions.

The ordinary score observation runs first. A new threshold may advance the
ladder by one when the score observation did not change the level, a confirmed
member remains selectable, and the improvement epoch has its step available.
The early ceiling is the lesser of L3 and the configured maximum. Only a score
improvement renews a spent step. Setting `plateau.ladder.max_level` to zero suppresses the bias, step, and
threshold event.

For example, admit A→B, then observe six returns from B→A, six from A→B and
six from B→A. The component confirms on the third observation. With an
observed A→C exit from which C cannot return, the reachable set fails the
reverse walk. A flat stream of distinct new hashes keeps adding arcs and can
trigger ordinary score windows without loop confirmation.

## Limits and recovery

| Local limit | Value |
| --- | ---: |
| Canonical hashes | 32,768 |
| Distinct directed arcs | 131,072 |
| Sparse applied sequences above the contiguous prefix | 256 |
| Hashes reached in a probe | 1,024 |
| Arcs inspected in a probe | 8,192 |
| Encoded loop checkpoint section | 2 MiB |
| Combined checkpoint metadata | 16 MiB |

Exact fits are admitted. Probe overflow withholds evidence for a batch.
Graph or coverage overflow releases loop evidence for the remainder of the
experiment and leaves ordinary score-based plateau available. A run can reach
the canonical graph cap well before the default one-million-node budget.

V2 transition metadata freezes the first-seal projection. Deterministic mode
also stages slot decisions before child and visit writes so replay can use the
same dispositions, IDs and score inputs. V2 checkpoints encode a length-delimited postcard loop section. It contains a
sorted hash table, sorted arcs and component members indexed into the table,
confirmation counters, the spent bit, and separate sequence coverage
(a contiguous applied prefix and any sparse applications above it).
Deterministic recovery derives the same logical loop state for the same
batches. Fast mode admits completed batches in commit order, so results can
differ when completion order changes. A routine Fast checkpoint remains active
with holes while work is in flight. If recovery has lost an unapplied sequence,
it drops the adjustment for the rest of the experiment before replaying later
evidence. Existing V1 runs require a fresh experiment.


On a threshold crossing the runner emits `loop-stall-detected` with
`experiment_id`, `batch_seq`, `parent_node_id`, `scc_states` and
`consecutive_returns`. That field counts qualifying member batches. A
value of three can represent 16 or more verified return slots across
those batches.

`loop-signal-unavailable` carries `experiment_id`, `batch_seq` and `reason` for
the first latch. The graph limits use `vertex_cap` and `arc_cap`, and the
out-of-order sequence limit uses `sparse_cap`. `future_endpoint` indicates
a verified endpoint outside the admitted graph and current retained
children. `resume_gap` indicates lost sequence coverage. `terminal_partial`
indicates a failed checkpoint whose bound extends past the applied graph.
`checkpoint_bytes` means the combined checkpoint exceeded the metadata
value limit and the runner tried again with compact loop state.
Events can repeat across attempts before a successful checkpoint. Use
experiment ID, event type and batch sequence to deduplicate repeated delivery
for the same batch. In Fast mode, changed completion order can produce a
threshold on a different batch.


Run the fake-backed signal checks with
`cargo +1.95.0 test -p orch-server --test plateau_loop_signal`. The
[execution handoff](../.agents/plans/plateau-loop-signal/04-execution-handoff.md#parity-and-determinism)
gives the base parity commands and the comparator's negative controls.
