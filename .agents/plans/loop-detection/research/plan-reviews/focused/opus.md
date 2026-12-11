**Verdict: not executable yet.** Five gaps remain, and each needs only a small text fix. Experiment-scoped identity, the 471-byte key bound, postcard round-trip canonicality and score-response validation are sound. Seal-after-`replay_commits` ordering is also sound.

### 1. Fixtures can bypass the duplicate branch
Live classification trusts the scorer. `experiment.rs:1542` marks duplicates only from `result.duplicate` or a sibling match, and `commit.rs:283` never consults `SeenMap`. Replay uses `seen.get` (`experiment.rs:1906`).

**Failure:** The scripted wrapper patches B's child to hash A but leaves the delegate's `duplicate=false`. Live `insert_child` then creates an alias row A′ under B. Tree edges alone produce the A/B SCC, with no ledger write.

**Fix:** The script sets `duplicate=true, prune=false` on duplicate slots. The self, ancestor and cross-branch cases each assert:
- exactly one stored observation with the expected matched ID,
- one projection,
- no new row carrying that hash.

### 2. Crash and ordering fixtures cannot be targeted
The sealed-crash, partial-crash and reclassification cases name only a `CrashPoint`. They need a specific occurrence, for example "after both commits".

**Failure:** The hook fires at the first reach, during P/Q preparation, so the asserted WAL and ledger state never exists. "Gate fake worker completion" has no named mechanism either.

**Fix:** Name the existing occurrence selector and completion gate (as in `fast_replay.rs`). If none exists, add a test-local Nth-occurrence selector and leave `CrashPoint::ALL` unchanged.

### 3. A confirmed ambiguous put can suppress its projection
The merge row "No change → succeed without put" conflicts with "emit only newly added projections after confirmed persistence".

**Failure:**
1. The observation put applies, then returns `Unavailable`.
2. The reread already shows the observation, so it merges as no-change.
3. An implementation that diffs against the reread emits nothing. The live projection is lost unless the batch is later replayed.

The plan tests events only for the exhaustion case.

**Fix:** Define "new" against the commit-start acknowledged record. Either an ack or a reread proof triggers emission. Assert exactly one projection in the apply-then-`Unavailable`-then-confirmed test.

### 4. Parity and seed gates have no shift policy
`loop_parity` requires exact legacy equality, and `seed_gate` must pass. The plan itself concedes that new metadata calls shift operation-keyed fault draws and charged latency.

**Failure:**
1. One extra put advances paused virtual time.
2. An `every_seconds` checkpoint or retry lands at a different expansion.
3. The legacy streams diverge, and the implementer must stop and ask.

`seed_gate`'s projection (`support/mod.rs:338`) also now includes `duplicate-transition` payloads.

**Fix:**
- For parity, disable store faults, latency and time-based checkpoints in the harness on both checkouts, or prove `runner_config(0x5EED)` already does.
- State whether `seed_gate` compares against a pinned hash. If it does, regenerate it on x86_64 and aarch64 and record why. If not, record that it is self-comparing.

### 5. The unknown tail does not qualify components
`load_graph` includes all current node rows but only observations below the bound. `Component.coverage_incomplete` covers missing and unsealed keys, not the tail.

**Failure:**
1. A crash after post-checkpoint commits leaves batch m ≥ bound with sealed duplicate exits from component C.
2. A default-bound load excludes them.
3. C is reported as a terminal attractor without qualification.

**Fix:** Probe the key at `bound`. If it exists, set the unknown tail and mark every terminal and attractor component `coverage_incomplete`. Add this to the existing post-checkpoint tail fixture.

With these five corrections the plan is executable as written.
