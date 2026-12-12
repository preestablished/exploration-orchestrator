One bounded divergence pass for your independent proposal. Do not use tools, delegate, implement, edit, or invoke skills. Preserve every constraint. Explore this concrete ownership axis: a graph interchange built around serialized existing GraphInput/LoopReport facts with rich DAG metadata joined by node/job IDs, rather than separate mirror DTOs for every analysis type. Propose one viable complete alternative with exact ownership, validation, field encoding, ordering, and two-PR execution gates. If this creates more state/special cases than a versioned DTO, explain unavoidable convergence and retain your original recommendation. Do not invent a weak alternative for variety. Resolve no missing facts by guessing. Keep under 1800 words.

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

# Grounded brief

User-confirmed context: has_active_users=false; backward_compatibility_required=false; feature_flags=not-applicable (no flags). Recorded 2026-12-12T00:00:00Z, date-level timestamp, no message time supplied.

## Revisions and inventory

- exploration-orchestrator: 977226cdde945fe93cc9dedb7a135ed451170266; pre-plan status SHA256 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; clean.

- reference-workload: dc7352e64a03c15c4750689b7180313cc3e843b0; pre-plan status SHA256 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; clean.

- state-scorer: 64b9084d7bc6628651a2cc15cc0852d130e41f78; pre-plan status SHA256 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; clean.

- snapshot-store: ad82117b5dc65b05cdb92ed5b392b886160f034f; pre-plan status SHA256 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; clean.

- determinism-hypervisor: 39f9b1a52166978d257043dc9b797b3d1ac94bb3; pre-plan status SHA256 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855; clean.

## Findings and map

Verified: EO GraphInput is analyzer-specific and omits rich NodeMeta fields. load_graph enforces scope/tree/hash invariants but analyze trusts validated input and can panic on dangling IDs. TransitionBatchV2 is crate-private; it retains job decisions with burst labels and sealed slots. Graph schema must retain analysis facts even for unresolved duplicates. Optional selection logs have no established durable store source; represent absence honestly. PersistentServices::reload_readonly reads the persisted simulation journal without mutation; no production SnapshotStoreClient transport adapter exists in this repository. Export CLI must select an actual usable store source rather than invent a transport.
Canonical identity is the scorer-novelty canonical_hash, not RAM/framebuffer chain, DH state hash, snapshot ID, novelty cell or fake scorer identity. Stable raw bytes are concatenated in authored feature order, after stable-layout digest. Discretization changes novelty cells, never canonical hashes. valid_when does not mask canonical hash input. Scorer layout encoding has explicit length-prefixed UTF-8, LE integers, region order, stable feature order and bytes width. Refwork already has all map data to reproduce it without a third repository change, but differential goldens are essential. refwork decode has known unsuitable paths: BCD returned packed value, unsigned big-endian conversion sign-extends, bytes XOR loses information, unsupported reads silently zero-fill. Do not blindly use this for a full decoded feature vector.
RW parse_feature_map returns validation errors alongside parsed map; caller must reject errors. Emulator exposes WRAM only for feature export; maps reading unavailable regions need fail-closed validation. Bytes features create tension with never exposing raw memory: choose an explicit safe digest representation or reject unsupported maps, do not XOR-fold or leak arrays. Frame numbering and --frames 0 need an explicit choice matching chain semantics. Existing double_run zero override means padlog length; map_check Option(0) yields zero.
These are design axes for independent proposals, not a preferred design. No active users/back-compat/flags. No external dependency request is filed in this planning-only session. Existing linked beans own the two deliverables; ekb2 stays blocked.

## exploration-orchestrator/crates/orch-server/src/loop_analysis.rs:1

