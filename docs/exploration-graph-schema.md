# Exploration graph v1

This is an analysis interchange, not a storage backup. All examples and goldens
under crates/orch-server/tests/fixtures/graph-v1 are synthetic.

~~~sh
orch-graph export --state-dir <dir> --experiment <id> --config-hash <hex64> --out <graph.json> [--end-batch-exclusive <u64>]
orch-graph analyze <graph.json> [--out <report.json>]
orch-graph import-trace --rows <rows.jsonl> --out <graph.json> [--hash proj_hash|feat_digest|wram_digest] [--collapse-runs]
~~~

Export reads the persisted **simulation journal**. Stop/quiesce it throughout
the read. Read-only reconstruction neither repairs torn tails nor reclaims
sessions nor appends records; export rejects a torn tail. The generic
export_graph library accepts SnapshotStoreClient implementations, including
the in-memory store. A production snapshot-store transport is not provided.

The concrete simulation uses the fake grid-state hash domain
orch-fakes/grid-state/v1. Store exports preserve their producing scorer's
identity unchanged; they do not certify the platform canonical projection.
Recorded workload rows use the frame-export command and import-trace.

## Graph document

Compact UTF-8 JSON ends in one LF. Top-level fields have this order:

| Field | Contract |
| --- | --- |
| schema | exploration-graph |
| schema_version | 1; unknown versions are rejected before payload decoding |
| source | Store or trace provenance, described below |
| coverage | Checkpoint-bounded scan facts |
| nodes | Nodes sorted by numeric ID |
| edges | Tree edges by child ID, then duplicates by batch/job |
| selection_log | Null if unavailable; [] if known empty |

Every digest/reference is exactly 64 lowercase hex digits. Integer fields use
exact JSON integer tokens, never floats. Duplicate object keys (including
escaped aliases and nested attrs) and unknown structural fields are rejected.
Attrs are the extension surface: recursively sorted objects with null,
bool, signed/unsigned integers, strings, arrays and objects, with no floats.
Canonical ordering does not depend on serde_json map feature configuration.
Readers can accept unordered arrays and canonicalize after checking uniqueness.

Store source is {kind:"store",experiment_id,config_hash}. Trace source is
{kind:"trace",hash_basis,collapse_runs,scan_complete,frames_read,visit_count,
final_node}; final_node is nullable. Hash basis is one of the three CLI strings.
No path or timestamp is included.

Nodes have id, nullable parent, depth, state_hash, nullable snapshot_ref,
nullable input_log_ref, status, expand_count, attrs. Status is frontier,
expanded, pruned or goal. Input-log refs are opaque stored DHILOG content
references; segment offsets are not invented. A store exports actual snapshot
and log refs. Its attrs explicitly include frame_counter and cell_key as
integers, goal as bool, and prune_reason as string when present. Root config,
opaque attr bytes and decoded feature dictionaries are omitted.

Edges have kind (tree or duplicate), from, nullable to, state_hash, nullable
label, nullable paired batch_seq/job_idx, saw_unresolved. Tree targets are
required and saw_unresolved is false. Exactly one tree edge agrees with each
nonroot parent. Tree hash equals target hash. Duplicate provenance is required;
its key is unique. A duplicate target can be any matching node, including a
different branch. A null target requires saw_unresolved and records evidence,
not a traversal arc. Both currently unresolved and ever-unresolved facts survive.

Labels are {kind:"burst",value:<hex64>} or {kind:"choice",value:<string>}.
Store labels use actual burst IDs. Available batch/job origins are verified
against parent, hash and burst; unavailable origins remain null. Conflicting
origins fail export, while the older load_graph API retains its existing
analyzer-only acceptance contract. The shared scan retains compact provenance,
not complete decoded transition batches. Staged and sealed facts are folded
once per batch.

Selection records have seq, node_id, nullable label and attrs. Sequence numbers
are unique and output is sorted by seq. Referenced nodes must exist. The store
has no durable authoritative selection producer, so its selection_log is null.

Coverage contains checkpoint_status, checkpoint_end_exclusive,
end_batch_exclusive, missing_batches, unsealed_batches, sealed_batch_count,
node_row_count, unknown_tail. Checkpoint statuses are pending, running, paused,
stopped, goal_reached, budget_exhausted, failed. Batch lists are ascending,
unique, disjoint and below the end bound. The sum of sealed count and the two
list lengths equals that bound. End cannot precede the checkpoint bound.
No observation references a missing batch. A batch/job provenance key belongs
to at most one edge across tree and duplicate records. Store unknown_tail remains true
because the checkpoint does not independently establish an end to all recorded
batches. Possible-input coverage is separate: budgets, pruning and untried
actions can hide exits even when all recorded batches were scanned.

