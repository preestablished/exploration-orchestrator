The runner keeps a per-experiment hash graph in memory, rebuilds it from the tree and the duplicate ledger on resume, and demotes frontier nodes whose canonical hash sits in a confirmed terminal cyclic SCC. Score stall and the escalation ladder stay on their current window rules. A new hash that leaves a component clears that demotion; a flat score with continued discovery does not demote anyone.

## Assumptions

- `feat/loop-detection` at `36263da` matches `docs/loop-detection.md`: single-parent tree, resolved duplicate arcs only, cyclic SCC = mutually reachable hashes or a self-edge, terminal = no recorded arc out.
- Higher `visits` already lower selection priority, and the increment that produces `FrontierEntry.visits` is the actuator to change. The increment site is not in the excerpts.
- `StateHash` and `NodeId` live in `orch-core`. `load_graph(..., Some(bound))` is an exclusive batch bound, as the report contract states.
- Cycles cannot be formed by tree edges alone. A confirming arc is a resolved duplicate, including a self-edge.
- `unknown_tail` is not missing evidence. The doc says the store has no complete-run bound, so that flag is always possible and must not disarm the signal.
- No plateau-rules doc is in the excerpts. The dated amendment is a new `docs/plateau-loop-signal.md`, plus a one-paragraph update to the rollout section of `docs/loop-detection.md`.
- Amendment date is 2026-12-11. Always on. No flag, no proto field, no checkpoint version bump.
- `.agents/docs` is absent, so the note lives under `docs/`. Beans stays read-only.

## Evidence gaps

- Policy formula and the live `increment_visits` call site.
- `loop_analysis` input types and the body of `analyze`.
- `PlateauConfig` proto fields and `config.rs` conversion.
- Test bodies, so existing assertion edits cannot be named by line.
- The B18 review paragraph itself. This proposal follows the operator paraphrase and the loop-detection contract.
- `events::` module path. Callers in `experiment.rs` already use `events::…_payload`.

## Central idea

Confirmed soft lock means all of the following:

- The hash is in a cyclic SCC under the existing definition.
- The component is terminal.
- No member has a currently unresolved departure.
- The prefix has no missing duplicate key, no unsealed included record, and no conflicting resolved endpoint.
- The graph is under the caps below.

`ever unresolved` stays diagnostic once a key has its sole resolved endpoint. It does not block confirmation.

Defaults, compile-time constants in `orch-core`:

- `SOFT_LOCK_VISIT_STRIDE = 4`
- `MAX_LOOP_HASHES = 65_536`
- `MAX_LOOP_ARCS = 262_144`

At the first sealed batch where a component becomes confirmed, add 4 visits to each of its current frontier nodes. After that, a selection of such a node records 4 visits where a normal selection records 1. Classify only after the batch seals, so an exit child committed in the same batch prevents confirmation.

## Ownership

| Owner | Responsibility |
| --- | --- |
| `orch-core::loop_signal` | Hash graph, ledger fold, Tarjan, confirmation predicate, stride constant |
| `Experiment` in `orch-server` | Live graph, seal-time fold, silent resume seed, visit bump, events |
| `loop_analysis::analyze` | Offline report counts and witness text; cyclic/terminal judgment calls the same predicate |
| Store ledger + node rows | Durable edges. Memory is a cache |
| `StallDetector`, `EscalationLadder`, `CheckpointV1` | Unchanged. Visits already persist the demotion |

`orch-core` does not read the store. If the only way to share the predicate is a new control-plane or determinism-proto field, stop and file that upstream request. This design does not need one.

## Types and interfaces

```rust
// orch-core::loop_signal

struct OccurrenceKey { batch_seq: u64, job_idx: u32 }

struct LoopGraph {
    // BTreeMap only, so SCC discovery order is sorted-hash order
    out: BTreeMap<StateHash, BTreeSet<StateHash>>,
    currently_unresolved: BTreeSet<OccurrenceKey>,
    resolved: BTreeMap<OccurrenceKey, StateHash>, // sole endpoint
    conflicts: BTreeSet<OccurrenceKey>,
    prefix_gap: bool,   // missing key or unsealed record inside the included prefix
    over_cap: bool,
}

struct Classified {
    confirmed: BTreeSet<StateHash>,
    // component id = minimum hash, for stable events
}

fn fold_tree_arc(graph: &mut LoopGraph, from: StateHash, to: StateHash)
fn fold_observation(graph: &mut LoopGraph, key: OccurrenceKey, child: StateHash, matched: Option<StateHash>)
fn classify(graph: &LoopGraph) -> Classified
```