```text

1: //! Offline analysis of a quiescent experiment's recorded state-hash graph.
2: 
3: use std::collections::{BTreeMap, BTreeSet, VecDeque};
4: 
5: use orch_checkpoint::{decode_checkpoint, ExperimentState};
6: use orch_clients::{
7:     snapshot_store::{
8:         GetMetadataRequest, MetadataKey, NodeMeta, OrderBy, QueryNodesRequest, SnapshotStoreClient,
9:     },
10:     ClientError, ClientErrorKind,
11: };
12: use orch_core::types::{NodeId, NodeStatus, StateHash};
13: use orch_driver::node_attrs::decode_node_attrs;
14: 
15: use crate::transition_log::{decode_batch, decode_format, DecodeError};
16: 
17: #[derive(Debug, Clone, PartialEq, Eq)]
18: pub struct GraphInput {
19:     pub nodes: Vec<GraphNode>,
20:     pub observations: Vec<GraphObservation>,
21:     pub coverage: ScanCoverage,
22: }
23: 
24: #[derive(Debug, Clone, Copy, PartialEq, Eq)]
25: pub struct GraphNode {
26:     pub node_id: NodeId,
27:     pub parent: Option<NodeId>,
28:     pub state_hash: StateHash,
29:     pub status: NodeStatus,
30:     pub expand_count: u64,
31: }
32: 
33: #[derive(Debug, Clone, Copy, PartialEq, Eq)]
34: pub struct GraphObservation {
35:     pub batch_seq: u64,
36:     pub job_idx: u32,
37:     pub parent: NodeId,
38:     pub matched: Option<NodeId>,
39:     pub state_hash: StateHash,
40:     pub saw_unresolved: bool,
41: }
42: 
43: #[derive(Debug, Clone, PartialEq, Eq)]
44: pub struct ScanCoverage {
45:     pub checkpoint_status: ExperimentState,
46:     pub checkpoint_end_exclusive: u64,
47:     pub end_batch_exclusive: u64,
48:     pub missing_batches: Vec<u64>,
49:     pub unsealed_batches: Vec<u64>,
50:     pub sealed_batch_count: u64,
51:     pub node_row_count: usize,
52:     pub unknown_tail: bool,
53: }
54: 
55: #[derive(Debug, Clone, PartialEq, Eq)]
56: pub struct LoopReport {
57:     pub vertices: Vec<Vertex>,
58:     pub cyclic_sccs: Vec<Component>,
59:     pub terminal_sccs: Vec<Component>,
60:     pub attractor_candidates: Vec<Component>,
61:     pub unresolved_diagnostics: Vec<GraphObservation>,
62:     pub counts: ObservationCounts,
63:     pub coverage: ScanCoverage,
64: }
65: 
66: #[derive(Debug, Clone, PartialEq, Eq)]
67: pub struct Vertex {
68:     pub state_hash: StateHash,
69:     pub nodes: Vec<GraphNode>,
70: }
71: 
72: #[derive(Debug, Clone, PartialEq, Eq)]
73: pub struct Component {
74:     pub members: Vec<StateHash>,
75:     pub witness: Option<Vec<WitnessHop>>,
76:     pub has_unresolved_outgoing: bool,
77:     /// Qualifies closure for a terminal component when the scan is incomplete.
78:     pub coverage_incomplete: bool,
79: }
80: 
81: #[derive(Debug, Clone, Copy, PartialEq, Eq)]
82: pub struct WitnessHop {
83:     pub from: StateHash,
84:     pub to: StateHash,
85:     pub evidence: EdgeEvidence,
86: }
87: 
88: #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
89: pub enum EdgeEvidence {
90:     Tree { parent: NodeId, child: NodeId },
91:     Duplicate { batch_seq: u64, job_idx: u32 },
92: }
93: 
94: #[derive(Debug, Clone, Copy, PartialEq, Eq)]
95: pub struct ObservationCounts {
96:     pub unique_job_keys: usize,
97:     pub resolved_keys: usize,
98:     pub currently_unresolved_keys: usize,
99:     pub ever_unresolved_keys: usize,
100:     pub distinct_traversal_arcs: usize,
101: }
102: 
103: #[derive(Debug, Clone, PartialEq, Eq)]
104: pub enum LoopAnalysisError {

```

## exploration-orchestrator/crates/orch-server/src/loop_analysis.rs:179

