The architecture can satisfy the stated constraints. The main corrections are to make first-seal ownership explicit, separate unavailable evidence from corrupt metadata, and define the exact application/checkpoint boundary. A replacement architecture is unnecessary.

The coverage map groups repeated requirements. “Partial” identifies missing decisions or evidence in this packet; it does not assert that the repository implementation is defective.

| Explicit requirement | Plan location | Acceptance criterion and coverage |
|---|---|---|
| Plan named `plateau-loop-signal`; correct branch/base; planning confined to its plan directory; no source changes, commits, pushes, PRs or questions | `00-overview`; `04-execution-handoff`; research handoff | Recorded consistently. **Evidence gap:** repository audit establishing compliance is outside this packet. This review performs no implementation work. |
| Follow `AGENTS.md`, `CLAUDE.md` and plan conventions; beans read-only | Research handoff | **Partial:** constraints are recorded, but the governing files and compliance evidence are absent. |
| Three-seat proposals and refinement using the specified models, CLIs and `panel.py`; timeout, background polling, host deadline, auth check, Grok retry/splitting and seat-failure rules | `00-overview`; `research/decision.md` reference | **Partial:** overview reports three completed proposal seats and pending refinement. Seat transcripts, invocation details, retries/splits and failure dispositions are absent. Keep the existing Blocked status until the required refinement and evidence are complete. |
| Report status, artifact path, design, all seat outcomes and decisions requiring Matt | `00-overview`; research references | Status and design are present. **Partial:** complete seat accounting and the final operator-decision record are not supplied. |
| Read the prior plans/reviews, as-built material, plateau code/tests, roadmap, reconciliation and research idea 2 | Research handoff; verified addenda | Several source-backed conclusions are supplied. **Evidence gap:** complete research/disposition material and plateau implementation excerpts are absent. |
| Identify live recorded-state loops; distinguish them from flat-score discovery; remain workload-agnostic | `01`, inputs and recurrence; `03`, fake checks/docs | Known-state closed-cycle returns qualify; canonical discovery and mixed/nonreturn batches clear confirmation. Tests cover novel flat-score states, exits, aliases and unresolved observations. Covered. |
| No UI, real infrastructure/private trace work, hash changes or workload-specific heuristics; clean-room artifacts and portable references | `00`; `03`, documentation; `04` | Implementation diff and documentation contain only permitted local changes and portable references. Covered as scope constraints; artifact compliance remains to be checked during implementation. |
| No flag; no backward compatibility requirement; intentional plateau behavior change; preserve L0 control | `00`; `02`; `04` | Feature ships directly; L0 reproduces base priorities, preferences and RNG behavior. Changed trajectories and assertions are individually documented. Covered. |
| Shared-proto changes require a blocking upstream request | `03`, documentation | Local types and open JSON events suffice; any newly proven shared dependency stops implementation and records consumer, package, wire criteria and released pin. Covered. |
| Online bounded computation rather than repeated offline analysis | `01`, bounded probe | Ordered iterative forward/reverse walks; exact-fit and one-over tests for 1,024 vertices and 8,192 arcs; compare eligible results with the offline analyzer. Covered. |
| Canonical graph ownership and admission; include retained exhausted/adopted rows; deduplicate arcs; validate identities | `01`, inputs; `03`, first seal | Runner owns one core signal; root is seeded; canonical aliases share a vertex; retained rows supply discovery. **Partial:** admission checks need an explicit relationship to unavailable evidence and replay. Finding 1. |
| Complete requested-slot accounting; unresolved and coverage-gap handling | `01`, inputs/availability; `03`, summary | Every requested slot receives one outcome; missing/abandoned slots permanently disable topology claims; unresolved departures persist conservatively. **Partial:** the authoritative producer and classification rules for the complete slot vector are underspecified. Finding 2. |
| Immutable first-seal projection; later ledger enrichment remains available offline | `01`; `03`, first seal | Repeated seals return identical online facts; post-seal enrichment changes only offline observations; resolution before first seal is included. **Partial:** the seal API and CAS-retry construction need to be specified. Finding 2. |
| Structural and encoded-state bounds; no partially admitted graph | `01`, bounded probe; `03`, checkpoint | Test 8,192 vertices, 32,768 distinct arcs and the 2 MiB encoding limit at/beyond their bounds. **Partial:** encoded-size overflow lacks a defined runtime transition. Finding 4. |
| Terminal cyclic membership, including self-loops and exclusion of upstream chains | `01`, bounded probe | Self-loop/two-state tests pass; an upstream parent reaching a terminal cycle does not qualify; unresolved reachable sources veto eligibility. Covered. |
| Three consecutive returns to the same exact set; reset on incompatible evidence; one active component | `01`, recurrence; `02`, thresholds | Counts 1–2 have no effect; count 3 crosses once; counts 4–6 increase only the penalty; discovery, exit, unresolved evidence, improvement and goal clear confirmation. Covered. |
| Explicit defaults/config policy and bounded priority effect | `02`, thresholds | Defaults are local constants; decrement is `0.25 × (count−2)`, capped at 1.0; no wire config/hash/catalog changes. Covered. |
| Reach all policy paths without changing stored visits, bucketing, ordering rules or RNG draws | `02`, policy acceptance; policy/UCB excerpts | Common candidate priority receives one adjustment after L3 bonus; softmax, staged selection and UCB consume it; raw visits and UCB exploration remain unchanged. Fixed-seed zero-effect parity and exact active-effect tests. Covered. |
| Preserve natural score-window semantics; early advancement at most once per qualified streak | `02`, ladder arbitration | Improvement/epsilon equality, coincident boundaries, catch-up windows, maximum levels and L4 version changes have explicit expected transitions. **Partial evidence:** existing `plateau.rs` and its return types are absent, so compatibility with the existing implementation cannot be verified here. |
| Existing ladder effects, dispatched intents and goal processing remain coherent | `02`; `03`, runner wiring | Cumulative L1–L4 effects remain; only new intents read committed changes; goal veto uses authoritative batch facts. **Partial:** goal-source ownership and application ordering need clarification. Findings 2–3. |
| Correct local events, ordering, timestamps and recovery independence | `02`, events; `03` | Genuine score windows alone emit `stall-detected`; one actual transition emits one `escalation-changed`; threshold event has specified fields and ordering; diagnostics never restore state. **Partial:** deduplication across restart is ambiguous. Finding 5. |
| Both commit paths use one authoritative post-seal application path | `03`, first seal/commit order | Fresh and replay commits produce equivalent projections and state transitions for the same ordered history. **Partial:** define the application result and checkpoint consequences at each failure boundary. Finding 3. |
| Deterministic checkpoint/resume without deriving evidence from adopted tail rows | `03`, checkpoint | Restore graph and recurrence from the snapshot; adopted rows only validate identities; replay alone admits new facts; covered sequences do not mutate the loop state. Covered in intent; application-boundary proof remains incomplete. Finding 3. |
| Persist sequence, availability, graph, unresolved sources, membership and streak alongside existing plateau state | `03`, checkpoint | Round-trip all fields; derive the penalty; validate ordering, endpoints and consistent combinations; preserve WAL codec. **Partial:** ownership of semantic validation and size-limit behavior need tightening. Finding 4. |
| Clear fresh-run rejection for old checkpoints and transition formats | `00`; `03` | Actual old-format byte fixtures receive the promised actionable rejection. **Partial:** the supplied checkpoint decoder deserializes the whole new structure before checking its version. Finding 4. |
| Safe handling of partial batches, ownership loss, seal failure, re-bin failure and checkpoint CAS ambiguity | `03`, checkpoint/fake checks | Verify authoritative prefix, loop state, ladder/map version, failure metadata and subsequent intent at each boundary. **Partial:** named faults do not establish all new boundary cases. Finding 3. |
| Fast-mode gaps/reclassification degrade safely; ordered-mode replay is deterministic | `03`; verified addenda | Fast gaps latch unavailable, covered sequences are not reapplied, and valid live-tree targets do not become false corruption errors. Ordered uninterrupted/resumed runs match logical state and subsequent scheduling. **Partial:** Finding 1. |
| Existing fake-backed positive/negative topology, threshold, policy and recovery tests | `01–03`, acceptance sections | Includes self-loop, ancestor cycle, known exit, unresolved, alias, mixed/empty batch, discovery, sequence/cap boundaries, active pause/resume and adopted-row cases. Covered, with the additional boundary assertions in Findings 1–4. |
| Base parity where unchanged; same-revision determinism where active; intentional divergence recorded | `04`, parity/determinism | Twice-per-revision tagged transcript comparison; explicit duplicate-event accounting; ordered resume comparison; first divergence attributed to evidence; no filtering logical plateau changes. Covered. |
| Preserve and deliberately update existing assertions/goldens | `03`, checkpoint; `04`, existing assertions | Individually justify checkpoint fixtures and any changed behavioral assertions; retain L0 control, single-step climbs and 15% corridor headroom. **Partial:** a concrete expected-change inventory is still deferred to implementation. |
| Required integration gates | `04`, integration gates; `03`, fake checks | Pass fmt, strict workspace Clippy, build, all-feature workspace tests, `seed_gate`, enabled `tier2_chaos`, `plateau_ladder`, topology/parity and recovery suites, plus diff checks. Covered. |
| Resolve known strict-Clippy baseline without suppressions; preserve parity pin | `04`, stable baseline | Verify equivalent maintenance fixes on integration branch; isolate minimal fixes if necessary; strict gate passes; comparison base stays `36263da`. Covered. |
| Design note and dated plateau-owner amendment; loop-capture documentation update | `03`, documentation | Deliver both new documents, README/W4.5 links and loop-detection amendment with actual defaults, semantics, limitations, determinism and changed behavior. Covered. |
| Independent reviews/focused confirmation before implementation; later review-gauntlet and correct PR target | `04`; research handoff | Record dispositions and confirmation before implementation; implementation later runs review-gauntlet; target remains `feat/loop-detection` until its merge. Covered as sequencing; completion evidence is pending. |