`fold_observation` matches the ledger contract: one resolved endpoint, OR the unresolved presence, conflict if two resolved targets differ. A resolved key is removed from `currently_unresolved`. An unresolved key adds no arc. Tree arcs and duplicate arcs collapse to a hash pair. Inserting past either cap sets `over_cap` and does not drop an existing arc.

`classify` runs iterative Tarjan in `BTreeMap` key order. A component is confirmed only when it is cyclic, terminal, and the graph is free of current unresolved departures from its members, conflicts, `prefix_gap`, and `over_cap`. `unknown_tail` is not an input.

Witness for the event, same rule as the doc: smallest tree edge by the two node ids, else smallest duplicate occurrence key, on a closed walk.

## Boundaries and flow

```text
commit batch
  keep child / exhausted-prune child → tree arc (parent hash → child hash)
  prune-drop, regression, no capture → no arc
  BatchCapture observations → fold_observation
  seal
  expansions += 1
  classify once
  on a hash set that newly entered `confirmed`:
      +4 visits on each frontier member
      emit soft-lock-confirmed
  on a hash set that left `confirmed`:
      emit soft-lock-cleared
      do not subtract visits
  observe_score(...)          // unchanged
  maybe_rebin()               // unchanged

build_intent / existing visit increment
  stride = 4 if selected hash ∈ confirmed else 1

checkpoint
  no new fields; frontier visits already store the bumps

resume
  rebuild tree as today
  seed LoopGraph from tree arcs with child id ≤ last_committed_node
  fold load_graph duplicates with exclusive bound = checkpoint.batch_seq
  missing/unsealed inside that prefix → prefix_gap
  ignore unknown_tail
  classify silently: no bump, no event
  WAL replay of seq ≥ bound folds through the normal seal path
```

Both commit paths (the live path and the WAL replay path around the two `observe_score` calls) use this seal-time fold. Mid-batch crash before seal bumps nothing; the completing replay seals once and bumps once.

Selection among hashes outside `confirmed` is unchanged, including RNG stream and ladder factors in `build_intent`.

## Exact change points

- New `crates/orch-core/src/loop_signal.rs`, exported from the crate root.
- `crates/orch-core/src/plateau.rs`: no change to `observe`, `restore`, or `apply_stall_observation`.
- `crates/orch-server/src/experiment.rs`:
  - `loop_graph` and `confirmed` on the experiment.
  - Seal-time fold on both commit paths, using kept children and `transition.observations()` (`saw_unresolved`, `matched`).
  - Visit bump and the two events beside `observe_score`, after `expansions += 1`, timestamped like `stall-detected`.
  - Stride at the existing visit-increment site. `PolicyContext` gains a `BTreeSet<StateHash>` only if that site is inside `policy.select`.
  - `resume`, after the tree and `seen` rebuild and before WAL replay: prefix seed and silent classify.
  - `build_checkpoint` / `PlateauCheckpoint`: unchanged.
- `orch_server::loop_analysis`: cyclic/terminal uses `classify`. Report counts, coverage fields, and witness selection stay.
- Event payload helper next to `duplicate_transition_payload`: sorted member hashes, witness, component minimum hash.
- `docs/plateau-loop-signal.md`, dated 2026-12-11.
- `docs/loop-detection.md` rollout: plateau integration is this visit signal; Observatory, M6, and private traces stay deferred.

## Dependency-ordered units

1. `loop_signal` plus unit tests of the predicate, caps, and ledger fold.
2. Point `analyze` at that predicate; ancestor-fixture parity on cyclic/terminal membership.
3. Seal-time fold on both experiment commit paths; in-memory `confirmed` equals `analyze` on the fake ancestor store.
4. Resume prefix seed and silent classify, including a crash before seal and a crash after the bump but before the next checkpoint.
5. Frontier bump, selection stride, and events.
6. Design note and the loop-detection rollout paragraph.
7. Workspace gates below.

## Compatibility

No shared proto edit, no `CHECKPOINT_VERSION` bump, no config field, no migration. `PlateauKnobs::from_plateau_config` stays. Stores without the transition marker have no duplicate arcs; the tree is acyclic, so `confirmed` stays empty. That is the same “fresh run for duplicate evidence” rule as the loop-detection rollout.

Resume of a checkpoint written by this branch is deterministic because visits are restored and the prefix graph is a pure function of node rows and the duplicate ledger below `batch_seq`. Replay does not re-bump a component that the silent classify already confirmed.

## Failure and recovery

| Condition | Result |
| --- | --- |
| Conflicting resolved endpoints | `conflicts` set; confirm nothing; batch commit still succeeds |
| Missing key or unsealed record in the included prefix | `prefix_gap`; confirm nothing |
| `unknown_tail` | Ignored for confirmation |
| Over hash or arc cap | `over_cap`; confirm nothing; keep arcs already stored |
| `increment_visits` fails for one node | Skip that node; continue the batch |
| Duplicate scan error on resume | Fail resume with the existing client error. Do not start with an empty graph |
| Score rejected by `Score::new` | `observe_score` still returns early; loop classify is independent |
| Event buffer drop | Safe. Ledger and visits are the state. Replay may emit the signal again |