```text

179:         DecodeError::Version => LoopAnalysisError::UnsupportedStore,
180:     }
181: }
182: 
183: /// Load a checkpoint-bounded duplicate prefix alongside all current node rows.
184: /// The caller must quiesce writes for the duration of the scan.
185: pub fn load_graph<S: SnapshotStoreClient>(
186:     store: &S,
187:     experiment_id: &str,
188:     config_hash: &[u8; 32],
189:     end_batch_exclusive: Option<u64>,
190: ) -> Result<GraphInput, LoopAnalysisError> {
191:     let marker = read_metadata(store, MetadataKey::transition_format(experiment_id))?
192:         .ok_or(LoopAnalysisError::UnsupportedStore)?;
193:     decode_format(&marker, experiment_id).map_err(decode_error)?;
194:     let bytes = read_metadata(store, MetadataKey::checkpoint(experiment_id))?
195:         .ok_or(LoopAnalysisError::MissingCheckpoint)?;
196:     let checkpoint = decode_checkpoint(&bytes, experiment_id, config_hash)
197:         .map_err(|error| LoopAnalysisError::Malformed(error.to_string()))?;
198:     let end = end_batch_exclusive.unwrap_or(checkpoint.batch_seq);
199:     if end < checkpoint.batch_seq {
200:         return Err(LoopAnalysisError::BoundBelowCheckpoint {
201:             requested: end,
202:             checkpoint: checkpoint.batch_seq,
203:         });
204:     }
205: 
206:     let query = QueryNodesRequest {
207:         experiment_id: experiment_id.to_owned(),
208:         statuses: Vec::new(),
209:         min_progress: None,
210:         max_progress: None,
211:         min_novelty: None,
212:         min_depth: None,
213:         max_depth: None,
214:         created_after: None,
215:         updated_after: None,
216:         order_by: OrderBy::CreatedAt,
217:         limit: None,
218:     };
219:     let rows = store
220:         .query_nodes(query)
221:         .map_err(LoopAnalysisError::Read)?
222:         .nodes;
223:     let nodes = validate_tree(experiment_id, &rows)?;
224:     let mut coverage = ScanCoverage {
225:         checkpoint_status: checkpoint.status,
226:         checkpoint_end_exclusive: checkpoint.batch_seq,
227:         end_batch_exclusive: end,
228:         missing_batches: Vec::new(),
229:         unsealed_batches: Vec::new(),
230:         sealed_batch_count: 0,
231:         node_row_count: nodes.len(),
232:         unknown_tail: true,
233:     };
234:     let mut observations = Vec::new();
235:     for seq in 0..end {
236:         let Some(bytes) = read_metadata(store, MetadataKey::transition_batch(experiment_id, seq))?
237:         else {
238:             coverage.missing_batches.push(seq);
239:             continue;
240:         };
241:         let batch = decode_batch(&bytes, experiment_id, seq).map_err(|error| match error {
242:             DecodeError::Scope => LoopAnalysisError::Scope,
243:             DecodeError::Malformed(message) => {
244:                 LoopAnalysisError::Malformed(format!("batch {seq}: {message}"))
245:             }
246:             DecodeError::Version => LoopAnalysisError::Malformed(format!(
247:                 "batch {seq}: unsupported transition format; start a fresh run"
248:             )),
249:         })?;
250:         if !nodes.contains_key(&batch.parent) {
251:             return Err(LoopAnalysisError::DanglingEndpoint(batch.parent));
252:         }
253:         if batch.summary.is_some() {
254:             coverage.sealed_batch_count += 1;
255:         } else {
256:             coverage.unsealed_batches.push(seq);
257:         }
258:         for (job_idx, observation) in batch.observations {
259:             if let Some(matched) = observation.matched {
260:                 let target = nodes
261:                     .get(&matched)
262:                     .ok_or(LoopAnalysisError::DanglingEndpoint(matched))?;
263:                 if target.state_hash != observation.state_hash {
264:                     return Err(LoopAnalysisError::HashMismatch {
265:                         batch_seq: seq,
266:                         job_idx,
267:                         matched,
268:                     });
269:                 }
270:             }
271:             observations.push(GraphObservation {
272:                 batch_seq: seq,
273:                 job_idx,
274:                 parent: batch.parent,
275:                 matched: observation.matched,
276:                 state_hash: observation.state_hash,
277:                 saw_unresolved: observation.saw_unresolved,
278:             });
279:         }
280:     }
281:     Ok(GraphInput {
282:         nodes: nodes.into_values().collect(),
283:         observations,
284:         coverage,
285:     })
286: }
287: 
288: fn validate_tree(

```

## exploration-orchestrator/crates/orch-server/src/loop_analysis.rs:323

