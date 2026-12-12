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

Use `parse_feature_map`; reject both parser errors and nonempty returned validation errors. Compile all feature reads and guards once. Accept only reads from the actual `wram` region; never silently alias another named region to WRAM. Check nonnegative offsets, checked offset-plus-width, declared region bounds and actual buffer bounds. Reject unresolved/zero/overlarge byte widths, including widths that do not fit the scorer's u16 contract. Reject unknown, volatile or bytes-valued guard references. Reject duplicate feature names if the shared validator has not already done so. There is no zero-fill fallback.

Proposed `ExactValue` covers signed integer, unsigned integer, flags and bytes digest. BCD8 means high_nibble * 10 + low_nibble, requiring each nibble <= 9. BCD16LE means bcd(byte[1]) * 100 + bcd(byte[0]), with the low digit pair first. Decode unsigned big-endian as unsigned, signed values with sign extension, and valid BCD decimal using validated nibbles and scorer digit-pair order. Decode every guard input needed to evaluate validity, using raw decoded values even if that input has its own false guard. A guard-false output must be null and must not decode or fail on its masked payload, except when that same feature is independently required as a guard input. A guard-valid malformed BCD or undecodable guard input fails the export; do not add a new sentinel value to the fixed row contract. Canonical raw-byte hashing remains unchanged. The scorer service decodes all fields before validity and may reject a state whose masked BCD payload is malformed; the exporter still reproduces its canonical_hash function on those bytes, without claiming the scorer service accepted that state. Evaluate leaf guards against the complete decoded values with all guard inputs treated as valid; do not chain null masks. Optional scalar width must equal the derived width when present, as both validators require. RW lib.rs:733-752 and scorer compile.rs:661-669 reject volatile guards; do not broaden them based on decode accepting volatile fields. Numeric comparisons may widen to i128. `compute_validity` at scorer `predicate.rs:494` verifies this interpretation. Never route export through the unchecked `read_feature_value` or unchanged `decode_packed` BCD path.

## Platform capture binding evidence

The same region-relative bytes reach the scorer: reference-workload `refwork-harness/src/regions.rs:147-159` turns the published mapping pointer into the exact array passed as RegionBuffers.wram (`:354`); `agent.rs:111-119` publishes that mapping under name wram and its full length. The hypervisor `dh-worker/src/service.rs:3405-3439` resolves each ExtractRange and calls channel.read_region(region, offset, destination). guest-sdk `detguest-host/src/manifest.rs:109-165` interprets the offset relative to the region's logical extent concatenation, without a bus-address or mirror rebase. Thus logical region start is the start of Core::wram, and lengths agree. guest-sdk revision: 40a2501449d799b08925f448d41834faee4ba5cf. Harness tests/mock_agent.rs:303 and regions.rs:552 check the published/active buffer length; host manifest tests cover extent stitching. Document this chain in the vector README and include a synthetic slice lookup case. These are source-verified bindings, not a claim that a private VM trace was run.

## Blocking implementation gate A0: independent canonical vectors

Create proposed `tests/canonical_projection.rs`, synthetic fixtures and fixture provenance under the existing `crates/refwork-verify/tests/` parent. Goldens must contain literal expected stable-layout and canonical hashes generated from the actual pinned scorer, not from the new RW implementation. Cover reordered features/regions, volatile-only changes, stable changes under false guards, metadata/discretization-only edits, signed/endian/BCD/bytes fields and unused region declarations. Include at least one reordered extraction layout to prove raw-byte lookup rather than concatenated capture-buffer hashing. Differentiate vector construction from CLI rejection of unavailable regions.

Add an ignored integration test `differential_against_pinned_scorer` in `canonical_projection.rs`. It reads `STATE_SCORER_REPO`, verifies the exact Git revision and clean relevant source inventory, and creates a disposable standalone oracle Cargo project outside both repositories under the system temporary directory, with its own empty [workspace] table and with path dependencies on the read-only `scorer-features` and `scorer-novelty` crates and a separate target directory. Its small generated driver uses only scorer-owned APIs: scorer_features::parse_feature_map(&artifact_bytes), scorer_features::compile(&doc, &artifact_bytes, &layout, None), scorer_features::ExtractRange and scorer_novelty::canonical_hash over the very same synthetic vector cases; compare oracle hashes to both literal goldens and the new RW implementation. Do not modify state-scorer or add this path dependency to RW's production workspace/CI. Record vector construction, expected outputs and oracle revision in proposed `tests/fixtures/canonical-projection/README.md`, with the exact portable invocation in the handoff. Capture oracle source, resolved dependency lock, revision and output in the A0 evidence. The generated scratch project resolves its own lock (the outer RW --locked does not lock this project); use pinned scorer-source dependencies and record resolved versions. Honor CARGO_NET_OFFLINE when requested and fail clearly on missing cached dependencies; do not silently skip. This opt-in oracle test fails clearly if the checkout/revision is unavailable; normal CI runs committed literal-vector tests without it. A disposable planning probe already compiled this standalone path-dependency arrangement offline with the exported scorer parser/compiler/hash APIs; this proves harness feasibility, not hash-vector parity. A0 is satisfied only by a real differential run and literal vectors in normal tests. Stop PR A on any mismatch; resolve encoding instead of relabeling a substitute hash.

Acceptance: `cargo test --locked -p refwork-verify --test canonical_projection` checks literal values, not only repeatability. It runs without state-scorer after vectors are committed. All numeric coordinates in synthetic maps are generated fixture data; never transcribe operator map offsets.
