No blockers and no major findings. The plan reproduces the platform's canonical hash byte for byte, its replay matches double-run, and its trace-graph semantics are right. There are 7 minor findings and 3 nits, all fixable inside the two PRs without touching CI.

I made no edits to either repo; the review is also saved to my session plan file. I didn't run any builds or tests; everything below comes from reading source in exploration-orchestrator (EO), `../rw-frame-export` (RW, dc7352e) and state-scorer (scorer, 64b9084).

## What I verified against source

**Canonical hash.** The plan's encoding table in `01 › The actual platform hash` matches the scorer exactly:
- **Domain strings:** the stable-layout and canonical domain strings are the same in both (`scorer-novelty/src/hash.rs:18-31`, `scorer-features/src/compile.rs:619-643`).
- **Regions:** authored order; each is the name with a u32 LE length prefix, then the size as u64 LE.
- **Stable features:** authored order; each is name, region, offset as u64, type name, and for `bytes` only, the width as u16.
- **Canonical hash body:** the raw stable bytes in map order. `valid_when` and discretization are excluded.
- **Type names and BCD:** the type names match `lib.rs:87-104`. BCD16LE is `pair(b[1])*100 + pair(b[0])` (`decode.rs:78-81`).
- **Platform use:** the scorer pipeline uses this hash (`pipeline.rs:47`), and EO copies `result.state_hash` into node attrs (`experiment.rs:~2771`).

The oracle APIs exist with the signatures the plan uses: `parse_feature_map(&[u8])`, `compile(doc, bytes, &[ExtractRange], Option<FrameSpec>)`, and `canonical_hash`.

**Replay.** `double_run.rs:64-114` and `map_check.rs:72-123` do the same thing: `Cartridge::from_rom(rom, None)`, `WRAM_INIT_BYTE` (0x55, valid BCD), `vram`/`sram` set to None, hold the last pad, `run_one_frame`, fault check, `blit_completed_frame`, `frame_hash`, then `chain_update` from zero. The padlog parser is `refwork_script::parse`, and `chain_a` comes from the unperturbed leg. The plan reproduces all of this.

**Trace graph.** I checked the plan's B3 matrix against `analyze()` (`loop_analysis.rs:336-446`) and every row holds:
- A single walk always has exactly one terminal SCC, the one containing the final hash. Any arc out of it leads to a vertex that reaches the final hash along the rest of the walk.
- A→B→C ends in a trivial terminal with no attractor candidate.
- A,A without collapsing makes a self-loop.
- With collapsing, A,A,B,B,A becomes three visits with a two-hash cycle whose witness is the earliest tree edge.
- An empty graph is safe.

The plan's `observed_trace_boundary` tag qualifies attractor candidates properly, since `unknown_tail=false` would otherwise leave `coverage_incomplete` false.

**CI and dependencies.**
- No workflow change is needed. `bins/*` is already a workspace member, and RW's `xtask` is already a dev-dependency of refwork-verify.
- The RW deny gate scans only refwork-emu, refwork-harness and refwork-protocol, so refwork-verify code isn't subject to it.
- `serde_json` has no `preserve_order` in either lockfile.
- The B0 read-only journal claims hold: `world.rs:478` calls the writable `Journal::load`, and `world.rs:641` prints the read-only marker.

## Findings

1. **Minor. The store hash is mislabelled as canonical.**
   - **Where:** `03 › Version 1 document`, Source and Node rows ("Store hash basis is canonical scorer identity").
   - **Evidence:** export only works on `PersistentServices::reload_readonly`. That replays `orch-fakes`, whose state hashes are fake grid hashes (`orch-fakes/src/grid.rs:419`, `hypervisor.rs:372`), not scorer canonical hashes.
   - **Fix:** define store `state_hash` in the schema doc as "the scorer-assigned `synth.state_hash` attr", and drop the word canonical for store sources.

