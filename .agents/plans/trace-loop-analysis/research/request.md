# User request (planning contract)

Use $implementation-plan with plan name `trace-loop-analysis` for preestablished/exploration-orchestrator; branch feat/trace-loop-analysis, fresh from origin/main. The plan also covers preestablished/reference-workload, read-only at ../rw-frame-export, branch feat/padlog-frame-export, fresh from origin/main. Read it, do not edit it. PLANNING ONLY: create the plan under .agents/plans/trace-loop-analysis/. Do not modify source code, commit, push, or open a PR. Do not ask questions. Run the full skill workflow, including the three-seat panel (Opus via claude, Sol via codex, Grok via grok) for proposals and refinement using panel.py. Pass --timeout 1800 from the start, run long calls in background and poll, allowing more than timeout plus 30-second auth check. If Grok times out or hits an internal CLI error, retry once with new output directory; split oversized packets. Other seat failures except explicit usage exhaustion are blockers. Each model only through its own subscription CLI; never opencode, Fable, or Astra.

Split work into two PR packages (reference-workload exporter; exploration-orchestrator schema + orch-graph CLI + import-trace), gates for each repo, and execution handoff listing exact CI-equivalent commands per repo. Final response: Ready/Blocked, plan path, plain chosen design, seat statuses with retries/splits, questions truly needing Matt.

## Goal
Bean exploration-orchestrator-d6ap expanded scope; linked reference-workload-muj9. Make merged offline loop analyzer usable outside Rust tests:
1. reference-workload per-frame exporter replays recorded padlog through reference emulator, JSONL decoded state per frame; operator supplies cartridge and feature map at runtime, neither enters repo.
2. exploration-orchestrator versioned exploration-DAG export, orch-graph export/analyze, frame-chain adapter import-trace feeding existing loop_analysis::analyze().
Two PRs, one per repo; this plan covers both.

## Verify existing code
EO: crates/orch-server/src/loop_analysis.rs GraphInput, GraphNode, GraphObservation, ScanCoverage, LoopReport, load_graph, analyze; PR #2 and docs/loop-detection.md. No serialization or CLI. d6ap: documented versioned schema nodes (id,parent,depth,canonical hash,snapshot ref,DHILOG segment ref,attrs), edges (tree/duplicate back-edge,action or choice label,batch/job keys), optional selection-log records; deterministic order. Acceptance export->import->analyze identical LoopReport on synthetic corridor fixture, byte-identical exports, reject unknown version, golden fixture + schema doc, no workload-specific fields.
RW: refwork-emu Core/Cartridge/RegionBuffers; refwork-featuremap parse_feature_map, stable|volatile, valid_when, discretize; refwork-verify decode.rs read_feature_value/is_valid, map_check replay, double_run replay chain hash via refwork-hash frame_hash/chain_update; refwork-script PadLog. feature-maps/demo-game.yaml placeholder only.
Find actual canonical projected hash in state-scorer, snapshot-store, exploration-orchestrator, reference-workload refwork-dh-client. Exporter must faithfully reproduce same projection, discretization, hash and encoding, or explain precisely inability and substitute. Over-merge meaningless with wrong hash.

## Fixed CLI contracts
```
refwork-verify frame-export --rom <cartridge-file> --map <feature-map.yaml> --padlog <padlog> --out <rows.jsonl> [--frames <n>]
```
Replays power-on like double-run/map-check. One JSON object per line per frame, ordered frames and deterministic key order:
```
{"frame":<u64>,"proj_hash":"<hex canonical projected hash>","feat_digest":"<hex digest of all decoded features, stable and volatile, invalid as null>","wram_digest":"<hex digest of full work RAM>","stable":{<name>:<value or null when valid_when false>},"volatile":{<name>:<value or null>}}
```
Never writes raw memory or framebuffer bytes; never prints cartridge path or feature offsets. Exactly one JSON summary line on stdout:
```
{"schema_version":1,"frames":<n>,"chain_hash":"<hex identical to double-run chain_a for same padlog>","projection":"<id of canonical projection used>"}
```
Byte-identical rows across runs.

New bin crate crates/orch-graph or bins/orch-graph:
```
orch-graph export ...
orch-graph analyze <graph.json> [--out <report.json>]
orch-graph import-trace --rows <rows.jsonl> --out <graph.json> [--hash proj_hash|feat_digest|wram_digest] [--collapse-runs]
```
Export reads quiesced store like load_graph. Analyze JSON LoopReport vertices, cyclic SCCs with witnesses, terminal SCCs, attractor candidates, counts, coverage. Import builds single-path graph one node per visit; collapse consecutive equal chosen hashes into one visit so cycles mean leaving and returning. Previous visit is parent. Generic attrs record frame ranges. Scan complete. Qualify end-of-trace terminal component; do not overstate attractors.

## Non-product over-merge
Offline script/report outside both repos, ekb2 remains blocked. Product emits canonical hash, full decoded feature vector and full-RAM digest. Metric numerator pairs of distinct frames/visits sharing projected hash but differing under finer projection; denominator all pairs sharing projected hash, per projection level.

## Constraints
No users, no backward compatibility, no feature flags. Clean-room: no game/ROM identity, RAM offsets, private paths, hostnames or absolute home paths in committed files, plan/PR text or fixtures. Synthetic cartridge/program + feature map tests only. Do not change CI workflows unless strictly necessary; .github changes require Matt review. No source or sibling edits in this planning session. Existing AGENTS bn tracking instructions read; no bn mutations because they commit/push a shared hub, conflicting with this explicit planning-only/no-publish request. Existing beans remain governing execution issues.