```text

323:                     node_id: row.node_id,
324:                     parent: row.parent_node_id,
325:                     state_hash: attrs.synth.state_hash,
326:                     status: row.status,
327:                     expand_count: row.expand_count,
328:                 },
329:             ))
330:         })
331:         .collect()
332: }
333: 
334: /// Analyze loader-validated inputs or equivalent in-memory fixtures.
335: /// Every node ID and observation key must be unique and all endpoints must exist.
336: pub fn analyze(input: &GraphInput) -> LoopReport {
337:     let mut grouped = BTreeMap::<_, Vec<_>>::new();
338:     for node in &input.nodes {
339:         grouped.entry(node.state_hash).or_default().push(*node);
340:     }
341:     let vertices: Vec<_> = grouped
342:         .into_iter()
343:         .map(|(state_hash, mut nodes)| {
344:             nodes.sort_unstable_by_key(|node| node.node_id);
345:             Vertex { state_hash, nodes }
346:         })
347:         .collect();
348:     let ids: BTreeMap<_, _> = vertices
349:         .iter()
350:         .enumerate()
351:         .flat_map(|(index, vertex)| vertex.nodes.iter().map(move |node| (node.node_id, index)))
352:         .collect();
353: 
354:     let mut edges = vec![BTreeMap::new(); vertices.len()];
355:     let mut insert_edge = |from: NodeId, to: NodeId, evidence: EdgeEvidence| {
356:         edges[ids[&from]]
357:             .entry(ids[&to])
358:             .and_modify(|prior: &mut EdgeEvidence| *prior = (*prior).min(evidence))
359:             .or_insert(evidence);
360:     };
361:     for node in &input.nodes {
362:         if let Some(parent) = node.parent {
363:             insert_edge(
364:                 parent,
365:                 node.node_id,
366:                 EdgeEvidence::Tree {
367:                     parent,
368:                     child: node.node_id,
369:                 },
370:             );
371:         }
372:     }
373: 
374:     let mut unresolved = BTreeSet::new();
375:     let mut unresolved_diagnostics = Vec::new();
376:     let mut resolved = 0;
377:     for observation in &input.observations {
378:         if let Some(matched) = observation.matched {
379:             resolved += 1;
380:             insert_edge(
381:                 observation.parent,
382:                 matched,
383:                 EdgeEvidence::Duplicate {
384:                     batch_seq: observation.batch_seq,
385:                     job_idx: observation.job_idx,
386:                 },
387:             );
388:         } else {
389:             unresolved.insert(ids[&observation.parent]);
390:         }
391:         if observation.saw_unresolved {
392:             unresolved_diagnostics.push(*observation);
393:         }
394:     }
395:     unresolved_diagnostics.sort_unstable_by_key(|obs| (obs.batch_seq, obs.job_idx));
396: 
397:     let (components, membership) = strongly_connected(&edges);
398:     let mut cyclic_sccs = Vec::new();
399:     let mut terminal_sccs = Vec::new();
400:     let mut attractor_candidates = Vec::new();
401:     let incomplete = input.coverage.unknown_tail
402:         || !input.coverage.missing_batches.is_empty()
403:         || !input.coverage.unsealed_batches.is_empty();
404:     for members in components {
405:         let first = members[0];
406:         let cyclic = members.len() > 1 || edges[first].contains_key(&first);
407:         let terminal = members.iter().all(|&from| {
408:             edges[from]
409:                 .keys()
410:                 .all(|&to| membership[from] == membership[to])
411:         });
412:         if !cyclic && !terminal {
413:             continue;
414:         }
415:         let component = Component {
416:             members: members.iter().map(|&id| vertices[id].state_hash).collect(),
417:             witness: cyclic.then(|| witness(first, members.len(), &edges, &membership, &vertices)),
418:             has_unresolved_outgoing: members.iter().any(|id| unresolved.contains(id)),
419:             coverage_incomplete: terminal && incomplete,
420:         };
421:         if cyclic {
422:             cyclic_sccs.push(component.clone());
423:         }
424:         if terminal {
425:             if cyclic {
426:                 attractor_candidates.push(component.clone());
427:             }
428:             terminal_sccs.push(component);
429:         }
430:     }
431: 
432:     LoopReport {
433:         vertices,
434:         cyclic_sccs,
435:         terminal_sccs,
436:         attractor_candidates,
437:         counts: ObservationCounts {
438:             unique_job_keys: input.observations.len(),
439:             resolved_keys: resolved,
440:             currently_unresolved_keys: input.observations.len() - resolved,
441:             ever_unresolved_keys: unresolved_diagnostics.len(),
442:             distinct_traversal_arcs: edges.iter().map(BTreeMap::len).sum(),
443:         },
444:         unresolved_diagnostics,
445:         coverage: input.coverage.clone(),
446:     }
447: }
448: 
449: type Edges = [BTreeMap<usize, EdgeEvidence>];
450: 

```

## exploration-orchestrator/crates/orch-clients/src/snapshot_store.rs:47

```text

47: }
48: 
49: #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
50: pub struct NodeMeta {
51:     pub experiment_id: String,
52:     pub node_id: NodeId,
53:     pub parent_node_id: Option<NodeId>,
54:     pub depth: u64,
55:     pub snapshot_ref: SnapshotRef,
56:     pub input_log_id: Option<InputLogId>,
57:     pub status: NodeStatus,
58:     pub progress_score: Score,
59:     pub novelty_score: Novelty,
60:     pub visit_count: u64,
61:     pub expand_count: u64,
62:     pub last_visited_at: u64,
63:     pub created_at: u64,
64:     pub updated_at: u64,
65:     pub attrs: NodeAttrs,
66: }
67: 
68: #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]

```

## exploration-orchestrator/crates/orch-driver/src/node_attrs.rs:35

