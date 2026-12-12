A viable alternative is a **versioned envelope containing the existing analysis types**, with supplementary DAG metadata joined by node and job IDs. It avoids mirror types for every analysis structure, but makes those Rust types part of the interchange contract.

This is a proposal only. No workflow, verification, edits, or panel invocations were performed.

### Ownership and boundary

`orch-server::loop_analysis` continues to own `GraphInput`, `GraphNode`, `GraphObservation`, `ScanCoverage`, `LoopReport`, and their nested types. Add explicit serialization contracts to those types. `analyze()` remains the sole owner of graph analysis.

A proposed `orch-server::graph_interchange` module owns:

- Versioned graph and report envelopes.
- Supplementary metadata types and joins.
- Canonical serialization and checked deserialization.
- A validated-input wrapper whose constructor performs all checks before calling `analyze()`.

The proposed `orch-graph` crate owns argument parsing, file handling, and source selection. It contains no independent graph interpretation.

The graph envelope has these fields, in order:

```text
schema_version
kind
source
analysis
node_details
tree_details
job_details
selection_log
```

`schema_version` is `1`; `kind` is `"exploration_dag"`. `analysis` is the serialized existing `GraphInput`. Do not embed a cached report: it would introduce a second authority that could become stale.

The report envelope contains `schema_version`, `kind`, `source`, and `report`; `report` is the existing `LoopReport`, serialized directly.

### Facts and supplementary metadata

Analysis facts have exactly one owner:

- Node identity, parent, canonical hash, status, and expansion count live in `analysis.nodes`.
- Duplicate occurrence identity, parent, target, hash, and unresolved history live in `analysis.observations`.
- Analysis consumes only these facts and coverage.

Supplementary records contain no second copy of those facts:

- `node_details`: node ID, depth, snapshot reference, DHILOG segment reference, generic attrs.
- `tree_details`: child node ID and nullable originating job key.
- `job_details`: `(batch_seq, job_idx)`, parent node ID, nullable retained child ID, nullable action/choice label, and recorded slot outcome.
- `selection_log`: `null` when unavailable; an array only when an actual source exists. An empty array means a known empty log.

Tree edges derive from node parents; duplicate back-edges derive from observations. A resolved duplicate may point to any validated matching node: the interchange must not impose an ancestor-only restriction.

Jobs include retained and other recorded slots, not merely duplicate observations. Otherwise the interchange would lose labels and provenance for tree edges. The adapter reads existing transition decisions and seals inside `orch-server`; it does not expose `TransitionBatchV2` as the public wire contract.

Absent labels and provenance remain `null`. They are never reconstructed from vector position or invented from hashes.

### Field encoding and ordering

Use UTF-8 compact JSON, one trailing LF, fixed struct-field order, recursively sorted object keys, and no insignificant whitespace. Reject duplicate object keys and unknown structural fields. Arbitrary keys are allowed only inside the documented attrs object.

Hashes are exactly 64 lowercase hexadecimal characters. Integers use JSON integer tokens, never floating-point intermediates. Options serialize explicitly as `null`. Enum spellings are explicitly assigned and pinned under version 1.

The brief does not establish the concrete wire representations of `NodeId`, snapshot references, or input-log identifiers. One exact, lossless alternative avoids guessing their internal types:

- Encode each as a string containing its canonical compact existing Serde JSON representation.
- On import, parse the string into the existing domain type and require byte-identical canonical re-encoding.
- Treat these strings as opaque identifiers externally.

This codec is mechanically specified, but less convenient for consumers than a purpose-designed identifier representation. Its usefulness must be assessed explicitly, not hidden behind “Serde handles it.”

Order nodes and node metadata by domain node-ID order; observations and job metadata by numeric `(batch_seq, job_idx)`; tree metadata by child ID. Preserve authored order only for actual ordered selection-log records. Reject duplicate keys before collecting into maps.

Report serialization preserves the analyzer’s established ordering. Golden tests pin vertices, SCC members, components, witnesses, diagnostics, enum encoding, and counts. Do not independently choose new witnesses in the serializer.

### Validation before analysis

Checked deserialization must reject:

- Unknown versions or kinds; malformed hashes, identifiers, integers, and enums.
- Duplicate node IDs or observation keys.
- Missing parents or matched targets, parent cycles, inconsistent depths, and matched-target hash mismatches.
- Metadata joins to nonexistent nodes or jobs.
- Conflicting parent, retained-child, observation, or label provenance.
- Inconsistent coverage counts and bounds.
- Source-inappropriate fields.

Extract and reuse the loader’s applicable invariants rather than maintaining a separate approximation. Preserve additional scope checks at store loading. `analyze()` must never receive unchecked external input, given its indexing assumptions.

For store exports, require one node-details record per analysis node. For traces, the same record exists, but snapshot and DHILOG references are `null`. Generic attrs hold frame ranges.

