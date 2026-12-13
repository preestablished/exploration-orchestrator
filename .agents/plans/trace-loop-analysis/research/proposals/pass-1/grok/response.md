**Ready.** Design proposal only. Plan path `.agents/plans/trace-loop-analysis/` was not written: this turn forbids tools and file edits. Body below is the plan. Seat: Grok proposal, no `panel.py`, no retries, no splits. Opus and Sol were not run. No question needs Matt before execution.

## Central idea

Keep `loop_analysis::analyze` as the only loop engine. Add a versioned exploration-DAG JSON document that converts to today’s `GraphInput`, and a frame-chain adapter that builds that document from exporter rows. In reference-workload, replay a padlog with the same power-on and chain as `double_run`’s unperturbed leg, and set `proj_hash` to a clean-room copy of state-scorer’s canonical hash (stable raw bytes, layout digest, domain separator). Do not call `read_feature_value`, `frame_hash`, or the hypervisor chain for that field.

`valid_when` and `discretize` never enter `proj_hash`. The row still carries a full decoded vector (`stable` / `volatile`, invalid as JSON null) and a full-WRAM digest so a later offline over-merge ratio is possible. That ratio is not implemented in either repo. `ekb2` stays blocked.

## Ownership

- `reference-workload-muj9`: PR on `feat/padlog-frame-export` from `origin/main`. Exporter only.
- `exploration-orchestrator-d6ap`: PR on `feat/trace-loop-analysis` from `origin/main`. DAG schema, `orch-graph`, `import-trace`.
- No third repo, no Cargo path to state-scorer, no `.github` edits, no `bn` mutations, no source edits in this session.
- Pinned scorer revision for goldens: `64b9084d7bc6628651a2cc15cc0852d130e41f78`.

## Boundaries

```text
padlog + operator ROM + operator map
  -> refwork-verify frame-export
  -> rows.jsonl + one stdout summary
  -> orch-graph import-trace
  -> ExplorationDagV1
  -> GraphInput
  -> analyze()
  -> LoopReport JSON

stopped simulate state dir
  -> PersistentServices::reload_readonly
  -> load_exploration_dag (same keys as load_graph)
  -> ExplorationDagV1
  -> orch-graph analyze
  -> same LoopReport as analyze(load_graph(...))
```

No gRPC store client. No live-server attach. `reload_readonly` only (not the break-mode replay). Cartridge path, feature offsets, framebuffer bytes, and raw WRAM never appear in rows, stdout, stderr, fixtures, or docs.

## Reference-workload design

Replay copies `run_one_leg` in `crates/refwork-verify/src/double_run.rs`: `Cartridge::from_rom`, WRAM-only `RegionBuffers`, `Core::new`, hold last pad, `run_one_frame`, fault check, `blit_completed_frame`, `frame_hash` + `chain_update` from `[0u8; 32]`, perturb `0`. Framebuffer is hashed for `chain_hash` and dropped. `WRAM_INIT_BYTE` stays the existing constant.

`--frames` omitted or `0` means padlog length, matching `double_run` (`frames > 0` else `script.len()`), not map-check’s zero. Empty padlog yields zero rows and a 64-zero `chain_hash` (`chains_a.last().unwrap_or(&[0u8; 32])`). Frame numbers are the `0..total` loop index. Longer than the padlog holds the last pad.

**Projection `scorer-canonical-v1`**, copied from `scorer-novelty` `canonical_hash` and `scorer-features` `compile.rs` layout hash:

- Domain `determinism.state-scorer.canonical.v1`, then `stable_layout_hash`, then each stable feature’s raw slice in map order.
- Layout hash domain `determinism.state-scorer.stable-layout.v1`: every region `{name,size}` in map order (`u32` LE length-prefixed UTF-8, `size` LE), then each stable feature `{name, region, offset, type name}` the same way, plus LE width when the type is bytes.

**Evidence gap:** `FieldType::name()` bodies are not in this packet. At implementation, read them from state-scorer `64b9084d` and copy those strings. Do not guess. YAML lowercase tokens are unverified.

**Evidence gap:** `bcd_byte` body is not in this packet. Match its nibble rule from that same revision. Invalid BCD fails the export.

Decode for the JSON vector and `feat_digest` is new code. Widths: 1 / 2 / 4 / `bytes.width`. Out of range fails. No zero-fill. `u32be` is `u32::from_be_bytes` as `u64` (the current `as i32 as i64` path is the sign-extend bug). BCD is decoded decimal, not the packed byte. `bytes` are not XOR-folded.

`parse_feature_map`: any `Err` or non-empty `ValidationError` list fails. Fail closed unless every feature’s region is `wram` and that region’s declared size is `0x20000`. **Gap:** the region name `wram` is only implied by `decode.rs` comments. If the synthetic map uses another name, accept only a single region of size `0x20000` whose name matches every feature, and still refuse a second region that a feature reads. Layout hash still hashes declared regions in order.

