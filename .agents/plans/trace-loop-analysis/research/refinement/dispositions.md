# Refinement dispositions

Pass 1 used two source-focused packets with the same complete selected numbered plan. Every material finding is tracked here; these are review dispositions, not implementation task tracking. Source-verified corrections are incorporated into numbered files. The focused follow-up is complete.

| ID / source | Disposition and evidence | Plan location |
| --- | --- | --- |
| Caller B0: transitive readonly mutation/output/panics | Accepted. Journal::load read+write and set_len at journal.rs:207,255; world.rs:478,494,641. Add a shared pure scanner and genuinely readonly/error-returning path; keep resume repair and chaos behavior. | 03 B0; 04 CLI; 05 sequence |
| Sol A1: hash goldens cannot prove decoder values | Accepted; canonical_hash reads raw bytes. Require literal numeric values and validity masks independently. | 02 A2 |
| Sol A2: alias tests missing | Accepted; direct/symlink/hard-link cases across input roles, unchanged input and empty stdout. | 02 A3 |
| Sol B1: output can overwrite its source directory | Accepted; resolved descendant and source-file identity rejection before temp creation, explicit inventory cases. | 04 store source |
| Sol B2: tampered collapse mode can fabricate a cycle | Accepted; range count equality, one frame without collapse, distinct adjacent hashes with collapse. | 04 checked trace documents/B3 |
| Sol B3: valid hash_basis cannot authenticate original column | Accepted; validate enum/combinations only, metadata is producer-declared; keep rows/summary outside graph. | 01 provenance; 04 B3 |
| Opus A1: BCD can make per-frame export fail | Partly accepted. False-guard payloads are null without needing BCD decode, leaving raw canonical hash unchanged. Reject proposed invalid_bcd sentinels and undefined guard fallback: they expand fixed value contract and invent values where decoding/validity is unknown. A valid malformed BCD or malformed guard input still fails cleanly. Explicitly document scorer service decode rejection versus its formula-defined canonical hash. This is a material clarification sent to all seats in follow-up. | 01 decoder; 02 A2/A3 |
| Opus A2: integration tests cannot access private projection | Accepted; narrow production FrameProjector compile/project_wram seam returns FrameProjection and is used by emitter and arbitrary-WRAM vectors. Internal codecs remain private. | 02 surface |
| Opus A3: canonical oracle does not prove capture binding | Accepted and resolved by source inspection. Harness regions.rs:147/354 maps the same published WRAM pointer into RegionBuffers, agent.rs:111 publishes it, worker service.rs:3405-3439 reads ExtractRange region-relative, guest-sdk detguest-host manifest.rs:109-165 walks logical extents. | 01 capture binding; vector README gate |
| Opus A4: allow volatile guards/unclear scalar widths | Rejected volatile widening: RW lib.rs:733-752 and scorer compile.rs:661 reject volatile references. Existing supplemental source said so. Accepted explicit scalar width equality, confirmed scorer compile.rs:314-324 and RW resolve_width. | 01 decoder |
| Opus A5: standalone oracle workspace/lock resolution | Accepted explicit external temp project with own [workspace], own recorded lock, cached-dependency/offline failure. Do not blindly copy another package's lock and claim it locks a new package; record actual resolution. Missing environment is a hard failed gate, never a skipped A0. | 01 A0; 05 |
| Opus A6: padlog parser and CLI parity | Accepted exact refwork_script::parse used by cmd_double_run; add real-CLI parity to PR A CI, not only manual B4. | 02 replay/A1 |
| Opus B1: source for invariants and coverage checks | Accepted cheap extra coverage/tree-hash checks; root/depth and unmatched-history rules verified in actual validate_tree and decode_batch. Do not weaken proven invariants because an excerpt omitted lines. | 03 validation |
| Opus B2: LoopReport equality can hide provenance loss | Accepted complete GraphInput equality before report equality. | 03 B1 |
| Opus B3: unique trace terminal SCC fact | Accepted statement and B3/B4 assertions. Every hash reaches final suffix; exactly one terminal SCC for nonempty trace. Candidates mean where recording stopped. | 04 interpretation; 05 Python assertions |
| Opus B4: store accessor and torn-tail uncertainty | Public Persistent::inner exists at world.rs:103. Rejected suggestion to avoid simstate change: actual loader mutates torn inputs, requiring B0; safe strict read rejects torn input and returns errors. | 03 B0; 04 source |
| Opus B5: duplicate labels may always be null | Verified deterministic stage stores SlotDecision for all scorable preview commits (experiment.rs:2470-2480), including duplicate dispositions; ProvenancedBurst.burst.burst_id exists. Test both available and absent labels rather than making them always null. | 03 provenance |
| Opus B6: retaining whole batches regresses memory | Accepted compact provenance indexes; decode/fold/drop batches, keeping existing observations. | 03 shared scan |
| Opus B7: fresh runner golden may be nondeterministic | Accepted separate hand-built graph/report golden and two exports of one quiesced store. Require proven deterministic fixture before comparing fresh runner bytes across architectures. | 03 B1 |

