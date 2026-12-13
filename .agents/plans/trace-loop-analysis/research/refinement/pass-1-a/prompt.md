Improve this selected implementation design; preserve user outcome and constraints. Do not implement, use tools, delegate, invoke skills or edit files. Trace it as a coding agent. Map explicit requirements to plan locations/acceptance, then findings: priority blocking/improvement, location, evidence/gap, failure mode, correction. Prefer smaller corrections. Another architecture only for a hard constraint. No style-only findings. Say No material findings if applicable. Two focused packets split oversized source evidence; both contain the identical complete numbered plan and verbatim request. Review the named focus; the other packet covers complementary source. Pending panel workflow is not a product blocker. Keep findings under 2200 words.

FOCUS: PR A: exporter, canonical encoding, exact decoder, replay, privacy, oracle, cross-repo ownership

# Verbatim user request
Use $implementation-plan with plan name `trace-loop-analysis` for this repository (preestablished/exploration-orchestrator; cwd is the repo root; branch feat/trace-loop-analysis, fresh from origin/main). The plan also covers work in the sibling repository preestablished/reference-workload, checked out read-only for you at ../rw-frame-export (branch feat/padlog-frame-export, fresh from origin/main); read it, do not edit it. PLANNING ONLY: create the plan under .agents/plans/trace-loop-analysis/. Do not modify source code, do not commit or push, do not open a PR. Do not ask questions; all context is below. Run the full skill workflow, including the three-seat panel (Opus via claude, Sol via codex, Grok via grok) for proposals and refinement, using the skill's panel.py helper. Pass --timeout 1800 to panel.py from the start, and run long panel calls in the background and poll (wait longer than the timeout plus the 30-second auth check). If Grok times out or hits an internal CLI error, retry once with a new output directory; if a packet is too large, split it. A seat failing for reasons other than explicit usage exhaustion is a blocker, not something to replace with a native subagent. Model routing: each model only through its own subscription's CLI; never use opencode; do not use Fable or Astra.
The plan must split the work into two PR packages (reference-workload exporter; exploration-orchestrator schema + orch-graph CLI + import-trace), with gates for each repo and an execution handoff file listing the exact CI-equivalent commands per repo.
At the end print: plan status (Ready or Blocked), plan path, chosen design in plain terms, seat statuses (with retries/splits), and any open questions that truly need Matt.

## Goal (bean exploration-orchestrator-d6ap, expanded scope; linked bean reference-workload-muj9)
Make the merged offline loop analyzer usable on recorded traces, outside Rust tests:
1. reference-workload: a per-frame exporter that replays a recorded padlog through the reference emulator and writes one JSONL row of decoded state per frame. It needs an operator-supplied cartridge image and feature map at run time; neither ever enters the repo.
2. exploration-orchestrator: the d6ap deliverable (a versioned exploration-DAG export schema plus an orch-graph CLI with export and analyze) and a frame-chain to GraphInput adapter (orch-graph import-trace) that feeds the existing loop_analysis::analyze().
Two PRs, one per repo. The plan lives in exploration-orchestrator under .agents/plans/trace-loop-analysis/ and covers both.

## What already exists (verify against the code)
- exploration-orchestrator: crates/orch-server/src/loop_analysis.rs (GraphInput, GraphNode, GraphObservation, ScanCoverage, LoopReport, load_graph, analyze), merged in PR #2; docs/loop-detection.md. GraphInput/LoopReport have no serialization and there is no CLI. bean d6ap text: "documented, versioned schema: nodes (id, parent, depth, canonical hash, snapshot ref, DHILOG segment ref, attrs), edges (tree / duplicate back-edge, action or choice label, batch/job keys), optional selection-log records; deterministic ordering. CLI: orch-graph export, orch-graph analyze <file> (SCCs, attractors, witnessed cycles). Acceptance: export->import->analyze yields an identical LoopReport on the synthetic corridor fixture; byte-identical export across two runs; unknown schema version rejected; golden fixture + schema doc checked in; no workload-specific fields in the schema."
- reference-workload: crates/refwork-emu (Core, Cartridge, RegionBuffers), crates/refwork-featuremap (parse_feature_map; features have stability stable|volatile, valid_when, discretize), crates/refwork-verify (decode.rs read_feature_value/is_valid; map_check.rs shows the replay loop over a PadLog; double_run.rs computes the replay chain hash with refwork-hash frame_hash/chain_update), crates/refwork-script (PadLog). feature-maps/demo-game.yaml is the only committed (placeholder) map.
- The platform canonical state hash: find where the exploration platform actually computes the canonical state hash over the feature projection (look in this workspace and sibling repos: state-scorer, snapshot-store, exploration-orchestrator, reference-workload refwork-dh-client). The exporter must reproduce that canonical hash faithfully (same projection, same discretization, same hash function and encoding) or the plan must explain precisely why it cannot and what it uses instead. This matters: the over-merge measurement is meaningless if the exported hash is not the platform's hash.

## Fixed CLI contracts (a private runner outside the repo calls these exactly; keep them)
reference-workload, new subcommand:
  refwork-verify frame-export --rom <cartridge-file> --map <feature-map.yaml> --padlog <padlog> --out <rows.jsonl> [--frames <n>]
  - Replays from power-on exactly like double-run/map-check do. Writes one JSON object per line per frame, in frame order, deterministic key order:
    {"frame":<u64>, "proj_hash":"<hex canonical projected hash>", "feat_digest":"<hex digest of all decoded features, stable and volatile, invalid as null>", "wram_digest":"<hex digest of full work RAM>", "stable":{<name>:<value or null when valid_when is false>}, "volatile":{<name>:<value or null>}}
  - Never writes raw memory bytes or framebuffer bytes, never prints the cartridge path or feature offsets.
  - Prints exactly one JSON summary line on stdout: {"schema_version":1,"frames":<n>,"chain_hash":"<hex, identical to refwork-verify double-run chain_a for the same padlog>","projection":"<id of the canonical projection used>"}.
  - Byte-identical rows across two runs.
exploration-orchestrator, new bin crate (crates/orch-graph or bins/orch-graph):
  orch-graph export ... (as d6ap specifies; reads a quiesced store like load_graph)
  orch-graph analyze <graph.json> [--out <report.json>]   (LoopReport as JSON: vertices, cyclic SCCs with witnesses, terminal SCCs, attractor candidates, counts, coverage)
  orch-graph import-trace --rows <rows.jsonl> --out <graph.json> [--hash proj_hash|feat_digest|wram_digest] [--collapse-runs]
  - import-trace builds a single-path graph: one node per visit; with --collapse-runs, consecutive frames with the same hash are one visit (so a cycle means the trace left a state and came back). Each node's parent is the previous visit. Record frame ranges per node as generic attrs. Coverage marks the scan complete. The plan must handle the trivial end-of-trace terminal component (a linear trace always ends in a terminal component) so attractor candidates are qualified, not overstated.

## Over-merge (NOT product code)
The over-merge computation on real traces is an offline analysis script and report outside both repos (bean exploration-orchestrator-ekb2 stays blocked). The product code only has to emit enough per-frame data: canonical projected hash, full decoded feature vector, full-RAM digest. Metric (from ekb2): numerator = pairs of distinct frames or visits that share a projected hash but differ under a finer projection; denominator = all pairs sharing the projected hash; reported per projection level.

## Constraints
- No users, no back-compat, no feature flags.
- Clean-room: no game or ROM identity, RAM offsets, private paths, hostnames or absolute home paths anywhere in committed files, plan text, PR text or test fixtures. Tests use synthetic fixtures only (a synthetic cartridge/program and synthetic feature map, as existing tests do).
- Don't change CI workflow files unless strictly necessary; changing .github/ makes the PR need Matt's review.

# Selected rationale
Versioned DTO separates external schema from storage/analyzer internals. Shared store scan avoids divergent facts; dedicated exporter loop avoids unrelated replay refactor. Pinned oracle proves locally reproduced canonical encoding without third PR/CI dependency. One node/edge authority derives GraphInput. Complete trace coverage is separate from finite-recording interpretation.

# Full plan snapshot
# Plan file: 00-overview.md
# Trace loop analysis

Status: Blocked — selected plan awaiting required three-seat refinement, no product decision outstanding.

Planning only. No implementation, source edits, commits, pushes or PRs occurred. All writes are confined to `.agents/plans/trace-loop-analysis/`; the sibling reference-workload checkout remains read-only. The user's explicit planning-only instruction overrides the general AGENTS session-push protocol. `bn prime` and governing beans were read; mutating bn commands also commit/push their separate hub, so none ran.

## Application context

```json
{
  "application_context": {
    "has_active_users": false,
    "backward_compatibility_required": false,
    "feature_flags": "not-applicable",
    "confirmation_digest": "59566359c88eb5fdee77fa58d772fd564a7a36d3d4a54683e1d1276c67c9d03d",
    "confirmed_at": "2026-12-12T00:00:00Z"
  }
}
```

Matt supplied “No users, no back-compat, no feature flags” in the request on 2026-12-12. The timestamp uses midnight UTC to represent that calendar date, not a claimed exact message time. No migrations, compatibility layers or feature flags are planned.

## Outcome and change model

Change type: additive host tooling and interchange schema, with a shared loader refactor. Two implementation PRs make recorded traces usable through the merged offline analyzer:

1. reference-workload replays operator-supplied cartridge/map/padlog from power-on and emits deterministic frame rows with the actual scorer canonical hash, decoded feature vector digest and full-RAM digest. The one-line summary reproduces double-run's chain.
2. exploration-orchestrator exports a versioned generic exploration graph, validates/imports it, exposes orch-graph export/analyze/import-trace, and calls existing loop_analysis::analyze. A trace becomes parented visits with optional equal-run collapsing; reports explicitly qualify finite-recording closure.

```
runtime cartridge + map + padlog -> frame-export -> JSONL rows
  -> import-trace -> versioned graph -> checked GraphInput -> analyze -> report JSON
quiesced simulation journal -> shared store scan -> versioned graph -> same analyzer
```

There is no shared build dependency between the PRs. No source, CI or API change is proposed in state-scorer, snapshot-store or refwork-dh-client. Over-merge measurement/report stays outside both repositories; exploration-orchestrator-ekb2 remains blocked.

## Grounded findings and selected design

EO revision `977226cdde945fe93cc9dedb7a135ed451170266`, branch feat/trace-loop-analysis. RW revision `dc7352e64a03c15c4750689b7180313cc3e843b0`, branch feat/padlog-frame-export. Both were clean before plan artifacts. [Research brief](research/brief.md) records relevant revisions and clean-inventory hashes. [Supplement](research/supplement.md) resolves type/parser details discovered after initial proposal dispatch.

The scorer canonical hash is BLAKE3 over its domain, stable-layout digest and raw stable-feature slices in authored order. Binning and validity do not modify it. Worker execution chains and storage content references are distinct identities. RW can reproduce the normative encoding directly from its map and WRAM; there is no evidence gap requiring a substitute hash. Independent vectors from the pinned scorer are an implementation acceptance gate.

GraphInput omits rich stored metadata and analyze assumes validated endpoints. Use an explicit version 1 DTO, one authoritative nodes/edges document, checked conversion and a shared store scan with load_graph. This preserves rich exports and unresolved observations while keeping analyzer/storage formats separately owned. A dedicated streaming exporter avoids a broader double-run refactor. Existing safe byte-feature digest convention covers bytes without raw-memory output. See [selection and alternatives](research/decision.md).