Coverage needs an honest domain change regardless of serialization strategy. Existing checkpoint fields cannot truthfully describe a frame trace. Proposed coverage ownership is:

```text
ScanCoverage::Store { existing store coverage fields }
ScanCoverage::Trace {
    frames_read,
    visits,
    scan_complete,
    boundary: "end_of_trace"
}
```

These are proposed variants, not existing symbols. `analyze()` derives completeness through one coverage method. A complete trace scan establishes recorded closure only. The report envelope carries the end-of-trace qualification alongside unchanged analyzer-produced candidates; CLI output must not claim proven attractors.

### Import and export behavior

Store export supports the actual persisted simulation journal through `PersistentServices::reload_readonly`, using explicit experiment ID and configuration hash. The operator must quiesce writers throughout reconstruction and extraction. Document this source limitation; do not claim a production SnapshotStore transport exists.

`import-trace` strictly validates required row fields, digest encodings, and contiguous increasing frame numbers. It defaults to `proj_hash`.

Each row becomes a visit whose parent is the previous visit. With `--collapse-runs`, consecutive equal selected hashes become one visit with an inclusive frame range. Returning after a different hash remains a separate visit. Duplicate observations are empty: repeated hashes already merge analyzer vertices. Trace visits must not be marked as experimentally exhausted; the exact existing `NodeStatus` choice requires source verification before execution.

The RW exporter remains independently owned by `refwork-verify`:

- Preserve the fixed CLI and stdout contract.
- Frame `0` is the state after the first replayed frame.
- Omitted `--frames` and explicit `--frames 0` use padlog length, matching `double_run`; longer runs repeat the final pad.
- Reproduce canonical hashing using authored stable-feature order, exact layout encoding, and raw bytes before validity or discretization.
- Decode scalar features correctly; reject invalid BCD and unavailable or out-of-range reads.
- Reject bytes-feature maps for this first exporter, explicitly, rather than emitting raw arrays or lossy XOR values.
- Emit invalid guarded scalar values as `null`; do not apply discretization to the decoded vector.
- Define `feat_digest` as BLAKE3 over a fixed domain separator plus canonical JSON of the emitted stable and volatile objects; define `wram_digest` as BLAKE3 over full WRAM.
- Use the existing framebuffer-inclusive frame hash and chain update internally for summary parity.
- Identify the projection by canonical algorithm version plus stable-layout digest.

Reject parser-reported validation errors. Errors must not echo cartridge paths or feature offsets. Synthetic fixtures only.

### Two-PR execution gates

**PR 1 — reference-workload exporter**, on the requested fresh branch. Its acceptance gate proves scalar decoding, guard behavior, canonical equivalence against the stated scorer revision, layout ordering, invalid-map rejection, repeated byte-identical exports, summary cardinality, and `double_run.chain_a` parity. No third repository modification is assumed.

Run the supplied CI-equivalent commands on both architectures with the required sibling checkouts:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p xtask -- deny
cargo build --workspace --locked
cargo test --workspace --locked
cargo run --locked -p refwork-featuremap -- validate feature-maps/demo-game.yaml --scoring scoring/demo-game.yaml
cargo run --locked -p refwork-featuremap -- schema > /tmp/feature-map.schema.json
diff -u schema/feature-map.schema.json /tmp/feature-map.schema.json
cargo test --release --locked -p xtask --test determinism -- --include-ignored
cargo test --release --locked -p xtask --test zero_alloc
cargo run --locked --release -p xtask -- hash-chain --frames 10000
```

Compare the extracted cross-architecture chains exactly as existing CI does.

**PR 2 — EO interchange, CLI, and import**, on the requested fresh branch. Gate it on frozen encoding goldens, malformed-input rejection without panic, rich provenance preservation, read-only journal behavior, byte-identical exports, and exact corridor `LoopReport` equality before and after interchange. Trace fixtures cover empty input, repeated runs, returns, and boundary qualification. Integration uses synthetic PR 1 rows.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test -p orch-core core_validation
cargo test --workspace --all-features
cargo test -p orch-server --test seed_gate
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
```

Run on both existing architecture lanes. No workflow edits are assumed.

### Recommendation

This alternative is viable and avoids analysis mirror structs. It does **not** eliminate versioned schema ownership: explicit encodings, metadata joins, validated construction, trace coverage, and golden contracts remain necessary.

Its extra coupling is substantial: internal analysis changes become wire changes, while opaque Serde-derived identifiers burden external consumers. I therefore favor the versioned DTO boundary over adopting this alternative wholesale. The useful convergence is narrower: keep one authoritative graph representation, reuse existing report types where their encoding can be explicitly pinned, and never maintain both stored analysis facts and a cached report.

The supplied material does not include the earlier proposal, so I cannot honestly claim this preserves its exact recommendation. Identifier/status verification and canonical differential evidence remain execution gates; none requires inventing a product decision for Matt.