```text

35:     }
36: }
37: 
38: #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
39: pub struct OrchNodeAttrsV1 {
40:     pub magic: [u8; 8],
41:     pub version: u16,
42:     pub machine_config_hash: Digest32,
43:     pub determinism_class: DeterminismClass,
44:     pub goal: bool,
45:     pub prune_reason: Option<String>,
46:     pub root: Option<RootNodeAttrs>,
47:     pub synth: SynthContextAttrs,
48: }
49: 
50: impl OrchNodeAttrsV1 {
51:     #[must_use]
52:     pub fn new(
53:         machine_config_hash: Digest32,
54:         determinism_class: DeterminismClass,
55:         synth: SynthContextAttrs,
56:     ) -> Self {
57:         Self {
58:             magic: ORCH_NODE_ATTRS_MAGIC,
59:             version: ORCH_NODE_ATTRS_VERSION,
60:             machine_config_hash,
61:             determinism_class,
62:             goal: false,
63:             prune_reason: None,
64:             root: None,
65:             synth,
66:         }
67:     }
68: 
69:     #[must_use]
70:     pub fn with_root(mut self, root: RootNodeAttrs) -> Self {
71:         self.root = Some(root);
72:         self
73:     }
74: 
75:     #[must_use]
76:     pub fn with_goal(mut self, goal: bool) -> Self {
77:         self.goal = goal;
78:         self
79:     }
80: 
81:     #[must_use]
82:     pub fn with_prune_reason(mut self, prune_reason: impl Into<String>) -> Self {
83:         self.prune_reason = Some(prune_reason.into());
84:         self
85:     }
86: }
87: 
88: #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
89: pub struct RootNodeAttrs {
90:     pub framebuffer: Option<FbInfo>,
91:     pub fps: Option<FpsRational>,
92:     pub pad_layout: Option<PadLayoutAttrs>,
93: }
94: 
95: #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
96: pub struct FpsRational {
97:     pub numerator: u32,
98:     pub denominator: u32,
99: }
100: 
101: #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
102: pub struct PadLayoutAttrs {
103:     pub alphabet: String,
104:     pub button_bits: BTreeMap<String, u32>,
105: }
106: 
107: #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
108: pub struct SynthContextAttrs {
109:     pub created_by_burst: Option<ProvenancedBurst>,
110:     pub config_fingerprint: Option<ConfigFingerprint>,
111:     pub decoded_features: BTreeMap<String, FiniteF64>,
112:     pub frame_counter: FrameCount,
113:     pub state_hash: StateHash,
114:     pub cell_key: CellKey,
115:     pub stage: Stage,
116:     pub score: Score,
117:     pub novelty: Novelty,
118:     pub recent_inputs: Option<Burst>,
119: }

```

## exploration-orchestrator/crates/orch-server/src/transition_log.rs:24

```text

24: pub(crate) const TRANSITION_FORMAT_VERSION: u8 = 2;
25: const MAX_VALUE_BYTES: usize = 16 * 1024 * 1024;
26: const MAX_KEY_BYTES: usize = 512;
27: const MAX_JOBS: u32 = 256;
28: 
29: #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
30: pub(crate) struct TransitionFormatV2 {
31:     pub version: u8,
32:     pub experiment_id: String,
33: }
34: 
35: #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
36: pub(crate) struct TransitionBatchV2 {
37:     pub version: u8,
38:     pub experiment_id: String,
39:     pub batch_seq: u64,
40:     pub parent: NodeId,
41:     pub observations: BTreeMap<u32, DuplicateObservation>,
42:     pub decisions: Option<Vec<Option<SlotDecision>>>,
43:     pub summary: Option<SealedLoopBatch>,
44: }
45: 
46: #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
47: pub(crate) struct SlotDecision {
48:     pub commit: ChildCommit,
49:     pub burst: BurstId,
50:     pub hash: StateHash,
51:     pub cell: CellKey,
52:     pub score_bits: u64,
53:     pub novelty_bits: u64,
54:     pub goal: bool,
55: }
56: 
57: #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
58: pub(crate) enum SealedSlot {
59:     Retained(RetainedSlot),
60:     Resolved { node: NodeId, hash: StateHash },
61:     Unresolved,
62:     Other,
63: }
64: 
65: #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
66: pub(crate) struct RetainedSlot {
67:     pub node: NodeId,
68:     pub hash: StateHash,
69:     pub burst: BurstId,
70:     pub live: bool,
71: }
72: 
73: #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
74: pub(crate) struct SealedLoopBatch {
75:     pub slots: Vec<SealedSlot>,
76:     pub observed_node: NodeId,
77:     pub score_bits: u64,
78:     pub raw_goal: bool,
79: }
80: 
81: pub(crate) struct SealFacts {
82:     pub expected: usize,
83:     pub retained: BTreeMap<u32, RetainedSlot>,
84:     pub observed_node: NodeId,
85:     pub score_bits: u64,
86:     pub raw_goal: bool,
87: }
88: 
89: #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
90: pub(crate) struct DuplicateObservation {
91:     pub state_hash: StateHash,
92:     pub matched: Option<NodeId>,
93:     pub saw_unresolved: bool,
94: }
95: 
96: #[derive(Debug, PartialEq, Eq)]
97: pub(crate) enum DecodeError {
98:     Malformed(&'static str),
99:     Scope,
100:     Version,
101: }
102: 
103: pub(crate) fn decode<T: DeserializeOwned + Serialize>(bytes: &[u8]) -> Result<T, DecodeError> {
104:     if bytes.len() > MAX_VALUE_BYTES {

```

