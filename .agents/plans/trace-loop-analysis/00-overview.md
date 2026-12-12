# Trace loop analysis

Status: Ready

Planning only. No implementation, source edits, commits, pushes or PRs occurred. All repository writes are confined to `.agents/plans/trace-loop-analysis/`; the sibling reference-workload checkout remains read-only. The user's explicit planning-only instruction overrides the general AGENTS session-push protocol. `bn prime` and governing beans were read; mutating bn commands also commit/push their separate hub, so none ran.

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

The review-folding checkout is `b946c56c4aefea073544cfa8d195f800d4c8c2cf` on the same EO branch. Product source remains at the pinned evidence revision; the later commit contains planning artifacts. The two supplied review files were untracked at fold start and are preserved unchanged. No tracker mutation or publication is authorized by this fold.

The scorer canonical hash is BLAKE3 over its domain, stable-layout digest and raw stable-feature slices in authored order. Binning and validity do not modify it. Worker execution chains and storage content references are distinct identities. RW can reproduce the normative encoding directly from its map and WRAM; there is no evidence gap requiring a substitute hash. Independent vectors from the pinned scorer are an implementation acceptance gate.

GraphInput omits rich stored metadata and analyze assumes validated endpoints. Use an explicit version 1 DTO, one authoritative nodes/edges document, checked conversion and a shared store scan with load_graph. This preserves rich exports and unresolved observations while keeping analyzer/storage formats separately owned. The current readonly reload transitively repairs journal tails and prints a marker; PR B must correct that before CLI use, preserving ordinary resume repair. A dedicated streaming exporter avoids a broader double-run refactor. Existing safe byte-feature digest convention covers bytes without raw-memory output. See [selection and alternatives](research/decision.md).

Export's concrete source is the persisted simulation journal, after a scoped B0 correction makes its transitive inspection truly read-only. The generic SnapshotStoreClient export library works with current store implementations; production transport is absent and is not promised here. Recorded workload traces use import-trace independently. Selection-log schema is optional; no durable producer exists, so store export records null rather than inventing evidence.

## Measurable acceptance

| User outcome | Package and gate |
| --- | --- |
| Actual canonical projected hash, not a similar hash | 01 A0 differential oracle and fixed vectors |
| Exact frame CLI, stable/volatile/null/full-RAM columns, summary and replay chain | 02 A1–A3, including empty/extended recordings and output privacy |
| Versioned generic DAG with nodes, refs, attrs, labeled tree/duplicate edges and optional selections | 03 B0/B1/B2, schema doc + synthetic golden |
| export→parse→analyze identical complete LoopReport, deterministic bytes, unknown version rejected | 03 B1/B2 and real bin export tests |
| Fixed analyze/import-trace CLIs, all hash modes, visit ranges and collapsing | 04 B3 and 05 B4 |
| Complete file scan with qualified trivial terminals and observed attractor candidates | 04 B3 report interpretation tests |
| Two independently mergeable repo packages, CI-equivalent handoff | 05 exact existing per-repo/matrix gates and B4 |

## Review coverage and snapshot

All three initial proposals completed through their own subscription CLIs: Opus/claude (reported claude-opus-5-5), Sol/codex (requested gpt-6.1-sol, no independently returned model identity) and Grok/grok (grok-4.7). Sol completed one bounded divergence pass; architecture converged on DTO ownership. No retries, usage-limit replacements or packet splits in proposals. A plan-local copy of the skill helper routes Grok to the user-required CLI; its changes and doctor result are recorded in [panel routing](research/panel-routing.md). No opencode or other model family was used.

All three seats completed first refinement in two source-focused packets (A and B), with no generation retries. Findings and evidence-backed dispositions are in research/refinement/dispositions.md. All three seats completed the focused follow-up through those same CLIs. Sol and Grok reported no material findings; Opus supplied a consumer-preserving torn-prefix policy correction, verified against the tier2 call sites and incorporated. No unresolved finding remains. Final reviewed packet SHA-256: `512f7b221dda1c9622cdff1c9b17f72e2825e4a763f17152a432f6a40fb2f639` ([packet](research/refinement/packet-focused.md), [reviewed file hashes](research/refinement/focused-snapshot.json)). Later local corrections are explicit: readonly inspection retains an intact torn prefix for tier2 while export rejects it; conversion ordering, store termination_reason=null, and count/null-mask wording were pinned. These preserve the reviewed architecture. Administrative status/coverage records and the delivered-file manifest were finalized afterward. No generation retry or native replacement occurred; refinement was split into two source packets and followed by this one focused packet. Initial proposal packet SHA-256 is `47e2c59b854e4af2fa1e1a4b9d10264dbf9b6f64d3c2e84cd36432a0dd3f4eb8`.

The subsequent supplied [Opus](research/plan-reviews/opus.md) and [Sol](research/plan-reviews/sol.md) reviews contribute 12 findings, each source-checked in [dispositions](research/plan-reviews/dispositions.md): nine accepted, two partially accepted and one rejected. Local corrections distinguish store hash semantics, add original-literal/duplicate-region validation and actionable BCD/advisory-hash tests, specify rejecting JSON visitors, qualify trace placeholders/self-loops, and strengthen B4 as a joint pre-merge run outside CI. The suggested summary flag is rejected; exact commands remain fixed in [CLI contracts](05-execution-handoff.md#cli-contracts). These edits preserve the selected design and do not require a material-design follow-up. No new panel invocation occurred, and the historical packet SHA does not claim review of this folded snapshot. The refreshed delivered manifest identifies its files. Raw model transport was removed for clean-room hygiene with hashes preserved in [artifact policy](research/artifact-redaction.md); responses and exact packets remain available.

## Risks, gates and decisions

Canonical duplication needs independently generated scorer vectors; A0 blocks PR A acceptance on mismatch. Finite traces reveal recorded transitions, not all possible inputs. Trace ScanCoverage is complete while source/report interpretation records the recording boundary; do not use unknown_tail to imply unseen actions. Strict file validation protects the analyzer's unchecked internals. Store quiescence is an explicit operator precondition. File publication and stdout cannot be one atomic transaction; retain a valid published file if summary output fails.

No blocking planning item remains. All required CLI responses and evidence-backed dispositions exist. No question needs Matt. Ordinary implementation choices have been resolved in the numbered files. A new third-repo dependency or unavoidable workflow change would require Matt's scoped review during later execution.

## Document map and execution ownership

- [01 Contracts and canonical hash](01-contracts-and-canonical-hash.md): file boundary, exact encoding and scorer-oracle gate.
- [02 Reference-workload PR A](02-reference-workload-pr.md): exporter implementation surfaces, replay, decoding and error tests.
- [03 Orchestrator schema/store PR B](03-orchestrator-schema-and-store.md): shared scan, graph DTO, validation and round-trip gates.
- [04 Orchestrator CLI/traces PR B](04-orchestrator-cli-and-traces.md): concrete CLIs, visit mapping and qualified reports.
- [05 Execution handoff](05-execution-handoff.md): ordered two-PR delivery, exact per-repo CI-equivalent commands, integration recipe and definition of done.

Canonical tracker ownership: exploration-orchestrator-d6ap owns PR B and the umbrella plan; reference-workload-muj9 owns PR A. No external request was created or accepted in this session. Those existing issues, not this planning status, track execution. Neither issue is closed by producing a plan. Source checks, panel runs and two disposable Cargo feasibility probes occurred; product implementation tests/builds and CI have not run. See research/experiments.md.
