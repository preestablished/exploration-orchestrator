# Proposal: trace-loop-analysis (Opus seat)

## Central idea

Use one canonical identity end to end: the state-scorer `canonical_hash`. It is computed in reference-workload from raw stable-feature bytes, and the analyzer never sees game data.

- **reference-workload (RW)** gets a frame-export path that reuses the existing double-run replay loop. This makes `chain_hash` equal `chain_a` by construction. It reimplements the scorer's stable-layout and canonical hash with no cross-repo dependency, and pins that reimplementation to the scorer with committed differential golden vectors.
- **exploration-orchestrator (EO)** gets a versioned, validated `exploration-graph` JSON document. This document is the only way external data reaches `analyze()`. It is produced either from a quiesced store, through the same scan that `load_graph` uses, or from RW rows through `import-trace`.

## Ownership

| Deliverable | Repo / bean | PR |
|---|---|---|
| Replay refactor, canonical projection, exact decoder, `frame-export` | RW / reference-workload-muj9 | PR A |
| Graph schema, validation, store export, report DTO, `import-trace`, `orch-graph` bin | EO / exploration-orchestrator-d6ap | PR B |
| Over-merge metric script | Neither repo; operator scratch. Spec lives only in `.agents/plans/trace-loop-analysis/overmerge.md`. ekb2 stays blocked. | none |

The PRs have no build-time dependency on each other. EO tests use a synthetic rows fixture. The cross-repo smoke is a manual acceptance step.

---

## PR A — reference-workload

### Change points (existing)

- `crates/refwork-verify/src/double_run.rs:64-114` (`run_one_leg`). Extract the power-on and per-frame loop into a new `replay` module. `run_one_leg` becomes a thin caller that keeps `hash_perturb` local. There is no behavior change, and the existing double-run and determinism tests are the guard.
- `crates/refwork-verify/src/decode.rs`. Leave `read_feature_value` and `is_valid` untouched for `map_check`. Add a module doc note that they are unsuitable for export: packed BCD, U16be-style sign handling, Bytes XOR-fold and silent zero-fill.
- The refwork-verify CLI entrypoint, which registers the existing `double-run` and `map-check` subcommands. **Evidence gap:** the exact file (probably `src/main.rs`) and the arg-parsing style were not shown. Add `frame-export` there, following the existing style.
- `crates/refwork-verify/Cargo.toml`. Add `blake3` and `serde_json` only if they are not already direct deps. **Gap:** the direct dep list was not shown. Both are likely already in the lockfile through `refwork-hash` and `refwork-featuremap`. Any lockfile change must be committed because CI uses `--locked`.

### New symbols and files

**`crates/refwork-verify/src/replay.rs`**

```rust
pub struct Replay { core: Core, fb: Box<[u8; FB_BYTES]>, chain: [u8; 32], frame: u64 }
pub struct FrameView<'a> { pub frame: u64, pub wram: &'a [u8; 0x20000], pub chain: [u8; 32] }
impl Replay {
    pub fn power_on(rom: &[u8]) -> Result<Self, ReplayError>;
    // run_one_frame, fault check, blit, frame_hash, chain_update
    pub fn step(&mut self, pad: u16, perturb: u8) -> Result<FrameView<'_>, ReplayError>;
}
pub fn pad_for(script: &PadLog, f: u64) -> u16;      // hold-last-pad, as double_run does
pub fn resolve_total(script: &PadLog, frames: Option<u64>) -> u64; // None|Some(0) => padlog len
```

**`--frames` semantics.** These match `double_run`, not `map_check`:

- Absent or `0` means the padlog length.
- `n` greater than the length holds the last pad.
- Frame numbers are 0-based. Row `f` reflects state after `run_one_frame(pad[f])`, the same point where `per_frame[f]` is chained.
- An empty padlog gives zero rows and a `chain_hash` of 64 zeros. This matches `unwrap_or(&[0;32])` at `double_run.rs:142`.

**`crates/refwork-verify/src/projection.rs`** reproduces `scorer-features/compile.rs:619-646` and `scorer-novelty/hash.rs:22-31`:

```rust
pub const PROJECTION_ID: &str = "state-scorer.canonical.v1";
pub struct CanonicalProjection { layout_hash: [u8;32], stable: Vec<FieldSlice> }
pub struct FieldSlice { name: String, offset: usize, width: usize, kind: ExactType }
impl CanonicalProjection {
    pub fn compile(map: &FeatureMap) -> Result<Self, ProjectionError>;
    pub fn hash(&self, wram: &[u8; 0x20000]) -> [u8; 32];
}
```

