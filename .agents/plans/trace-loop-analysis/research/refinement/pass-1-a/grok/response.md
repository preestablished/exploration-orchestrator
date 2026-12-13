The canonical byte spec and the power-on replay loop match the scorer and `double_run`. The material gap is the oracle harness that is supposed to prove that spec, plus a few decoder and acceptance pins the nearest reference-workload helpers get wrong.

## Requirements map

- **Exact `frame-export` CLI, row, and summary.** [01](01-contracts-and-canonical-hash.md) fixes the flag names, the six row keys in order, lex feature keys, integer or `null` or `blake3:` values, 64 lowercase hex digests, and the one-line summary `schema_version`, `frames`, `chain_hash`, `projection`. JSONL has no header. A1 checks key count, key order, compact stdout, and a second byte-identical run.
- **Power-on replay and `chain_a`.** [02](02-reference-workload-pr.md) follows `double_run.rs:64-114` and `126-142`: `Cartridge::from_rom`, `WRAM_INIT_BYTE`, WRAM-only `RegionBuffers`, hold-last pad, empty script pad `0`, fault check, completed blit, `frame_hash` then `chain_update` from zero, no hash perturb. `--frames` omitted or `0` means padlog length. A1 compares `chain_hash` to unperturbed `double_run(...).chain_a`, including short, long, empty, and zero-frame cases.
- **Platform canonical hash, not the worker chain.** `canonical_hash` (`scorer-novelty/src/hash.rs:22-30`) and the layout hasher (`scorer-features/src/compile.rs:625-645`) match the [01](01-contracts-and-canonical-hash.md) table: ASCII domains, `u32` LE UTF-8 lengths, all regions then stable features in authored order, `u64` LE size and region-relative offset, type name, `u16` LE width only for `bytes`, then raw layout-hash bytes and raw stable slices. `buf_offset` only locates slices (`scorer-features/src/decode.rs:47-48`). Discretize and `valid_when` stay out of the hash (`hash.rs:11-14`, `pipeline.rs:47`). Worker `state_hash` (`dh-worker/src/runtime.rs:656`) is a different identity and is not used. Projection id is `determinism.state-scorer.canonical.v1:<layout-hex>`. A0 is the proof; mismatch stops PR A rather than renaming the hash.
- **Decoded vector, full-RAM digest, privacy.** Stable and volatile maps, invalid as `null`, bytes as `blake3:` plus lowercase hex (the `phase4_capture_export.rs:471` precedent, not raw bytes). `wram_digest` is plain BLAKE3 of work RAM, not `frame_hash` (`refwork-hash/src/lib.rs:26-30`). A3 forbids paths, offsets, raw RAM, and framebuffer in diagnostics. No scorer, snapshot-store, or `refwork-dh-client` change.
- **Two repos, file contract only.** `reference-workload-muj9` owns PR A; `exploration-orchestrator-d6ap` owns PR B. No Cargo edge. `import-trace` reads rows only and keeps the summary as operator provenance. B4 is a scratch JSONL handoff. Synthetic fixtures only; existing CI commands; no `.github` edit.

Panel wait is not treated as a product blocker.

## Findings

### 1. Blocking — A0 harness cannot be built as written

**Location.** [01](01-contracts-and-canonical-hash.md) gate A0; first command in [05](05-execution-handoff.md).

**Evidence.** `parse_feature_map` is reference-workload’s (`refwork-featuremap/src/lib.rs:1179`) and returns `(FeatureMap, Vec<ValidationError>)`. The scratch crate is specified to depend only on `scorer-features` and `scorer-novelty`. `canonical_hash` takes `&CompiledFeatureMap` and a packed buffer. `ExtractRange` is not in the source packet. `decode` already exposes the real layout fields: `buf_offset` and `width`.

**Failure mode.** The driver cannot call the RW parser without a path dependency on reference-workload, and it cannot pass an RW `FeatureMap` into scorer `compile`. A harness that does not compile invites committing literals produced by the new RW hasher, which is the circular proof A0 forbids. A freestanding path dependency is also unsound if those crates use workspace inheritance; their manifests are not in this packet, so that stays a condition to check, not an assumed fact.

**Correction.** Keep the pinned-scorer subprocess. Build it through the scorer workspace at `64b9084d7bc6628651a2cc15cc0852d130e41f78` (temp copy if cargo would otherwise write the checkout). Do not modify that checkout and do not path-depend the oracle on reference-workload. Follow existing `scorer-novelty` hash_golden setup so parse and `compile` use scorer types only. Fill `feature_bytes` at each compiled `buf_offset` for `width` bytes, including one buffer whose order is not authored order. Compare scorer layout and canonical digests to committed literals and to the RW implementation. Scratch and any absolute checkout path stay out of the repo; the committed invocation uses `STATE_SCORER_REPO` only.

### 2. Improvement — the exact decoder is not what A0 locks

**Location.** [01](01-contracts-and-canonical-hash.md) decoder; [02](02-reference-workload-pr.md) A2.

**Evidence.** Scorer decimalizes BCD and errors before the hash: `bcd16le = bcd(b[1]) * 100 + bcd(b[0])`, low digit-pair in the first byte (`scorer-features/src/decode.rs:73-81`, `pipeline.rs:43-47`). Local helpers do the opposite: `decode_packed` uses `Bcd8 => b[0] as u64` and `Bcd16le => from_le_bytes` (`phase4_capture_export.rs:457-460`), and `read_feature_value` zero-fills (`decode.rs:48-52`). A0 compares hashes only. [01](01-contracts-and-canonical-hash.md) says “validated nibbles” and “digit-pair order” without the formula.