Export's concrete source is the existing read-only persisted simulation journal. The generic SnapshotStoreClient export library works with current store implementations; production transport is absent and is not promised here. Recorded workload traces use import-trace independently. Selection-log schema is optional; no durable producer exists, so store export records null rather than inventing evidence.

## Measurable acceptance

| User outcome | Package and gate |
| --- | --- |
| Actual canonical projected hash, not a similar hash | 01 A0 differential oracle and fixed vectors |
| Exact frame CLI, stable/volatile/null/full-RAM columns, summary and replay chain | 02 A1–A3, including empty/extended recordings and output privacy |
| Versioned generic DAG with nodes, refs, attrs, labeled tree/duplicate edges and optional selections | 03 B1/B2, schema doc + synthetic golden |
| export→parse→analyze identical complete LoopReport, deterministic bytes, unknown version rejected | 03 B1/B2 and real bin export tests |
| Fixed analyze/import-trace CLIs, all hash modes, visit ranges and collapsing | 04 B3 and 05 B4 |
| Complete file scan with qualified trivial terminals and observed attractor candidates | 04 B3 report interpretation tests |
| Two independently mergeable repo packages, CI-equivalent handoff | 05 exact existing per-repo/matrix gates and B4 |

## Review coverage and snapshot

All three initial proposals completed through their own subscription CLIs: Opus/claude (reported claude-opus-5-5), Sol/codex (requested gpt-6.1-sol, no independently returned model identity) and Grok/grok (grok-4.7). Sol completed one bounded divergence pass; architecture converged on DTO ownership. No retries, usage-limit replacements or packet splits in proposals. A plan-local copy of the skill helper routes Grok to the user-required CLI; its changes and doctor result are recorded in [panel routing](research/panel-routing.md). No opencode or other model family was used.

Refinement packet(s), final reviewed SHA-256 and dispositions will be recorded here after review. Initial proposal packet SHA-256 is `47e2c59b854e4af2fa1e1a4b9d10264dbf9b6f64d3c2e84cd36432a0dd3f4eb8`.

## Risks, gates and decisions

Canonical duplication needs independently generated scorer vectors; A0 blocks PR A acceptance on mismatch. Finite traces reveal recorded transitions, not all possible inputs. Trace ScanCoverage is complete while source/report interpretation records the recording boundary; do not use unknown_tail to imply unseen actions. Strict file validation protects the analyzer's unchecked internals. Store quiescence is an explicit operator precondition. File publication and stdout cannot be one atomic transaction; retain a valid published file if summary output fails.

Blocking planning item: complete and disposition all three refinement seats, with one focused follow-up if material changes remain. Owner: planning caller; exact unblock evidence is successful CLI responses against the final snapshot and evidence-backed dispositions. No question currently needs Matt. Ordinary implementation choices have been resolved in the numbered files. A new third-repo dependency or unavoidable workflow change would require Matt's scoped review during later execution.

## Document map and execution ownership

- [01 Contracts and canonical hash](01-contracts-and-canonical-hash.md): file boundary, exact encoding and scorer-oracle gate.
- [02 Reference-workload PR A](02-reference-workload-pr.md): exporter implementation surfaces, replay, decoding and error tests.
- [03 Orchestrator schema/store PR B](03-orchestrator-schema-and-store.md): shared scan, graph DTO, validation and round-trip gates.
- [04 Orchestrator CLI/traces PR B](04-orchestrator-cli-and-traces.md): concrete CLIs, visit mapping and qualified reports.
- [05 Execution handoff](05-execution-handoff.md): ordered two-PR delivery, exact per-repo CI-equivalent commands, integration recipe and definition of done.

Canonical tracker ownership: exploration-orchestrator-d6ap owns PR B and the umbrella plan; reference-workload-muj9 owns PR A. No external request was created or accepted in this session. Those existing issues, not this planning status, track execution. Neither issue is closed by producing a plan. Source checks and panel runs occurred; implementation tests, builds and CI have not run.


# Plan file: 01-contracts-and-canonical-hash.md
# 01 — Freeze the two-repository boundary and prove canonical identity

Goal: freeze the rows consumed by the private runner before either PR implements downstream logic. Prerequisites are the overview revisions, confirmed application context, and runtime-only operator inputs. Every named file or symbol below that does not already exist is proposed.

## Ownership and dependency contract

PR A belongs to reference-workload-muj9 in reference-workload. It owns replay, validated feature reads and JSONL. PR B belongs to exploration-orchestrator-d6ap in exploration-orchestrator. It owns the generic graph document, store scan/export, trace import and report JSON. They exchange files and have no Cargo dependency on one another. State-scorer is a read-only oracle, not a third PR or a required new CI checkout. Snapshot-store and refwork-dh-client need no changes.

The existing beans are canonical tracker locations. No new request was filed: `bn request list --json` returned none in EO. The concrete consumer is the private runner described by Matt and the existing `loop_analysis::analyze`; prospective downstream DAG consumers in d6ap do not add scope. Matt owns any later expansion requiring another repo or a CI workflow change. An actual canonical mismatch blocks PR A until the implementation agent supplies matching oracle vectors or records the precise incompatibility; never substitute a different hash. No current product question needs Matt.

## Fixed frame-export contract

```
refwork-verify frame-export --rom <cartridge-file> --map <feature-map.yaml> --padlog <padlog> --out <rows.jsonl> [--frames <n>]
```

One compact UTF-8 JSON object and LF per successful frame, fixed top-level order: `frame`, `proj_hash`, `feat_digest`, `wram_digest`, `stable`, `volatile`. The feature maps use lexicographic name order, integer JSON values, `null` when invalid, and `"blake3:<64 lowercase hex>"` for valid bytes features. Digest representations of bytes features follow the existing `phase4_capture_export::decode` precedent; they are content fingerprints, not raw decoded byte arrays. Every declared feature occurs exactly once in its stability map, including invalid and bytes features. All digest fields are 64 lowercase hex digits.

Row `frame=0` describes the state after the first `run_one_frame`, at the same instant as double-run's first frame hash. Omitted `--frames` or `--frames 0` means padlog length, matching `double_run`. A positive override runs exactly that many frames. Past the padlog, hold its last pad; an empty padlog uses zero pads for a positive override. Zero actual frames gives an empty JSONL and an all-zero replay chain.

Stdout after successful file publication contains exactly this one compact JSON line, in this key order:

```
{"schema_version":1,"frames":<u64>,"chain_hash":"<hex>","projection":"determinism.state-scorer.canonical.v1:<stable-layout-hex>"}
```

The projection ID binds the algorithm and actual runtime stable layout. The map and cartridge are operator-supplied; never copy either into the repository. Tests generate their synthetic equivalents. JSONL has no summary/header row. `import-trace` receives rows only, so it records `hash_basis` but cannot authenticate the map/layout ID from the separate summary. Operator provenance must retain that summary alongside the rows; the CLI does not infer missing projection provenance.

## The actual platform hash

Verified at state-scorer `64b9084d7bc6628651a2cc15cc0852d130e41f78`:

- `scorer-features/src/compile.rs:619` builds the stable layout hash.
- `scorer-novelty/src/hash.rs:22` computes canonical identity.
- `scorer-novelty/src/pipeline.rs:47` uses it for duplicate identity, separately from cell discretization.
- EO `crates/orch-server/src/experiment.rs:2771` copies scorer `result.state_hash` into node attrs. `loop_analysis.rs:327` reads it.
- Snapshot/page/log content IDs and HypervisorWorker execution chains are different identities. `refwork-dh-client` transports the worker API; it does not implement scorer projection hashing.

Proposed `projection.rs` must encode the following bytes exactly. `str(s)` means UTF-8 byte length as u32 LE followed by the bytes; every length/cast must be checked.

| Digest | Exact byte sequence before BLAKE3-256 |
| --- | --- |
| Stable layout | ASCII `determinism.state-scorer.stable-layout.v1`; for every declared region in authored order: `str(name)`, size u64 LE; for every stable feature in authored order: `str(name)`, `str(region)`, authored region-relative offset u64 LE, `str(type-name)`, and only for `bytes`, width u16 LE |
| `proj_hash` | ASCII `determinism.state-scorer.canonical.v1`; 32 raw stable-layout hash bytes; each stable feature's raw captured bytes in authored feature order |
| `feat_digest` | ASCII `refwork.frame-export.features.v1`; compact deterministic JSON bytes of a struct with `stable` then `volatile`, using exactly the name/value/null maps written to the row |
| `wram_digest` | All work RAM bytes, once, in address order; plain BLAKE3-256 |
| Bytes feature value | `blake3:` followed by lowercase hex BLAKE3-256 of that feature's full raw slice |

Do not lexically sort regions or features for either canonical hash. Only output feature-object keys are sorted. Type names are exactly RW's serialized names (`u8`, explicit endian scalar names, `bitflags8`, `bitflags16le`, `bitflags32le`, `bcd8`, `bcd16le`, `bytes`), verified against scorer `FieldType::name` at `scorer-features/src/lib.rs:87`. Region sizes and offsets are u64; bytes width is u16. Captured buffer packing only locates each slice; it does not add bytes or padding to the canonical stream.

Discretization does **not** affect canonical identity. `valid_when` does **not** mask canonical bytes, even when the row shows null. Do not hash novelty cells, binned integers, JSON values, framebuffer, map YAML text, map metadata, or whole RAM into `proj_hash`. Declared region metadata still participates in layout binding, including unused region declarations. A map with reads outside available WRAM is rejected before replay; unused declarations need not be read.

`feat_digest` is complete for the exported decoded vector, with invalid values null. It need not refine canonical equivalence: canonical identity still sees raw stable bytes hidden by nulls. Full-RAM equality implies the same canonical hash under the same map, but cross-map comparisons require matching projection provenance. The external metric can compare conditional pairwise disagreements; do not claim a universal strict hierarchy between all three columns.

## Decoder and map validity

Use `parse_feature_map`; reject both parser errors and nonempty returned validation errors. Compile all feature reads and guards once. Accept only reads from the actual `wram` region; never silently alias another named region to WRAM. Check nonnegative offsets, checked offset-plus-width, declared region bounds and actual buffer bounds. Reject unresolved/zero/overlarge byte widths, including widths that do not fit the scorer's u16 contract. Reject unknown, volatile or bytes-valued guard references. There is no zero-fill fallback.

Proposed `ExactValue` covers signed integer, unsigned integer, flags and bytes digest. Decode unsigned big-endian as unsigned, signed values with sign extension, and BCD decimal using validated nibbles and scorer digit-pair order. Invalid BCD is an error even for a guard-false feature, matching scorer decode-before-validity. Evaluate leaf guards against the complete decoded values with all guard inputs treated as valid; do not chain null masks. Numeric comparisons may widen to i128. `compute_validity` at scorer `predicate.rs:494` verifies this interpretation. Never route export through the unchecked `read_feature_value` or unchanged `decode_packed` BCD path.

## Blocking implementation gate A0: independent canonical vectors