2. **Minor. Rows carry no version or projection, so traced graphs lose provenance.**
   - **Where:** `01 › Fixed frame-export contract` and `04 › import-trace`.
   - **Evidence:** the six-key row contract has no version, `import-trace` only reads rows, and `GraphSourceV1` has no projection field. A per-projection over-merge comparison then depends on files kept outside the graph.
   - **Fix:** add an optional `--summary <summary.json>` to `import-trace`; this extends the fixed CLI contract without breaking it. It would reject an unknown `schema_version` or a `frames` mismatch, and copy `projection` into `GraphSourceV1` (nullable when the flag is absent).

3. **Minor. One malformed BCD value aborts the whole export.**
   - **Where:** `01 › Decoder and map validity`.
   - **Evidence:** the scorer rejects such states too (`decode.rs:26-34`), so this is consistent with the platform. But on a real trace, one transient bad volatile BCD value kills the run.
   - **Fix:** keep the failure, but make the error name the frame and the feature (names are already allowed output). Document adding `valid_when` as the remedy, and add an A3 test.

4. **Minor. The padlog's `rom_blake3` handling is unspecified.**
   - **Where:** `02 › Replay and lifecycle`.
   - **Evidence:** `PadLog.rom_blake3` is advisory (`refwork-script/src/lib.rs:21-23`), and it is a cartridge identity.
   - **Fix:** state that it is ignored, as double-run does, and never printed, even on mismatch. Add a sentinel check for it in A3.

5. **Minor. The `research/` directory is a clean-room and size risk.**
   - **Where:** `research/` and `00 › Review coverage`.
   - **Evidence:** it holds 3.3 MB across 88 files, including 1.9 MB of raw model `stdout.jsonl` transcripts. Those echo the RW demo fixture's RAM offsets (`refwork-featuremap/src/lib.rs:1357+`), and the metadata files record CLI tool paths (`<home>/.local/bin/...`). I found no real home paths or hostnames.
   - **Fix:** don't commit the raw transcripts. Keep the dispositions, hashes and decision docs, and run a sentinel search before committing.

6. **Minor. The exporter may hash maps the scorer would reject.**
   - **Where:** `01 › Blocking implementation gate A0`.
   - **Evidence:** the scorer's `compile` enforces extra checks such as layout coverage, layout overlap and size limits (`compile.rs:185-263`), so RW could produce a "canonical" hash for a map the platform never accepts.
   - **Fix:** have the A0 oracle assert that `compile` succeeds for every map RW accepts, and document that RW's acceptance is no guarantee the platform will accept the map.

7. **Minor. The B4 smoke test can pass trivially.**
   - **Where:** `05 › Cross-repository B4 recipe`.
   - **Evidence:** nothing requires the synthetic map to vary. With a constant projection, collapsing yields one visit and every assertion still passes.
   - **Fix:** have `frame_export_fixture` emit one constant and one per-frame-changing stable feature. Then assert that `proj_hash` gives at least 1 and fewer visits than frames, and `wram_digest` gives more than one visit.

8. **Nit. Duplicate-key rejection needs a stated mechanism** (`03 › Deterministic serialization` and `04 › import-trace`). Serde's derive only catches duplicate struct fields; `serde_json::Map` and `BTreeMap` silently keep the last value. Specify a rejecting map visitor for attrs and the `stable`/`volatile` maps, and always serialize from a `BTreeMap`.

9. **Nit. Two placeholders need documenting** (`04 › Trace coverage` and `› Report JSON`). For traces, `checkpoint_status=Stopped` is a fabricated value. Without `--collapse-runs`, self-loops just mean the trace stayed on the same hash, not that it left and came back. Say both in the schema doc, and surface `collapse_runs` in `interpretation`.

10. **Nit. A stale line reference** (`02 › Existing insertion points`). The dispatch is at `main.rs:~107-112`, not `:87`.

## Verdict

The plan is well grounded. Its central claim, that the exporter reproduces the platform's canonical state hash, holds byte for byte against the pinned scorer source. Replay matches double-run, so the summary `chain_hash` will equal `chain_a`. The trace-graph semantics are correct, including the end-of-trace terminal component. Determinism, versioning, synthetic-only tests and staying inside the existing CI are all designed in properly, and the B0 read-only-journal correction is real and well scoped. What remains is labelling and provenance (findings 1 and 2), operational robustness (3 and 4), and pruning committed research transcripts (5). It's ready to implement once those minor fixes are folded in.
