# Review: PR B (graph schema, shared scan, import-trace, coverage, reports, CLI)

## Requirement → plan mapping

| Explicit requirement (focus) | Plan location | Acceptance |
| --- | --- | --- |
| Versioned schema: nodes (id, parent, depth, canonical hash, snapshot ref, DHILOG ref, attrs) | 03 "Version 1 document", Node row | B1 golden, B2 |
| Edges: tree and duplicate back-edge, action/choice label, batch/job keys | 03 Tree/Duplicate edge and Label rows; tree/duplicate provenance join | B1 "labels and available batch/job keys survive" |
| Optional selection-log records | 03 Selection record (null = unavailable) | B2 validation |
| Deterministic ordering, byte-identical export across two runs | 03 "Deterministic serialization" | B1 two exports and golden |
| export→import→analyze identical LoopReport on corridor fixture | 03 B1 | full `LoopReport` equality |
| Unknown schema version rejected | 03 defensive validation | B2 |
| Golden fixture and schema doc checked in | 03 fixtures/graph-v1, docs/exploration-graph-schema.md | B1 |
| No workload-specific fields | 03 Attrs allowlist, generic attrs | doc and golden review |
| `orch-graph export` reads a quiesced store like `load_graph` | 03 shared `scan_store`; 04 `reload_readonly` | B1, CLI inventory test |
| `orch-graph analyze <graph.json> [--out]` emitting the LoopReport JSON | 04 Report JSON | B3, B4 |
| `import-trace --rows --out [--hash …] [--collapse-runs]`, one node per visit, parent = previous visit, frame ranges as attrs | 04 import-trace | B3 matrix, B4 |
| Coverage marks the scan complete | 04 trace coverage, `scan_complete` | B3, B4 |
| Trivial end-of-trace terminal qualified, attractors not overstated | 04 interpretation, `observed_trace_boundary` | B3 rows A, A,A,B,B,A, A,B,A,C |
| Two PRs, EO CI-equivalent commands | 05 | full EO matrix |

All explicit focus requirements have a plan location and a gate. The findings below are corrections inside the selected design. No other architecture is needed.

## Findings

### 1. Improvement: validator invariants are asserted, not derived from what `load_graph` actually guarantees

- **Location:** 03 "Deterministic serialization and defensive validation". These rules are stated there: one root at ID 0/depth 0, "checked depth increment", "unmatched implies saw_unresolved", "tree edge/parent equivalence".
- **Evidence/gap:** `GraphNode` has no depth. Depth comes from `NodeMeta.depth` (`snapshot_store.rs:54`). The shown `validate_tree` excerpt (`loop_analysis.rs:288-332`) does not show that depth is checked as parent+1. The excerpt also does not show that root is ID 0. No source shown proves that `DuplicateObservation{matched: None}` always has `saw_unresolved: true`. `analyze` computes `currently_unresolved = len - resolved` and `ever_unresolved` from the flag independently (`loop_analysis.rs:438-441`), so the store does not need that invariant to produce a report.
- **Failure mode:** The file validator could be stricter than the store. A legitimate store (for example one with nonstandard depth accounting, or a legacy unresolved flag) would then export a document that its own `parse → validate` rejects. B1 would catch this only if the corridor fixture happens to exercise the case.
- **Correction:** For store-sourced documents, limit validation rules to invariants that `scan_store`/`validate_tree`/`decode_batch` already enforce, or add those checks to `scan_store` so that `load_graph` and export fail identically. Document each rule's source in the schema doc. Make "depth = parent.depth + 1" mandatory only after confirming `validate_tree` or the runner guarantees it; otherwise validate depth only as checked u64 and leave it uninterpreted. Also include these cheap, provable checks:
  - tree edge `state_hash` equals the target node's hash;
  - for store sources, `sealed_batch_count + |unsealed| + |missing| == end_batch_exclusive`;
  - no duplicate edge's `batch_seq` appears in `missing_batches`.