Create proposed `tests/canonical_projection.rs`, synthetic fixtures and fixture provenance under the existing `crates/refwork-verify/tests/` parent. Goldens must contain literal expected stable-layout and canonical hashes generated from the actual pinned scorer, not from the new RW implementation. Cover reordered features/regions, volatile-only changes, stable changes under false guards, metadata/discretization-only edits, signed/endian/BCD/bytes fields and unused region declarations. Include at least one reordered extraction layout to prove raw-byte lookup rather than concatenated capture-buffer hashing. Differentiate vector construction from CLI rejection of unavailable regions.

Add an ignored integration test `differential_against_pinned_scorer` in `canonical_projection.rs`. It reads `STATE_SCORER_REPO`, verifies the exact Git revision and clean relevant source inventory, and creates a disposable standalone oracle Cargo project in test scratch with path dependencies on the read-only `scorer-features` and `scorer-novelty` crates and a separate target directory. Its small generated driver uses existing `parse_feature_map`, `compile`, `ExtractRange` and `canonical_hash` over the very same synthetic vector cases; compare oracle hashes to both literal goldens and the new RW implementation. Do not modify state-scorer or add this path dependency to RW's production workspace/CI. Record vector construction, expected outputs and oracle revision in proposed `tests/fixtures/canonical-projection/README.md`, with the exact portable invocation in the handoff. This opt-in oracle test fails clearly if the checkout/revision is unavailable; normal CI runs committed literal-vector tests without it. A0 is satisfied only by a real differential run and literal vectors in normal tests. Stop PR A on any mismatch; resolve encoding instead of relabeling a substitute hash.

Acceptance: `cargo test --locked -p refwork-verify --test canonical_projection` checks literal values, not only repeatability. It runs without state-scorer after vectors are committed. All numeric coordinates in synthetic maps are generated fixture data; never transcribe operator map offsets.


# Plan file: 02-reference-workload-pr.md
# 02 — PR A: reference-workload per-frame exporter

Goal: deliver reference-workload-muj9 with the exact [row and hash contracts](01-contracts-and-canonical-hash.md). Prerequisite: A0 oracle evidence before claiming canonical correctness. This plan does not authorize edits to the read-only sibling during planning.

## Existing insertion points and proposed files

| Surface | Change |
| --- | --- |
| `crates/refwork-verify/src/main.rs:87` | Add hand-rolled `frame-export` dispatch, parser and help with fixed `--padlog` spelling |
| `crates/refwork-verify/src/lib.rs:20` | Export proposed `frame_export` API; keep decoder/projection helpers crate-private |
| `crates/refwork-verify/src/frame_export.rs` (new) | `FrameExportOptions`, `FrameRowV1`, `FrameExportSummaryV1`, `export_frames`; replay and atomic file ownership |
| `crates/refwork-verify/src/projection.rs` (new) | Validated map, checked slices, typed decoder/guards and canonical/hash encodings; keep this small instead of creating a generalized feature platform |
| `crates/refwork-verify/tests/frame_export.rs` (new) | Library and real CLI acceptance tests |
| `crates/refwork-verify/tests/canonical_projection.rs` (new) | Independent scorer goldens and encoding regressions |
| `crates/refwork-verify/examples/` (new directory under existing crate) | Synthetic smoke-bundle generator described in handoff |
| `docs/frame-export.md` (new under existing docs) | CLI, row/digest definitions, numbering, failures and provenance; synthetic examples only |

`refwork-verify/Cargo.toml` already has serde, serde_json and blake3; do not add a new runtime dependency or scorer checkout. Workspace membership is already `crates/*`. Regenerate Cargo.lock only if actual dependency resolution changes, and keep `--locked` gates valid.

## Replay and lifecycle

Keep the existing double-run and map-check code outside this change. A dedicated streaming exporter loop follows `double_run.rs:64-114`: Cartridge::from_rom with no operator identity in diagnostics; WRAM_INIT_BYTE; the same RegionBuffers, Core construction and framebuffer initialization; hold-last-pad policy; `run_one_frame`; fault check; completed framebuffer blit; `frame_hash(wram, framebuffer)`; `chain_update` starting at zero. Use existing refwork-hash functions. Do not expose or honor double-run's nondeterminism test hook. Keep no per-frame RAM/framebuffer copies or chain vector after each row is serialized. Memory is bounded by emulator state, compiled map, feature maps and one row, apart from the already parsed padlog.

The emitter owns the file and serializes fixed-order structs plus sorted feature maps. The CLI alone prints the summary after file publication. Library calls return the summary as data and do not print. Stdout must be empty on failure; progress, decoded data and usage failures do not pollute the successful summary stream. Never call existing fault printers that include raw data, paths or feature offsets.

Validate input arguments and map before creating output. Reject duplicate/unknown flags, missing values, invalid frame counts and output aliases of the cartridge/map/padlog, including symlinks and hard links to existing files. Use file identity where applicable rather than string comparison. Create a unique adjacent temporary file using exclusive creation; do not use a fixed `.partial` name that can overwrite another run. Flush and sync rows, then atomically rename to the requested output. Preserve a preexisting output on any pre-publication failure. Remove the temporary file on ordinary failure. An orphan from a crash is not resumable; rerun from power-on. Never read or truncate an output to resume.

Report a nonzero status with stable categories and frame/line numbers where useful. Usage/input validation exits 2; emulator/decode/I/O errors exit 1. Wrap underlying errors without echoing argv, cartridge/map paths, YAML excerpts, validation path/detail text, feature offsets, raw bytes or Debug-formatted faults. Parse errors can contain source snippets, so sanitize them too. Zero-frame success follows the contract. If rename succeeds but stdout later breaks, exit failure while leaving the already-published valid output; document this unavoidable file/stdout transaction boundary.

## Ordered implementation and acceptance

1. Compile checked map slices, exact decoder and guards; land oracle vectors and A0 checks in the same PR.
2. Implement the streaming power-on loop and typed row/summary writer, then wire the exact CLI.
3. Add a synthetic bundle generator for the cross-repo smoke, CLI integration coverage and documentation.

Gate A1 is a synthetic cartridge from existing `xtask::build_synth_rom` plus a generated map. Invoke the real binary twice and compare JSONL byte for byte and summaries byte for byte. Assert exactly six row keys in the specified order and every feature in exactly one stability map. Assert one compact stdout line, four summary keys and no header/summary in JSONL. Compare summary `chain_hash` against unperturbed `double_run(...).chain_a` with matching frame overrides. Test omitted/zero/one/shorter/longer overrides, zero actual frames and empty padlog with a positive override. Existing double-run tests remain unchanged and pass.

Gate A2 covers each scalar family, unsigned big-endian high-bit values, signed minima, BCD decimal/invalid nibble, bytes with equal XOR but different content, guard-false nulls and nonchained guards. Volatile-only changes alter `feat_digest` while leaving canonical identity unchanged. An invalid stable field's raw-byte change can change `proj_hash` while its row remains null. Whole-RAM changes outside the map alter only `wram_digest` among row identity fields. Compute expected feature digests independently from the emitted maps using the documented encoding; do not test only the writer against itself.

Gate A3 injects malformed map/padlog/cartridge, validation errors, unavailable regions, overflow/bounds/unsupported bytes width, emulator faults and failed output writes. Assert nonzero, no success summary, old output preserved where publication did not happen, and no leaked path, offset, source text, raw memory or framebuffer data. Search both stdout and stderr for test sentinel path/name/snippet strings. All tests use synthetic inputs; no private fixture is required to merge.

Run targeted gates and the exact complete per-PR CI commands in [05-execution-handoff.md](05-execution-handoff.md) on the existing matrix. No CI workflow change is expected. If implementation requires `.github` changes, stop that expansion for Matt's review and document why existing workspace tests cannot cover it. Rollback is reverting PR A; no persisted emulator state or service migration exists. No feature flag, compatibility shim or backfill is needed.


# Plan file: 03-orchestrator-schema-and-store.md
# 03 — PR B: graph schema and quiesced-store export

Goal: implement d6ap's portable graph document without exposing the durable storage format as a wire contract. Prerequisites: the cross-repo row contract and this graph contract are frozen. PR B includes [04](04-orchestrator-cli-and-traces.md) and its gates; do not split these into additional PRs.

## Change surface and ownership

Existing `crates/orch-server/src/loop_analysis.rs` defines the analyzer types and loader. Existing `transition_log.rs` owns crate-private V2 batches, decisions and seals. Existing `orch-clients/src/snapshot_store.rs:50` defines NodeMeta, and `orch-driver/src/node_attrs.rs` decodes canonical state identity and originating burst. Keep durable codecs crate-private.

Add proposed `crates/orch-server/src/graph_schema.rs` with `ExplorationGraphV1`, `GraphNodeV1`, `GraphEdgeV1`, `GraphSourceV1`, `SelectionRecordV1`, `Hex32`, `validate` and `to_graph_input`. Add proposed `graph_export.rs` for `export_graph<S: SnapshotStoreClient>`. Export these modules from existing `src/lib.rs`; serde is present and serde_json is a workspace dependency. Add serde_json to orch-server's manifest. Proposed DTOs own explicit field order, hex/enum codecs and checked numeric conversions, rather than adding serde to every analyzer type.

Extract a private `scan_store` from existing `load_graph` that retains original NodeMeta rows, decoded batches and ScanCoverage through one checkpoint-bounded scan. Both `load_graph` and `export_graph` consume those same verified facts. Preserve existing loader signature, bounds, transition version checks, experiment/config scope, tree validation, duplicate hash checks and error variants. `analyze` stays the sole SCC/witness implementation. Do not introduce a second scan or make live transition records public.

## Version 1 document

Proposed top-level fields in order: `schema` (`exploration-graph`), `schema_version` (1), `source`, `coverage`, `nodes`, `edges`, `selection_log`. All hash/reference values use lowercase 64-hex; u64/u32 values are JSON integer tokens, never floats. Consumers must use exact integer parsing. The format has no workload-specific required fields.

| Record | Required shape and semantics |
| --- | --- |
| Source | Tagged `kind=store` or `trace`; store has experiment_id and config_hash; trace has hash_basis (`proj_hash`, `feat_digest`, `wram_digest`), collapse_runs, scan_complete, frames_read, visit_count and nullable final_node. Store hash basis is canonical scorer identity. Do not place local paths or current time here. |
| Coverage | Explicit DTO for all existing ScanCoverage fields, preserving checkpoint_status, both bounds, missing/unsealed batch lists, sealed_batch_count, node_row_count and unknown_tail. Enum spellings fixed in snake_case. Trace applicability is specified in 04. |
| Node | id, parent (nullable), depth, state_hash, snapshot_ref (nullable), input_log_ref (nullable), status, expand_count, attrs. `state_hash` is canonical for a store or proj_hash trace, and the chosen digest for other trace hash bases. Do not mislabel all values as canonical. |
| Tree edge | `kind=tree`, from, to (required), state_hash of target, label (nullable), batch_seq/job_idx (nullable paired fields), saw_unresolved=false. Exactly one for each nonroot parent link. |
| Duplicate edge | `kind=duplicate`, from, to (nullable), observed state_hash, label (nullable), batch_seq/job_idx (required), saw_unresolved. Null target is an unresolved occurrence, not a traversal arc. A resolved duplicate may target any matching node, not just an ancestor. |
| Label | Tagged `kind=burst` or `choice`, value string. Store uses actual BurstId hex, never a hash-derived invented action. Choice labels are available to other producers through the schema. |
| Attrs | Generic object with recursively canonical JSON values; null, bool, exact integers, strings, arrays, objects; no float values. Store's default allowlist is frame_counter, cell_key, goal and prune_reason when present. Do not dump the opaque root config, feature-map source, decoded feature dictionary or raw attrs bytes. Trace adds generic frame range/count attrs. |
| Selection record | Optional generic record `{seq,node_id,label,attrs}`; seq u64, existing node ID, nullable label, generic attrs. Version 1 store source has no authoritative durable selection source, so selection_log=null; null means unavailable, [] means known empty. Validate provided records and their order; do not add a new runtime logger. |