- The layout hash is `"determinism.state-scorer.stable-layout.v1"`, then the regions in map order as (u32-LE length + name, size LE), then each stable feature as (len+name, len+region, region_offset LE, len+type-name, width LE for bytes).
- The canonical hash is `"determinism.state-scorer.canonical.v1"`, then the layout hash, then the raw stable bytes in map order.
- Discretization and `valid_when` are not inputs. This follows `hash.rs:11-14`.

**Evidence gaps.** These must be resolved against scorer revision `64b9084` at implementation time:

- the integer width of `r.size`, `region_offset` and the bytes `width`
- the exact strings returned by `FieldType::name()`
- the scorer's region-offset semantics

The differential goldens settle all three.

**Fail-closed checks in `compile`:**

- Any feature whose region is not `wram` is rejected, stable or volatile, because the emulator exposes only WRAM.
- `offset + width` must fit both the declared region size and 0x20000.
- Missing `width` on a `bytes` feature is rejected.

**`crates/refwork-verify/src/exact_decode.rs`** mirrors `scorer-features/decode.rs:43-88`:

```rust
pub enum ExactValue { UInt(u64), Int(i64), Flags(u64), BytesDigest([u8;32]) }
pub fn decode_exact(f: &FieldSlice, wram: &[u8;0x20000]) -> Result<ExactValue, DecodeFault>;
pub fn valid_exact(map: &FeatureMap, f: &Feature, values: &[ExactValue]) -> Result<bool, DecodeFault>;
```

- Typing is correct: BE unsigned types are not sign-extended, and BCD is decoded to a decimal value using the scorer's digit-pair order.
- An invalid BCD nibble produces `DecodeFault`. This mirrors the scorer, which rejects such a state.
- Bytes features become `BytesDigest = blake3("refwork.frame-export.bytes.v1" ‖ bytes)`. Raw bytes are never emitted and never XOR-folded.
- For `valid_when`, a guard pointing at a missing or `bytes` guard feature is a compile-time error. Comparisons widen to i128.

**Gap:** the scorer's `compute_validity` handles a "full predicate grammar", and its semantics for nested guards on invalid features were not shown. The RW leaf grammar evaluates on raw decoded values. Test this against a scorer vector.

**`crates/refwork-verify/src/frame_export.rs`**

```rust
pub struct FrameExportArgs { rom: PathBuf, map: PathBuf, padlog: PathBuf, out: PathBuf, frames: Option<u64> }
pub struct ExportSummary { schema_version: u32 /*1*/, frames: u64, chain_hash: String, projection: &'static str }
pub fn frame_export(args: &FrameExportArgs) -> Result<ExportSummary, ExportError>;
```

**Flow:**

1. Read the map. Call `parse_feature_map` and reject it if `errors` is non-empty.
2. Compile the projection and decoder plan.
3. Load the cartridge and padlog.
4. Open `<out>.partial`.
5. For each frame, call `Replay::step(pad, 0)` and write one row.
6. Flush, fsync and rename to `<out>`.
7. Print the summary line to stdout.

**Row encoding** uses a hand-ordered `serde_json` serializer: fixed struct field order, and `stable` and `volatile` as maps in authored map order. Values are JSON integers. Bytes features are written as `"blake3:<hex>"`. An invalid feature is `null`.

- `feat_digest = blake3("refwork.frame-export.features.v1" ‖ for each feature in map order: u32len+name ‖ tag(0 null, 1 uint, 2 int, 3 flags, 4 bytes) ‖ 8-byte LE value or 32-byte digest)`.
- `wram_digest = blake3("refwork.frame-export.wram.v1" ‖ wram)`.

All hex is lowercase. There are no floats and no `HashMap`, so the code is safe under the `xtask deny` gate. **Gap:** whether `deny` scans refwork-verify.

### Errors and recovery

- Exit codes: `2` for usage errors and `1` for runtime errors.
- Every message is a short category only:
  - `cartridge unreadable`
  - `feature map invalid (N errors: <codes>)`
  - `unsupported region`
  - `bcd fault at frame F feature <name>`
  - `emulator fault at frame F`
- Messages never include the cartridge or map path, offsets, or `ValidationError` detail text. `std::io::Error` messages do not carry paths.
- On any error the `.partial` file is removed and nothing is printed to stdout. Rerunning is idempotent.

### Tests (new `crates/refwork-verify/tests/frame_export.rs`, plus unit tests)

All tests use `xtask::build_synth_rom` and a new synthetic map, `crates/refwork-verify/tests/fixtures/synth-export.yaml`, written against synth-ROM WRAM.