**Finding 1 — Blocking: graph admission validation conflicts with unavailable evidence and valid Fast recovery.**

**Location:** `01`, “Inputs and data ownership”; `03`, post-seal projection and Fast recovery.

**Evidence:** The adapter must verify that a resolved endpoint already belongs to the logical graph or is retained in the current batch. Separately, unavailable evidence releases the graph while ordinary execution and ledger capture continue. The supplied resume code adopts all stored rows, and the verified Fast test establishes that replay can reclassify an occurrence.

**Implementing-agent failure mode:** An unconditional membership check rejects ordinary resolved duplicates after the graph has been released. A valid endpoint in the rebuilt live tree can also be absent from the logical prefix. Treating either case as corrupt metadata would turn the intended fallback into experiment failure.

**Correction:** Specify the validation order and distinguish two checks:

- Always validate store identity: experiment, parent/target row, canonical hash and slot identity.
- Apply sequence/availability gating before graph-admission checks. Unavailable or already-covered batches perform no topology mutation or membership claim.
- For an otherwise active batch whose valid endpoint cannot be supported by the logical prefix, latch the specified incomplete-evidence state rather than report corrupt row identity.

Acceptance must include a resolved duplicate after each unavailable latch, plus a valid post-checkpoint/Fast endpoint outside the admitted prefix. Both retain ordinary plateau operation; genuinely mismatched row/hash pairs still take the data-loss path.