`input_log_ref` is the stored `NodeMeta.input_log_id`, an opaque content reference to the DHILOG container/segment associated with that node. Do not fabricate segment offsets, ranges or absent log data. Root/trace refs can be null. Store nodes retain their actual snapshot refs. The schema is an analysis export, not a lossless storage backup.

The edges are the only wire authority for duplicate observations. `to_graph_input` derives observations from duplicate edges and tree topology from node parents after verifying tree edges agree exactly. No independent observations array is stored alongside edges. Conversion includes every currently unresolved and ever-unresolved fact. Node status and expand_count survive conversion exactly.

Store tree labels come from `attrs.synth.created_by_burst`. Recover tree batch/job keys by joining `SlotDecision.commit.node_id` (or retained sealed slot) to the existing child, verifying parent/hash/burst; a missing scanned origin yields null keys, never an inferred index. SlotDecision's Vec index is the original job slot (`transition_log.rs:159-187` validates these indices). For duplicate labels use the same job slot's decision burst when present; absence stays null. If two available origins disagree, fail malformed export. Do not change runner persistence to make optional provenance total.

## Deterministic serialization and defensive validation

Write compact JSON with one LF, fixed struct order, recursively sorted attr keys. Sort nodes numerically by ID; edges have all tree edges ordered by child ID followed by duplicate edges ordered by `(batch_seq,job_idx)`; selection records by seq. Coverage lists are ascending, unique and disjoint. Preserve analyzer output order; do not independently recompute witnesses.

Check schema_version and kind before decoding the version-specific payload. Reject unknown versions, unknown structural fields, duplicate JSON object keys, invalid hash/reference widths, negative/fractional/overflowing numbers and unknown enums. Generic attrs are the documented extension surface, not an excuse to accept unknown structural fields. Readers can canonicalize unordered input arrays after validating uniqueness; canonical writer output is mandatory, input ordering itself need not be rejected.

Before `analyze`, validate unique node IDs, one root at ID 0/depth 0, parent existence and checked depth increment, no cycles, endpoint existence, unique duplicate job keys, matched-target hash equality, unmatched implies saw_unresolved, tree edge/parent equivalence, paired provenance fields, consistent source metadata and coverage counts/bounds. Incomplete store coverage remains valid; do not reject missing/unsealed batches solely because they exist. Every supplied batch key must be below end_batch_exclusive. Optional tree keys are provenance and may refer outside the scanned prefix only if explicitly null instead; they must not add duplicate observations. No unchecked indexing may reach the analyzer from a file.

An empty trace document is allowed under the explicit exception in 04; a store document still requires its root. Typed conversion returns structured errors with a location/category, never panic. Schema docs and golden fixtures pin these invariants.

## Gates B1 and B2

Add proposed `crates/orch-server/tests/graph_export.rs`, using existing support/loop_fixture and the real runner with ScriptedScorer, plus a corridor with a witnessed return and an unresolved observation. Assert `analyze(load_graph(store)) == analyze(parse(export_graph(store)).to_graph_input())` as complete Rust LoopReport equality, including coverage, statuses, diagnostics, counts and witnesses. Add a straightforward linear corridor as well. Prove actual snapshot/log refs, labels and available batch/job keys survive export; unavailable provenance stays null. Run two exports over the same quiesced store, compare bytes and the committed synthetic graph golden. Include incomplete prefixes and resolved-after-unresolved history.

B2 feeds malformed files through checked conversion/CLI and asserts nonzero without panic: unknown schema, duplicate object keys/IDs/job keys, missing endpoint, duplicate or inconsistent tree edge, root/depth cycle, matched hash mismatch, invalid hex/integer/enum, impossible coverage and conflicting origin metadata. Add a deep synthetic path to exercise iterative validation and existing nonrecursive SCC behavior. Validation is linear or O(n log n), with no recursive parent walk per node that becomes quadratic on a trace.

Proposed docs live at `docs/exploration-graph-schema.md`; amend existing `docs/loop-detection.md` to point to the CLIs and retain observed-transition caveats. Proposed fixtures live under existing `crates/orch-server/tests/` in new `fixtures/graph-v1/`. Runtime graph files can contain operator data; committed goldens use only synthetic hashes, generic labels and synthetic attrs. Do not change .github or the storage schema. Rollback reverts PR B and leaves the store unchanged; no migrations or feature flags.


# Plan file: 04-orchestrator-cli-and-traces.md
# 04 — PR B continued: orch-graph, trace visits and qualified reports

Goal: make graph analysis executable outside Rust tests with the fixed private-runner commands. Prerequisite: checked schema/conversion from [03](03-orchestrator-schema-and-store.md). All new symbols/files here are proposed.

## CLI and concrete store source

Add the bin crate `bins/orch-graph/` with Cargo.toml, `src/main.rs` and `tests/cli.rs` under existing `bins/`. Workspace members already include `bins/*`; no member-list or workflow edit is necessary. Follow orchestratord's small hand-rolled parser. Depend on orch-server, orch-simstate, orch-clients/core as needed and existing serde_json; do not require a network service for file analysis/import. Keep parsing/file publication in the bin and graph logic in server library modules.

```
orch-graph export --state-dir <dir> --experiment <id> --config-hash <hex64> --out <graph.json> [--end-batch-exclusive <u64>]
orch-graph analyze <graph.json> [--out <report.json>]
orch-graph import-trace --rows <rows.jsonl> --out <graph.json> [--hash proj_hash|feat_digest|wram_digest] [--collapse-runs]
```

Export uses existing `orch_simstate::world::PersistentServices::reload_readonly`, then its public `store.inner()` with the shared `export_graph` boundary. No async store adapter is required for this reconstructed store. Never call mutating reload or create a missing store. Require a stopped/quiesced journal for the whole read; help/docs state this operator precondition. Detect malformed or replay-divergent journals and fail. Test the entire source-directory byte inventory before/after export and export failure, including a torn tail; no truncation, reclaim, new journal or checkpoint writes are allowed.

This source is the persisted simulation journal, the repository's only current concrete store implementation. The generic `export_graph<S: SnapshotStoreClient>` library also works with the current in-memory store and future adapters. Do not claim production snapshot-store endpoint connectivity; that adapter is absent and outside these two PRs. Workload recordings use frame-export/import-trace independently of this limitation. No live attach, HTTP endpoint, service deployment or fake substitute for a workload hash is added.

Analyze reads/validates the document, converts to GraphInput, calls existing `analyze` once and maps its report to the DTO. Without --out print exactly one compact JSON report plus LF to stdout; with --out publish the file and keep stdout empty. Export/import keep stdout empty; their output goes to --out. Help and errors do not masquerade as successful JSON. Reject unknown/repeated/incomplete args and input/output aliases. Use adjacent exclusive temporary outputs and atomic rename as in PR A; no existing final file is replaced on validation/analysis failure. Exit 2 for usage/schema/input errors, 1 for store/runtime/I/O failures; diagnostics identify a category and line/field without echoing private paths or raw input snippets. No timestamps or progress logs in deterministic output.

## import-trace and one visit per retained run

Add proposed `crates/orch-server/src/trace_import.rs`: `TraceHashBasis`, `import_trace(reader, hash_basis, collapse_runs)`. Stream JSONL; do not retain the full decoded feature vector. Validate each row against frame-export v1: exactly the six required top-level fields, exact u64 frame, all three lowercase 32-byte hashes, nonoverlapping stable/volatile names and permitted integer/null/bytes-digest values. Reject duplicate JSON object keys and malformed records. Omit copying feature names/values into graph attrs. Report a bad line by number, not its contents.

Frames start at 0 and must increase by exactly one with checked arithmetic. Reject gaps, duplicates, reordering, missing hashes and truncated JSON; a skipped frame would invent an edge. Treat whitespace-only records as invalid, while allowing an empty file and a last valid row without a trailing LF. Default chosen field is proj_hash; the enum accepts only the three fixed strings. Parse all row fields regardless of selected hash; do not silently accept malformed unused digests.

Assign visit IDs 0..visits-1, depth equal to visit index, parent previous visit (root null). Use chosen digest as state_hash, nullable refs and no fabricated labels/job keys. Generic attrs: frame_start and frame_end inclusive, frame_count; for a noncollapsed visit these describe one frame. Use checked counters. NodeStatus=Frontier and expand_count=0 for every trace visit; these are placeholders for a recorded path, never evidence that alternate inputs were explored. Source kind qualifies them. Add only tree edges. Observations are empty: analyzer hash quotienting already turns a recorded return into a cycle.

With --collapse-runs retain one node per maximal consecutive run of the chosen hash. Extend that node's end/count, and create its outgoing edge only when the selected hash changes. Equal hashes under another column do not affect collapsing. Returning to a hash after a different hash still creates another node whose parent is the prior visit; never deduplicate visit IDs by hash. This preserves actual traversal witnesses.

Trace coverage: checkpoint_status=Stopped, checkpoint_end_exclusive=0, end_batch_exclusive=0, missing_batches=[], unsealed_batches=[], sealed_batch_count=0, node_row_count=visit_count, unknown_tail=false. These batch/checkpoint fields mean not applicable/zero for this source, not a real experiment checkpoint. Source metadata records actual frames/visits and `scan_complete=true` (include this explicit field in GraphSourceV1). Complete means all input records were scanned, not all possible actions.

Empty input exports a valid trace-source graph with zero frames/visits/nodes/edges, null final_node and complete zero coverage. Its report has no components. This is the explicit empty-trace exception to the single-root store invariant; it also composes with PR A's zero-frame success. Nonempty trace final_node is the last visit ID. Validate trace parent chain, IDs/depths, counts and inclusive nonoverlapping contiguous ranges after graph deserialization, as well as initial row import. Do not trust editable source metadata.

## Report JSON and finite-trace interpretation

Add proposed `crates/orch-server/src/report_json.rs` with `LoopReportV1` and explicit DTO conversions for vertices, nodes, components, witness hops and evidence. Top-level fields in order: schema_version=1, source, vertices, cyclic_sccs, terminal_sccs, attractor_candidates, unresolved_diagnostics, counts, coverage, interpretation. Preserve every analyzer field/value and deterministic ordering, including tree/duplicate witness evidence and currently/ever-unresolved distinctions. Use the same lowercase hex and enum codecs as the graph document. JSON represents the LoopReport plus interpretation; do not filter away inconvenient terminal components or recalculate graph facts.