Grok A/B and focused results are recorded below. No review concern is resolved by majority vote; source facts and the fixed user contract decide.

## Grok packet A

| ID | Disposition | Evidence / location |
| --- | --- | --- |
| GA1 oracle parser/standalone crate | Clarified parser namespace/signature to scorer_features; no RW parser dependency. Rejected need for a temp scorer workspace copy: real disposable offline cargo check succeeded with standalone path dependencies and scorer workspace inheritance, preserving both source trees. | research/oracle-probe.json; 01 A0 |
| GA2 exact BCD | Accepted explicit decimal formulas and literal decoder checks. Retain chosen false-guard null masking; no sentinel and no claim of scorer service acceptance for malformed masked BCD. Valid/guard-input decode failures remain errors. | 01 decoder; 02 A2; focused follow-up |
| GA3 volatile guards | Rejected widening; both actual validators reject volatile targets. | RW lib.rs:733-752; scorer compile.rs:661 |
| GA4 RAM versus framebuffer digest | Accepted property test keeping row identities fixed while frame_hash changes. | 02 A2 |
| GA5 privacy output coverage | Accepted scans include JSONL and leftovers; metadata/path/offset canaries, not legal feature names. | 02 A3 |
| GA6 examples/dev-dependencies and CLI shape | Rejected claim examples cannot use dev-dependencies: isolated offline Cargo example with a dev-only path dependency executed successfully. Existing RW dev-dependency xtask is sufficient. Verified cmd_double_run --script/--report and top-level chain_a from actual source; no guessed interface remains. | research/experiments.md; main.rs:1177-1275; 05 |
| GA7 widths, region, duplicate names, byte-cell strings | Accepted explicit checks; most were already specified. Fixed exact byte-cell lexical rule and explicit duplicate-name rejection. | 01 map validity; 04 row reader |

## Grok packet B

| ID | Disposition | Evidence / location |
| --- | --- | --- |
| GB1 unmatched/ever-unresolved independence | Rejected weakening: transition_log.rs:151-157 explicitly rejects matched=None with saw_unresolved=false, and load_graph calls decode_batch. Preserve both fields and the proven invariant. | 03 validation |
| GB2 cycle-check domain and self-loop candidate | Accepted explicit parent/tree-only acyclicity and uncollapsed A,A boundary candidate. | 03/04 B3 |
| GB3 inclusive ranges and source counters | Accepted exact collapsed A,A triple and explicit node/visit/frame partition equations. | 04 B3 |
| GB4 attrs/burst conversion and store report JSON | Accepted explicit insertion/typed integers, no wholesale attrs serde; same burst_id accessors verified. Added actual store CLI analyze comparison for duplicate witnesses and unresolved facts. | 03 attrs; 04 bin tests |
| GB5 synchronous store accessor | Public Persistent::inner verified world.rs:103 and preserved in capture-binding.md; no async runtime/transport needed. Reject unchanged reload_readonly because transitive mutation was demonstrated; B0 fixes it. | 03 B0; 04 source |

All pass-1 findings have dispositions. Material B0 and decoder/validation corrections go to every seat in one focused follow-up. No open product question needs Matt.

## Focused follow-up (results received so far)

- Sol: No material findings; complete closure map for all corrections.
- Opus F1: Accepted source-verified policy correction. tier2_chaos.rs:876 inspects immediately after SIGKILL and needs intact-prefix tolerance. Shared readonly scan returns prefix/stats without mutation; export alone rejects nonzero ignored/torn bytes. :599-607 consumes the ordinary daemon reload marker, not readonly marker; ordinary marker stays. Caller inventory is recorded in store-inspection-correction.md. This changes no architecture, ownership or public API; B0 gains explicit consumer regression coverage.
- Opus I1: Existing GraphInput/parts already derive required equality/debug traits, so no new derives needed. Explicit node/job ordering added to checked conversion.
- Opus I2: Accepted always-present termination_reason, null for stores.
- Opus I3: Accepted mandatory false-guard null handling and unambiguous frame-count equations, allowing equal frame/visit counts when collapse finds no runs.

These local corrections follow the reviewed architecture and exact recommended consumer-preserving policy. The final delivered file hashes distinguish them from the focused packet snapshot. Grok focused response completed with No material findings. It reviewed the same focused packet as Sol/Opus; the source-verified local F1 correction is explicitly distinguished from that snapshot in the overview.

## Closure

All initial proposals, bounded divergence, both split refinements and the single focused follow-up completed via the requested subscription CLIs. No seat was replaced or retried. All blocking findings are resolved with exact source evidence and corresponding implementation gates. The final readonly-prefix policy is the focused review's concrete consumer-preserving correction, checked against actual callers; no unresolved architectural change remains. The final overview discloses post-snapshot local corrections. Plan Ready; implementation not performed.
