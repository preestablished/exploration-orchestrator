**Blocked for workflow completion; the design below is a complete independent proposal.** The current instruction prohibits tools, delegation, skill execution, and file writes, so no plan directory, branches, panel artifacts, or verification results were created.

Intended plan path: `.agents/plans/trace-loop-analysis/`.

Opus, Sol, and Grok proposal/refinement seats: **not run**; no retries or packet splits occurred. This response is one proposal, not a completed panel decision.

### 1. Central idea and ownership

Deliver two PRs joined by a documented, deterministic JSONL boundary:

1. **reference-workload exporter:** replay runtime-supplied inputs, emit checked decoded features and three distinct identities: canonical projected hash, decoded-feature digest, and full-WRAM digest.
2. **exploration-orchestrator graph tooling:** export a versioned graph document from a quiesced persisted simulation store, validate graph documents before analysis, and adapt frame rows into visit chains consumed by existing `loop_analysis::analyze()`.

Keep canonical hashing separate from decoded features, validity, and discretization. The authoritative formula is embedded in `scorer-novelty/src/hash.rs:4–14,22–30`: domain separator, stable-layout hash, then captured stable bytes in authored order. Neither `valid_when` nor discretization changes canonical identity.

Ownership:

| Boundary | Owner |
|---|---|
| Replay, map validation, feature decoding, projection reproduction, rows | reference-workload / existing muj9 bean |
| Graph schema, store extraction, trace adaptation, validation, report CLI | exploration-orchestrator / existing d6ap bean |
| Canonical equivalence oracle | supplied state-scorer revision; read-only |
| Pairwise over-merge analysis | external offline work; ekb2 remains blocked |

No third repository change is planned.

### 2. Exporter contract and flow

Preserve the fixed command exactly:

```text
refwork-verify frame-export --rom <cartridge-file> --map <feature-map.yaml> --padlog <padlog> --out <rows.jsonl> [--frames <n>]
```

**Explicitly new files and symbols**, under the existing `crates/refwork-verify/src/` parent:

- `frame_export.rs`: `FrameExportOptions`, `FrameExportRowV1`, `FrameExportSummaryV1`, `frame_export`.
- `export_decode.rs`: `ValidatedExportMap`, `DecodedScalar`, `decode_export_features`.
- `projection.rs`: `CanonicalProjectionV1`, `stable_layout_hash`, `canonical_projected_hash`, `feature_vector_digest`.

Modify the existing CLI dispatch and crate module declarations. **Evidence gap:** their filenames, argument framework, and manifest dependencies were not supplied; determine these insertion points before implementation.

Flow:

1. Read runtime cartridge, map, and padlog. Reject every validation error returned alongside `parse_feature_map` (`refwork-featuremap/src/lib.rs:1179`).
2. Compile a checked WRAM-only map. Reject unavailable regions, invalid ranges, unsupported types, and guards unsuitable for scalar comparison.
3. Construct `Cartridge`, `RegionBuffers`, and `Core` using the initialization and replay sequence in `double_run.rs:70–109`.
4. After each successful `run_one_frame`, decode features, evaluate guards, compute identities, and write one row.
5. Blit the framebuffer internally and update the existing `frame_hash`/`chain_update` chain. Never export framebuffer or raw memory.
6. Publish the completed rows file, then print exactly one JSON summary line.

Choose **zero-based post-step frame numbers**: row `0` follows the first frame execution. Omitted `--frames` and explicit `--frames 0` both mean padlog length, matching `double_run.rs:126–130`. Longer runs hold the last pad value; empty padlogs use zero, matching lines 81–92. Zero executed frames produce an empty rows file and the all-zero chain.

Use typed structs for fixed field order and `BTreeMap` for lexically ordered feature keys. Emit lowercase, fixed-width hex, compact JSON, and one trailing newline per row and summary.

`DecodedScalar` supports signed and unsigned integers. Decode endian values and decimal BCD correctly; reject malformed BCD. Guard-false values serialize as `null`. Export decoded values before discretization.

**Choose to reject maps containing `Bytes` features.** This preserves the complete supported decoded vector without exporting raw byte arrays or disguising XOR-folds as values. The brief explicitly permits rejection. Supporting those maps later requires a separately documented representation.

Do not reuse existing `decode.rs` unchecked: its packed BCD, unsigned big-endian sign extension, zero-filled reads, and bytes XOR behavior are directly evidenced at lines 48–110. Leave existing callers unchanged in this PR.

Define:

- `proj_hash`: exact scorer canonical hash.
- `feat_digest`: BLAKE3 of a new domain-separated, deterministic encoding of all features in authored order, including names, numeric type tags, validity tags, and fixed-width scalar encodings. Invalid values contribute `null` tags.
- `wram_digest`: BLAKE3 of the entire exposed WRAM slice.
- Summary `projection`: `determinism.state-scorer.canonical.v1:<stable-layout-hash>`.

