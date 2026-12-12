The selected architecture fits the requested outcome. Keep the DTO boundary, shared scan and existing analyzer. Two validation gaps need explicit corrections; one acceptance claim needs narrowing. This review uses only the supplied plan and source evidence.

| Explicit requirement | Plan location and observable acceptance |
|---|---|
| Versioned, workload-neutral graph with refs, attrs, labeled edges and optional selections | 03 document contract; B1 synthetic golden, metadata/provenance assertions and schema documentation |
| Deterministic export, unknown-version rejection, identical complete LoopReport after round-trip | 03 B1/B2; repeated byte comparisons, malformed-file tests and full Rust report equality |
| Shared store facts without changing loader behavior | 03 `scan_store`; B1 parity with `load_graph`, including incomplete and resolved-after-unresolved history |
| Usable `orch-graph export` over a quiesced store | 04 concrete journal source; 05 real-bin export test and unchanged source inventory |
| Exact `analyze` and `import-trace` command contracts | 04 CLI contract; B2/B3 real CLI tests and B4 actual exporter integration |
| All three hash modes, visit parents, frame ranges and optional run collapsing | 04 import contract; B3 matrix and B4 semantic assertions |
| Complete trace scan with qualified terminal components and attractor candidates | 04 coverage/report contract; B3 empty, linear, return-cycle and exit cases |
| Canonical exporter identity and sufficient offline measurement data | 01 A0 and 02 A1–A3; exporter implementation belongs to the complementary review |
| Exactly two PRs, repository gates and execution handoff | 00 ownership and 05 package sequence, targeted commands and full CI matrix |
| Planning-only scope, sibling read-only, synthetic fixtures, no flags/back-compat or unnecessary workflow changes | 00, 03 and 05 constraints and definition of done |

The pending panel workflow is outside these product findings.

1. **Blocking — explicitly prevent export publication inside its source store.**

   **Location:** 04, “CLI and concrete store source”; 05 store CLI acceptance.

   **Evidence/gap:** `reload_readonly` promises no reconstruction writes, but publication separately creates an adjacent temporary file and renames it to `--out`. The plan rejects “input/output aliases” without defining how a directory input relates to descendant output files. Its normal inventory test does not explicitly exercise this boundary.

   **Failure mode:** `--out` can name an existing journal artifact, allowing successful export to replace part of its own source. Even a new output beneath `--state-dir` changes the source-directory inventory. Using the read-only reload API does not prevent either publication write.

   **Correction:** Before creating any temporary output, require the resolved output parent/destination to lie outside the resolved source directory. Account for symlinked parent directories and retain applicable existing-file identity checks. Add CLI cases for an existing journal destination, a new descendant destination and a destination reached through a parent symlink. Each must fail before publication and preserve the complete source inventory.

2. **Blocking — freeze the collapse-specific invariants for graph-file validation.**

   **Location:** 03 defensive validation; 04 trace-document validation and B3.

   **Evidence/gap:** Import correctly constructs maximal runs. Deserialized trace validation explicitly checks chain topology, IDs/depths, counts and contiguous ranges, but does not explicitly require:
   
   - Without collapsing, every visit represents exactly one frame.
   - With collapsing, adjacent visits have different selected hashes.

   The general “consistent source metadata” requirement should name these conditions so the importer and graph reader implement the same semantics.

   **Failure mode:** A graph declaring `collapse_runs=true` can contain two adjacent visits with hash A, valid contiguous ranges and consistent totals. The analyzer quotients those visits into a self-loop and reports a cyclic terminal candidate. Under the declared import contract, those visits should have been one collapsed node with no cycle. Likewise, multi-frame nodes under `collapse_runs=false` violate one-node-per-frame semantics.

   **Correction:** Add these source-specific checks before conversion to `GraphInput`:

   - `frame_count == frame_end - frame_start + 1`, using checked arithmetic.
   - For `collapse_runs=false`, `frame_start == frame_end` and `frame_count == 1`.
   - For `collapse_runs=true`, adjacent visit hashes differ.

   Add tampered-document tests for both collapse modes, including the false A→A cycle. This preserves the selected architecture and requires no analyzer change.

3. **Improvement — distinguish invalid hash-basis metadata from unauthenticated provenance.**

   **Location:** 04 B3, “reject tampered trace documents with inconsistent … hash basis”; 01 provenance limitation.

   **Evidence/gap:** A trace graph retains only the chosen digest as `state_hash`. It omits the original rows and other digest columns. Consequently, changing a valid `hash_basis` value from `proj_hash` to `feat_digest` cannot generally be detected from the graph alone. Section 01 already acknowledges a related inability to authenticate projection provenance.

   **Failure mode:** The acceptance wording invites either an impossible test or a heuristic that treats hash bytes as proof of their origin. Consumers may then overtrust the claim that a graph uses canonical projected identity.

   **Correction:** Specify that validation rejects unknown hash-basis values and invalid source-field combinations. Document that a valid basis tag is producer-declared metadata and cannot be authenticated from this graph format alone. Narrow B3 accordingly; retain original rows and the exporter summary as external provenance. No additional format or authentication mechanism is needed for this scope.