## exploration-orchestrator/crates/orch-server/src/experiment.rs:705

```text

705:                 }],
706:             )
707:             .await?;
708:         let result = results.into_iter().next().ok_or_else(|| {
709:             ClientError::new(ClientErrorKind::DataLoss, "scorer returned no root result")
710:         })?;
711: 
712:         let payload = NodePayload::new(
713:             root.snapshot,
714:             result.progress_score,
715:             result.novelty_score,
716:             result.novelty_detail.cell_key,
717:             result.state_hash,
718:             result.stage,
719:             root.frame_counter,
720:         );
721:         self.commit_state = CommitState::from_root(payload);
722:         self.loop_signal = LoopSignal::new(payload.state_hash);
723:         self.runtimes.insert(
724:             NodeId::ROOT,
725:             NodeRuntime {
726:                 snapshot: root.snapshot,
727:                 class: root.determinism_class.clone(),
728:             },
729:         );
730: 
731:         let attrs = OrchNodeAttrsV1::new(
732:             root.machine_config_hash,
733:             root.determinism_class.clone(),
734:             SynthContextAttrs {
735:                 created_by_burst: None,
736:                 config_fingerprint: None,
737:                 decoded_features: decoded_map(&self.cfg.config, &self.bringup, &result),
738:                 frame_counter: root.frame_counter,
739:                 state_hash: result.state_hash,
740:                 cell_key: result.novelty_detail.cell_key,
741:                 stage: result.stage,
742:                 score: result.progress_score,
743:                 novelty: result.novelty_score,
744:                 recent_inputs: None,
745:             },

```

## exploration-orchestrator/crates/orch-simstate/src/world.rs:389

```text

389: pub struct PersistentServices {
390:     pub hypervisor: Persistent<FakeHypervisor>,
391:     pub scorer: Persistent<FakeScorer>,
392:     pub store: Persistent<InMemorySnapshotStore>,
393:     pub synth: Persistent<FakeSynth>,
394: }
395: 
396: fn fresh_fakes() -> (FakeHypervisor, FakeScorer, InMemorySnapshotStore, FakeSynth) {
397:     // Must match `orchestratord`'s `--simulate` world (fault plans stay

```

## exploration-orchestrator/crates/orch-simstate/src/world.rs:450

```text

450:     }
451: 
452:     /// Read-only reconstruction for end-state inspection (comparators). Unlike
453:     /// [`Self::reload`] it has **no on-disk side effect**: it neither reclaims
454:     /// sessions nor journals anything, so computing a fingerprint is
455:     /// idempotent and never grows a never-crashed control run's journal. The
456:     /// returned world is journal-less (do not drive it further).
457:     pub fn reload_readonly(dir: &Path) -> std::io::Result<(Self, LoadStats)> {
458:         Self::reload_inner(dir, None, true)
459:     }
460: 
461:     /// [`Self::reload_readonly`] re-applying a break mode — reads back a
462:     /// deliberately-broken state-dir for the negative control without
463:     /// mutating it (the broken run journaled its post-resume ops against
464:     /// perturbed state, so a plain read-only replay would trip the digest
465:     /// tripwire; re-applying the mutation reconstructs the divergent state).

```

## exploration-orchestrator/docs/loop-detection.md:65