Reproduce the layout encoding from `scorer-features/src/compile.rs:619–645`: ordered regions, length-prefixed UTF-8, LE sizes/offsets, ordered stable fields, exact type names, and bytes width where applicable. Feature-map metadata, guards, and discretization never enter this layout hash.

### 3. Graph document and analysis boundary

**Explicitly new EO files and symbols:**

- `crates/orch-server/src/graph_export.rs`: `GraphDocumentV1`, `GraphNodeV1`, `GraphEdgeV1`, `GraphObservationV1`, `GraphSourceV1`, `export_graph`.
- `crates/orch-server/src/graph_validation.rs`: `validate_document`, `to_graph_input`.
- `crates/orch-graph/Cargo.toml`, `crates/orch-graph/src/main.rs`.
- `crates/orch-graph/src/import_trace.rs`: `TraceHashBasis`, `FrameVisit`, `import_trace`.
- `docs/exploration-graph-schema.md`.
- Synthetic fixtures and integration tests under the existing test parents.

Modify workspace membership, relevant manifests/module declarations, `loop_analysis.rs`, and `docs/loop-detection.md`. **Evidence gap:** workspace/module manifests and dependency versions are absent.

`GraphDocumentV1` contains:

- `schema_version: 1`.
- Tagged source and hash basis.
- Nodes ordered by node ID.
- Explicit tree and duplicate edges.
- The complete observation ledger, including unresolved observations.
- Existing scan coverage.
- Optional selection-log records, with absence represented as `null`.

Nodes retain ID, parent, depth, state hash, snapshot reference, input-log reference, status, expand count, and typed attrs. For store exports, the state hash is explicitly identified as canonical projected identity. Preserve the stored input-log reference; do not fabricate a DHILOG segment range when none is evidenced.

Edges retain action/burst or choice labels when recorded, plus batch/job provenance. Unknown labels remain absent. A duplicate observation with no matched node remains in the ledger; it is never converted into a fictitious resolved edge.

Use existing `NodeMeta` fields (`snapshot_store.rs:50–65`) and decoded node attrs (`node_attrs.rs:39–48,108–119`). Keep transition-log decoding inside `orch-server`, where `TransitionBatchV2` and slot decisions are accessible (`transition_log.rs:35–78`).

Refactor the existing loader into a shared internal scan returning validated node rows, decoded batch facts, and coverage. Both `load_graph()` and `export_graph()` consume this result. This avoids two scans with divergent validation or checkpoint bounds. Preserve `load_graph()`’s public signature and existing analysis results.

The CLI export source is concrete:

```text
orch-graph export --simulation-state-dir <dir> --experiment-id <id> --config-hash <hex> --out <graph.json> [--end-batch-exclusive <n>]
```

Use `PersistentServices::reload_readonly` (`world.rs:452–459`) and its reconstructed store. Require the operator to quiesce writers throughout reconstruction and export.

**Scope limitation:** this supports persisted simulation journals. The embedded brief states that no production snapshot-store transport adapter exists. Do not advertise production-store connectivity or substitute fake scorer hashes for canonical real-workload hashes.

### 4. Trace import and report semantics

Preserve:

```text
orch-graph analyze <graph.json> [--out <report.json>]
orch-graph import-trace --rows <rows.jsonl> --out <graph.json> [--hash proj_hash|feat_digest|wram_digest] [--collapse-runs]
```

Default hash basis is `proj_hash`. Validate every row’s required fields, lowercase 32-byte hashes, and frame sequence beginning at zero.

Import creates monotonically numbered visit nodes with the preceding visit as parent. Without collapse, each frame is one visit. With collapse, maximal consecutive runs of equal selected hashes become one visit. Generic attrs record inclusive start/end frame and frame count.

The document’s hash basis identifies what `state_hash` means; feature or WRAM digests must never be labeled canonical hashes. Trace nodes have no invented snapshot/input-log references. Unavailable references are nullable.

Use existing supported node status values with zero expand counts; **evidence gap:** the enum variants were not supplied and must be checked before choosing the exact mapping.

Trace coverage is complete for the input: no missing or unsealed batches and `unknown_tail=false`. It has no duplicate-job observations. Tree traversal alone creates quotient-graph cycles when hashes recur.

Before calling `analyze()`, validate unique IDs and observation keys, endpoints, parent/depth consistency, acyclicity of the visit tree, hash consistency, coverage coherence, and source-specific requirements. This boundary is mandatory because `analyze()` indexes endpoints directly (`loop_analysis.rs:334–390`).

Produce a versioned JSON report DTO containing the existing `LoopReport` fields plus interpretation metadata. Preserve all analyzer results, including witnesses and counts. For trace reports, mark the component containing the final visit as reaching the observed trace boundary. State that terminality and attractor candidacy describe recorded transitions only. A complete file is not evidence that all possible exits were explored; the existing documentation already makes that distinction (`loop-detection.md:94–96`).

