# Loop detection

Dec 10, 2026 amendment to Exploration Orchestrator ARCHITECTURE §4 and API §6.

## Commit Rules

Pruning takes precedence over duplicate discard. The runner keeps its existing
visit and cell-mirror bookkeeping, scorer archive updates, and single-parent
tree. Kept children and children retained by the exhausted prune policy get
parent-child edges from their stored node rows. A prune-drop, regression, or
job without a capture adds no edge.

A duplicate discard also records an observation from the expanded parent to
the existing node with the same canonical child hash. Each occurrence has the
key `(experiment_id, batch_seq, job_idx)`, using the dispatch sequence and
original job slot. A duplicate with no verified route records the child hash
and an unresolved diagnostic. It contributes no traversal arc until replay
actually matches it to a stored node. The first verified endpoint remains
authoritative and a later match preserves the earlier unresolved diagnostic.

## Events and Storage

The `duplicate-transition` event carries these payload fields.

| Field | Payload type | Meaning |
| --- | --- | --- |
| `experiment_id` | Text | Durable experiment identity |
| `parent_node_id` | Decimal text | Node from which the burst was run |
| `matched_node_id` | Decimal text, optional | Verified target node, omitted for an unresolved projection |
| `state_hash` | Text | Canonical child hash as 64 lowercase hexadecimal digits |
| `batch_seq` | Unsigned integer | Dispatch sequence |
| `job_idx` | Unsigned integer | Original job slot |

The envelope's run and producer IDs attribute an emission to its session.
The logical timestamp follows the expansion counter. Replay can emit an
occurrence again, including both the unresolved and resolved projections for
the same key. Deduplicate by the occurrence key, retain the sole resolved
endpoint, and OR the presence of unresolved projections. Conflicting resolved
endpoints indicate corrupt projections. Merge order has no effect.

The event emitter has a bounded buffer and may drop events. Legacy node events
carry only part of the state information. Offline analysis reads snapshot-store
node rows and the orchestrator's transition metadata. Per-batch records and
the experiment's format marker survive WAL truncation. A seal means one
incarnation finished duplicate capture for that batch. Replay can append
observations to an already sealed batch.

## Report Contract

`load_graph` takes a quiesced store, the experiment ID, the effective config
hash, and an optional exclusive batch bound. It reads all current node rows and
scans duplicate batches from zero to the checkpoint bound by default. A larger
explicit bound includes a known post-checkpoint tail. Missing keys and present
unsealed records are reported separately, and either can precede other
records included in the scan. The report retains an unknown-tail indicator
because the store provides no independent complete-run bound.

`analyze` groups node rows by canonical hash and combines tree arcs with
resolved duplicate arcs. A cyclic strongly connected component (SCC) has
multiple mutually reachable hashes or a singleton with a self-edge. A
terminal SCC has no recorded arc to another component. A terminal cyclic SCC
is an observed attractor candidate. Currently unresolved departures flag
their components separately from scan coverage. A cycle witness is a closed
directed walk with evidence for every hop, preferring the smallest tree edge
by node IDs and then the smallest duplicate occurrence key.

The report counts unique job keys, resolved keys, currently unresolved keys,
and keys that were ever unresolved. A key that gains a match still counts as
ever unresolved. Traversal arcs are counted separately because several job
keys, or a tree edge and a duplicate observation, can share an arc.

In the fake-backed ancestor fixture, the runner keeps B from A and later
records B→A. Once the runner has stopped, inspect the shared fake store with
the experiment ID and effective config hash saved before starting it.

```rust
use orch_server::loop_analysis::{analyze, load_graph};

let store = world.store.service();
let store = store.lock().await;
let input = load_graph(&*store, &experiment_id, &config_hash, None)?;
let report = analyze(&input);
println!("{report:#?}");
```

The `ancestor_return_reports_a_two_state_cycle` test asserts two sealed
batches, one resolved duplicate, and two distinct arcs. It checks both members,
their node IDs, and the provenance of A→B and B→A before printing the report.

```sh
cargo test -p orch-server --test loop_detection -- --nocapture
```

Closure describes recorded transitions. Unexplored inputs, budget limits and
prune policy can hide exits. The canonical hash ignores volatile fields and
can group states that differ in gameplay.

## Rollout

Use fresh runs. V1 transition markers, rows and checkpoints require a fresh
experiment for this release. The [online plateau signal](plateau-loop-signal.md)
reads the immutable first-seal slot projection and verified tree identities.
A match added after first seal continues to enrich the offline occurrence
ledger without changing that projection. The event and offline report
contracts still use the enriched ledger. This release uses the existing shared
proto dependency. Observatory UI, M6 infrastructure and private trace
analysis remain deferred.

The offline commands and versioned interchange are documented in
[Exploration graph v1](exploration-graph-schema.md). Use orch-graph export for
a quiesced simulation journal, import-trace for frame-export rows, and analyze
for JSON reports. Trace reports explicitly distinguish complete file scanning
from possible-input coverage and qualify terminal candidates at the recording
boundary. Collapsing equal runs distinguishes departure/return from staying.