JSON values: integers for numeric and flag types (all fit in exact JSON integers; max is `u32`). `bytes` values are lowercase hex BLAKE3 of the raw slice, never the bytes. `valid_when` false forces `null` in JSON and in `feat_digest`, and does not remove raw bytes from `proj_hash`. `discretize` is ignored.

`feat_digest` = BLAKE3 of `determinism.refwork.feat-digest.v1` plus, in map order, `u32` LE name length, name, then tag `0` null, `1` `u64` LE, `2` `i64` LE, `3` flags `u64` LE, or `4` plus 32-byte content digest. `wram_digest` = BLAKE3 of `determinism.refwork.wram-digest.v1` plus the full `0x20000` WRAM. Both are separate from `frame_hash`.

Row key order: `frame`, `proj_hash`, `feat_digest`, `wram_digest`, `stable`, `volatile`. Feature objects are `BTreeMap` order. Compact JSON, one object per line. Stdout, only after the file is durably written, is one line: `schema_version`, `frames`, `chain_hash`, `projection` = `scorer-canonical-v1`.

## Exploration-orchestrator design

`GraphInput` stays the analyzer input. It does not grow snapshot or log fields. New public document `ExplorationDagV1` (`schema_version: 1`):

- Nodes, sorted by id: `id`, `parent`, `depth`, `state_hash` (hex of `attrs.synth.state_hash`, the same field `validate_tree` already copies), `snapshot_ref`, `input_log_id` (stored log ref; **gap:** this packet does not prove the wire name inside `InputLogId`), `status`, `expand_count`, `attrs`.
- Edges, sorted by `(kind, from, batch_seq, job_idx, to)`: `tree` from parent links, or `duplicate` from batch observations including unresolved (`to: null`, hash kept). Label is the slot burst only when `TransitionBatchV2.decisions` is present and indexable by `job_idx`. **Gap:** vec-index versus `BTreeMap` key must be confirmed in the writer. If absent, label is null and the edge remains.
- `selection_log: null` always. No durable source. Null means absent.
- Coverage object copied from the `load_graph` scan.

`load_graph` and `analyze` keep their signatures. `analyze` may still panic on dangling ids. The CLI validates first.

`import-trace` builds one parented path. Default column `proj_hash`. `--collapse-runs` merges consecutive equal chosen hashes into one visit so a cycle is leave-and-return; without it, a repeated hash is a self-loop. Attrs are only `frame_start`, `frame_end`, `hash_source`. Depth is the visit index. Observations are empty. First node is parentless, using the parentless `NodeId` from `crates/orch-server/tests/support/loop_fixture.rs` (**gap:** constructor not in this packet).

Scan of the file is complete (`missing_batches` and `unsealed_batches` empty, `sealed_batch_count` 0). `unknown_tail: true` so `analyze` sets `coverage_incomplete` on terminal components. That is the existing qualification lever. Cyclic terminal components still appear in `attractor_candidates`, flagged incomplete, and are not unqualified attractors. A pure path end is terminal and not an attractor, because `analyze` requires cyclic as well.

`dag_to_graph_input` keeps analysis facts: parent, canonical hash, status, expand count, and every observation, resolved or not. Extra DAG fields are ignored by `analyze`.

Export CLI:

```text
orch-graph export --state-dir <dir> --experiment <id> --config-hash <64-hex> [--end-batch-exclusive <u64>] --out <graph.json>
orch-graph analyze <graph.json> [--out <report.json>]
orch-graph import-trace --rows <rows.jsonl> --out <graph.json> [--hash proj_hash|feat_digest|wram_digest] [--collapse-runs]
```

Report JSON uses lowercase hex for hashes and the existing `LoopReport` field set: vertices, cyclic SCCs, witnesses, terminal SCCs, attractor candidates, unresolved diagnostics, counts, coverage. Explicit DTO, so internal types stay free of serde. Unknown `schema_version` is an error. Two exports of one dir are byte-identical (sorted compact JSON, trailing newline, temp file then rename).

## Change points and new symbols

Reference-workload, existing:

- `crates/refwork-verify` binary command parser (add `frame-export`). **Gap:** `main` is not in the packet. If there is no bin, add one named `refwork-verify`.
- Do not change `decode.rs`, `double_run`, `frame_hash`, or `feature-maps/demo-game.yaml`.

New:

- `frame_export`, `FrameExportSummary`, `FrameExportError` in `crates/refwork-verify/src/frame_export.rs`.
- `docs/frame-export.md`.
- `crates/refwork-verify/tests/frame_export.rs` plus a synthetic map fixture. ROM comes from `xtask::build_synth_rom`.
- `serde_json` on `refwork-verify` only if that crate does not already depend on it (**gap**). No new registry crate if the workspace lock already has it. No `HashMap`, floats, clocks, threads, or rand (xtask deny list).

Exploration-orchestrator, existing:

- `crates/orch-server/src/loop_analysis.rs`: add `validate_for_analyze`. Leave `analyze` / `load_graph` behavior.
- `crates/orch-server/src/transition_log.rs`: read `decode_batch` from the same crate only. Do not make `TransitionBatchV2` public.
- Workspace `Cargo.toml`: member `orch-graph`.
- `docs/loop-detection.md`: one pointer to the schema doc. No contract change.