1. `chain_hash` equals `double_run(...).chain_a` for padlog length, for `--frames 0` and for `n > len`.
2. Two exports produce byte-identical rows and summary.
3. **Canonical goldens.** `projection.rs` vectors are synthetic maps and byte buffers whose expected layout and canonical hashes were produced by running scorer `canonical_hash` at `64b9084`. The scorer revision is recorded in a comment. The vectors cover every type, bytes widths, and multiple regions in the layout.
4. Exact-decode unit tests: BCD8 and BCD16le values, BCD fault, `u32be` large values not sign-extended, `i16be` negative values, bytes digest stable and non-raw.
5. Rejections: a map with validation errors, a non-wram region, an out-of-range offset, a missing bytes width.
6. Hygiene: stdout and rows contain no fixture path substring. Each row parses with exactly the six keys in order.
7. `valid_when` false gives `null`, and `proj_hash` is unchanged.

### Docs

Add a `frame-export` section to the existing refwork-verify docs, or `docs/frame-export.md`. Keep `feature-maps/demo-game.yaml` a placeholder.

---

## PR B — exploration-orchestrator

### Change points (existing)

- `crates/orch-server/src/loop_analysis.rs:185-286`. Split `load_graph` into a crate-private `scan_store(store, id, cfg_hash, end) -> ScannedStore` that holds the validated `NodeMeta` rows plus decoded `TransitionBatchV2` (decisions included) plus `ScanCoverage`. `load_graph` becomes `scan_store(..).to_graph_input()`. The invariants (scope, tree, dangling endpoints, hash mismatch) and errors are unchanged.
- `crates/orch-server/src/lib.rs`. Add `pub mod graph_schema; pub mod graph_export; pub mod report_json; pub mod trace_import;`.
- The workspace `Cargo.toml` members list gets `crates/orch-graph`.
- `docs/loop-detection.md:98-107`. Replace "private trace analysis remain deferred" with a pointer to the new CLI and the schema doc.

### New symbols and files

**`crates/orch-server/src/graph_schema.rs`**

```rust
pub const GRAPH_SCHEMA_VERSION: u32 = 1;
#[serde(deny_unknown_fields)]
pub struct ExplorationGraphV1 {
  pub schema: String,              // "exploration-graph"
  pub schema_version: u32,         // must == 1, checked before full deserialize
  pub source: GraphSource,         // {kind:"store"} | {kind:"trace", hash_field, collapse_runs, final_node}
  pub coverage: CoverageV1,        // ScanCoverage mirror
  pub nodes: Vec<NodeV1>,          // sorted by id
  pub edges: Vec<EdgeV1>,          // tree by child id, then duplicate by (batch_seq, job_idx)
  pub selection_log: Option<Vec<SelectionRecordV1>>, // store export: null (no durable source)
}
pub struct NodeV1 { id: u64, parent: Option<u64>, depth: u64, canonical_hash: Hex32,
  status: String, expand_count: u64, snapshot_ref: Option<String>,
  segment_ref: Option<String>, attrs: BTreeMap<String, AttrValue> }
pub enum AttrValue { U64(u64), I64(i64), Bool(bool), Str(String) }
pub struct EdgeV1 { kind: EdgeKind /*tree|duplicate*/, from: u64, to: Option<u64>,
  state_hash: Hex32, label: Option<EdgeLabel /*{kind:"burst"|"choice", value:String}*/>,
  batch_seq: Option<u64>, job_idx: Option<u32>, saw_unresolved: bool }
impl ExplorationGraphV1 {
  pub fn from_json(bytes: &[u8]) -> Result<Self, SchemaError>;
  pub fn to_canonical_json(&self) -> Vec<u8>;           // compact, field order fixed, trailing '\n'
  pub fn to_graph_input(&self) -> Result<GraphInput, SchemaError>;
}
```

**Field mapping:**

- `segment_ref` is the DHILOG `input_log_id`.
- An unresolved duplicate is `to: null`, which keeps it as an analysis fact.
- `to_graph_input` validates everything `analyze` assumes, which closes the panic path:
  - the version, sort order and unique IDs
  - exactly one root, parents that exist, and an acyclic tree
  - unique `(batch_seq, job_idx)`
  - existing duplicate endpoints
  - each matched node's hash equals the observation hash
  - a tree edge set equal to the node parents

**Attrs from the store:** `frame_counter`, `cell_key` (hex), `goal`. `decoded_features` and `prune_reason` are excluded, so the schema carries no workload-specific names.

**Gaps:**

- the string forms of `NodeStatus`, `SnapshotRef`, `InputLogId` and `BurstId`, and the `NodeId` constructor
- whether `StateHash` is `[u8;32]`