### 5. Dependency-ordered execution and gates

1. **Confirm contracts:** resolve missing CLI/manifests, projection type names, input-log semantics, and full loader invariants. Confirm supplied revisions against fresh `origin/main`; refresh evidence if changed.
2. **Specify interchange contracts:** document row encoding, scalar support, graph schema, ordering, source/hash semantics, and trace terminal qualification.
3. **PR package 1:** implement exporter and synthetic tests on `feat/padlog-frame-export`. The sibling remains read-only during planning.
4. **Gate PR1:** prove projection parity, replay-chain parity, deterministic bytes, privacy-safe failures, and numeric decoding before claiming usable canonical exports.
5. **PR package 2:** implement shared scan, rich export, validation, CLI, report serialization, and trace adapter on `feat/trace-loop-analysis`.
6. **Gate PR2:** demonstrate corridor export→deserialize→`GraphInput`→analyze equality with direct `load_graph()` analysis; verify deterministic graph bytes and import behavior.
7. **Integration handoff:** run PR1-produced synthetic rows through PR2 and compare expected graphs/reports. Run both repositories’ complete CI-equivalent commands.

Keep existing beans as execution tracking. No bn mutations, source changes, publication, CI workflow changes, or task-checkbox documents during planning.

### 6. Acceptance, errors, and recovery

Acceptance must include:

- Differential canonical vectors against state-scorer revision `64b9084…`, covering authored order, region encoding, stable/volatile differences, guards, and rebin invariance.
- Unsigned big-endian maxima, signed minima, valid/invalid BCD, null guards, bounds failures, unavailable regions, and rejected bytes maps.
- Exporter summary chain equal to `double_run` leg A for omitted/zero/short/extended frame counts.
- Two runs producing identical row bytes.
- Rich graph golden fixture/schema documentation; unknown-version rejection.
- Unresolved observations surviving round-trip unchanged.
- Trace cases `A,A`, collapsed `A,A`, and collapsed `A,A,B,B,A`: respectively self-loop, no cycle, and return cycle.
- Report qualification at the trace boundary.
- Synthetic fixtures only; no cartridge identity, private paths, offsets, or raw memory in artifacts or diagnostics.

Write outputs to adjacent temporary files and rename only after success. On validation, emulator, decode, or I/O failure: nonzero exit, no success summary, sanitized stderr, and preserve any existing destination. Reject input/output aliasing. Recovery is correcting inputs or rerunning from power-on; no partial resume.

No users, compatibility layer, migrations, or flags are required. Version 1 readers reject unsupported versions. Rollback removes the tooling; export remains read-only.

External over-merge analysis uses, per selected finer representation:

```text
distinct pairs sharing proj_hash but differing under finer representation
-----------------------------------------------------------------------
                 all distinct pairs sharing proj_hash
```

Report frames and collapsed visits separately, and report an undefined ratio when the denominator is zero.

### 7. Exact evidenced verification commands

These commands are **proposed, not executed**. Run on both evidenced CI architectures with the sibling checkouts required by each workflow.

EO:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test -p orch-core core_validation
cargo test --workspace --all-features
cargo test -p orch-server --test seed_gate
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
cargo test -p orch-server --test loop_detection -- --nocapture
```

RW:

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
```

Also reproduce the supplied RW hash-chain artifact gate on each architecture:

```sh
set -euo pipefail
out=$(cargo run --locked --release -p xtask -- hash-chain --frames 10000)
echo "$out"
chain=$(echo "$out" | sed -nE 's/.*chain=([0-9a-f]{64}).*/\1/p')
test -n "$chain" || { echo "could not extract a 64-hex chain"; exit 1; }
echo "$chain" > "/tmp/hash-$(uname -m).txt"
```

After collecting artifacts:

```sh
set -euo pipefail
x=$(cat hashes/hash-x86_64.txt)
a=$(cat hashes/hash-aarch64.txt)
test "$x" = "$a" || { echo "CROSS-ARCH HASH MISMATCH"; exit 1; }
```

**Verification gap:** no exact canonical differential-test command is embedded. The execution plan must name its new test target and command before implementation handoff.

### 8. Tradeoff and decision-changing uncertainty

This approach duplicates the scorer’s small normative hashing contract inside RW. It avoids a new cross-repository dependency, but requires differential goldens to prevent drift.

A credible alternative is depending directly on scorer feature compilation and canonical hashing. Reject it initially because it expands dependency ownership beyond the two requested packages. Prefer it if differential testing reveals an unrepresentable layout or decoding mismatch.

The most consequential uncertain fact is whether simulation-journal export satisfies the intended operational store use. If production-store export is required immediately, the missing transport adapter becomes an explicit scope blocker.

**Questions truly needing Matt:** none for this proposal’s bounded scope. Workflow readiness remains blocked by unexecuted panel/refinement, missing plan artifacts, and the labeled evidence gaps.