New:

- `crates/orch-server/src/exploration_dag.rs`: `ExplorationDagV1`, `load_exploration_dag`, `dag_to_graph_input`, `graph_input_from_trace`, `report_json`, `TraceImportError`, `HashColumn`.
- `crates/orch-graph` bin `orch-graph`.
- `docs/exploration-dag.md`.
- Fixtures under `crates/orch-server/tests/fixtures/corridor/` (`trace.jsonl`, `graph.json`, `report.json`) and a store round-trip beside `ancestor_return_reports_a_two_state_cycle`.

## Work order

Reference-workload: read `FieldType::name` and `bcd_byte` → fail-closed map checks → raw slices and canonical hash → corrected decode → `feat_digest` / `wram_digest` → replay and chain → atomic JSONL and stdout → tests and doc.

Exploration-orchestrator, after the row schema above is frozen: DAG types and version reject → `load_exploration_dag` → JSON codec → `validate_for_analyze` and report DTO → `import-trace` → `orch-graph` → ancestor round-trip and corridor goldens → schema doc.

The repos do not share a crate. EO tests use a checked-in synthetic JSONL.

## Compatibility, errors, recovery

No users, no compatibility shim, no feature flags. Version 1 only. Older transition markers stay `UnsupportedStore`. Fresh experiments, as `docs/loop-detection.md` already says.

Failures exit non-zero, write no final file, and print no summary. Stderr has no cartridge path, offset, hostname, or home path. Validation and unknown version are distinct from emulator faults. No retries. A fault mid-replay discards the temp file. Import reports the line number and stops. Export surfaces `LoopAnalysisError` (`MissingCheckpoint`, `BoundBelowCheckpoint`, `DanglingEndpoint`, `HashMismatch`, `Malformed`, `Scope`, `UnsupportedStore`) unchanged. `reload_readonly` I/O or digest tripwire stops export; do not fall through to mutating reload.

## Over-merge (not built)

Columns are enough for an external script. For a projection level, denominator = unordered pairs of distinct frames sharing that hex; numerator = those pairs that differ on a finer column (`proj_hash` finer than `feat_digest` finer than `wram_digest`). Not an in-repo tool.

## Acceptance

- Same padlog and frame count: stdout `chain_hash` equals `double_run` `chain_a` with `nondet_test` false.
- Two exporter runs: byte-identical JSONL.
- Synthetic map golden: `proj_hash` equals `canonical_hash` at scorer `64b9084d` for known WRAM. Stable bytes still hashed when `valid_when` is false. Bucket change does not change `proj_hash`.
- BCD, `u32be`, and `bytes` fixtures differ from `read_feature_value`. Output contains no raw slice and no offset.
- Bad region, validation errors, short reads, bad BCD: non-zero, no file.
- `--frames 0` exports `script.len()` frames.
- Ancestor store: `analyze(dag_to_graph_input(load_exploration_dag(...)))` equals `analyze(load_graph(...))` (two sealed batches, one resolved duplicate, two arcs, per the existing test).
- Export twice: identical bytes. `schema_version` other than 1 rejected.
- Corridor JSONL `A,B,B,A` with `--collapse-runs`: three visits, one two-member cyclic SCC, tree witness, `coverage_incomplete: true` on that terminal component, empty observations.
- Committed files have no ROM identity, offsets, or private paths. `selection_log` is null. Existing `loop_detection` tests still pass.

## Verification (from the CI workflows; repo root = CI `working-directory: repo`)

Reference-workload:

```text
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
cargo test --locked -p refwork-verify --test frame_export
```

Exploration-orchestrator:

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test -p orch-core core_validation
cargo test --workspace --all-features
cargo test -p orch-server --test seed_gate
cargo test -p orch-server --test loop_detection -- --nocapture
cargo test -p orchestratord --test tier2_chaos -- --nocapture
```

The last command needs `TIER2_ENABLE=1` and is unchanged by this work. CI also checks out `control-plane` for both repos, and `determinism-hypervisor`, `snapshot-store`, and `guest-sdk` for reference-workload. Do not add a state-scorer checkout to CI.

## Tradeoff, rejected alternative, uncertain fact

Clean-room hash can drift from the scorer. Cost is a golden pinned to `64b9084d`. Benefit is no third-repo dependency and no workflow edit. CI for reference-workload does not check out state-scorer.

Rejected: path-depend on `scorer-novelty::canonical_hash`, or treat `frame_hash` / `read_feature_value` as the projection. The first needs a new sibling checkout and a Matt-reviewed `.github` change. The second hashes WRAM plus framebuffer (or packed BCD, sign-extended `u32be`, and XOR-folded bytes), so shared hashes would not mean the same states the orchestrator stored.

Uncertain fact that changes this recommendation: if `stable_layout_hash` type names or raw-byte packing use scorer-compiler state that is not determined by the feature-map document plus the WRAM image, goldens cannot match. Stop and ask Matt for a state-scorer test-vector patch. Do not add a library dependency and do not ship a substitute hash. That question is not open on the evidence here.
