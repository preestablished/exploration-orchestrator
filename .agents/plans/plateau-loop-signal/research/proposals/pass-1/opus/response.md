# B18 plateau loop signal: design proposal

## Central idea

The runner keeps an online transition graph over canonical hashes. It is built from the same evidence the offline report uses: tree arcs from kept and exhausted-retained children, plus resolved duplicate arcs.

After each sealed batch, the runner runs one bounded probe from the expanded parent's hash. The probe checks three things:

- Is the parent's forward closure strongly connected?
- Is the closure cyclic?
- Is the closure free of currently unresolved departures?

If all three hold, and the batch both found no new state and returned at least one live resolved duplicate into the component, the batch is **confined**. Every frontier row whose hash is in that component then gains one **loop strike**.

Strikes become extra "phantom visits" in selection. They are soft, capped and reversible. They never evict a node, and they never touch the escalation ladder or `StallDetector`.

The plateau rules gain one sentence of substance. Score stall is one signal and confinement is another. A batch that discovers a new canonical state is never confined, however flat its score.

The key simplification: a hash is in a terminal cyclic SCC exactly when its forward closure is that SCC. So no global Tarjan is needed. Each probe is two breadth-first searches capped at a fixed vertex limit:

1. Forward from the parent, up to the limit.
2. Reverse from the parent, restricted to the forward set.

## Ownership

| Concern | Owner | Notes |
| --- | --- | --- |
| Graph, probe, strikes, knobs (pure, no I/O) | `orch-core`, new `src/confinement.rs` | Deterministic `BTreeMap`/`BTreeSet` only |
| Phantom-visit consumption | `orch-core` policy (`PolicyContext`) | Single read path for visits |
| Live instance, ingestion hooks, events, checkpoint and resume | `orch-server/src/experiment.rs` runner | Lives next to `stall` and `ladder` |
| Persisted strikes and loop counters | `orch_checkpoint` (`FrontierEntry`, `PlateauCheckpoint`) | Version bump; compatibility not required |
| Offline report | `orch-server::loop_analysis` | **Unchanged**; used as the parity oracle in tests |
| Wire config, shared proto | **Unchanged** | No upstream request. Knobs are local constants. |

`StallDetector` and `EscalationLadder` in `plateau.rs` have no code change.