**Finding 2 — Blocking: first-seal construction needs an explicit interface and one owner for complete batch facts.**

**Location:** `03`, “First seal and commit order”; interaction with `01` slot outcomes and `02` goal veto.

**Evidence:** The existing transition row contains duplicate observations and a sealed bit. Its current `seal` accepts no batch facts and returns `()`. The proposed summary additionally requires retained children, expected slots, nonduplicate outcomes and goal status. The supplied commit excerpt processes `scorable` jobs and takes an adoption `continue`; the complete intent/result structures are absent.

**Implementing-agent failure mode:** An agent can construct the summary from only scorable jobs, lose original slot associations on adoption, freeze a stale unresolved classification before a CAS reload, or read replay-time goal state instead of the frozen goal fact. Returning `()` also invites an extra metadata read despite the no-new-RPC requirement.

**Correction:** Define the concrete seal contract before implementation. It should accept validated immutable commit facts and return the authoritative stored first-seal summary through the existing CAS operation. Define:

- The source of every requested slot, including jobs with no scorable capture.
- Retained-child slot associations and classification precedence when retained facts and ledger observations coexist.
- How missing/abandoned differs from completed `other`.
- The source and consumer of the frozen goal fact.
- Reconstruction against the latest merged duplicate map on every CAS attempt; an already-sealed row returns its original summary.

Use the returned summary for topology, recurrence and the goal veto. Keep ordinary score behavior under the existing runner contract.