### 2. Improvement: B1 compares only `analyze` outputs, which can hide lost or misattributed observation fields

- **Location:** 03 Gate B1, "`analyze(load_graph(store)) == analyze(parse(export_graph(store)).to_graph_input())`".
- **Evidence/gap:** `analyze` collapses node IDs into hash vertices. For resolved observations it keeps only the smallest evidence per vertex arc (`loop_analysis.rs:355-359`). A conversion bug could rewrite a resolved duplicate's `from` to another node with the same hash, or reorder or merge equal-arc observations, and the `LoopReport` would still be equal.
- **Failure mode:** The round trip passes while the exported document misstates which node produced a duplicate. That is the exact provenance d6ap asks the DAG to carry.
- **Correction:** Also assert `load_graph(store) == parse(export_graph(store)).to_graph_input()`. `GraphInput` derives `PartialEq`, and both sides produce nodes in ID order and observations in `(seq, job)` order. Keep the `LoopReport` equality as well. This is a one-line addition to the same test.

### 3. Improvement: for traces, the terminal/attractor classification is structurally fixed; the plan should say so and assert it

- **Location:** 04 "Report JSON and finite-trace interpretation"; B3 matrix; B4 python checks.
- **Evidence/gap:** Every visited hash can reach the final visit by following the recorded walk forward. So the final hash's SCC can have no outgoing arc. It is the only terminal SCC of any nonempty trace, and every other SCC is non-terminal. The plan's rule "observed_trace_boundary=true only when member hashes contain the final visit's hash" therefore tags exactly the terminal components, but the plan never states this. `coverage_incomplete` is false for traces because `unknown_tail=false` (`loop_analysis.rs:401-403`). A naive consumer of `attractor_candidates` sees at most one "complete-coverage" candidate, which is always the recording's end.
- **Failure mode:** Readers or the offline report treat the end-of-trace candidate as loop evidence. They also miss that non-terminal `cyclic_sccs` are the meaningful loop signal for traces. That is the overstated-attractor outcome the user asked to prevent.
- **Correction:**
  - State in `docs/loop-detection.md`/schema doc: "For a nonempty trace, exactly one terminal SCC exists and it contains the final visit; trace attractor candidates only describe where the recording stopped. Use `cyclic_sccs` for recorded loops."
  - Add a trace-graph report invariant test (B3) asserting exactly one terminal SCC containing the final hash, all candidates tagged, and the empty trace having none.
  - Add the same assertion to the B4 python block, which then holds for arbitrary real rows.

### 4. Improvement: the store accessor and torn-tail behavior for `orch-graph export` are unverified or ambiguous

- **Location:** 04 "CLI and concrete store source". The plan cites "its public `store.inner()` … No async store adapter is required" and "Detect malformed or replay-divergent journals and fail … including a torn tail".
- **Evidence/gap:**
  - `world.rs:389-394` shows `store: Persistent<InMemorySnapshotStore>`. The only usage shown (`loop-detection.md:79-81`) is `world.store.service()` then `.lock().await`, which is an async mutex. No `inner()` accessor appears in the evidence or the supplement.
  - `reload_readonly` exists for crash-recovery comparators (`world.rs:452-459`). It plausibly tolerates a torn tail as a normal crash artifact. The plan both tests a torn tail and says export should "fail", without saying which outcome is expected.
- **Failure mode:** If `inner()` is absent, the "no async adapter" claim fails and the bin needs a runtime. A torn-tail export test may assert failure against a reload that by design recovers. Fixing that would push edits into orch-simstate, outside the plan's change surface.
- **Correction:**
  - Add a verify-first step. Use a public synchronous accessor if one exists. Otherwise use a current-thread tokio runtime in the bin to `lock()` the service, which adds no new dependency if tokio is already workspace-wide.
  - Define the torn-tail expectation as "export behaves exactly as `reload_readonly` recovers (succeeds on its recovered prefix or fails with its error) and never mutates the directory".
  - Keep the byte-inventory non-mutation assertion, and do not require orch-simstate changes.