`interpretation` has closure_basis=`recorded_transitions`, scan_complete (derived from coverage), possible_input_coverage=`not_established`, and nullable trace_boundary `{final_node,state_hash}`. For trace reports also set termination_reason=`end_of_trace`. Component DTOs have observed_trace_boundary=true only when their member hashes contain the final visit's hash, false otherwise. Every attractor candidate remains an observed candidate; no `proven` claim exists. A linear A→B→C has a trivial terminal SCC at C and no attractor candidate because analyze already requires cyclicity. A→B→A has a cyclic terminal candidate, but its boundary tag explicitly attributes observed closure to the finite trace. Do not force unknown_tail=true or coverage_incomplete=true to express this; those flags describe scan omissions. Preserve raw analyzer coverage exactly.

For store exports preserve unknown_tail=true and missing/unsealed details from load_graph. The interpretation reiterates that budgets, pruning and untried inputs can hide exits, as existing docs/loop-detection.md states. A complete trace scan and a store's unknown tail have different meanings and must stay distinguishable.

## Gates B3 and B4

Add proposed `crates/orch-server/tests/trace_import.rs` and bin CLI tests. Required matrix:

| Synthetic input | Expected observed behavior |
| --- | --- |
| empty | zero nodes/components, complete scan, no final node |
| A | one trivial terminal, no cyclic SCC/candidate |
| A,A without collapse | two visits, quotient self-loop with tree witness |
| A,A collapsed | one visit, frame range 0..1, no cycle |
| A,A,B,B,A collapsed | three visits, 2-hash cycle with real visit-hop evidence, boundary-qualified candidate |
| A,B,A,C | cyclic A/B component with outgoing arc to trivial terminal C; A/B is not an attractor candidate |
| Distinct per-column fixture | all three hash modes choose expected vertices and collapse ranges |
| Bad/gapped/reordered/duplicate-key row | nonzero, line number, no final output or panic |

Also reject tampered trace documents with inconsistent source counts/final_node/ranges/hash basis/topology, and malicious value types. Compare complete expected report facts and deterministic JSON rather than snapshotting only CLI exit status. Use a large synthetic path to check linear storage growth and iterative validation/SCC behavior; no benchmark project needed.

B4 runs the actual binaries end to end with freshly PR A-generated synthetic rows and all three hash modes, including collapse. It checks summary/double-run parity, byte-identical repeated JSONL/import/report bytes, semantic node counts/ranges, complete coverage and boundary metadata. The command recipe is in 05. Cross-repo acceptance does not rely on running a private cartridge, uploading traces, or unblocking ekb2. Update schema/CLI docs with honest store-source and finite-trace examples; exclude offline metric scripts from product code.


# Plan file: 05-execution-handoff.md
# 05 — Execution handoff and exact verification gates

Planning only: none of the implementation commands or tests below ran in this session. A later explicitly authorized implementation session owns source changes, tracker claims, commits and publication. The two existing beans remain open; ekb2 remains blocked. No plan is registered in the shared hub during this no-commit/no-push session.

## Package sequence and stop/go gates

| Order | PR / owner | Files and contract | Required evidence |
| --- | --- | --- | --- |
| 1 | Both / implementing agents | 01 row/projection and 03 graph/report contracts | Freeze v1 shapes/encodings before consuming them; no runtime private fixtures |
| 2 | A / reference-workload-muj9 | 01 A0, projection.rs + canonical_projection test | Actual pinned-scorer differential run and literal normal-CI vectors |
| 3 | A / reference-workload-muj9 | 02 exporter/parser/docs/tests/example | A1 chain/output determinism, A2 exact values, A3 failure/privacy; complete RW CI |
| 4 | B / exploration-orchestrator-d6ap | 03 shared scan, graph DTO, conversion/docs/goldens | B1 full LoopReport equality and deterministic exports, B2 malformed-input rejection |
| 5 | B / exploration-orchestrator-d6ap | 04 trace/report modules + bins/orch-graph | B3 complete trace and qualified SCCs; complete EO CI |
| 6 | Both | Two actual CLIs and synthetic bundle | B4 cross-repo smoke, exact per-repo matrix and semantic assertions below |

After contract freeze, PR B can develop against synthetic JSONL while PR A develops the exporter; they do not share source files or build dependencies. A0 blocks acceptance of canonical rows. Final B4 waits for PR A binary/output evidence and PR B CLI evidence. Merge/package order is A then B, although either repository's independent CI can run first. Keep exactly two implementation PRs. Reference-workload's checkout is read-only throughout this planning session; a later executor needs a writable implementation checkout before PR A.

Record actual source and sibling dependency SHAs at execution start. The plan pins source facts in research/brief.md, not released library dependencies. If origin/main changed the canonical formula, loader or CLI contracts, refresh affected evidence and re-review material changes before coding to stale assumptions. Use bn prime and existing beans for execution status; do not create markdown task tracking or mark implementation beans closed for this plan. No new external request is necessary. If a third-repo change becomes necessary, stop that package, record the observed mismatch and ask Matt for the scoped decision; do not silently add CI checkouts.

## Targeted commands (new test/example targets are proposed)

From a writable reference-workload implementation root, with STATE_SCORER_REPO set to the read-only scorer checkout at the pinned revision:

```sh
cargo test --locked -p refwork-verify --test canonical_projection differential_against_pinned_scorer -- --ignored --exact --nocapture
cargo test --locked -p refwork-verify --test canonical_projection
cargo test --locked -p refwork-verify --test frame_export
cargo test --locked -p refwork-verify --test integration
```

The first command is opt-in A0. It must verify STATE_SCORER_REPO is exactly 64b9084d7bc6628651a2cc15cc0852d130e41f78, and use a separate scratch oracle project/target. It must not mutate the scorer checkout. If absent or mismatched, it fails rather than skipping. Commit only synthetic cases/provenance and literal goldens. Normal CI never needs the scorer checkout.

From exploration-orchestrator:

```sh
cargo test -p orch-server --test graph_export
cargo test -p orch-server --test trace_import
cargo test -p orch-server --test loop_detection -- --nocapture
cargo test -p orch-graph
```

These targeted commands are not substitutes for the complete commands below.

## Cross-repository B4 recipe

Proposed RW example frame_export_fixture accepts one output directory and generates a synthetic cartridge.bin, feature-map.yaml and trace.padlog, using xtask::build_synth_rom. It produces no operator data and no success rows itself. Use a non-existing scratch path as TRACE_FIXTURE_DIR; both sessions must refer to that same absolute path through the environment variable. Do not write an absolute example path into committed docs. The CI acceptance tests run their own temporary-directory variant; this recipe proves the independently built CLI boundary without editing workflows.

Run from reference-workload (bash):

```sh
set -euo pipefail
cargo run --locked -p refwork-verify --example frame_export_fixture -- "$TRACE_FIXTURE_DIR"
cargo build --locked -p refwork-verify
./target/debug/refwork-verify frame-export --rom "$TRACE_FIXTURE_DIR/cartridge.bin" --map "$TRACE_FIXTURE_DIR/feature-map.yaml" --padlog "$TRACE_FIXTURE_DIR/trace.padlog" --out "$TRACE_FIXTURE_DIR/rows.jsonl" > "$TRACE_FIXTURE_DIR/summary.json"
./target/debug/refwork-verify frame-export --rom "$TRACE_FIXTURE_DIR/cartridge.bin" --map "$TRACE_FIXTURE_DIR/feature-map.yaml" --padlog "$TRACE_FIXTURE_DIR/trace.padlog" --out "$TRACE_FIXTURE_DIR/rows-again.jsonl" > "$TRACE_FIXTURE_DIR/summary-again.json"
./target/debug/refwork-verify double-run --rom "$TRACE_FIXTURE_DIR/cartridge.bin" --script "$TRACE_FIXTURE_DIR/trace.padlog" --report "$TRACE_FIXTURE_DIR/double-run.json" > /dev/null
cmp "$TRACE_FIXTURE_DIR/rows.jsonl" "$TRACE_FIXTURE_DIR/rows-again.jsonl"
cmp "$TRACE_FIXTURE_DIR/summary.json" "$TRACE_FIXTURE_DIR/summary-again.json"
python3 - <<'PYTHON'
import json, os
from pathlib import Path
p = Path(os.environ["TRACE_FIXTURE_DIR"])
lines = (p / "summary.json").read_text().splitlines()
assert len(lines) == 1
s = json.loads(lines[0]); d = json.loads((p / "double-run.json").read_text())
rows = [json.loads(line) for line in (p / "rows.jsonl").read_text().splitlines()]
assert s["schema_version"] == 1 and s["chain_hash"] == d["chain_a"]
assert s["frames"] == len(rows) and rows
assert s["projection"].startswith("determinism.state-scorer.canonical.v1:")
assert [r["frame"] for r in rows] == list(range(len(rows)))
PYTHON
```

Run from exploration-orchestrator (bash):

```sh
set -euo pipefail
cargo build -p orch-graph
for basis in proj_hash feat_digest wram_digest; do
  ./target/debug/orch-graph import-trace --rows "$TRACE_FIXTURE_DIR/rows.jsonl" --out "$TRACE_FIXTURE_DIR/$basis.graph.json" --hash "$basis" --collapse-runs
  ./target/debug/orch-graph import-trace --rows "$TRACE_FIXTURE_DIR/rows.jsonl" --out "$TRACE_FIXTURE_DIR/$basis.again.graph.json" --hash "$basis" --collapse-runs
  cmp "$TRACE_FIXTURE_DIR/$basis.graph.json" "$TRACE_FIXTURE_DIR/$basis.again.graph.json"
  ./target/debug/orch-graph analyze "$TRACE_FIXTURE_DIR/$basis.graph.json" --out "$TRACE_FIXTURE_DIR/$basis.report.json"
  ./target/debug/orch-graph analyze "$TRACE_FIXTURE_DIR/$basis.graph.json" --out "$TRACE_FIXTURE_DIR/$basis.again.report.json"
  cmp "$TRACE_FIXTURE_DIR/$basis.report.json" "$TRACE_FIXTURE_DIR/$basis.again.report.json"
done
python3 - <<'PYTHON'
import json, os
from pathlib import Path
p = Path(os.environ["TRACE_FIXTURE_DIR"])
rows = [json.loads(line) for line in (p / "rows.jsonl").read_text().splitlines()]
for basis in ("proj_hash", "feat_digest", "wram_digest"):
    g = json.loads((p / (basis + ".graph.json")).read_text())
    r = json.loads((p / (basis + ".report.json")).read_text())
    visits = 1 + sum(a[basis] != b[basis] for a, b in zip(rows, rows[1:]))
    assert g["source"]["hash_basis"] == basis and len(g["nodes"]) == visits
    assert g["coverage"]["unknown_tail"] is False
    assert g["source"]["scan_complete"] is True
    assert g["nodes"][-1]["attrs"]["frame_end"] == len(rows) - 1
    assert r["coverage"] == g["coverage"]
    assert r["interpretation"]["termination_reason"] == "end_of_trace"
    assert r["interpretation"]["possible_input_coverage"] == "not_established"
    assert r["interpretation"]["trace_boundary"]["final_node"] == g["nodes"][-1]["id"]
PYTHON
```

Explicit A/B/A and exit cases in B3 prove cycle semantics; the smoke cartridge need not deliberately visit a cycle. A separate orch-graph CLI test creates a quiesced simulation journal with real existing PersistentServices, runs export twice, compares output bytes/golden and asserts unchanged journal inventory. Store parity requires B1 as well as trace smoke.