Acceptance needs seal retry races with unresolved-to-resolved enrichment, an already-sealed row enriched during replay, adopted children, nonscorable slots and goal batches. Verify identical returned summaries and no added read RPC. The complete intent/result definitions are missing evidence needed to finalize this interface.

**Finding 3 — Blocking: the application boundary is described, but its failure/checkpoint contract is not executable yet.**

**Location:** `03`, shared post-seal helper, checkpoint/failures and recovery tests.

**Evidence:** The plan places counter updates, score observation, evidence, ladder changes, events and re-bin after seal. It promises that later re-bin failure checkpoints the completed batch and that covered replay skips loop mutation. Supplied excerpts do not include the commit tails, replay-queue removal, terminal failure checkpoint path or the checkpoint CAS acknowledgement handling.

**Implementing-agent failure mode:** The new helper can update the loop prefix while the checkpoint still treats that intent as replayable, or persist score/ladder state without matching loop state. On replay, the ordinary score path may clear or otherwise influence confirmation despite the covered-sequence rule. A generic `AfterCasPut` test may exercise a different CAS entirely.

**Correction:** Add a compact boundary contract with explicit states: unsealed, durably sealed/unapplied, locally applied, checkpoint-covered. Define one application operation that determines covered/apply/gap status and coordinates the score observation, loop reset/confirmation and ladder result. State precisely:

- Which effects occur for an already-covered sequence.
- When the loop prefix advances.
- Which WAL intent remains replayable after each failure.
- Which score, ladder, map-version and loop state a failure checkpoint contains.
- How ownership loss and ambiguous successful CAS responses preserve that contract.

Add targeted fault tests immediately after durable seal before application, after application before re-bin, on re-bin failure, and after successful checkpoint CAS with a lost response. Assert logical state and the next intent, including exactly one threshold actuation; diagnostic delivery may be retried.

This is a missing boundary specification, not evidence that the existing runner is broken.

**Finding 4 — Blocking: the checkpoint size limit needs a defined fallback; format validation must work on actual old bytes.**

**Location:** `01`, bounded resources; `03`, checkpoint; supplied checkpoint codec.

**Evidence:** Structural overflow has a defined unavailable latch, but exceeding the encoded 2 MiB limit does not. The existing decoder calls `postcard::from_bytes` for the complete structure before inspecting `version`, so adding fields can make old bytes fail before the promised fresh-run version message.

**Implementing-agent failure mode:** The implementation can turn resource exhaustion into checkpoint failure, retain a live penalty after encoding fallback, or reject old checkpoints with an incidental decoding error. Core and checkpoint validation can also disagree about valid active/unavailable state combinations.

**Correction:** Make encoded-size overflow an explicit capacity transition: clear membership and graph, suppress the live penalty, and persist the compact unavailable state. Perform the check at a defined point before publishing the checkpoint snapshot. Either prove that the selected bounded representation always fits or test the actual encoded boundary.

Assign semantic validation to a shared contract: unavailable states have no active penalty; streak/member combinations are consistent; active members satisfy the stored graph’s eligibility rules. Specify an explicit version-dispatch/rejection approach for postcard and transition metadata; no migration is required.

Acceptance must use genuine old-format bytes, malformed state combinations, and an encode-overflow case. Verify successful fallback checkpoint/resume and unchanged ordinary plateau behavior.

**Finding 5 — Improvement: diagnostic deduplication has an undefined durability guarantee.**

**Location:** `02`, events; `03–04`, recovery comparisons.

**Evidence:** Events are best effort and never recovery input, yet the plan also requires deduplication by experiment and batch sequence. Recovery tests explicitly exclude delivery retries. No persistent deduplication mechanism is identified.

**Implementing-agent failure mode:** A process-local set can be mistaken for restart-safe deduplication, or an agent may introduce durable event bookkeeping that unnecessarily expands the commit protocol.

**Correction:** Define a stable logical event identity using experiment, batch sequence and event type. State whether deduplication is emitter-local or consumer-visible and explicitly allow crash-related delivery duplicates if that is the intended best-effort contract. Test one logical threshold identity and correct ordering without requiring exactly-once transport.

The remaining evidence needed for final confirmation is the actual plateau transition implementation, complete intent/result types, commit/failure/checkpoint tails, relevant ownership/CAS guarantees, and panel/refinement records. Those gaps should be supplied or recorded explicitly; they should not be filled with assumptions about the base.