### 5. Improvement: duplicate-edge labels are probably always null in store exports; the B1 label claim should match that

- **Location:** 03 Label/edge provenance paragraph ("For duplicate labels use the same job slot's decision burst when present"); B1 "Prove … labels … survive export".
- **Evidence/gap:** `SlotDecision` carries a non-optional `commit: ChildCommit` (`transition_log.rs:47-55`). `SealedSlot::Resolved{node, hash}` and `Unresolved` carry no burst (`transition_log.rs:58-63`). No source shown records the burst for a duplicate slot unless a duplicate can also hold a `SlotDecision`.
- **Failure mode:** The label check for duplicates becomes vacuous, or the implementer is tempted to infer a burst to satisfy "labels survive". The plan forbids that inference elsewhere.
- **Correction:** Verify whether any duplicate slot can carry a `SlotDecision`.
  - If none can, document "store duplicate-edge labels are null in v1 (no durable source)".
  - Restrict B1's label assertion to tree edges (from `created_by_burst` and the decision/retained-slot join), with an explicit null assertion for duplicates.
  - Also confirm that `ProvenancedBurst` exposes the `BurstId` used for the "burst" label value and for the disagreement check. Neither is shown.

### 6. Improvement: `scan_store` retains decoded batches whole; keep a compact provenance index instead

- **Location:** 03 "Extract a private `scan_store` … that retains original NodeMeta rows, decoded batches and ScanCoverage".
- **Evidence/gap:** `load_graph` currently processes each batch and keeps only `GraphObservation`s (`loop_analysis.rs:235-280`). Batches can be up to 16 MiB each (`transition_log.rs:25`). Export needs only, per job slot, a `node_id → (batch_seq, job_idx, burst)` origin map and per-duplicate burst presence.
- **Failure mode:** Peak memory for both `load_graph` and export grows with total batch bytes. This regresses the existing loader on large stores through a refactor meant only to share facts.
- **Correction:** Have `scan_store` fold each decoded batch into the existing observation vector plus a compact `BTreeMap<NodeId, TreeOrigin>`, rejecting conflicting origins at fold time, then drop the batch. The `load_graph` signature, errors and bounds are unchanged.

### 7. Improvement: the store-export golden may be flaky across runs or architectures; separate the schema golden from store determinism

- **Location:** 03 B1 ("compare bytes and the committed synthetic graph golden"), produced from "the real runner with ScriptedScorer".
- **Evidence/gap:** The golden is compared against a fresh runner execution on each test run, on both x86_64 and aarch64 (05 matrix). Nothing in the plan establishes that the async runner's batch composition, node ID assignment and content-addressed snapshot refs are byte-stable across scheduling and architectures. The existing tests assert semantic facts, not bytes.
- **Failure mode:** An intermittent or architecture-specific CI failure in PR B, unrelated to schema correctness.
- **Correction:**
  - Commit a hand-built synthetic `graph-v1` golden, and test that it parses, analyzes to a committed report golden and reserializes byte-identically.
  - For store export, keep the two-export byte comparison over one quiesced store, plus semantic assertions.
  - Compare a store-export golden only if the fixture is shown to be deterministic. Record that as a precondition in the test.

## Summary

No blocking findings for the PR B focus. Every explicit requirement has a location and a gate. The seven improvements are local corrections that tighten correctness evidence or remove unverified assumptions:

1. validator rules derived from the scanner;
2. `GraphInput` equality in B1;
3. the structural trace-terminal fact and its assertion;
4. verified store accessor and defined torn-tail behavior;
5. honest duplicate labels;
6. bounded scan memory;
7. a deterministic golden.

None changes the selected DTO, shared-scan or CLI architecture.