Each needs an explicit `to_string` or `parse` pair added beside the schema, not serde derives on core types.

**`crates/orch-server/src/graph_export.rs`.** `pub fn export_graph<S: SnapshotStoreClient>(store, id, cfg_hash, end) -> Result<ExplorationGraphV1, LoopAnalysisError>`. It labels duplicate edges with `decisions[job_idx].burst` when present, and labels tree edges with `created_by_burst` when present. Otherwise `label` is `null`.

**`crates/orch-server/src/report_json.rs`.** `pub struct LoopReportV1` is a DTO built from `LoopReport` plus `GraphSource`. It contains:

- `vertices`
- `cyclic_sccs` (with witness hops and evidence)
- `terminal_sccs`
- `attractor_candidates`
- `unresolved_diagnostics`
- `counts`
- `coverage`

For a trace source, every terminal SCC and attractor candidate containing `final_node`'s hash gets `closure_basis: "end_of_trace"`. Store sources use `"recorded_transitions"` with the existing `coverage_incomplete`. In a single-path graph, the only terminal SCC is the one containing the last visit, so the doc states that trace attractors are never evidence of a true sink.

**`crates/orch-server/src/trace_import.rs`**

```rust
pub enum TraceHash { Proj, Feat, Wram }
pub fn import_trace(rows: impl BufRead, hash: TraceHash, collapse_runs: bool) -> Result<ExplorationGraphV1, TraceError>;
```

- Each row is parsed leniently. Only `frame` and the chosen hash field are read. `stable` and `volatile` are never copied.
- Frames must be contiguous from 0. A gap or duplicate is an error, because a hole would fabricate a transition.
- Visit `i` is node id `i` with parent `i-1`, `depth = i`, and attrs `first_frame`, `last_frame`, `frame_count`.
- With `--collapse-runs`, consecutive equal hashes become one visit. Without it, each frame is a visit, so staying put appears as a self-loop.
- There are no observations. Cycles arise because `analyze` groups nodes by hash and tree edges connect the vertices.
- Coverage is complete: `unknown_tail = false`, no missing or unsealed batches. **Gap:** which `ExperimentState` value to report for a non-experiment source. Proposed: the variant meaning completed. Empty rows produce an error.

**`crates/orch-graph/` (bin crate; `src/main.rs`, `Cargo.toml`)**

```
orch-graph export --state-dir <dir> --experiment <id> --config-hash <hex64> [--end-batch <n>] --out <graph.json>
orch-graph analyze <graph.json> [--out <report.json>]
orch-graph import-trace --rows <rows.jsonl> --out <graph.json> [--hash proj_hash|feat_digest|wram_digest] [--collapse-runs]
```

- `export` uses `PersistentServices::reload_readonly(dir)`, which reads the simulation journal without side effects, and then `export_graph` on its store. This is the only real store source today. The help text and docs say so plainly, and no transport is invented. **Gap:** whether the store lock is async (the docs show `.lock().await`). If so, use a current-thread tokio runtime in `main`.
- `analyze` prints to stdout when `--out` is absent.
- All file writes go to a temp file and are then renamed.

### Tests

- Unit tests in each module.
- `crates/orch-graph/tests/cli.rs`.
- Golden `crates/orch-graph/tests/fixtures/corridor.graph.v1.json` and `crates/orch-graph/tests/fixtures/trace.rows.jsonl` (synthetic hashes).

**Cases:**

1. **Corridor parity.** On the synthetic corridor run from `tests/support/loop_fixture.rs` (add a corridor scenario if only the ancestor fixture exists; **gap**), `analyze(load_graph)` equals `analyze(from_json(to_canonical_json(export_graph)).to_graph_input())`.
2. Exporting twice gives byte-identical output, and it equals the committed golden.
3. `schema_version: 2`, an unknown field, a dangling parent, a duplicate ID or a matched-hash mismatch each produce a `SchemaError`, with no panic.
4. `import-trace`:
   - A→B→A collapsed gives a 2-member cyclic SCC with witness, and the terminal SCC is flagged `end_of_trace`.
   - The uncollapsed version gives self-loops.
   - A frame gap is rejected.
   - Each `--hash` choice gives a different vertex set on the fixture.
5. An unresolved duplicate survives the round trip as `to: null`, and `currently_unresolved_keys` is preserved.

### Docs

New `docs/exploration-graph-schema.md` covers the fields, ordering, version policy (reject unknown), the end-of-trace qualification and the CLI.

---

## Dependency-ordered work