```text

65: by node IDs and then the smallest duplicate occurrence key.
66: 
67: The report counts unique job keys, resolved keys, currently unresolved keys,
68: and keys that were ever unresolved. A key that gains a match still counts as
69: ever unresolved. Traversal arcs are counted separately because several job
70: keys, or a tree edge and a duplicate observation, can share an arc.
71: 
72: In the fake-backed ancestor fixture, the runner keeps B from A and later
73: records B→A. Once the runner has stopped, inspect the shared fake store with
74: the experiment ID and effective config hash saved before starting it.
75: 
76: ```rust
77: use orch_server::loop_analysis::{analyze, load_graph};
78: 
79: let store = world.store.service();
80: let store = store.lock().await;
81: let input = load_graph(&*store, &experiment_id, &config_hash, None)?;
82: let report = analyze(&input);
83: println!("{report:#?}");
84: ```
85: 
86: The `ancestor_return_reports_a_two_state_cycle` test asserts two sealed
87: batches, one resolved duplicate, and two distinct arcs. It checks both members,
88: their node IDs, and the provenance of A→B and B→A before printing the report.
89: 
90: ```sh
91: cargo test -p orch-server --test loop_detection -- --nocapture
92: ```
93: 
94: Closure describes recorded transitions. Unexplored inputs, budget limits and
95: prune policy can hide exits. The canonical hash ignores volatile fields and
96: can group states that differ in gameplay.
97: 
98: ## Rollout
99: 
100: Use fresh runs. V1 transition markers, rows and checkpoints require a fresh
101: experiment for this release. The [online plateau signal](plateau-loop-signal.md)
102: reads the immutable first-seal slot projection and verified tree identities.
103: A match added after first seal continues to enrich the offline occurrence
104: ledger without changing that projection. The event and offline report
105: contracts still use the enriched ledger. This release uses the existing shared
106: proto dependency. Observatory UI, M6 infrastructure and private trace
107: analysis remain deferred.

```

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

## Existing build/test contracts

### exploration-orchestrator/.github/workflows/ci.yaml

```yaml

name: ci
on:
  pull_request:
  push:
jobs:
  rust:
    name: rust (${{ matrix.arch }})
    strategy:
      matrix:
        include:
          - runner: ubuntu-latest
            arch: x86_64
          - runner: ubuntu-24.04-arm
            arch: aarch64
    runs-on: ${{ matrix.runner }}
    steps:
      - uses: actions/checkout@v4
        with:
          path: repo
      - uses: actions/checkout@v4
        with:
          repository: ${{ github.repository_owner }}/control-plane
          path: control-plane
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: clippy
      - run: cargo fmt --all -- --check
        working-directory: repo
      - run: cargo clippy --workspace --all-targets --all-features -- -D warnings
        working-directory: repo
      # Both feature configurations must build: default (transport-free) and
      # all-features (orch-driver's grpc adapter).
      - run: cargo build --workspace
        working-directory: repo
      - run: cargo test -p orch-core core_validation
        working-directory: repo
      - run: cargo test --workspace --all-features
        working-directory: repo
      # Determinism gate: same seed twice must be bit-identical (tree +
      # event-sequence hashes) on both matrix arms.
      - run: cargo test -p orch-server --test seed_gate
        working-directory: repo
  # Tier-2 true-SIGKILL chaos smoke (plan D-T5): reduced matrix — 1 seed,
  # 3 lattice points, both torn-write kinds, 2 random kills, the served-gRPC
  # resume smoke, and the negative control. Every mechanism exercised on
  # every push; the full matrix is the evidence lane
  # (scripts/evidence-tier2.sh). Separate job so its runtime stays visible
  # and its failure names itself.
  tier2-chaos-smoke:
    name: tier2-chaos-smoke (${{ matrix.arch }})
    # Bounded so a hung child (e.g. an unreachable served process) fails
    # fast instead of burning the 6 h default. The reduced smoke is minutes.
    timeout-minutes: 30
    strategy:
      matrix:
        include:
          - runner: ubuntu-latest
            arch: x86_64
          - runner: ubuntu-24.04-arm
            arch: aarch64
    runs-on: ${{ matrix.runner }}
    steps:
      - uses: actions/checkout@v4
        with:
          path: repo
      - uses: actions/checkout@v4
        with:
          repository: ${{ github.repository_owner }}/control-plane
          path: control-plane
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo test -p orchestratord --test tier2_chaos -- --nocapture
        working-directory: repo
        env:
          TIER2_ENABLE: "1"


```

### reference-workload/.github/workflows/ci.yaml