## Exact CI-equivalent commands per repository

## reference-workload per-PR rust job
Requires sibling control-plane, determinism-hypervisor, snapshot-store and guest-sdk checkouts and stable Rust with rustfmt/clippy. Run from its repository root on x86_64 and aarch64:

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

Exact existing hash-chain extraction step (bash):

```sh
set -euo pipefail
out=$(cargo run --locked --release -p xtask -- hash-chain --frames 10000)
echo "$out"
chain=$(echo "$out" | sed -nE 's/.*chain=([0-9a-f]{64}).*/\1/p')
test -n "$chain" || { echo "could not extract a 64-hex chain"; exit 1; }
echo "$chain" > "/tmp/hash-$(uname -m).txt"
```

The cross-arch job downloads these per-architecture artifacts to `hashes/` then runs:

```sh
set -euo pipefail
ls -l hashes
x=$(cat hashes/hash-x86_64.txt)
a=$(cat hashes/hash-aarch64.txt)
echo "x86_64:  $x"
echo "aarch64: $a"
test "$x" = "$a" || { echo "CROSS-ARCH HASH MISMATCH"; exit 1; }
echo "cross-arch chained hashes identical"
```

## exploration-orchestrator per-PR jobs
Requires sibling control-plane, stable Rust with clippy/rustfmt. Both x86_64 and aarch64 run:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test -p orch-core core_validation
cargo test --workspace --all-features
cargo test -p orch-server --test seed_gate
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
```

The final line is the separate tier2-chaos-smoke job with a 30-minute workflow bound. It must not be omitted from a claimed CI-equivalent pass. Neither feature-specific test filters nor a single local architecture establish the full matrix result.

## Definition of done and handoff

Both PRs pass their targeted gates and the existing full CI matrix; canonical golden provenance is independent; B4 passes using actual exporter rows. New graph/report docs agree with goldens and CLI help. Unknown versions/malformed inputs fail without panic. No source, tests or fixtures carry private game/ROM identity, operator feature offsets, private paths or raw captured memory/framebuffer. Review all changed artifacts and PR prose with clean-room sentinel searches. No .github change is planned. No flags, migrations, compatibility layer, service deployment or operator data ingestion are required. A revert removes only these tools; quiesced store export has no mutations to roll back.

The future implementer records checks actually run versus matrix evidence supplied by CI, fixture/vector hashes, actual dependency pins, and any unresolved gate with owner/unblock evidence. It does not call a locally tested single architecture the full matrix. Commit/push/PR actions need later implementation authorization, not this planning request.

Deferred: offline over-merge computation and real trace report outside both repos, production snapshot-store transport, selection-log production, exit-closure probes, dashboards and workload-specific fixtures. ekb2 stays blocked on its existing dependencies. Product exports sufficient data; it does not implement a pair counter. For the external report, numerator counts distinct-frame/visit pairs sharing a projected hash but disagreeing under the chosen finer representation; denominator counts all distinct pairs sharing that hash. State frame versus visit granularity and projection provenance, and report an undefined ratio for denominator zero. This is context, not an in-repo work package.

# Supplemental verified facts
# Supplemental evidence for selected-plan refinement

No changed user constraint or criterion. A more precise reusable pattern was located after proposal dispatch: reference-workload `phase4_capture_export::decode_packed` already preserves unsigned big-endian integers and represents bytes features as `blake3:<hex>` without raw output. It still returns BCD packed integers, so it cannot directly supply scorer-compatible numeric BCD decoding. Existing command behaviors must remain outside this change unless a shared helper is intentionally corrected with regressions. The new exporter can use a small dedicated typed decoder, referencing this digest precedent.

## reference-workload/crates/refwork-verify/src/phase4_capture_export.rs:435
```text
435: pub(crate) fn decode_packed(map: &FeatureMap, bytes: &[u8]) -> Result<Vec<Value>, String> {
436:     let mut at = 0;
437:     let mut out = Vec::new();
438:     for f in &map.features {
439:         let width = f
440:             .feature_type
441:             .derived_width()
442:             .or(f.width)
443:             .ok_or("unresolved feature width")? as usize;
444:         let b = bytes
445:             .get(at..at + width)
446:             .ok_or("feature decode width mismatch")?;
447:         out.push(decode(&f.feature_type, b));
448:         at += width;
449:     }
450:     if at != bytes.len() {
451:         return Err("feature bytes contain trailing data".into());
452:     }
453:     Ok(out)
454: }
455: fn decode(t: &FeatureType, b: &[u8]) -> Value {
456:     match t {
457:         FeatureType::U8 | FeatureType::Bitflags8 | FeatureType::Bcd8 => b[0] as u64,
458:         FeatureType::I8 => return Value::from(b[0] as i8 as i64),
459:         FeatureType::U16le | FeatureType::Bitflags16le | FeatureType::Bcd16le => {
460:             u16::from_le_bytes([b[0], b[1]]) as u64
461:         }
462:         FeatureType::U16be => u16::from_be_bytes([b[0], b[1]]) as u64,
463:         FeatureType::I16le => return Value::from(i16::from_le_bytes([b[0], b[1]]) as i64),
464:         FeatureType::I16be => return Value::from(i16::from_be_bytes([b[0], b[1]]) as i64),
465:         FeatureType::U32le | FeatureType::Bitflags32le => {
466:             u32::from_le_bytes(b.try_into().unwrap()) as u64
467:         }
468:         FeatureType::U32be => u32::from_be_bytes(b.try_into().unwrap()) as u64,
469:         FeatureType::I32le => return Value::from(i32::from_le_bytes(b.try_into().unwrap()) as i64),
470:         FeatureType::I32be => return Value::from(i32::from_be_bytes(b.try_into().unwrap()) as i64),
471:         FeatureType::Bytes => return Value::String(format!("blake3:{}", blake3::hash(b).to_hex())),
472:     }
473:     .into()
474: }
475: fn validate_resume(
476:     path: &Path,
477:     opts: &CaptureExportOptions,
478:     layout: &Layout,
479: ) -> Result<usize, String> {
480:     if !path.exists() {
481:         return Ok(0);
482:     }
483:     let text = fs::read_to_string(path).map_err(|e| format!("cannot read existing index: {e}"))?;
484:     let mut ids = BTreeSet::new();
```

## Further verified boundaries
- `orch-core::types::NodeId::ROOT` is 0 (`types.rs:21`). NodeStatus variants are Frontier, Expanded, Pruned, Goal (`types.rs:283`).
- `orch-checkpoint::ExperimentState` variants include Stopped (`lib.rs:28`).
- `orch-server/src/experiment.rs:2752-2777` stores scorer `result.state_hash` directly in `SynthContextAttrs`; no recomputation in the orchestrator.
- `refwork-dh-client` wraps HypervisorWorker. `determinism-hypervisor/crates/dh-worker/src/runtime.rs:656` returns the execution hash-chain, not the scorer feature hash. Mock hashes likewise are synthetic worker identities.
- Snapshot-store snapshot/page/input-log identifiers bind storage bodies; these are distinct from feature canonical identity. No snapshot-store modification required.
- Both inspected state-scorer worktrees resolve the identical brief revision. No source changes occurred during research.
- `bn request list --json` in exploration-orchestrator returned an empty array. Existing d6ap/muj9 beans are canonical execution ownership, not new upstream requests. External request filing is deferred to future authorized execution if needed.

## Resolved canonical details (source read after proposal dispatch)
- state-scorer `scorer-features/src/lib.rs:47-105`: Bytes width is u16; exact type strings are u8, u16le, u16be, u32le, u32be, i8, i16le, i16be, i32le, i32be, bitflags8, bitflags16le, bitflags32le, bcd8, bcd16le, bytes. All identical to RW serde type strings.
- `scorer-features/src/schema.rs:33-35` region size is u64. `lib.rs:219-227` region_offset is u64. `compile.rs:577` assigns authored p.offset directly to region_offset; buffer offsets only locate captured slices and are not hashed.
- `scorer-features/src/predicate.rs:494-510` compute_validity evaluates each guard against decoded values with all fields treated as valid. Guards do not chain. RW leaf guards can use this same interpretation; compare numeric values in a widened signed domain. Invalid BCD decoding fails before validity in scorer pipeline.
- EO workspace auto-discovers `bins/*` and `crates/*`; adding orch-graph needs no explicit member list change. serde_json and blake3 already exist in EO workspace dependencies; RW verify already depends on both.
- RW `main.rs:87-123` is a hand-rolled command dispatch. `lib.rs:20-43` owns module exports. No argument framework/dependency invention is needed.

# Focused source evidence
## Revisions and inventory

- exploration-orchestrator: 977226cdde945fe93cc9dedb7a135ed451170266; pre-plan status SHA256 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; clean.

- reference-workload: dc7352e64a03c15c4750689b7180313cc3e843b0; pre-plan status SHA256 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; clean.

- state-scorer: 64b9084d7bc6628651a2cc15cc0852d130e41f78; pre-plan status SHA256 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; clean.

- snapshot-store: ad82117b5dc65b05cdb92ed5b392b886160f034f; pre-plan status SHA256 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; clean.

- determinism-hypervisor: 39f9b1a52166978d257043dc9b797b3d1ac94bb3; pre-plan status SHA256 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; clean.


## reference-workload/crates/refwork-verify/src/double_run.rs:48

```text

48: fn fmt_hash(h: &[u8; 32]) -> String {
49:     h.iter().map(|b| format!("{:02x}", b)).collect()
50: }
51: 
52: /// Run one leg: returns per-frame chains, the final fb, and the final wram.
53: ///
54: /// `hash_perturb`: when non-zero, XORs the first byte of every per-frame hash
55: /// with this value before chaining.  This provides a guaranteed divergence
56: /// signal for the `nondet_test` path that is independent of whether the ROM
57: /// actually reflects the pad stream into WRAM (e.g. a stale-read-only joypad
58: /// protocol never writes the raw pad value to WRAM, so pad-stream XOR alone
59: /// would produce no observable WRAM diff).  The spec explicitly allows
60: /// perturbing "the pad stream **or hash input**" on run 2.
61: /// One leg's evidence: per-frame hashes, final framebuffer, final WRAM.
62: type LegState = (Vec<[u8; 32]>, Box<[u8; FB_BYTES]>, Box<[u8; 0x20000]>);
63: 
64: fn run_one_leg(
65:     rom_bytes: &[u8],
66:     script: &PadLog,
67:     total: u64,
68:     hash_perturb: u8,
69: ) -> Result<LegState, String> {
70:     let rom = rom_bytes.to_vec();
71:     let cart = Cartridge::from_rom(rom, None).map_err(|e| format!("bad ROM: {:?}", e))?;
72:     let wram: &'static mut [u8; 0x20000] = Box::leak(Box::new([WRAM_INIT_BYTE; 0x20000]));
73:     let regions = RegionBuffers {
74:         wram,
75:         vram: None,
76:         sram: None,
77:     };
78:     let mut core =
79:         Core::new(cart, regions).map_err(|e| format!("core construction failed: {:?}", e))?;
80: 
81:     let last_pad: u16 = script.frames.last().copied().unwrap_or(0);
82:     // Boxed: a quarter-MiB by value blows the default test-thread stack.
83:     let mut fb: Box<[u8; FB_BYTES]> = Box::new([0u8; FB_BYTES]);
84:     let mut chain = [0u8; 32];
85:     let mut per_frame: Vec<[u8; 32]> = Vec::with_capacity(total as usize);
86: 
87:     for f in 0..total {
88:         let pad = if (f as usize) < script.frames.len() {
89:             script.frames[f as usize]
90:         } else {
91:             last_pad
92:         };
93: 
94:         core.run_one_frame(pad);
95: 
96:         if let Some(fault) = core.fault() {
97:             return Err(format!("fault at frame {} leg: {:?}", f, fault));
98:         }
99: 
100:         core.blit_completed_frame(&mut fb);
101:         let mut fh = frame_hash(core.wram(), &fb[..]);
102:         // TEST-ONLY: perturb the hash directly so divergence is guaranteed
103:         // regardless of whether the ROM reflects the pad value into WRAM.
104:         if hash_perturb != 0 {
105:             fh[0] ^= hash_perturb;
106:         }
107:         chain = chain_update(&chain, &fh);
108:         per_frame.push(chain);
109:     }
110: 
111:     // Copy WRAM into an owned box so we can compare below the borrow.
112:     let wram_snap: Box<[u8; 0x20000]> = Box::new(*core.wram());
113:     Ok((per_frame, fb, wram_snap))
114: }
115: 
116: /// Run the double-run determinism gate.
117: ///
118: /// `nondet_test`: when true, perturbs run 2's pad stream so the run
119: /// deliberately diverges (TEST-ONLY).
120: pub fn double_run(
121:     rom: Vec<u8>,
122:     script: &PadLog,
123:     frames: u64,
124:     nondet_test: bool,
125: ) -> Result<DoubleRunReport, String> {
126:     let total = if frames > 0 {
127:         frames
128:     } else {
129:         script.len() as u64
130:     };
131: 
132:     // TEST-ONLY: perturb the hash input on run 2 so CI can assert divergence.
133:     // We perturb the *hash* rather than the pad stream because the synth ROM
134:     // reads joypad via a stale-read protocol (waits for auto-joy or uses
135:     // joy_prev), so a pad-stream XOR alone may not produce any WRAM diff.
136:     // Perturbing the hash input byte[0] guarantees divergence from frame 0.
137:     let hash_perturb_b: u8 = if nondet_test { 0x01 } else { 0x00 };
138: 
139:     let (chains_a, fb_a, wram_a) = run_one_leg(&rom, script, total, 0x00)?;
140:     let (chains_b, fb_b, wram_b) = run_one_leg(&rom, script, total, hash_perturb_b)?;
141: 
142:     let chain_a = fmt_hash(chains_a.last().unwrap_or(&[0u8; 32]));

```


## reference-workload/crates/refwork-verify/src/decode.rs:1

```text

1: //! Decode a feature value from WRAM using the `refwork-featuremap` types.
2: //!
3: //! All reads are pure — no side effects on the emulator state.
4: 
5: use refwork_featuremap::{Feature, FeatureMap, FeatureType};
6: 
7: /// Decoded feature value, represented as a signed 64-bit integer.
8: ///
9: /// For `bytes` type features the value is the XOR-fold of all bytes (used
10: /// only for change-detection; the raw bytes are not surfaced here).
11: pub type FeatureValue = i64;
12: 
13: /// Resolve a feature by name; returns `None` if the name is unknown.
14: pub fn find_feature<'a>(map: &'a FeatureMap, name: &str) -> Option<&'a Feature> {
15:     map.features.iter().find(|f| f.name == name)
16: }
17: 
18: /// Check whether a feature's `valid_when` guard passes at the current WRAM
19: /// state.  Features without a guard are always valid.
20: pub fn is_valid(map: &FeatureMap, feat: &Feature, wram: &[u8; 0x20000]) -> bool {
21:     let vw = match &feat.valid_when {
22:         Some(v) => v,
23:         None => return true,
24:     };
25:     let guard_feat = match find_feature(map, &vw.feature) {
26:         Some(f) => f,
27:         None => return false, // broken map; treat as invalid
28:     };
29:     let gval = read_feature_value(guard_feat, wram);
30:     let threshold = vw.value.0;
31:     use refwork_featuremap::CompareOp;
32:     match vw.op {
33:         CompareOp::Eq => gval == threshold,
34:         CompareOp::Ne => gval != threshold,
35:         CompareOp::Lt => gval < threshold,
36:         CompareOp::Le => gval <= threshold,
37:         CompareOp::Gt => gval > threshold,
38:         CompareOp::Ge => gval >= threshold,
39:     }
40: }
41: 
42: /// Read the current value of `feat` from `wram`.
43: ///
44: /// The `wram` slice is 128 KiB (indices 0x00000–0x1FFFF). Feature `offset`
45: /// values in a feature-map are relative to the declared region; this function
46: /// assumes the region is `wram` with base 0 (the only region used by the
47: /// synthetic ROM and demo-game maps).
48: pub fn read_feature_value(feat: &Feature, wram: &[u8; 0x20000]) -> FeatureValue {
49:     let off = feat.offset.0 as usize;
50:     match feat.feature_type {
51:         FeatureType::U8 | FeatureType::Bitflags8 | FeatureType::Bcd8 => {
52:             wram.get(off).copied().unwrap_or(0) as i64
53:         }
54:         FeatureType::I8 => wram.get(off).copied().unwrap_or(0) as i8 as i64,
55:         FeatureType::U16le | FeatureType::Bitflags16le | FeatureType::Bcd16le => {
56:             let lo = wram.get(off).copied().unwrap_or(0) as u16;
57:             let hi = wram.get(off + 1).copied().unwrap_or(0) as u16;
58:             (lo | (hi << 8)) as i64
59:         }
60:         FeatureType::U16be => {
61:             let hi = wram.get(off).copied().unwrap_or(0) as u16;
62:             let lo = wram.get(off + 1).copied().unwrap_or(0) as u16;
63:             (lo | (hi << 8)) as i64
64:         }
65:         FeatureType::I16le => {
66:             let lo = wram.get(off).copied().unwrap_or(0) as u16;
67:             let hi = wram.get(off + 1).copied().unwrap_or(0) as u16;
68:             (lo | (hi << 8)) as i16 as i64
69:         }
70:         FeatureType::I16be => {
71:             let hi = wram.get(off).copied().unwrap_or(0) as u16;
72:             let lo = wram.get(off + 1).copied().unwrap_or(0) as u16;
73:             (lo | (hi << 8)) as i16 as i64
74:         }
75:         FeatureType::U32le | FeatureType::Bitflags32le => {
76:             let b0 = wram.get(off).copied().unwrap_or(0) as u32;
77:             let b1 = wram.get(off + 1).copied().unwrap_or(0) as u32;
78:             let b2 = wram.get(off + 2).copied().unwrap_or(0) as u32;
79:             let b3 = wram.get(off + 3).copied().unwrap_or(0) as u32;
80:             (b0 | (b1 << 8) | (b2 << 16) | (b3 << 24)) as i64
81:         }
82:         FeatureType::U32be => {
83:             let b0 = wram.get(off).copied().unwrap_or(0) as u32;
84:             let b1 = wram.get(off + 1).copied().unwrap_or(0) as u32;
85:             let b2 = wram.get(off + 2).copied().unwrap_or(0) as u32;
86:             let b3 = wram.get(off + 3).copied().unwrap_or(0) as u32;
87:             (b0 | (b1 << 8) | (b2 << 16) | (b3 << 24)).swap_bytes() as i32 as i64
88:         }
89:         FeatureType::I32le => {
90:             let b0 = wram.get(off).copied().unwrap_or(0) as u32;
91:             let b1 = wram.get(off + 1).copied().unwrap_or(0) as u32;
92:             let b2 = wram.get(off + 2).copied().unwrap_or(0) as u32;
93:             let b3 = wram.get(off + 3).copied().unwrap_or(0) as u32;
94:             (b0 | (b1 << 8) | (b2 << 16) | (b3 << 24)) as i32 as i64
95:         }
96:         FeatureType::I32be => {
97:             let b0 = wram.get(off).copied().unwrap_or(0) as u32;
98:             let b1 = wram.get(off + 1).copied().unwrap_or(0) as u32;
99:             let b2 = wram.get(off + 2).copied().unwrap_or(0) as u32;
100:             let b3 = wram.get(off + 3).copied().unwrap_or(0) as u32;
101:             (b0 | (b1 << 8) | (b2 << 16) | (b3 << 24)).swap_bytes() as i32 as i64
102:         }
103:         FeatureType::Bytes => {
104:             // XOR-fold all bytes in the width range (change detection only).
105:             let width = feat.width.unwrap_or(1) as usize;
106:             let mut acc: u64 = 0;
107:             for i in 0..width {
108:                 acc ^= wram.get(off + i).copied().unwrap_or(0) as u64;
109:             }
110:             acc as i64
111:         }
112:     }
113: }

```


## reference-workload/crates/refwork-featuremap/src/lib.rs:98

```text

98: 
99: /// Top-level feature-map document (API.md §1.1).
100: #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
101: pub struct FeatureMap {
102:     pub schema_version: u32,
103:     pub kind: String,
104:     pub meta: FeatureMapMeta,
105:     pub regions: Vec<RegionDecl>,
106:     pub features: Vec<Feature>,
107: }
108: 
109: #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
110: pub struct FeatureMapMeta {
111:     pub name: String,
112:     pub workload: String,
113:     pub game_revision: String,
114:     pub version: u32,
115:     #[serde(default, skip_serializing_if = "Option::is_none")]
116:     pub authors: Option<Vec<String>>,
117: }
118: 
119: #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
120: pub struct RegionDecl {
121:     pub name: String,
122:     pub size: u64,
123: }
124: 
125: /// A feature entry (API.md §1.2).
126: ///
127: /// Feature-name pattern: `^[a-z][a-z0-9_]{0,63}$` — the strict intersection of
128: /// refwork §1.2 `[a-z0-9_]+` and state-scorer §3/§4 `^[a-z][a-z0-9_]*$` + 64-char cap.
129: #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
130: pub struct Feature {
131:     pub name: String,
132:     pub region: String,
133:     pub offset: IntOrHex,
134:     #[serde(rename = "type")]
135:     pub feature_type: FeatureType,
136:     #[serde(default, skip_serializing_if = "Option::is_none")]
137:     pub width: Option<u32>,
138:     pub semantics: Semantics,
139:     #[serde(default, skip_serializing_if = "Option::is_none")]
140:     pub description: Option<String>,
141:     pub stability: Stability,
142:     #[serde(default, skip_serializing_if = "Option::is_none")]
143:     pub discretize: Option<Discretize>,
144:     #[serde(default, skip_serializing_if = "Option::is_none")]
145:     pub valid_when: Option<ValidWhen>,
146: }
147: 
148: /// Feature data type (API.md §1.2). Endianness is explicit — no platform default (rule 6).
149: #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
150: #[serde(rename_all = "lowercase")]

```


## reference-workload/crates/refwork-featuremap/src/lib.rs:287

```text

287: 
288: /// Feature stability.
289: #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
290: #[serde(rename_all = "lowercase")]
291: pub enum Stability {
292:     Stable,
293:     Volatile,
294: }
295: 
296: /// Discretization hint (API.md §1.2).
297: #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
298: #[serde(tag = "kind", rename_all = "lowercase")]
299: pub enum Discretize {
300:     Identity,
301:     Bucket {
302:         size: u64,
303:     },
304:     Bits,
305:     Threshold {
306:         edges: Vec<i64>,
307:     },
308:     Grid {
309:         x: String,
310:         y: String,
311:         room: String,
312:         cell_w: u64,
313:         cell_h: u64,
314:     },
315:     None,
316: }
317: 
318: /// `valid_when` guard (API.md §1.2).
319: #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
320: pub struct ValidWhen {
321:     pub feature: String,
322:     pub op: CompareOp,
323:     pub value: IntOrHex,
324: }
325: 
326: /// Comparison operator for leaf predicates (equality/ordering operations).
327: #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
328: #[serde(rename_all = "snake_case")]
329: pub enum CompareOp {
330:     Eq,
331:     Ne,
332:     Lt,
333:     Le,
334:     Gt,
335:     Ge,
336: }
337: 
338: // ─── Scoring-program types (API.md §2) ────────────────────────────────────────
339: 
340: /// Top-level scoring-program document (API.md §2.1).
341: #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
342: pub struct ScoringProgram {
343:     pub schema_version: u32,
344:     pub kind: String,

```


## reference-workload/crates/refwork-featuremap/src/lib.rs:1175

```text

1175: // ─── Parse with envelope pre-check ───────────────────────────────────────────
1176: 
1177: /// Parse a feature-map YAML document. Checks `schema_version` and `kind` via a
1178: /// permissive envelope first, then deserializes the full model.
1179: pub fn parse_feature_map(yaml: &str) -> Result<(FeatureMap, Vec<ValidationError>), String> {
1180:     // Step 1: parse the envelope
1181:     let env: Envelope =
1182:         serde_yaml::from_str(yaml).map_err(|e| format!("YAML parse error: {}", e))?;
1183: 
1184:     let mut preamble_errors = Vec::new();
1185: 
1186:     match &env.schema_version {
1187:         None => {
1188:             preamble_errors.push(err(
1189:                 "preamble/version",
1190:                 "schema_version".to_string(),
1191:                 "schema_version is required".to_string(),
1192:             ));
1193:         }
1194:         Some(v) => {
1195:             let major = match v {

```


## reference-workload/crates/refwork-hash/src/lib.rs:25

```text

25: /// framebuffer (256×224 XRGB8888, `FB_BYTES` long).
26: pub fn frame_hash(wram: &[u8], fb: &[u8]) -> [u8; 32] {
27:     let mut h = blake3::Hasher::new();
28:     h.update(wram);
29:     h.update(fb);
30:     h.finalize().into()
31: }
32: 
33: /// Advance the running hash chain: `blake3(chain ‖ frame_hash)`.
34: ///
35: /// Initialise `chain` as `[0u8; 32]` before the first frame.
36: pub fn chain_update(chain: &[u8; 32], frame_hash: &[u8; 32]) -> [u8; 32] {
37:     let mut c = blake3::Hasher::new();
38:     c.update(chain);
39:     c.update(frame_hash);
40:     c.finalize().into()
41: }
42: 
43: #[cfg(test)]
44: mod tests {
45:     use super::*;
46: 
47:     /// Smoke: deterministic — same inputs produce the same output across calls.
48:     #[test]

```


## state-scorer/crates/scorer-novelty/src/hash.rs:1

```text

1: //! Canonical state hash — exact dedup (ARCHITECTURE §5, normative).
2: //!
3: //! ```text
4: //! H = BLAKE3-256(
5: //!       "determinism.state-scorer.canonical.v1" ||   // domain sep, fixed ASCII
6: //!       feature_map.stable_layout_hash ||             // binds hash-relevant layout
7: //!       for f in stable features (map order): raw_bytes(f)  // as captured
8: //!     )
9: //! ```
10: //!
11: //! Raw captured bytes, pre-decode. Binning-independent: `discretize` and
12: //! `meta.version` changes never touch `stable_layout_hash`, so hashes (and
13: //! the seen-set) survive re-bins. `valid_when` guards do NOT affect the
14: //! hash — stable-field raw bytes are always hashed.
15: 
16: use scorer_features::CompiledFeatureMap;
17: 
18: pub const DOMAIN_SEP: &[u8] = b"determinism.state-scorer.canonical.v1";
19: 
20: /// `feature_bytes` must already be length-checked (== map.total_len);
21: /// callers go through decode first, which enforces it.
22: pub fn canonical_hash(map: &CompiledFeatureMap, feature_bytes: &[u8]) -> [u8; 32] {
23:     debug_assert_eq!(feature_bytes.len(), map.total_len);
24:     let mut h = blake3::Hasher::new();
25:     h.update(DOMAIN_SEP);
26:     h.update(&map.stable_layout_hash);
27:     for &id in &map.stable_fields {
28:         h.update(map.raw_bytes(id, feature_bytes));
29:     }
30:     *h.finalize().as_bytes()
31: }

```


## state-scorer/crates/scorer-novelty/src/pipeline.rs:34

```text

34: 
35: /// Score one state against an archive epoch (immutable read — items in the
36: /// same batch must not see each other's inserts; ARCHITECTURE §9.3).
37: pub fn score_state(
38:     map: &CompiledFeatureMap,
39:     program: &CompiledScoringProgram,
40:     epoch: &CountArchive,
41:     feature_bytes: &[u8],
42: ) -> Result<ScoredState, DecodeError> {
43:     let decoded = decode(map, feature_bytes)?;
44:     let validity = compute_validity(map, &decoded);
45:     let eval = evaluate(program, &decoded, &validity);
46: 
47:     let state_hash = canonical_hash(map, feature_bytes);
48:     let tuple = cell_tuple(map, &decoded, &validity);
49:     let key = cell_key(&tuple);
50: 
51:     let n = epoch.cell_count(key);
52:     let count_novelty = bonus(n);
53:     let duplicate = epoch.is_duplicate(&state_hash);
54:     let novelty_score =
55:         program.novelty_cfg.count_weight * count_novelty + program.novelty_cfg.visual_weight * 0.0;

```


## state-scorer/crates/scorer-features/src/compile.rs:619

```text

619:     // stable_layout_hash: canonical serialization of the hash-relevant
620:     // subset (ARCHITECTURE §5): regions[].{name,size} in map order, then
621:     // every stable feature's {name, region, offset, type} in map order.
622:     // Encoding: length-prefixed strings (u32 LE) and LE integers — explicit
623:     // and platform-independent.
624:     {
625:         let mut h = blake3::Hasher::new();
626:         h.update(b"determinism.state-scorer.stable-layout.v1");
627:         for r in &doc.regions {
628:             h.update(&(r.name.len() as u32).to_le_bytes());
629:             h.update(r.name.as_bytes());
630:             h.update(&r.size.to_le_bytes());
631:         }
632:         for f in fields.iter().filter(|f| f.stability == Stability::Stable) {
633:             h.update(&(f.name.len() as u32).to_le_bytes());
634:             h.update(f.name.as_bytes());
635:             h.update(&(f.region.len() as u32).to_le_bytes());
636:             h.update(f.region.as_bytes());
637:             h.update(&f.region_offset.to_le_bytes());
638:             let ty = f.ty.name();
639:             h.update(&(ty.len() as u32).to_le_bytes());
640:             h.update(ty.as_bytes());
641:             if let FieldType::Bytes { width } = f.ty {
642:                 h.update(&width.to_le_bytes());
643:             }
644:         }
645:         map.stable_layout_hash = *h.finalize().as_bytes();
646:     }
647: 
648:     // -- valid_when guards (full predicate grammar; needs the map) ---------

```


## state-scorer/crates/scorer-features/src/decode.rs:43

```text

43:     }
44: 
45:     let mut values: SmallVec<[FeatureValue; 64]> = SmallVec::with_capacity(map.fields.len());
46:     for f in &map.fields {
47:         let at = f.buf_offset;
48:         let b = &feature_bytes[at..at + f.width as usize];
49:         let v = match f.ty {
50:             FieldType::U8 => FeatureValue::UInt(b[0] as u64),
51:             FieldType::U16Le => FeatureValue::UInt(u16::from_le_bytes([b[0], b[1]]) as u64),
52:             FieldType::U16Be => FeatureValue::UInt(u16::from_be_bytes([b[0], b[1]]) as u64),
53:             FieldType::U32Le => {
54:                 FeatureValue::UInt(u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as u64)
55:             }
56:             FieldType::U32Be => {
57:                 FeatureValue::UInt(u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as u64)
58:             }
59:             FieldType::I8 => FeatureValue::Int(b[0] as i8 as i64),
60:             FieldType::I16Le => FeatureValue::Int(i16::from_le_bytes([b[0], b[1]]) as i64),
61:             FieldType::I16Be => FeatureValue::Int(i16::from_be_bytes([b[0], b[1]]) as i64),
62:             FieldType::I32Le => {
63:                 FeatureValue::Int(i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as i64)
64:             }
65:             FieldType::I32Be => {
66:                 FeatureValue::Int(i32::from_be_bytes([b[0], b[1], b[2], b[3]]) as i64)
67:             }
68:             FieldType::Bitflags8 => FeatureValue::Flags(b[0] as u64),
69:             FieldType::Bitflags16Le => FeatureValue::Flags(u16::from_le_bytes([b[0], b[1]]) as u64),
70:             FieldType::Bitflags32Le => {
71:                 FeatureValue::Flags(u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as u64)
72:             }
73:             // bcd8: one byte; two decimal digits.
74:             FieldType::Bcd8 => FeatureValue::UInt(bcd_byte(b[0], &f.name)?),
75:             // bcd16le: two bytes, little-endian digit-pair order — the first
76:             // (lower-address) byte holds the LOW digit pair:
77:             // value = pair(b[1]) * 100 + pair(b[0]).
78:             FieldType::Bcd16Le => {
79:                 let lo = bcd_byte(b[0], &f.name)?;
80:                 let hi = bcd_byte(b[1], &f.name)?;
81:                 FeatureValue::UInt(hi * 100 + lo)
82:             }
83:             FieldType::Bytes { .. } => FeatureValue::Raw,
84:         };
85:         values.push(v);
86:     }
87:     Ok(DecodedState { values })
88: }

```


## determinism-hypervisor/crates/dh-worker/src/runtime.rs:656

```text

656:     pub fn state_hash(&self) -> [u8; 32] {
657:         self.chain.value()
658:     }
659: }

```


## Instructions and gaps

Only planning artifacts may be written, all in this plan directory. Sibling read-only. No commits, pushes, PRs, bn mutation or implementation. Use bn for later task tracking; no task markdown checkbox list. Existing source tests: EO crates/orch-server/tests/loop_detection.rs and support/loop_fixture.rs, plus loop_parity and loop_signal_parity. RW crates/refwork-verify/tests/integration.rs uses xtask::build_synth_rom; hash_golden tests exist in scorer-novelty. Tests and CI commands here are evidence, not executed checks. Only source reads, bn reads and helper doctor have run. No game identity or private paths are included. Open integration evidence: canonical equivalence vectors must be proven at implementation time against stated state-scorer revision; no third PR/dependency required unless a demonstrated contract mismatch blocks execution.