**RW:**
1. Replay extraction, with existing tests green.
2. Projection plus scorer goldens. This is the blocking gate; see Uncertain fact.
3. Exact decoder.
4. `frame_export` and the CLI.
5. Integration tests and docs.

**EO:**
1. Schema types and validation.
2. `scan_store` refactor.
3. `export_graph`.
4. Report DTO.
5. `import_trace`.
6. The `orch-graph` bin.
7. Goldens, CLI tests and docs.

**Cross-repo smoke (manual, post-merge or on the branches):**

```
refwork-verify frame-export --rom <synth.sfc> --map <synth-export.yaml> --padlog <synth.padlog> --out rows.jsonl
orch-graph import-trace --rows rows.jsonl --out g.json --collapse-runs
orch-graph analyze g.json
```

## Compatibility

There are no users, no back-compat and no flags. RW changes are additive: `map_check` and `decode.rs` behavior is untouched, and `double_run` is refactored with identical output. EO's `load_graph` and `analyze` keep their signatures and semantics. No `.github` changes. No third repo: state-scorer is read only to mint golden vectors.

## Acceptance and verification (from CI evidence)

**RW**, run in `repo/` with sibling checkouts of control-plane, determinism-hypervisor, snapshot-store and guest-sdk:

```
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p xtask -- deny
cargo build --workspace --locked
cargo test --workspace --locked
cargo run --locked -p refwork-featuremap -- validate feature-maps/demo-game.yaml --scoring scoring/demo-game.yaml
cargo run --locked -p refwork-featuremap -- schema > /tmp/feature-map.schema.json && diff -u schema/feature-map.schema.json /tmp/feature-map.schema.json
cargo test --release --locked -p xtask --test determinism -- --include-ignored
cargo test --release --locked -p xtask --test zero_alloc
cargo run --locked --release -p xtask -- hash-chain --frames 10000
cargo test --locked -p refwork-verify --test frame_export   # targeted
```

**EO**, run in `repo/` with a control-plane sibling:

```
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test -p orch-core core_validation
cargo test --workspace --all-features
cargo test -p orch-server --test seed_gate
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
cargo test -p orch-server --test loop_detection          # targeted
cargo test -p orch-graph                                 # targeted
```

**Clean-room check, both repos:** grep the diff for absolute home paths, hostnames, game identity and non-synthetic offsets before opening the PR.

## Over-merge metric (non-product)

The script lives in operator scratch and reads rows only. For each level pair (proj_hash → feat_digest, proj_hash → wram_digest), at frame granularity and at collapsed-visit granularity:

- Group rows by `proj_hash`.
- `denominator = Σ C(k,2)` over the groups.
- `numerator = denominator − Σ C(c,2)` over finer-key classes within each group.

`wram_digest` is strictly finer than `proj_hash`. `feat_digest` is not strictly finer, because a null-masked stable feature hides its bytes. The metric only conditions on shared `proj_hash`, so it stays well defined.

## Tradeoff and rejected alternative

**Chosen:** a reimplementation in RW pinned by committed scorer-generated goldens. This costs duplicated hashing logic and the risk of silent drift if the scorer changes its layout encoding. The goldens catch drift only when they are regenerated, not automatically.

**Rejected:** a path dependency from RW on `scorer-features` and `scorer-novelty`, so RW calls the real `compile` and `canonical_hash`. That would give structural equality. It was rejected because:

- it requires adding a state-scorer checkout to RW CI, a `.github` change that needs Matt's review
- it couples two map parsers (`refwork-featuremap` and scorer compile) that may disagree on validation
- it pulls scorer deps under RW's `--locked` and `deny` gates

**Also rejected:** deriving serde on `LoopReport` and the core types. That would make internal analyzer types a wire contract. The DTO keeps the version boundary explicit.

## Uncertain fact that changes the recommendation

The decisive unknown is whether the scorer's `CompiledFeatureMap` layout inputs can be reproduced exactly from a refwork `FeatureMap`. Three things are not shown in the evidence:

- the integer widths of region `size`, `region_offset` and bytes `width`
- the `FieldType::name()` strings
- how `region_offset` relates to the authored `offset`

A related question is whether refwork-dh-client already captures stable bytes in exactly the scorer's buffer order, which would make it the better shared source.

If any scorer golden cannot be matched from refwork map data alone, the plan should switch to the path-dependency alternative, which needs Matt to approve the `.github` change. Until then, `frame-export` must refuse to ship a `proj_hash` and the PR is blocked. A wrong hash makes the over-merge measurement meaningless.

A secondary uncertainty is the scorer's `valid_when` semantics for nested or invalid guards. It affects only the null placement in `stable`/`volatile` and `feat_digest`, never `proj_hash`.
