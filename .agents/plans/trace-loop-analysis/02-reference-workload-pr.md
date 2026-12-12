# 02 — PR A: reference-workload per-frame exporter

Goal: deliver reference-workload-muj9 with the exact [row and hash contracts](01-contracts-and-canonical-hash.md). Prerequisite: A0 oracle evidence before claiming canonical correctness. This plan does not authorize edits to the read-only sibling during planning.

## Existing insertion points and proposed files

| Surface | Change |
| --- | --- |
| `crates/refwork-verify/src/main.rs:87` | Add hand-rolled `frame-export` dispatch, parser and help with fixed `--padlog` spelling |
| `crates/refwork-verify/src/lib.rs:20` | Export proposed frame_export API plus narrow FrameProjector/FrameProjection types; keep internal codecs private |
| `crates/refwork-verify/src/frame_export.rs` (new) | `FrameExportOptions`, `FrameRowV1`, `FrameExportSummaryV1`, `export_frames`; replay and atomic file ownership. Public FrameProjector::compile(map) and project_wram(wram) return FrameProjection (layout/projection ID, three hashes and feature maps); the exporter and arbitrary-WRAM integration vectors use this same production seam |
| `crates/refwork-verify/src/projection.rs` (new) | Validated map, checked slices, typed decoder/guards and canonical/hash encodings; keep this small instead of creating a generalized feature platform |
| `crates/refwork-verify/tests/frame_export.rs` (new) | Library and real CLI acceptance tests |
| `crates/refwork-verify/tests/canonical_projection.rs` (new) | Independent scorer goldens and encoding regressions |
| `crates/refwork-verify/examples/` (new directory under existing crate) | Synthetic smoke-bundle generator described in handoff |
| `docs/frame-export.md` (new under existing docs) | CLI, row/digest definitions, numbering, failures and provenance; synthetic examples only |

`refwork-verify/Cargo.toml` already has serde, serde_json and blake3; do not add a new runtime dependency or scorer checkout. Workspace membership is already `crates/*`. Regenerate Cargo.lock only if actual dependency resolution changes, and keep `--locked` gates valid.

## Replay and lifecycle

Keep the existing double-run and map-check code outside this change. A dedicated streaming exporter loop follows `double_run.rs:64-114`: Cartridge::from_rom with no operator identity in diagnostics; WRAM_INIT_BYTE; the same RegionBuffers, Core construction and framebuffer initialization; hold-last-pad policy; `run_one_frame`; fault check; completed framebuffer blit; `frame_hash(wram, framebuffer)`; `chain_update` starting at zero. Load padlogs with the same refwork_script::parse text parser used by cmd_double_run (main.rs:1250); do not invent a second file decoder. Use existing refwork-hash functions. Do not expose or honor double-run's nondeterminism test hook. Keep no per-frame RAM/framebuffer copies or chain vector after each row is serialized. Memory is bounded by emulator state, compiled map, feature maps and one row, apart from the already parsed padlog.

The emitter owns the file and serializes fixed-order structs plus sorted feature maps. The CLI alone prints the summary after file publication. Library calls return the summary as data and do not print. Stdout must be empty on failure; progress, decoded data and usage failures do not pollute the successful summary stream. Never call existing fault printers that include raw data, paths or feature offsets.

Validate input arguments and map before creating output. Reject duplicate/unknown flags, missing values, invalid frame counts and output aliases of the cartridge/map/padlog, including symlinks and hard links to existing files. Use file identity where applicable rather than string comparison. Create a unique adjacent temporary file using exclusive creation; do not use a fixed `.partial` name that can overwrite another run. Flush and sync rows, then atomically rename to the requested output. Preserve a preexisting output on any pre-publication failure. Remove the temporary file on ordinary failure. An orphan from a crash is not resumable; rerun from power-on. Never read or truncate an output to resume.

Report a nonzero status with stable categories and frame/line numbers where useful. Usage/input validation exits 2; emulator/decode/I/O errors exit 1. Wrap underlying errors without echoing argv, cartridge/map paths, YAML excerpts, validation path/detail text, feature offsets, raw bytes or Debug-formatted faults. Parse errors can contain source snippets, so sanitize them too. Zero-frame success follows the contract. If rename succeeds but stdout later breaks, exit failure while leaving the already-published valid output; document this unavoidable file/stdout transaction boundary.

## Ordered implementation and acceptance

1. Compile checked map slices, exact decoder and guards; land oracle vectors and A0 checks in the same PR.
2. Implement the streaming power-on loop and typed row/summary writer, then wire the exact CLI.
3. Add a synthetic bundle generator for the cross-repo smoke, CLI integration coverage and documentation.

Gate A1 is a synthetic cartridge from existing `xtask::build_synth_rom` plus a generated map. Invoke the real binary twice and compare JSONL byte for byte and summaries byte for byte. Assert exactly six row keys in the specified order and every feature in exactly one stability map. Assert one compact stdout line, four summary keys and no header/summary in JSONL. Compare summary `chain_hash` against unperturbed `double_run(...).chain_a` with matching frame overrides. Test omitted/zero/one/shorter/longer overrides, zero actual frames and empty padlog with a positive override. Also invoke the real double-run CLI on the identical padlog file and compare its --report chain_a with the frame-export stdout chain_hash inside PR A CI with REFWORK_NONDET_TEST removed from the child environment; B4 is not the first CLI parity check. Existing double-run tests remain unchanged and pass.

Gate A2 asserts literal expected decoded values and validity masks independently of canonical/digest checks: include BCD digit-pair order, unsigned high-bit guard inputs, signed boundary comparisons and a guard whose referenced field is itself invalid. Canonical raw-byte parity cannot prove numeric decoding. Gate A2 covers each scalar family, unsigned big-endian high-bit values, signed minima, BCD decimal, false-guard malformed BCD as null, valid/guard-input malformed BCD failure, bytes with equal XOR but different content, guard-false nulls and nonchained guards. Volatile-only changes alter `feat_digest` while leaving canonical identity unchanged. An invalid stable field's raw-byte change can change `proj_hash` while its row remains null. Whole-RAM changes outside the map alter only `wram_digest` among row identity fields. Also hold WRAM/features fixed while changing only a synthetic completed framebuffer: all three row digests remain equal, while frame_hash/replay chain changes. Compute expected feature digests independently from the emitted maps using the documented encoding; do not test only the writer against itself.

Gate A3 explicitly tests direct-path, symlink and hard-link output aliases across all three input roles: exit 2, empty stdout, unchanged input bytes and no temporary output. Gate A3 injects malformed map/padlog/cartridge, validation errors, unavailable regions, overflow/bounds/unsupported bytes width, emulator faults and failed output writes. Assert nonzero, no success summary, old output preserved where publication did not happen, and no leaked path, offset, source text, raw memory or framebuffer data. Search stdout, stderr, published JSONL and any unexpectedly leftover temporary output for sentinel input paths, YAML snippets, map metadata identity strings and an offset sentinel distinct from decoded values. Feature names are required output and must not be used as forbidden canaries. Cleanup failure itself fails the test. All tests use synthetic inputs; no private fixture is required to merge.

Run targeted gates and the exact complete per-PR CI commands in [05-execution-handoff.md](05-execution-handoff.md) on the existing matrix. No CI workflow change is expected. If implementation requires `.github` changes, stop that expansion for Matt's review and document why existing workspace tests cannot cover it. Rollback is reverting PR A; no persisted emulator state or service migration exists. No feature flag, compatibility shim or backfill is needed.