A cleared component does not refund visits. Later selections use stride 1 once the hash leaves `confirmed`.

## Acceptance

1. Tree edge A→B and one resolved B→A, no unresolved key, no prefix gap: both hashes confirmed. Each frontier member’s visits increase by 4 before the next `build_intent`. The next selection of a member adds 4; a node outside adds 1.
2. Same cycle plus a currently unresolved departure from either hash: `confirmed` empty, visits increase by 1 on selection.
3. A later match of that key, with no remaining current unresolved key: confirmation then applies, and the key still counts as ever unresolved in the offline report.
4. Resolved exit from a member to a hash outside the component: not terminal, visits stride 1, `soft-lock-cleared` if it had been confirmed.
5. Flat scores and only new hashes: stall windows and ladder levels match today’s `StallDetector` / `EscalationLadder`; `confirmed` empty.
6. Flat scores and a confirmed cycle: the same stall window still advances the ladder on the same batch; the visit bump happens on that sealing batch, before `window_n` is required.
7. A score improvement resets the ladder to L0 and leaves `confirmed` in place while the hashes remain in a terminal cyclic SCC.
8. A new child of a member, new hash, clears terminality without resetting stall counters.
9. Singleton resolved self-edge, no exit, no unresolved key: confirmed.
10. Prune-drop adds no arc and cannot confirm.
11. Two resolved targets for one occurrence key: nothing confirmed.
12. `soft-lock-confirmed` does not change `EscalationLevel` and does not emit `escalation-changed` by itself.
13. Resume at the confirming checkpoint: no second bump, same `confirmed` set, same next stride as an uninterrupted run.
14. Resume scan with a missing ledger key: `confirmed` empty even if the tree plus the keys that did load would form a cycle.
15. Offline ancestor report still shows two sealed batches, one resolved duplicate, and two arcs, with the same node ids and A→B / B→A provenance.

## Existing expectations and base parity

Unchanged, so existing assertions stay:

- `StallDetector` window math and `EscalationLadder` level steps.
- `ancestor_return_reports_a_two_state_cycle` report counts, members, and provenance.
- `duplicate-transition` payload fields.
- `PlateauCheckpoint` fields and checkpoint version.
- Selection order and visit totals on runs that never confirm a soft lock.

Update only tests that snapshot frontier visits, or the next selected node, after a resolved return into a cycle. Expected delta: +4 on each frontier member at the confirming seal, then +4 per later selection of a member. Suites to re-check for that snapshot: `loop_detection`, `loop_parity`, `plateau_ladder`, `fast_replay`, `chaos_resume`, `pause_resume`.

## Commands

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test --workspace --all-features
cargo test -p orch-server --test seed_gate
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
cargo test -p orch-server --test plateau_ladder
cargo test -p orch-server --test loop_detection -- --nocapture
cargo test -p orch-core loop_signal
cargo test -p orch-server --test loop_parity
cargo test -p orch-server --test fast_replay
cargo test -p orch-server --test chaos_resume
cargo test -p orch-server --test pause_resume
```

The new coverage is the `loop_signal` unit tests plus the resume and “new hash versus flat score” cases in the orch-server fakes. `loop_detection` is the base-parity check for the offline report.

## Tradeoff

The demotion is a fixed visit stride on recorded hash identity. It changes the next selection as soon as a return seals, while a run that is still discovering hashes keeps today’s stall timing. A canonical hash can alias different gameplay, and an unrecorded exit can hide behind prune or budget, so a confirmed component is evidence about the ledger, not a proof the region is unwinnable. Unresolved keys and prefix gaps refuse confirmation so a missing exit arc cannot demote the frontier. The cost is that a true cycle over the cap, or behind a gap, gets no demotion at all.

## Rejected alternative

Advance `EscalationLadder` as soon as a terminal SCC is confirmed, skipping stall windows. That would change burst length, temperature, L3 backtrack, and L4 rebin for the whole experiment because one region returned to known hashes, including while other frontier nodes are still new states. The score ladder would no longer mean slow score progress.

## Fact that would change this

The unread B18 text might require that global ladder response. If it says a confirmed attractor must shorten stall windows or step the ladder, the actuator moves into `apply_stall_observation` and the visit stride is the wrong mechanism. If B18 only says those states should be visited less, this design stands. A second implementation fact, which changes the insertion point only: if `visits` do not lower selection priority, put an explicit penalty on `PolicyContext` instead of a stride.
