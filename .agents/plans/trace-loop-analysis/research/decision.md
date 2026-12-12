# Decision record

## Criteria declared before proposals
Weights sum to 100: canonical identity fidelity and provable encoding (30); complete generic graph and safe validation preserving analyzer semantics (25); fewest owners/layers/dependencies across exactly two PRs (20); deterministic synthetic acceptance and exact executable gates (15); safe replay/output/failure and honest finite-trace claims (10).

Hard constraints: fixed CLI flags/output; exact platform canonical hash or explicitly justified inability; two repos/two PRs only; sibling read-only now; planning only with no publication; no private data/raw memory output; synthetic fixtures; existing analyze reused; full three-seat proposal and refinement workflow via each own CLI, no unauthorized model substitution. Reject a hard-constraint violation before scoring.

Initial state: criteria declared before independent proposals; completed selection is recorded below.

## Proposal reading and bounded divergence

Read every `response.md` end to end: Opus, Sol and Grok pass-1, and Sol's bounded divergence. Initial designs converge on a locally reproduced scorer hash plus a versioned graph DTO and the existing analyzer. They differ in replay ownership (shared engine extraction versus isolated streaming loop), validation/graph authority, bytes support and finite-trace coverage. Sol was asked for one viable alternative on serializing existing analysis facts with joined metadata. It produced a complete envelope alternative, then recommended the DTO boundary to avoid internal wire coupling and metadata joins. This is documented convergence, not three wholly different architectures.

CLI result labels inside a seat response describe that seat's isolated role; they do not establish whole-plan readiness. Caller metadata and this decision record own actual panel status. Opus reported claude-opus-5-5. Sol requested gpt-6.1-sol; the CLI did not independently return model identity. Grok requested/reported grok-4.7. No usage-limit replacements, retries or packet splits so far. The Sol divergence is a deliberate additional design pass, not a transport retry.

## Hard constraints and scores

Scores below use the five predeclared weighted criteria in order. All three correctly identify canonical identity and the two-PR boundary. Grok's proposed `unknown_tail=true` for a complete trace violates the explicit scan-complete requirement; reject that part before considering its other ideas. It also incorrectly asserts a universal ordering of feature/WRAM projections. The primary DTO ownership in its proposal is otherwise usable. Opus and Sol have locally correctable evidence gaps, not missing product decisions.

| Approach | Hash /30 | Graph /25 | Simplicity /20 | Gates /15 | Replay/claims /10 | Total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Opus DTO + shared scan/replay | 29 | 24 | 17 | 13 | 9 | 92 |
| Sol DTO + dedicated exporter | 28 | 23 | 18 | 13 | 9 | 91 |
| Grok separate loader/DTO | 27 | 18 | 16 | 12 | 5 | 78; rejected trace coverage |
| Sol bounded envelope alternative | 27 | 21 | 13 | 12 | 8 | 81 |

Evidence: Opus explicitly preserves unresolved edges and proposes shared store scan instead of duplicate validation. Its byte-feature digest representation preserves information without exposing raw arrays. Sol gives the clearer projection ID, exact CLI source limitation and alias-safe atomic output. Grok correctly separates worker hashes and scorer hashes, but duplicate scanning risks divergence. The envelope alternative makes core types wire contracts and adds joins/coverage changes with no consumer benefit.

## Selected base and coherent amendments

Choose the Opus versioned DTO + shared-store-scan architecture. Simplify its exporter to Sol's dedicated streaming loop with differential chain tests: extracting a generic replay engine or touching double-run's nondeterminism hook is unnecessary for this deliverable. Adopt Sol's domain-separated compact JSON feature-vector digest, plain BLAKE3 full-RAM digest, projection ID with stable-layout hash, and clear file/stdout publication boundary. Use the existing byte-digest precedent found after dispatch. Keep one authoritative node/edge document; derive GraphInput rather than storing both nodes/edges and an independently editable observation array. Explicitly mark hash basis when state_hash contains a selected finer digest.

Reject unknown_tail=true for imported traces and reject changing ScanCoverage into a new enum: complete file scans use existing fields with documented synthetic applicability, plus source/interpretation metadata distinguishing file completeness from possible-input coverage. Reject native serialization coupling and extra metadata joins. Reject bytes-map exclusion because the existing safe digest convention covers those features. Do not assume all finer columns form a strict refinement ladder.

## Verified supplemental source facts

See `supplement.md`. Type widths, type names, authored offsets, nonchained guard validity, CLI parser location, dependencies and workspace wildcard membership are now verified, resolving proposal gaps without changing any hard constraint or criterion. The new evidence changes neither scope nor chosen interfaces, so a complete proposal restart is unnecessary. It is supplied uniformly to every refinement seat. The user request is retained verbatim for refinement, alongside the normalized initial proposal contract.

## Tradeoffs and implementation gates

The canonical algorithm is duplicated locally to preserve two PRs and avoid .github changes. Pinned independent scorer oracle vectors are mandatory; do not claim algorithm proof from two self-consistent RW runs. Store export uses the repository's only current concrete source, the quiesced persisted simulation journal, with a generic SnapshotStoreClient library export boundary. A production transport is not invented. Trace import supplies the recorded workload path independently. Optional selection logs have a schema but no durable producer, so store export writes null. Any newly discovered inability to match canonical bytes or requirement for a third dependency stops the affected package with exact evidence.

Refinement and focused follow-up completed; see refinement/dispositions.md for every material finding and source-backed correction.

## Selection recheck after transitive source inspection

All initial approaches use the same persisted journal source; following the call path exposes a shared missing prerequisite, not a competing ownership winner. Retain the selected DTO/shared-scan boundary, add B0 inside PR B, and send the material correction to all three seats. No hard constraint, rubric, application context or product scope changed. The original proposals/packet remain preserved; refreshed brief and focused follow-up evidence supersede the inaccurate transitive readonly claim.

## Final choice after refinement

Retain the chosen versioned DTO/shared-scan boundary and dedicated exporter loop. Refinement tightened independent hash/decoded-value proof, verified capture binding, made store inspection nonmutating without breaking the pre-relaunch tier2 guard, rejected source-directory outputs, and made trace-file run/count validation explicit. All three seats completed both split refinement packets and the same focused snapshot. Sol/Grok found no material issue in the focus; the remaining Opus reader-consumer finding is resolved by its exact suggested policy and actual call-site inventory. See the overview for final reviewed SHA and later local corrections. No Matt decision, native replacement, retry or extra PR is needed.

## Supplied plan reviews folded afterward

[Opus and Sol dispositions](plan-reviews/dispositions.md) record all 12 source-checked findings: nine accepted, two partially accepted and one rejected. Preserve DTO/shared-scan ownership, the dedicated exporter and all fixed commands. Reject the optional summary-flag expansion because external retention already supplies projection provenance without another input contract. Limit scorer-acceptance claims to compiled positive oracle cases rather than universal validator parity. Make the B4 stable projection constant and the changing frame counter volatile so the fixture actually exercises collapse and varying finer hashes. B4 is mandatory joint pre-merge evidence outside repository CI. These are local correctness and verification refinements, not another selection or architecture change; no new panel round ran. Historical packets remain exact; removed raw transport has a digest inventory.