**Failure mode.** `proj_hash` goldens pass while rows emit packed BCD, or while a guard-false feature with a bad nibble is skipped instead of failing the frame. `feat_digest` then is not the platform’s decoded vector. A2 expected values computed from the new decoder would freeze that.

**Correction.** Pin in [01](01-contracts-and-canonical-hash.md): each nibble must be `0..=9`; `bcd8 = hi * 10 + lo`; `bcd16le = bcd(byte[1]) * 100 + bcd(byte[0])`; invalid BCD fails the frame even when `valid_when` is false. A2 expected decimals come from that formula. Have the same oracle print scorer `decode` values for those vectors and compare. Do not call `read_feature_value` or `decode_packed`.

### 3. Improvement — volatile guard rejection is not in the cited scorer rule

**Location.** [01](01-contracts-and-canonical-hash.md) map validity.

**Evidence.** The cited `compute_validity` behavior evaluates each leaf on decoded values, treats guard inputs as valid, and does not chain. `is_valid` (`decode.rs:20-39`) does not inspect stability. Guards do not affect `canonical_hash`.

**Failure mode.** A map the platform already scores is rejected at export, so the trace never reaches `import-trace`. Hash fidelity does not require that rejection.

**Correction.** Reject unknown targets, bytes/raw targets, and comparisons `compute_validity` cannot perform. Allow volatile numeric targets when scorer compile accepts them. Cover that rule in A3. Keep i128 widening only where both sides are numeric and the scorer coerces the same way.

### 4. Improvement — `wram_digest` can silently become `frame_hash`

**Location.** [01](01-contracts-and-canonical-hash.md) `wram_digest`; [02](02-reference-workload-pr.md) A2.

**Evidence.** `frame_hash` is BLAKE3 of WRAM then the full framebuffer. The row column is specified as BLAKE3 of work RAM only. A2 never changes the picture while holding RAM fixed. A1 can still match `chain_a`.

**Failure mode.** Pixel changes split the finer column and the over-merge denominator, even though the feature projection did not change.

**Correction.** Add one A2 case: same WRAM and features, different completed framebuffer, all three row digests unchanged, `chain_hash` changed.

### 5. Improvement — privacy checks can miss the file or ban legal names

**Location.** [02](02-reference-workload-pr.md) A3.

**Evidence.** Successful rows must contain feature names and decoded integers. They must not contain cartridge or map paths, offsets, raw RAM, or framebuffer bytes. A3 scans stdout and stderr for path, name, and snippet sentinels.

**Failure mode.** A compiled-map debug dump writes offsets into the JSONL or a temp file and the test still passes. A feature-name sentinel fails the success path and gets removed from the assertion.

**Correction.** Scan stdout, stderr, the published JSONL, and any leftover temp file. Sentinels are the input paths, a YAML snippet, `meta.workload` / `meta.game_revision`, and an offset that is not a decoded value. Do not use feature names as canaries.

### 6. Improvement — B4’s generator and double-run CLI shape

**Location.** [02](02-reference-workload-pr.md) `examples/`; [05](05-execution-handoff.md) B4 shell.

**Evidence.** `crates/refwork-verify/tests/integration.rs` already calls `xtask::build_synth_rom`. Cargo examples cannot use dev-dependencies. This packet shows library `double_run` and `chain_a` (`double_run.rs:120-142`), not the `main.rs` flag or `--report` schema. The shell assumes `--script` and top-level `chain_a`.

**Failure mode.** `cargo run --example frame_export_fixture` fails if `xtask` is dev-only, or the Python check reads the wrong report field, while A1 is actually green.

**Correction.** Generate the bundle from the existing test or an xtask subcommand that already links `build_synth_rom`. Keep A1’s `double_run(..., nondet_test=false).chain_a` as the chain authority. In the shell, use the flag and JSON field `main.rs` uses today.

### 7. Improvement — width rule, region name, and the bytes-cell pattern

**Location.** [01](01-contracts-and-canonical-hash.md) map validity; [04](04-orchestrator-cli-and-traces.md) row check.

**Evidence.** Layout hashing writes a width only for `Bytes` (`compile.rs:641-643`). Scalar slices use compiled `width` (`decode.rs:47-48`). RW’s explicit `width` is `Option<u32>` (`refwork-featuremap/src/lib.rs:137`). Existing reads assume the region string `wram` at base 0 (`decode.rs:46-47`). [01](01-contracts-and-canonical-hash.md) requires `blake3:` plus 64 lowercase hex; [04](04-orchestrator-cli-and-traces.md) says only “bytes-digest”.

**Failure mode.** A redundant scalar `width` hashes a different slice than `compile`. A region other than `wram` is aliased onto the emulator buffer, or a `wram` feature is refused because the name was not pinned. `import-trace` accepts an arbitrary string in a feature cell. Duplicate names, if the parser does not already reject them, collapse in the JSON object and stay distinct in `proj_hash`.

**Correction.** Non-bytes types use derived width and reject a disagreeing explicit `width`. Bytes reject missing, zero, and widths that do not fit `u16`. The only readable region name is exactly `wram`; do not alias other names; unused declarations still enter the layout hash; a feature in any other region is a map error. Reject duplicate feature names if validation does not already. `import-trace` accepts a bytes cell only when it matches `blake3:` and 64 lowercase hex, otherwise an integer or `null`.