## Proposed types and interfaces (`orch-core/src/confinement.rs`)

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopKnobs { pub probe_limit: u32, pub visit_penalty: u32, pub strike_cap: u16 }
impl LoopKnobs {
    pub const DEFAULT: Self = Self { probe_limit: 1024, visit_penalty: 4, strike_cap: 64 };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct OccurrenceKey { pub batch_seq: u64, pub job_idx: u32 }

pub enum ProbeOutcome {
    Acyclic,                       // closure == {start}, no self-arc
    Open,                          // some closure vertex cannot reach start (exit)
    OpenUnresolved,                // closure has a currently-unresolved departure
    ProbeLimit,                    // |closure| > probe_limit
    Closed { members: Vec<StateHash> }, // sorted; cyclic terminal SCC
}

pub enum BatchLoopOutcome {
    NewState,                      // batch created ≥1 new hash vertex via a tree arc
    Quiet,                         // closed, but no live resolved return this batch
    Confined { members: Vec<StateHash> },
    Open, OpenUnresolved, ProbeLimit, Acyclic,
}

pub struct GraphCounts {
    pub vertices: u64, pub distinct_arcs: u64, pub tree_arcs: u64,
    pub current_unresolved: u64, pub ever_unresolved: u64,
}

pub struct TransitionGraph { /* index: BTreeMap<StateHash,u32>; vertices: Vec<Vertex{out,inn: BTreeSet<u32>, rows: Vec<NodeId>, unresolved_out: u32}>;
                               unresolved: BTreeMap<OccurrenceKey,u32>; ever_unresolved: BTreeSet<OccurrenceKey>;
                               tree_bound: NodeId; scratch: Option<BatchScratch{seq,new_vertices,live_returns}> */ }
impl TransitionGraph {
    pub fn with_root(hash: StateHash) -> Self;
    pub fn begin_batch(&mut self, seq: u64);
    pub fn add_tree_arc(&mut self, parent: StateHash, child: StateHash, child_id: NodeId) -> bool; // idempotent by child_id
    pub fn observe_duplicate(&mut self, key: OccurrenceKey, parent: StateHash,
                             child: StateHash, resolved: bool) -> Result<(), GraphError>;   // order-independent merge
    pub fn finish_batch(&mut self, parent: StateHash, knobs: &LoopKnobs) -> BatchLoopOutcome;
    pub fn probe(&self, start: StateHash, limit: u32) -> ProbeOutcome;
    pub fn tree_bound(&self) -> NodeId;
    pub fn counts(&self) -> GraphCounts;
}

pub struct LoopStrikes { by_node: BTreeMap<NodeId, u16> }   // frontier rows only
pub struct LoopSignal {
    pub graph: TransitionGraph, pub strikes: LoopStrikes, pub knobs: LoopKnobs,
    pub confined_batches: u64, pub batches_since_new_state: u64,
}
impl LoopSignal {
    /// Applies a batch outcome; `frontier_rows` = frontier rows whose hash ∈ members (sorted).
    pub fn apply(&mut self, parent: NodeId, outcome: &BatchLoopOutcome, frontier_rows: &[NodeId]) -> Option<ConfinementReport>;
}
```

**Probe rules.** A full forward BFS runs from `start`, in `BTreeSet` order, and stops only when the visited count exceeds `limit`.

The outcome is decided by a fixed precedence that does not depend on traversal order:

**ProbeLimit > OpenUnresolved > Acyclic > Open > Closed**

- `OpenUnresolved` applies when any closure vertex has `unresolved_out > 0`.
- `Open` applies when the reverse BFS within the closure fails to cover it.

**Ledger merge.** Unresolved and resolved projections for the same key are merged with OR.

- A resolved projection deletes the key from `unresolved` and adds the arc.
- The key stays in `ever_unresolved`.
- If a resolved projection arrives first, a later unresolved projection for the same key only adds to `ever_unresolved`.
- Arc insertion is a set insert, so replaying a projection is a no-op.

**Policy.** `PolicyContext::with_loop_strikes(&LoopStrikes, visit_penalty)` adds the strikes. All visit reads in the policy go through one function:

`effective_visits(id) = visits + visit_penalty * strikes(id)`

When there are no strikes, this is exactly `visits`.

## Control and data flow per batch (both commit paths)

1. **Batch start.** At `BatchCapture::load`, call `loop_signal.graph.begin_batch(done.seq)`.
2. **Duplicate observations.** Loaded projections (`experiment.rs:1911-1918`) and newly recorded ones (`record_duplicate`, `:2422-2434`) both call `emit_duplicate_transition`.
   - Rename that function to `note_duplicate_transition`.
   - It first calls `observe_duplicate`, then emits.
   - The parent hash comes from `tree.get(done.parent)`. A resolved arc's target is `observation.state_hash`.
   - If the matched node is missing from the tree, fail with `DataLoss`.
3. **Tree arcs.** Ingest a tree arc in three places:
   - the adoption branch (`:1940-1963`, needed so replay re-ingests post-checkpoint rows);
   - the exhausted-prune insert (`:1989-2000`);
   - `register_committed_child` (`:2209`), whose `_hash` parameter is currently unused and becomes the hook.
   - A prune-drop, a regression, or a job without a capture adds no arc. This matches loop-detection.md.
4. **Batch outcome.** After seal and `batch-completed` (`:1762-1771` replay path; `:2177-2181` fresh path), and before `observe_score`, call `apply_loop_signal(done.seq, parent)`:
   - `finish_batch` decides `NewState`, `Quiet`, `Confined`, or a not-closed outcome.
   - `LoopSignal::apply` updates strikes as follows:

| Outcome | Strike effect |
| --- | --- |
| `Confined` | +1, capped, on every frontier row in the members, including the parent if it is still frontier. `confined_batches += 1`. |
| `NewState`, `Open`, `Acyclic`, `ProbeLimit` | Clear the parent's strikes. Resolved evidence of an exit, or no evidence of a lock. |
| `OpenUnresolved`, `Quiet` | Hold. Ignorance or no live return is not evidence either way. |

   - `batches_since_new_state` resets on `NewState` and increments otherwise.
   - On `Confined`, emit `loop-confined`.
5. **Eviction.** On `FrontierEvict` (`:1750-1752` and `:2166-2168`), and whenever a row leaves the frontier, call `strikes.remove(row)`.
6. **Selection.** In `build_intent` (`:1346-1353`), chain `.with_loop_strikes(&self.loop_signal.strikes, knobs.visit_penalty)`.

Members whose component opens because a *different* member found an exit keep their strikes until they are expanded. This is acceptable because damping is soft, and it keeps the rule local and deterministic.

### `loop-confined` event (local event type; existing emitter, best-effort)

| Field | Type |
| --- | --- |
| `experiment_id` | Text |
| `parent_node_id` | Decimal text |
| `state_hash` | 64 lowercase hex (parent's canonical hash) |
| `batch_seq` | Unsigned |
| `scc_states` | Unsigned |
| `frontier_members` | Unsigned |
| `max_strikes` | Unsigned |
| `confined_batches` | Unsigned |
| `batches_since_new_state` | Unsigned |

The logical timestamp is `self.expansions`, after the increment. The event is emitted after `batch-completed` and before `best-score-improved`, `stall-detected` and `escalation-changed`. On replay it may be emitted again; deduplicate by `batch_seq`.

### Ladder semantics (the amendment)

- A confined batch is still exactly one ordinary stall observation.
- Confinement never changes the level, the window counters, or `feature_map_version`.
- `stall-detected` and `escalation-changed` are unchanged.

## Checkpoint and resume (deterministic)

### `orch_checkpoint` changes

Bump `CHECKPOINT_VERSION`; older versions are rejected.

```rust
FrontierEntry { ..., loop_strikes: u16 }
PlateauCheckpoint { ..., loop_signal: LoopCheckpoint }
LoopCheckpoint {
    tree_bound: NodeId,                 // exclusive; tree arcs for child ids < bound are in the graph
    counts: GraphCountsV1,              // vertices, distinct_arcs, tree_arcs, current_unresolved, ever_unresolved
    confined_batches: u64, batches_since_new_state: u64,
    knobs_in_effect: LoopKnobsInEffect { probe_limit: u32, visit_penalty: u32, strike_cap: u16 },
}
```

`build_checkpoint` changes at `:2649-2657` (add `loop_strikes`) and at `:2697-2714` (add `loop_signal`).

### Resume steps

These run inside `resume`, after the tree rebuild at about `:906` and before replay is queued at `:948`.

1. **Knobs check.** Compare `knobs_in_effect` with the runner's `LoopKnobs`. A mismatch fails with `FailedPrecondition` and reason `REASON_LOOP_KNOBS_MISMATCH`.
2. **Rebuild tree arcs.** Start from `with_root(root hash)`. Ingest tree arcs from `decoded` rows with `id < tree_bound`, in id order.
3. **Rebuild duplicate observations.** Read the per-batch transition records for `seq ∈ [0, checkpoint.batch_seq)` and feed every projection through `observe_duplicate`.
   - Use the same record reader `loop_analysis::load_graph` uses, adapted to the runner's store client with `retry_rpc`.
   - Missing or unsealed records are counted as rebuild coverage gaps. Their observations are still ingested.
   - Records below the bound are immutable after the checkpoint because WAL truncation means they are never replayed.
4. **Verify counts.** Compare `graph.counts()` with `checkpoint.counts`. A mismatch fails with `DataLoss`: "loop graph rebuild mismatch". Recovery is a fresh run.
5. **Restore state.** Restore strikes from `checkpoint.frontier[*].loop_strikes`, and restore the two counters.
6. **Replay.** Replayed batches re-ingest their own rows (adoption branch) and their own records (loaded projections) in sequence order. Each replayed batch therefore sees the graph the uninterrupted run saw.
7. **Leftover rows.** After the replay queue drains, any row `≥ tree_bound` that was never adopted is ingested in id order. One diagnostic is logged. This is a recovery path that is not expected to fire.

Clean pause/resume has an empty replay queue, so `tree_bound == next_id` and the rebuild is exact.

## Exact change points

| File | Change |
| --- | --- |
| `crates/orch-core/src/confinement.rs` (new), `lib.rs` | Types above, unit tests |
| `crates/orch-core/src/policy*` (location: gap G1) | `with_loop_strikes`; route visit reads through `effective_visits` |
| `crates/orch-checkpoint/src/*` | `FrontierEntry.loop_strikes`, `LoopCheckpoint`, version bump, golden fixtures |
| `crates/orch-server/src/experiment.rs` | `loop_signal` field. Root seeding at bring-up. Hooks at `:1898`/replay equivalent (`begin_batch`), `:1911-1918`, `:1940-1963`, `:1989-2000`, `:2209-2231`, `:2438-2457` (rename), `:1762-1779`/`:2177-2186` (`apply_loop_signal`), the two FrontierEvict sites, `:1346-1353`, resume `:906-985`, `build_checkpoint` |
| `crates/orch-server/src/events.rs` | `loop_confined_payload` |
| `crates/orch-server/tests/loop_confinement.rs` (new) | Integration tests below |
| `docs/plateau-loop-signal.md` (new) | Design note and dated plateau-rules amendment |
| `docs/loop-detection.md` | Rollout: "Plateau integration … deferred" becomes a pointer to the new note |
| `docs/config-validation-rejections.md` | **No change.** There are no new config fields, so no new rejections. |

## Dependency-ordered units

1. **U1 `orch-core` confinement.** Graph, probe, ledger, strikes, unit tests. No dependencies.
2. **U2 policy.** `with_loop_strikes` and `effective_visits`, plus a zero-strike parity test. Depends on U1.
3. **U3 checkpoint.** New fields, version bump, golden update. Depends on U1 types.
4. **U4 runner live path.** Ingestion hooks, `apply_loop_signal`, event, `build_intent`. Depends on U1 and U2.
5. **U5 runner persistence.** `build_checkpoint`, resume rebuild and verification, eviction cleanup. Depends on U3 and U4.
6. **U6 integration tests.** New file, plus extensions to `chaos_resume` and `pause_resume`. Depends on U4 and U5.
7. **U7 docs.** Design note, amendment, rollout edit.

## Thresholds and defaults

All values are local constants in `LoopKnobs::DEFAULT`. They are not wire config, so there are no flags and no validation. Tests can override them through a field on the runner's local config struct, which is not on the wire.

- **`probe_limit = 1024` hash states.** The cost per probe is bounded at well under one burst.
- **`visit_penalty = 4` phantom visits per strike.**
- **`strike_cap = 64`.** At most 256 phantom visits. Never eviction.
- **Confinement requires all of:** a cyclic component (at least two hashes, or a self-arc); no new vertex this batch; at least one live resolved return this batch.

## Compatibility

Compatibility is not required. Checkpoint V-next rejects older versions, and the documented recovery is a fresh run. This matches loop-detection.md's existing rollout stance.

The shared proto and control-plane config are untouched, so **no blocking upstream request**.

If operators later want to tune the knobs, exposing them would need a control-plane config field. That would be a non-blocking future upstream request.

## Failure and recovery

| Condition | Handling |
| --- | --- |
| Probe exceeds the limit | `ProbeLimit`. Treated as open; the parent's strikes are cleared. |
| Conflicting resolved endpoint for one key | `Internal` error. Indicates corrupt projections; BatchCapture should already prevent this. |
| Matched node missing from tree | `DataLoss` |
| Rebuild count mismatch | `DataLoss`; fresh run |
| Knobs mismatch | `FailedPrecondition` |
| Dropped events | Harmless. Strikes and checkpoint are the source of truth. |
| Hash aliasing or hidden exits | Mitigated by damping rather than pruning; any recorded exit clears strikes on next expansion. |

## Tests and acceptance

### `orch-core` unit tests (`confinement`)

1. A self-arc singleton is `Closed`.
2. A→B with B→A is `Closed`. Adding a tree arc A→C, where C is new, gives `NewState`, and a probe then gives `Open`.
3. A duplicate exit to an existing outside vertex gives `Open`.
4. An unresolved departure gives `OpenUnresolved`. Resolving it gives `Closed`, and `ever_unresolved` stays at 1.
5. A chain of `limit` vertices into a cycle at exactly the limit is `Closed`; at `limit + 1` it is `ProbeLimit`.
6. Every permutation of arc and projection ingestion order gives identical outcomes, counts and strikes.
7. Replaying a projection is idempotent.
8. Strike rules: increment, cap, clear on open, hold on unresolved and on `Quiet`.
9. **Policy parity:** across 64 seeds, empty strikes give a selection identical to a context without strikes. Strikes strictly lower a member's selection probability.

### `orch-server --test loop_confinement`

- **`two_state_attractor_damps_members`:** the ancestor fixture with an extra outside branch C. Expect:
  - a `loop-confined` payload with the exact fields;
  - strikes on the A and B frontier rows;
  - fewer A/B expansions over N batches than with `visit_penalty = 0`.
- **`flat_score_new_states_not_confined`:** flat scores while every batch discovers a new state. Expect zero `loop-confined`, and `stall-detected`/`escalation-changed` identical to a run with `visit_penalty = 0`.
- **`unresolved_departure_holds_until_resolved`.**
- **`exit_to_existing_state_clears_parent`.**
- **`online_matches_offline_report`:** at quiescence, the online tree and resolved arc sets equal those from `load_graph(.., None)`/`analyze`. Every `Closed` probe is one of `analyze`'s attractor candidates without an unresolved flag.
- **`resume_rebuild_detects_missing_record`:** delete one record below the bound in the fake store. Expect `DataLoss`.
- **`resume_rejects_knob_mismatch`.**

### Resume suites

`chaos_resume` (crash points `MidBatchCommit`, `BeforeCheckpointArchive`, after seal) and `pause_resume` get one new requirement. The resumed run's final strikes, `LoopCheckpoint`, and `loop-confined` set (deduplicated by `batch_seq`) must equal the uninterrupted run's, using the comparison those suites already apply to tree and frontier.

### Existing expectation changes

- Checkpoint golden and round-trip tests: new version and fields.
- `loop_detection`: only if it asserts an exact event list. The ancestor fixture may now also emit `loop-confined`; the report assertions are unchanged.

### Base parity (must be unchanged)

- `plateau.rs` unit tests;
- `plateau_ladder`, `seed_gate`, `loop_parity`, `fast_replay`, `tier2_chaos`, except where a fixture demonstrably emits `loop-confined`;
- `loop_analysis` behavior.

Any such fixture change must be listed in the PR with the event as justification.

### Commands

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test -p orch-core confinement
cargo test -p orch-core plateau
cargo test -p orch-checkpoint
cargo test -p orch-server --test loop_confinement -- --nocapture
cargo test -p orch-server --test loop_detection -- --nocapture
cargo test -p orch-server --test loop_parity
cargo test -p orch-server --test fast_replay
cargo test -p orch-server --test chaos_resume
cargo test -p orch-server --test pause_resume
cargo test -p orch-server --test plateau_ladder
cargo test -p orch-server --test seed_gate
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
cargo test --workspace --all-features
```

## Docs (U7)

`docs/plateau-loop-signal.md` follows the loop-detection.md style. It opens with a dated amendment line, using the merge date, to ARCHITECTURE's plateau section, and covers:

- the confinement definition;
- the evidence classes: resolved arcs, currently unresolved, ever unresolved, rebuild coverage gaps, probe limit;
- strike rules and defaults;
- event table;
- checkpoint fields;
- the score-versus-discovery contrast;
- the aliasing caveat ("an observed loop is evidence about recorded states");
- the explicit statement that the ladder is unaffected.

## Main tradeoff

The design uses soft, region-local, reversible damping driven by hash-SCC evidence. This is robust to canonical-hash aliasing and to exits hidden by unexplored inputs or budget. The cost is that it escapes a true soft lock more slowly than eviction or global escalation would. It also relies on the policy still sampling outside the component.

## Rejected alternative

**Feed confinement into `StallDetector` or the ladder**, for example by calling the unused `advance_one_stall_window` on confined batches. Rejected for four reasons:

- The ladder is global. A local loop would change burst length, temperature and macro weights everywhere.
- L4 is one-way and bumps `feature_map_version`.
- It breaks `plateau_ladder` parity.
- It conflates score stall with lack of state discovery, which the request asks to keep distinct.

## Assumptions (A) and evidence gaps (G)

- **A1.** Commits are serial in `batch_seq` order across incarnations, so node ids increase with batch sequence. Supported by the "Lockstep" comment at `:2534` and the FIFO replay queue. `tree_bound` depends on this.
- **A2.** `orch_checkpoint`, the orchestrator node attrs, and the event names in `events.rs` are local crates or strings, not shared proto.
- **A3.** The existing resume reproduces frontier membership per replayed batch to the tolerance `chaos_resume` already asserts. The new parity checks use that same tolerance.
- **G1.** The selection policy source is not shown. This is the uncertain fact that could change the recommendation. If the policy does not rank by visits, or visits enter a saturating term, phantom visits would not lower priority enough. In that case, replace `effective_visits` with a logit penalty of `visit_penalty × strikes` before temperature. Strike semantics and checkpointing stay the same.
- **G2.** Whether batch records can be range-scanned at resume. If only per-key reads exist and resume latency on long runs matters, persist the sorted resolved-arc list and unresolved keys in `LoopCheckpoint`, and drop the scan.
- **G3.** Whether `register_committed_child` also runs for exhausted-retained children. If not, add the explicit hook at `:1999` (already listed).
- **G4.** The exact assertions in `seed_gate` and `loop_detection` are unknown, so their expectation changes are conditional, as listed above.
- **G5.** The roadmap ARCHITECTURE section number for the plateau rules is needed for the amendment header.