```yaml

name: ci
on:
  pull_request:
  push:
jobs:
  rust:
    strategy:
      # aarch64 leg (plan phase-2/07 item 3): GitHub-hosted arm64 runner —
      # rung 1 of the decision ladder (hosted arm → self-hosted Spark →
      # QEMU). Historically free for public repos only; if this leg fails
      # to schedule, fall back per the plan and record the change there.
      matrix:
        runner: [ubuntu-latest, ubuntu-24.04-arm]
    runs-on: ${{ matrix.runner }}
    steps:
      - uses: actions/checkout@v4
        with:
          path: repo
      - uses: actions/checkout@v4
        with:
          repository: ${{ github.repository_owner }}/control-plane
          path: control-plane
      # dh-proto (worker gRPC contract) is a path dep on the sibling
      # determinism-hypervisor checkout, like determinism-proto above.
      - uses: actions/checkout@v4
        with:
          repository: ${{ github.repository_owner }}/determinism-hypervisor
          path: determinism-hypervisor
      # dh-snapshot in determinism-hypervisor resolves snapstore workspace
      # dependencies even when this repository builds only dh-proto.
      - uses: actions/checkout@v4
        with:
          repository: ${{ github.repository_owner }}/snapshot-store
          path: snapshot-store
      # detguest-sdk (in-guest region publication) is a path dep on the
      # sibling guest-sdk checkout — the GS-5/GS-6 join point.
      - uses: actions/checkout@v4
        with:
          repository: ${{ github.repository_owner }}/guest-sdk
          path: guest-sdk
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: clippy, rustfmt
      - run: cargo fmt --all -- --check
        working-directory: repo
      - run: cargo clippy --workspace --all-targets -- -D warnings
        working-directory: repo
      # Determinism deny-gate (ARCHITECTURE.md §1 D1-D4): bans thread/clock/
      # rand/float/HashMap tokens from the core and harness crates.
      - run: cargo run -p xtask -- deny
        working-directory: repo
      - run: cargo build --workspace --locked
        working-directory: repo
      - run: cargo test --workspace --locked
        working-directory: repo
      # M0 gate: the platform-canonical demo artifacts must validate
      # (IMPLEMENTATION-PLAN.md M0 acceptance).
      - run: cargo run --locked -p refwork-featuremap -- validate feature-maps/demo-game.yaml --scoring scoring/demo-game.yaml
        working-directory: repo
      # Schema-drift gate: the committed JSON Schema must match the types.
      # Regenerate with:
      #   cargo run -p refwork-featuremap -- schema > schema/feature-map.schema.json
      - run: |
          cargo run --locked -p refwork-featuremap -- schema > /tmp/feature-map.schema.json
          diff -u schema/feature-map.schema.json /tmp/feature-map.schema.json
        working-directory: repo
      # M1 acceptance gates (IMPLEMENTATION-PLAN.md M1), release mode:
      # synthetic-ROM 10,000-frame double-run with identical frame hashes,
      # and the zero-allocations-per-frame counting-allocator check.
      - run: cargo test --release --locked -p xtask --test determinism -- --include-ignored
        working-directory: repo
      - run: cargo test --release --locked -p xtask --test zero_alloc
        working-directory: repo
      # M2 cross-arch probe (plan phase-2/07 item 3): per-PR 10k-frame
      # chained hash, published as a per-arch artifact and byte-compared by
      # the cross-arch job (artifacts avoid the documented matrix-job
      # output-overwrite hazard). Nightly runs the same compare at 100k.
      - run: |
          set -euo pipefail
          out=$(cargo run --locked --release -p xtask -- hash-chain --frames 10000)
          echo "$out"
          chain=$(echo "$out" | sed -nE 's/.*chain=([0-9a-f]{64}).*/\1/p')
          test -n "$chain" || { echo "could not extract a 64-hex chain"; exit 1; }
          echo "$chain" > "/tmp/hash-$(uname -m).txt"
        working-directory: repo
      - uses: actions/upload-artifact@v4
        with:
          name: hash-chain-${{ matrix.runner }}
          path: /tmp/hash-*.txt
          if-no-files-found: error
  # Cross-arch determinism gate: the synthetic-ROM chained hash must be
  # bit-identical on x86_64 and aarch64 (catches latent float/UB issues —
  # IMPLEMENTATION-PLAN.md M2). CI covers the synthetic ROM only; the M2
  # evidence run (demo game, real aarch64 hardware) is a lab job.
  cross-arch:
    needs: rust
    runs-on: ubuntu-latest
    steps:
      - uses: actions/download-artifact@v4
        with:
          pattern: hash-chain-*
          merge-multiple: true
          path: hashes
      - run: |
          set -euo pipefail
          ls -l hashes
          x=$(cat hashes/hash-x86_64.txt)
          a=$(cat hashes/hash-aarch64.txt)
          echo "x86_64:  $x"
          echo "aarch64: $a"
          test "$x" = "$a" || { echo "CROSS-ARCH HASH MISMATCH"; exit 1; }
          echo "cross-arch chained hashes identical"


```

## Instructions and gaps

Only planning artifacts may be written, all in this plan directory. Sibling read-only. No commits, pushes, PRs, bn mutation or implementation. Use bn for later task tracking; no task markdown checkbox list. Existing source tests: EO crates/orch-server/tests/loop_detection.rs and support/loop_fixture.rs, plus loop_parity and loop_signal_parity. RW crates/refwork-verify/tests/integration.rs uses xtask::build_synth_rom; hash_golden tests exist in scorer-novelty. Tests and CI commands here are evidence, not executed checks. Only source reads, bn reads and helper doctor have run. No game identity or private paths are included. Open integration evidence: canonical equivalence vectors must be proven at implementation time against stated state-scorer revision; no third PR/dependency required unless a demonstrated contract mismatch blocks execution.