Checked conversion requires unique IDs, root 0 at depth 0, parent existence
and checked depth increments. These strictly decreasing parent depths rule out
tree cycles in linear/log-linear time. Duplicate/hash-quotient cycles are valid.
Endpoint, target-hash, provenance, tree-equivalence, counts and source invariants
are validated before the existing analyzer is called. No second SCC algorithm
is implemented.

## Trace visits and completeness

Rows must have exactly frame, proj_hash, feat_digest, wram_digest, stable,
volatile. All three hashes are validated even when unused. Frame numbering
starts at zero without gaps, duplicates or reordering. Feature maps must have
disjoint names and integer/null/blake3:<hex64> values. Duplicate keys fail before
map insertion. Whitespace-only rows and truncated JSON fail with a line number;
empty input and a final valid row without LF are accepted. Decoded maps are
validated and discarded, never copied into graph attrs.

Each retained visit gets consecutive id/depth, parent previous visit, null
refs, frontier status and zero expand_count. Those are path placeholders, not
evidence of alternate-input exploration. Attrs frame_start/frame_end are
inclusive, with frame_count equal to their checked inclusive length. Ranges
partition all input frames contiguously. Without collapse, each visit is one
frame. With collapse, each maximal equal-hash run is one visit, adjacent visits
must differ and a later return still gets a new ID. No duplicate edges are added.

Trace coverage has checkpoint_status stopped, both bounds zero, empty batch
lists, zero sealed count, node_row_count equal to visit count and unknown_tail
false. Stopped is a synthetic, not-applicable placeholder required by the
existing analyzer type; it asserts no real experiment checkpoint. Source
scan_complete=true means the entire file was read. It does not establish
possible-input coverage. Empty traces have no nodes/edges, zero counts and null
final_node; this is the single-root exception. Nonempty final_node is the last
visit. Counts, chain, ranges, collapse rules and coverage are rechecked when
reading graph files, not trusted as editable metadata.

The importer cannot authenticate which row column produced a supplied graph
hash, nor recover the canonical projection/layout ID. Retain the original
rows and separately emitted frame-export summary, bound by external file
digests and row counts. Cross-trace canonical comparisons require matching
summary projection IDs.

## Reports and finite recordings

Analyze emits schema_version=1, source, vertices, cyclic_sccs, terminal_sccs,
attractor_candidates, unresolved_diagnostics, counts, coverage, interpretation.
Every LoopReport fact survives: vertex nodes with status/expand_count, SCC
members, witness hops and tree/duplicate evidence, unresolved history flags,
all five observation counts and raw scan coverage. Components add
observed_trace_boundary, true only if they contain the final recorded hash.

Interpretation has closure_basis=recorded_transitions, scan_complete derived
from coverage, possible_input_coverage=not_established, nullable trace_boundary
{final_node,state_hash}, termination_reason=end_of_trace for traces (null for
stores), and collapse_runs=true/false for traces (null for stores).

A linear A,B,C trace has a trivial terminal component at C and no candidate.
Every nonempty single walk has exactly one terminal component containing its
final hash. A,B,A has a cyclic terminal candidate qualified by the recording
boundary; it is not a proven sink. Without collapsing, A,A records a self-loop
that can simply mean staying. Collapsing A,A gives one visit and no cycle.
A,A,B,B,A collapsed witnesses departure and return. A,B,A,C has a cyclic A/B
component with a recorded exit, so A/B is not an attractor candidate.

Use cyclic_sccs for recorded cycle evidence. Boundary candidates describe
where recording stopped. Complete trace scan flags remain complete; do not
use unknown_tail to imply unknown actions. Store closure remains qualified
by its unchanged coverage facts and possible-input caveats.

## Publication and errors

Export/import write --out and keep stdout empty. Analyze prints one JSON line,
or writes --out with empty stdout. Validation precedes temporary creation.
Outputs aliasing inputs, source descendants, symlinked source parents and
hard-linked source artifacts are rejected. Adjacent exclusive staging files
use adjacent private staging directories, are flushed/synced before atomic rename
and are removed on ordinary failure; old
outputs survive prepublication errors. Usage/schema/input errors exit 2;
store/runtime/I/O errors exit 1. Diagnostics contain categories/locations,
not input paths or snippets.

Generic attribute values allow at most 120 nested value levels, including the
leaf, so accepted output remains readable within the JSON parser limit.
Inputs and the output parent directory must remain quiescent during each command.
