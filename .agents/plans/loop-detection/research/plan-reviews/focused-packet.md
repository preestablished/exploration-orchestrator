Focused implementation-plan follow-up. We verified 30 extra independent findings against the repo and revised the existing observational ledger/SCC plan. Review the enclosed revised plan and sources. Do not implement, use tools, delegate or edit files. Limit your response to 500 words. Identify material unresolved defects in experiment-based identity, canonical encoding, score-response validation, CAS ambiguity, seal/replay order, stored-tree validation and fake verification. For each blocker provide a failure sequence grounded in source and the smallest correction. If the plan is executable say so. Do not revisit unrelated design choices or expect runtime results from this planning session. The overview's draft Blocked status is the panel gate itself.

---

# Request for refinement

Operator request excerpts, with machine-local references omitted. Procedural constraints are also captured in the shared brief.

> Enable cycle and attractor detection on the exploration state-hash graph, as the first step toward generic workloads while keeping game workloads working.
>
> Commit rule 1 (`orch-core/src/commit.rs`, `if child.duplicate`) discards any child whose hash duplicates an existing state, and only bumps that node's visit count. Each stored node has a single parent, so the graph is a tree, and the transitions that would close loops are lost. The only trace left is a `node-pruned{reason:"duplicate"}` event carrying `node_id` and `reason`.
>
> - Record every duplicate transition as an edge or event that carries the parent node, the matched existing node, and the state hash. It lands in the orchestrator's events and storage, covered by tests on the existing fakes.
> - Add an offline analysis tool (a CLI or library in this workspace) that reads a run's event log or stored graph and reports cycles, attractors and terminal strongly connected components, and the states inside each. It must work on fakes and be workload-agnostic.
> - Update the orchestrator docs. They own the commit rules and event vocabulary, so add a dated amendment.
>
> - Changing `plateau.rs` behavior. Integrating with plateau detection comes next; note it as a follow-up.
> - Observatory UI.
> - Running on the real hypervisor or store (orchestrator M6).
> - Analysis of the real hand-play trace from the private infra host.
> - Changing the scorer's hash definition. Note the caveat that the canonical hash ignores volatile fields, so it can merge states that differ in gameplay.
>
> - has_active_users=false
> - backward_compatibility_required=false
> - Feature-flag policy: not-applicable. Matt said no flag, just ship it.
> - Event and proto changes may break old formats. If shared protos in control-plane / determinism-proto are affected, follow references/cross-repository-requests.md.
>
> - Clean-room rule: use only the project docs, public hardware and toolchain docs, and operator-supplied artifacts.
> - Never put ROM identity, RAM offsets, or private paths in committed files.
>
> A second Codex session will implement this plan on feat/loop-detection and then run $review-gauntlet. Afterwards a PR is opened for Matt to merge. Write the plan so that session can execute it without further questions.

---

# Loop detection evidence

Target branch feat/loop-detection, HEAD 6f5475345bbd845a1e1f2859fb6dbb2a3730bde5. Baseline index and worktree clean, including untracked inventory (empty). Beans discovery via bn list returned no issues. Planning only, with no source changes, PR, commits, pushes, or shared hub mutations. Use only project docs, public hardware/toolchain docs and operator-supplied artifacts. Do not include ROM identity, RAM offsets, or private paths. Matt confirmed December 10, 2026 that active users and backward compatibility are both false and feature flags are not-applicable. Shared contract changes require a control-plane owner request and verified usable contract pin.

Record every duplicate transition with parent, matched node and state hash in events and storage. Add a workspace offline CLI or library that reads an event log or stored graph and reports cycles, attractors and terminal SCCs, including member states. Exercise existing fakes. Add a dated amendment to orchestrator-owned commit rules and events docs. Keep game workloads working and preserve plateau behavior. Defer plateau integration, Observatory UI, real hypervisor/store (M6), and real hand-play trace analysis. Canonical hashes can merge states that differ in gameplay because volatile fields are ignored.

Explora's idea log #2 suggests SCC analysis as the first experiment. Architecture review B18 calls out unwinnable-but-alive states such as soft locks. Neither implies a closed SCC in a sampled graph proves a workload trap. Roadmap reference names are Exploration Orchestrator ARCHITECTURE §4 and API §6, and Phase 5 Closed Loop. This checkout has no .agents/docs directory. As-built evidence comes from source, README, and local docs/ and .agents/plans/ and .agents/requests/.

Relevant tests are crates/orch-server/tests/{runner_smoke,fast_replay,chaos_resume,seed_gate,plateau_ladder}.rs and common fakes in tests/support/mod.rs. CI checks cargo fmt --all -- --check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo build --workspace, cargo test -p orch-core core_validation, cargo test --workspace --all-features, cargo test -p orch-server --test seed_gate, plus TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture. The path dependency on sibling control-plane/crates/determinism-proto is available. No runtime tests have run in planning.

## crates/orch-core/src/commit.rs

```text
73     pub const fn goal(mut self) -> Self {
74         self.goal = true;
75         self
76     }
77 }
78 
79 #[derive(Clone, Debug, PartialEq, Eq)]
80 pub struct ChildCommit {
81     pub disposition: CommitDisposition,
82     pub node_id: Option<NodeId>,
83     pub duplicate_route: Option<NodeId>,
84 }
85 
86 impl ChildCommit {
87     const fn new(
88         disposition: CommitDisposition,
89         node_id: Option<NodeId>,
90         duplicate_route: Option<NodeId>,
91     ) -> Self {
92         Self {
93             disposition,
94             node_id,
95             duplicate_route,
96         }
97     }
98 }
99 
100 #[derive(Clone, Debug, PartialEq, Eq)]
258     child: ScoredChild,
259     rules: &CommitRules,
260 ) -> Result<ChildCommit, CommitError> {
261     if child.prune {
262         return match rules.prune_action {
263             PruneAction::Drop => Ok(ChildCommit::new(
264                 CommitDisposition::Discard(DiscardReason::PruneDrop),
265                 None,
266                 None,
267             )),
268             PruneAction::Exhausted => {
269                 let child_id = state.tree.insert_child(parent, child.payload)?;
270                 state.ensure_tracking(child_id);
271                 state.tree.mark_pruned(child_id)?;
272                 state.seen.insert(child.payload.state_hash, child_id);
273                 state.cell_mirror.bump(child.payload.cell);
274                 Ok(ChildCommit::new(
275                     CommitDisposition::PrunedExhausted,
276                     Some(child_id),
277                     None,
278                 ))
279             }
280         };
281     }
282 
283     if child.duplicate {
284         state.cell_mirror.bump(child.payload.cell);
285         let route = state.seen.get(child.payload.state_hash);
286         if let Some(existing) = route {
287             if existing != parent {
288                 state.tree.increment_visits(existing)?;
289             }
290         }
291         return Ok(ChildCommit::new(
292             CommitDisposition::Discard(DiscardReason::Duplicate),
293             None,
294             route,
295         ));
296     }
297 
298     let worse_than_parent = child.payload.score.get() + rules.epsilon_keep < parent_score;
299     let known_cell = state.cell_mirror.count(child.payload.cell) > 0;
300     if worse_than_parent && known_cell {
301         return Ok(ChildCommit::new(
302             CommitDisposition::Discard(DiscardReason::Regression),
303             None,
304             None,
305         ));
306     }
307 
308     let child_id = state.tree.insert_child(parent, child.payload)?;
309     state.ensure_tracking(child_id);
310     state.seen.insert(child.payload.state_hash, child_id);
311     state.cell_mirror.bump(child.payload.cell);
312     state.frontier.insert(child_id)?;
313 
314     if child.goal {
315         state.tree.mark_goal(child_id)?;
316     }
317 
318     Ok(ChildCommit::new(
```

## crates/orch-server/src/experiment.rs

```text
1515         };
1516 
1517         // Scored children; a guest_hang child routes through the prune rule
1518         // so it commits frontier-ineligible.
1519         let mut sibling_hashes = BTreeSet::new();
1520         let mut children = Vec::with_capacity(scorable.len());
1521         for (job, result) in scorable.iter().zip(&results) {
1522             let capture = job.capture.as_ref().expect("scorable");
1523             let novelty = Novelty::new(
1524                 self.commit_state
1525                     .cell_mirror
1526                     .novelty(result.novelty_detail.cell_key),
1527             )
1528             .map_err(|error| {
1529                 ClientError::new(ClientErrorKind::Internal, format!("novelty: {error}"))
1530             })?;
1531             let payload = NodePayload::new(
1532                 capture.snapshot,
1533                 result.progress_score,
1534                 novelty,
1535                 result.novelty_detail.cell_key,
1536                 result.state_hash,
1537                 result.stage,
1538                 capture.frame_counter,
1539             );
1540             let sibling_duplicate = !sibling_hashes.insert(result.state_hash);
1541             let mut child = ScoredChild::new(payload);
1542             if result.duplicate || sibling_duplicate {
1543                 child = child.duplicate();
1544             }
1545             if result.prune || job.verdict == JobVerdict::GuestHang {
1546                 child = child.prune();
1547             }
1548             if result.goal_hit {
1549                 child = child.goal();
1550             }
1551             children.push(child);
1552         }
1553 
1554         self.crash_check(CrashPoint::BeforeCommitOwnerCheck)?;
1555         self.ensure_checkpoint_owner("node-commit").await?;
1556 
1557         let rules = CommitRules::from_config(&self.cfg.config);
1558         let outcome = commit_batch(&mut self.commit_state, done.parent, &children, &rules)
1559             .map_err(|error| {
1560                 ClientError::new(
1561                     ClientErrorKind::Internal,
1562                     format!("commit failed: {error:?}"),
1563                 )
1564             })?;
1565 
1566         // Store writes + events per the commit rules.
1567         let ts = self.expansions;
1568         let mut committed_states = Vec::new();
1569         let mut committed_count = 0u64;
1570         let mut discarded_count = 0u64;
1571         let mut best_committed: Option<(NodeId, f64)> = None;
1572         for (index, (job, child_commit)) in scorable.iter().zip(&outcome.child_commits).enumerate()
1573         {
1574             if index > 0 && index == scorable.len() / 2 {
1575                 self.crash_check(CrashPoint::MidBatchCommit)?;
1576             }
1577             let result = &results[index];
1578             match child_commit.node_id {
1579                 Some(node_id) => {
1580                     let (payload, status) = {
1581                         let record = self
1582                             .commit_state
1583                             .tree
1584                             .get(node_id)
1585                             .expect("committed child in tree");
1586                         (record.payload(), record.status)
1587                     };
1588                     self.create_child_node(node_id, done.parent, job, result, status)
1589                         .await?;
1590                     self.crash_check(CrashPoint::AfterCreateNode)?;
1591                     committed_states.push(CommittedState {
1592                         state_hash: payload.state_hash,
1593                         cell_key: payload.cell,
1594                     });
1595                     committed_count += 1;
1660                         CommitDisposition::Discard(DiscardReason::Regression) => {
1661                             self.discarded_regression += 1;
1662                             PruneReason::Regression
1663                         }
1664                         _ => {
1665                             self.discarded_dup += 1;
1666                             PruneReason::Duplicate
1667                         }
1668                     };
1669                     if let Some(existing) = child_commit.duplicate_route {
1670                         self.update_node(NodeUpdate {
1671                             node_id: existing,
1672                             status: None,
1673                             progress_score: None,
1674                             novelty_score: None,
1675                             visit_count_delta: 1,
1676                             expand_count_delta: 0,
1677                             touch_visited: true,
1678                             attrs: None,
1679                         })
1680                         .await?;
1681                     }
1682                     self.emitter.emit(
1683                         ts,
1684                         "node-pruned",
1685                         events::node_pruned_payload(done.parent, reason, None),
1686                     );
1687                 }
1688             }
1689         }
1690 
1691         // Parent bookkeeping (rules 4/5).
1692         let parent_status = self
1693             .commit_state
1694             .tree
1695             .get(done.parent)
1696             .expect("parent in tree")
1697             .status;
1698         self.update_node(NodeUpdate {
1699             node_id: done.parent,
1700             status: Some(parent_status),
1701             progress_score: None,
1702             novelty_score: None,
1703             visit_count_delta: 1,
1704             expand_count_delta: 1,
1705             touch_visited: true,
1706             attrs: None,
1707         })
1708         .await?;
1709         if outcome.parent_evicted.is_some() {
1710             self.emitter.emit(
1711                 ts,
1712                 "node-pruned",
1713                 events::node_pruned_payload(done.parent, PruneReason::FrontierEvict, None),
1714             );
1715         }
1716 
1717         self.replay_commits(committed_states).await?;
1718 
1719         self.expansions += 1;
1720         self.commits_since_checkpoint += 1;
1721         self.emitter.emit(
1722             ts,
1723             "batch-completed",
1724             events::batch_completed_payload(
1725                 done.seq,
1726                 done.parent,
1727                 committed_count,
1728                 discarded_count,
1729             ),
1730         );
1731 
1732         // Plateau observation on the batch's best committed score (or the
1733         // parent's when nothing committed — still an observation).
1734         let observed = best_committed
1852             .await?
1853         };
1854 
1855         self.crash_check(CrashPoint::BeforeCommitOwnerCheck)?;
1856         self.ensure_checkpoint_owner("node-commit").await?;
1857 
1858         let rules = CommitRules::from_config(&self.cfg.config);
1859         let parent = done.parent;
1860         let parent_score_value = parent_score(&self.commit_state, parent);
1861         let ts = self.expansions;
1862         let mut committed_states = Vec::new();
1863         let mut committed_count = 0u64;
1864         let mut discarded_count = 0u64;
1865         let mut best_committed: Option<(NodeId, f64)> = None;
1866         let mut goal_node: Option<NodeId> = None;
1867         let mut all_duplicate = !scorable.is_empty();
1868 
1869         for (index, (job, result)) in scorable.iter().zip(&results).enumerate() {
1870             if index > 0 && index == scorable.len() / 2 {
1871                 self.crash_check(CrashPoint::MidBatchCommit)?;
1872             }
1873             let capture = job.capture.as_ref().expect("scorable");
1874             let hash = result.state_hash;
1875             let cell = result.novelty_detail.cell_key;
1876 
1877             // Adoption: this exact child row already exists (same parent,
1878             // same producing burst, same state hash).
1879             if let Some(&existing) = self.node_bursts.get(&(parent, job.burst.burst.burst_id)) {
1880                 let adopted = self.commit_state.tree.get(existing).is_some_and(|record| {
1881                     record.parent == Some(parent) && record.state_hash == hash
1882                 });
1883                 if adopted {
1884                     all_duplicate = false;
1885                     committed_count += 1;
1886                     committed_states.push(CommittedState {
1887                         state_hash: hash,
1888                         cell_key: cell,
1889                     });
1890                     let record = self
1891                         .commit_state
1892                         .tree
1893                         .get(existing)
1894                         .expect("adopted node in tree");
1895                     if best_committed.is_none_or(|(_, best)| record.score.get() > best) {
1896                         best_committed = Some((existing, record.score.get()));
1897                     }
1898                     if record.goal && goal_node.is_none() {
1899                         goal_node = Some(existing);
1900                     }
1901                     continue;
1902                 }
1903             }
1904 
1905             let prune = result.prune || job.verdict == JobVerdict::GuestHang;
1906             let duplicate = self.commit_state.seen.get(hash).is_some();
1907             let novelty =
1908                 Novelty::new(self.commit_state.cell_mirror.novelty(cell)).map_err(|error| {
1909                     ClientError::new(ClientErrorKind::Internal, format!("novelty: {error}"))
1910                 })?;
1965             if duplicate {
1966                 discarded_count += 1;
1967                 self.discarded_dup += 1;
1968                 self.commit_state.cell_mirror.bump(cell);
1969                 let route = self.commit_state.seen.get(hash);
1970                 if let Some(existing) = route {
1971                     if existing != parent {
1972                         self.commit_state.tree.increment_visits(existing).ok();
1973                     }
1974                     self.update_node(NodeUpdate {
1975                         node_id: existing,
1976                         status: None,
1977                         progress_score: None,
1978                         novelty_score: None,
1979                         visit_count_delta: 1,
1980                         expand_count_delta: 0,
1981                         touch_visited: true,
1982                         attrs: None,
1983                     })
1984                     .await?;
1985                 }
1986                 self.emitter.emit(
1987                     ts,
1988                     "node-pruned",
1989                     events::node_pruned_payload(parent, PruneReason::Duplicate, None),
1990                 );
1991                 continue;
1992             }
1993 
1994             all_duplicate = false;
1995             let worse = payload.score.get() + rules.epsilon_keep < parent_score_value;
1996             let known_cell = self.commit_state.cell_mirror.count(cell) > 0;
1997             if worse && known_cell {
1998                 discarded_count += 1;
1999                 self.discarded_regression += 1;
2000                 self.emitter.emit(
2001                     ts,
2341     // ── checkpoint (§8 lockstep) ────────────────────────────────────────────
2342 
2343     /// The seq a checkpoint may claim as fully covered: everything below
2344     /// the first still-queued replay intent (or batch_seq once the replay
2345     /// queue has drained).
2346     fn effective_checkpoint_seq(&self) -> u64 {
2347         self.replay_queue
2348             .front()
2349             .map_or(self.batch_seq, |intent| intent.seq)
2350     }
2351 
2352     async fn maybe_checkpoint(&mut self) -> ClientResult<()> {
2353         let cadence = &self.cfg.config.checkpoint;
2354         let due_commits =
2355             cadence.every_commits > 0 && self.commits_since_checkpoint >= cadence.every_commits;
2356         let due_time = cadence.every_seconds > 0
2357             && self.last_checkpoint_at.elapsed()
2358                 >= Duration::from_secs(u64::from(cadence.every_seconds));
2359         if due_commits || due_time {
2360             self.checkpoint().await?;
2361         }
2362         Ok(())
2363     }
2364 
2365     async fn checkpoint(&mut self) -> ClientResult<()> {
2366         // Lockstep: the C stage scores serially in this task, so there are
2367         // no in-flight ScoreBatch calls here by construction (drain happened
2368         // upstream for pause/stop paths).
2369         let checkpoint_id = format!("ckpt-{}", self.expansions);
2370         self.crash_check(CrashPoint::BeforeCheckpointArchive)?;
2371         let scorer = self.scorer.clone();
2372         let archive_request = CheckpointArchiveRequest {
2373             experiment_id: self.cfg.experiment_id.clone(),
2374             checkpoint_id: checkpoint_id.clone(),
2375         };
2376         let mut archive = retry_rpc(&self.retry, || {
2377             scorer.checkpoint_archive(archive_request.clone())
2378         })
2379         .await?;
2380         if archive.archive_seq != self.scorer_archive_seq {
2381             // A straggler landed: re-issue with the same id (idempotent by
2382             // overwrite).
2383             archive = retry_rpc(&self.retry, || {
2384                 scorer.checkpoint_archive(archive_request.clone())
2385             })
2386             .await?;
2387             if archive.archive_seq != self.scorer_archive_seq {
2388                 return Err(ClientError::new(
2389                     ClientErrorKind::FailedPrecondition,
2390                     format!(
2391                         "{REASON_ARCHIVE_SEQ_MISMATCH}: archive {} vs applied {}",
2392                         archive.archive_seq, self.scorer_archive_seq
2393                     ),
2394                 ));
2395             }
2396         }
2397         self.crash_check(CrashPoint::AfterCheckpointArchive)?;
2398 
2399         let checkpoint =
2400             self.build_checkpoint(&checkpoint_id, &archive.archive_ref, archive.archive_seq)?;
2401         let bytes = encode_checkpoint(&checkpoint)
2402             .map_err(|error| ClientError::new(ClientErrorKind::Internal, error.to_string()))?;
2403 
2404         self.crash_check(CrashPoint::BeforeCasPut)?;
2405         let store = self.store.clone();
2406         let expected = match self.ckpt_generation {
2407             Some(generation) => MetadataExpectation::generation(generation),
2408             None => MetadataExpectation::create_only(),
2409         };
2410         let put = PutMetadataRequest {
2411             key: MetadataKey::checkpoint(&self.cfg.experiment_id),
2412             value: bytes,
2413             expected_generation: expected,
2414         };
2415         let response = match retry_rpc(&self.retry, || store.put_metadata(put.clone())).await {
2416             Ok(response) => response,
2417             Err(error)
2418                 if matches!(
2419                     error.kind(),
2420                     ClientErrorKind::FailedPrecondition | ClientErrorKind::AlreadyExists
2421                 ) =>
2422             {
2423                 // Single-writer CAS: another orchestrator owns the
2424                 // experiment; stand down.
2425                 return Err(ClientError::new(
2426                     ClientErrorKind::FailedPrecondition,
2427                     format!("{REASON_CAS_OWNERSHIP_LOST}: {}", error.message()),
2428                 ));
2429             }
2430             Err(error) => return Err(error),
2431         };
2432         self.ckpt_generation = Some(response.generation);
2433         self.crash_check(CrashPoint::AfterCasPut)?;
2434 
2435         // WAL truncation: the checkpoint covers every batch below the
2436         // effective seq. While WAL replay is still outstanding (a Pause or
2437         // goal checkpoint can fire mid-replay) the effective seq is capped
2438         // at the first un-replayed intent, so queued replays are never
2439         // truncated and a restart re-loads a batch_seq that still points at
2440         // them (review finding).
2441         let effective_seq = self.effective_checkpoint_seq();
2442         self.crash_check(CrashPoint::BeforeWalDelete)?;
2443         let store = self.store.clone();
2444         for seq in self.wal_floor..effective_seq {
2445             let delete = DeleteMetadataRequest {
2446                 key: MetadataKey::wal(&self.cfg.experiment_id, seq),
2447                 expected_generation: MetadataExpectation::unconditional(),
2448             };
2449             match retry_rpc(&self.retry, || store.delete_metadata(delete.clone())).await {
2450                 Ok(_) => {}
2451                 Err(error) if error.kind() == ClientErrorKind::NotFound => {}
2452                 Err(error) => return Err(error),
2453             }
2454         }
2455         self.wal_floor = effective_seq;
2456         self.crash_check(CrashPoint::AfterWalDelete)?;
2457 
2458         self.checkpointed_batch_seq = effective_seq;
2459         self.commits_since_checkpoint = 0;
2460         self.last_checkpoint_at = tokio::time::Instant::now();
```

## crates/orch-server/src/events.rs

```text
43 /// Bounded drop-oldest emitter in front of an [`EventSink`].
44 pub struct EventEmitter<S> {
45     sink: S,
46     run_id: String,
47     producer_id: String,
48     next_seq: u64,
49     ring: VecDeque<EventEnvelope>,
50     capacity: usize,
51     dropped_total: u64,
52     metrics: Option<Arc<MetricsRegistry>>,
53 }
54 
55 impl<S: EventSink> EventEmitter<S> {
56     pub fn new(sink: S, run_id: impl Into<String>, producer_id: impl Into<String>) -> Self {
57         Self {
58             sink,
59             run_id: run_id.into(),
60             producer_id: producer_id.into(),
61             next_seq: 1,
62             ring: VecDeque::new(),
63             capacity: DEFAULT_RING_CAPACITY,
64             dropped_total: 0,
65             metrics: None,
66         }
67     }
68 
69     #[must_use]
70     pub fn with_capacity(mut self, capacity: usize) -> Self {
71         self.capacity = capacity.max(1);
72         self
73     }
74 
75     #[must_use]
76     pub fn with_metrics(mut self, metrics: Arc<MetricsRegistry>) -> Self {
77         self.metrics = Some(metrics);
78         self
79     }
80 
81     #[must_use]
82     pub fn sink(&self) -> &S {
83         &self.sink
84     }
85 
86     #[cfg(test)]
87     fn sink_mut(&mut self) -> &mut S {
88         &mut self.sink
89     }
90 
91     #[must_use]
92     pub fn dropped_total(&self) -> u64 {
93         self.dropped_total
94     }
95 
96     #[must_use]
97     pub fn pending(&self) -> usize {
98         self.ring.len()
99     }
100 
101     /// Enqueues one event and opportunistically flushes the ring. Never
102     /// blocks and never fails: on sink outage events wait in the ring and
103     /// the oldest are dropped once it is full.
104     pub fn emit(&mut self, ts_logical: u64, event_type: &str, payload: Payload) {
105         let envelope = EventEnvelope {
106             run_id: self.run_id.clone(),
107             source_service: SOURCE_SERVICE.to_owned(),
108             producer_id: self.producer_id.clone(),
109             seq: self.next_seq,
110             ts_logical,
111             event_type: event_type.to_owned(),
112             payload,
113         };
114         self.next_seq += 1;
115         // Give a recovered sink the chance to drain before dropping.
116         self.flush();
117         if self.ring.len() == self.capacity {
118             self.ring.pop_front();
119             self.dropped_total += 1;
120             if let Some(metrics) = &self.metrics {
121                 metrics.set_observatory_dropped_total(self.dropped_total);
122             }
123         }
124         self.ring.push_back(envelope);
125         self.flush();
126     }
127 
128     /// Drains as much of the ring as the sink will take right now.
129     pub fn flush(&mut self) {
130         while let Some(envelope) = self.ring.front() {
131             match self.sink.emit(envelope.clone()) {
132                 Ok(()) => {
133                     self.ring.pop_front();
134                 }
135                 Err(_) => break,
136             }
137         }
138     }
139 }
140 
141 /// Clonable, thread-safe wrapper for a sink shared between the service and
142 /// an inspector (tests) or across service clones (the binary).
165     }
166 
167     fn acked_seq(&self) -> orch_clients::ClientResult<u64> {
168         self.0
169             .lock()
170             .unwrap_or_else(|poisoned| poisoned.into_inner())
171             .acked_seq()
172     }
173 }
174 
175 // ── payload builders (API.md §6 catalog field shapes) ──────────────────────
176 
177 fn node_id_value(node: NodeId) -> PayloadValue {
178     // Node ids render as decimal strings in payloads.
179     PayloadValue::Text(node.get().to_string())
180 }
181 
182 fn finite(value: f64) -> PayloadValue {
183     match FiniteF64::new(value) {
184         Ok(finite) => PayloadValue::F64(finite),
185         Err(_) => PayloadValue::Null,
186     }
187 }
188 
189 #[must_use]
190 pub fn node_added_payload(
191     node: NodeId,
192     parent: NodeId,
193     score: f64,
194     novelty: f64,
195     cell_key: u64,
196     stage: u32,
197     features: &[(String, f64)],
198 ) -> Payload {
199     let mut payload = Payload::new();
200     payload.insert("node_id".to_owned(), node_id_value(node));
201     payload.insert("parent_node_id".to_owned(), node_id_value(parent));
202     payload.insert("score".to_owned(), finite(score));
203     payload.insert("novelty".to_owned(), finite(novelty));
204     payload.insert("cell_key".to_owned(), PayloadValue::U64(cell_key));
205     payload.insert("stage".to_owned(), PayloadValue::U64(u64::from(stage)));
206     let mut map = std::collections::BTreeMap::new();
207     for (name, value) in features {
208         if let Ok(finite_value) = FiniteF64::new(*value) {
209             map.insert(name.clone(), PayloadValue::F64(finite_value));
210         }
211     }
212     payload.insert("features".to_owned(), PayloadValue::Map(map));
213     payload
214 }
215 
216 #[must_use]
217 pub fn node_pruned_payload(parent: NodeId, reason: PruneReason, node: Option<NodeId>) -> Payload {
218     let mut payload = Payload::new();
219     payload.insert("parent_node_id".to_owned(), node_id_value(parent));
220     payload.insert(
221         "reason".to_owned(),
222         PayloadValue::Text(reason.as_str().to_owned()),
223     );
224     if let Some(node) = node {
225         payload.insert("node_id".to_owned(), node_id_value(node));
226     }
227     payload
228 }
229 
230 #[must_use]
231 pub fn best_score_improved_payload(node: NodeId, best_score: f64, previous: f64) -> Payload {
232     let mut payload = Payload::new();
233     payload.insert("node_id".to_owned(), node_id_value(node));
234     payload.insert("best_score".to_owned(), finite(best_score));
235     payload.insert("previous_best_score".to_owned(), finite(previous));
236     payload
237 }
```

## crates/orch-clients/src/snapshot_store.rs

```text
15 use crate::{ClientError, ClientErrorKind, ClientResult};
16 
17 pub trait SnapshotStoreClient {
18     fn create_node(&mut self, request: CreateNodeRequest) -> ClientResult<CreateNodeResponse>;
19 
20     fn update_nodes(&mut self, request: UpdateNodesRequest) -> ClientResult<UpdateNodesResponse>;
21 
22     fn get_node(&self, request: GetNodeRequest) -> ClientResult<GetNodeResponse>;
23 
24     fn get_children(&self, request: GetChildrenRequest) -> ClientResult<GetChildrenResponse>;
25 
26     fn get_path(&self, request: GetPathRequest) -> ClientResult<GetPathResponse>;
27 
28     /// Returns the complete logical result set for the query.
29     ///
30     /// Real transport adapters must drain every streamed `QueryNodesResponse` page
31     /// from the owner API before returning. Resume-style pagination is expressed by
32     /// issuing a new request with `created_after` or `updated_after` set to the last
33     /// logical counter consumed by the caller.
34     fn query_nodes(&self, request: QueryNodesRequest) -> ClientResult<QueryNodesResponse>;
35 
36     fn put_metadata(&mut self, request: PutMetadataRequest) -> ClientResult<PutMetadataResponse>;
37 
38     fn get_metadata(&self, request: GetMetadataRequest) -> ClientResult<GetMetadataResponse>;
39 
40     fn delete_metadata(
41         &mut self,
42         request: DeleteMetadataRequest,
43     ) -> ClientResult<DeleteMetadataResponse>;
44 
45     fn prune_subtree(&mut self, request: PruneSubtreeRequest)
46         -> ClientResult<PruneSubtreeResponse>;
47 }
48 
49 #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
50 pub struct NodeMeta {
51     pub experiment_id: String,
52     pub node_id: NodeId,
53     pub parent_node_id: Option<NodeId>,
54     pub depth: u64,
55     pub snapshot_ref: SnapshotRef,
56     pub input_log_id: Option<InputLogId>,
57     pub status: NodeStatus,
58     pub progress_score: Score,
59     pub novelty_score: Novelty,
215 }
216 
217 #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
218 pub struct QueryNodesResponse {
219     pub nodes: Vec<NodeMeta>,
220 }
221 
222 #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
223 pub struct PutMetadataRequest {
224     pub key: MetadataKey,
225     pub value: Vec<u8>,
226     pub expected_generation: MetadataExpectation,
227 }
228 
229 #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
230 pub struct PutMetadataResponse {
231     pub generation: MetadataGeneration,
232 }
233 
234 #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
235 pub struct GetMetadataRequest {
236     pub key: MetadataKey,
237 }
238 
239 #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
240 pub struct GetMetadataResponse {
241     pub value: Vec<u8>,
242     pub generation: MetadataGeneration,
243 }
244 
245 #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
246 pub struct DeleteMetadataRequest {
247     pub key: MetadataKey,
248     pub expected_generation: MetadataExpectation,
249 }
250 
251 #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
252 pub struct DeleteMetadataResponse;
253 
254 #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
255 pub struct PruneSubtreeRequest {
256     pub experiment_id: String,
257     pub node_id: NodeId,
258     pub allow_root: bool,
259 }
260 
261 #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
262 pub struct PruneSubtreeResponse {
263     pub nodes_pruned: u64,
264 }
265 
266 #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
267 pub struct NodeAttrs(pub Vec<u8>);
268 
269 impl NodeAttrs {
270     pub const MAX_BYTES: usize = 16 * 1024 * 1024;
271 
272     pub fn new(bytes: Vec<u8>) -> ClientResult<Self> {
273         if bytes.len() > Self::MAX_BYTES {
274             return Err(ClientError::new(
275                 ClientErrorKind::InvalidRequest,
```

## crates/orch-clients/src/observatory.rs

```text
1 //! Transport-free observatory event boundary.
2 //!
3 //! Owner docs: observatory's event-envelope contract (API.md §6 lists the
4 //! orchestrator-side v1 event vocabulary and producer rules). The trait
5 //! models the wire: one envelope per emit, at-least-once, ordered per
6 //! producer. The *bounded ring, drop-oldest, never-blocks* semantics are
7 //! producer rules and live in the orchestrator's emitter (orch-server),
8 //! not here.
9 //!
10 //! Payload schemas are observatory's contract; on fakes the orchestrator
11 //! emits the v1 vocabulary with the documented field shapes as
12 //! serde-serialized maps ([`Payload`]), which also gives the deterministic
13 //! canonical bytes the seed-gate event hash is computed over.
14 
15 use std::collections::BTreeMap;
16 
17 use orch_core::types::FiniteF64;
18 use serde::{Deserialize, Serialize};
19 
20 use crate::ClientResult;
21 
22 /// One structured payload value. Floats are finite by construction so the
23 /// canonical encoding (and therefore the event-sequence hash) is total.
24 #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
25 pub enum PayloadValue {
26     Null,
27     Bool(bool),
28     U64(u64),
29     I64(i64),
30     F64(FiniteF64),
31     Text(String),
32     Bytes(Vec<u8>),
33     List(Vec<PayloadValue>),
34     Map(BTreeMap<String, PayloadValue>),
35 }
36 
37 /// Deterministically ordered event payload.
38 pub type Payload = BTreeMap<String, PayloadValue>;
39 
40 /// Observatory event envelope (observatory's envelope contract).
41 ///
42 /// `producer_id` is wall-clock-derived in production
43 /// (`orchestratord-<startup_unix>`) and `seq` restarts per session — both
44 /// nondeterministic run-to-run by design. The seed-gate determinism hash is
45 /// therefore defined over `(ts_logical, event_type, payload)` only.
46 #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
47 pub struct EventEnvelope {
48     pub run_id: String,
49     pub source_service: String,
50     pub producer_id: String,
51     pub seq: u64,
52     /// Logical timestamp: the orchestrator's commit counter, not wall time.
53     pub ts_logical: u64,
54     pub event_type: String,
55     pub payload: Payload,
56 }
57 
58 /// Sync observatory sink boundary, matching the style of the other four
59 /// service boundaries. Implementations acknowledge the highest contiguous
60 /// sequence they have durably accepted.
61 pub trait EventSink {
62     fn emit(&mut self, envelope: EventEnvelope) -> ClientResult<()>;
63 
64     /// Highest acknowledged producer sequence (0 = nothing acked). Resume
65     /// re-sends events from `acked_seq + 1`.
66     fn acked_seq(&self) -> ClientResult<u64>;
67 }
68 
69 #[cfg(test)]
70 mod tests {
71     use super::*;
72 
```

---

# Source checks for selection and refinement

- `crates/orch-core/src/mirror.rs:101` defines `SeenMap`. Its insert preserves the first node for a state hash. Prune-exhausted can insert a second node with an identical hash because prune precedes duplicate. An analyzer of the state-hash graph must quotient by hash, retain node IDs as provenance and preserve resulting self-loops.
- `crates/orch-sched/src/driver.rs:106` gives `JobResult.job_idx: u32`. Use it instead of the loop index for occurrence identity. `crates/orch-sched/src/pipeline.rs:204` returns in arrival order in fast mode. `experiment.rs:1130` replays WAL in dispatch sequence, so fresh replay classification can differ from original arrival-time classification. A persisted observation's validated endpoints should remain authoritative.
- `experiment.rs:1072–1094` treats simulated SIGKILL specially, but checkpoints after ordinary runtime errors. `experiment.rs:2343–2349` computes coverage from queue/dispatch state, which is not proof that each batch has committed. `experiment.rs:1360–1422` builds and dispatches intents. Any solution enumerating per-sequence keys from the checkpoint needs an explicit policy for missing keys and out-of-order completion.
- `experiment.rs:747–807` queries all nodes unfiltered and decodes `OrchNodeAttrsV1` to rebuild. `experiment.rs:2246–2295` writes child hash in node attrs. `crates/orch-driver/src/node_attrs.rs:132` exposes `decode_node_attrs`. These interfaces already give offline analysis nodes, hashes and tree edges from a quiesced store.
- `experiment.rs:248–254` distinguishes store `experiment_id`, event `run_id`, and per-process `producer_id`. Do not conflate them. `crates/orch-clients/src/observatory.rs:41` serializes both run and session identity. `crates/orch-server/tests/support/mod.rs:338` hashes a deterministic event projection. Stable logical observation identity cannot use session event seq.
- `crates/orch-fakes/src/snapshot_store.rs:356–393` supports generic metadata CAS including create-only, get and absence. Snapshot Store API §1.5 documents opaque keys up to 512 bytes and values up to 16 MiB. The fake stores metadata in memory for tests, and runner restarts reuse the same fake.
- The checked-out control-plane revision is `c0de539e708f19348e55e04d77459279bb3b72b5`. Its `crates/determinism-proto/proto/determinism/observatory/v1/events.proto:21–41` defines a string event type, payload version and opaque JSON bytes. A local producer payload does not require shared proto edits. Treat Observatory consumption/adoption as out of scope, with no claim of owner acceptance.
- Exploration Orchestrator ARCHITECTURE §4 and API §6 document the earlier commit rules and event catalog. The as-built docs convention visible in `docs/runtime-terminal-reasons.md` is an in-repo operational contract, with README as the workspace entry point.

---

# Loop detection

Status: Blocked

Planning only. Implementation has not occurred. Target branch `feat/loop-detection` at `6f5475345bbd845a1e1f2859fb6dbb2a3730bde5`.

## Application context

```json
{
  "application_context": {
    "has_active_users": false,
    "backward_compatibility_required": false,
    "feature_flags": "not-applicable",
    "confirmation_digest": "ae93eb8571d867fecd875da626dd2cbce0126a5424a0a28829dc855602796d1d",
    "confirmed_at": "2026-12-10T00:00:00-05:00"
  }
}
```

Matt supplied the calendar date. The timestamp uses midnight Eastern to represent that date. Ship directly on fresh runs, with no feature flag or legacy-format migration.

## Outcomes

This change adds durable exploration telemetry and an offline analysis library. The orchestrator records each matched duplicate occurrence with the source node, matched node and canonical state hash in storage and events. The analyzer combines stored parent-child rows and duplicate transitions, identifies cycles, observed attractor candidates and terminal strongly connected components, and reports member states. Forward tree edges and duplicate returns together explain cycles. The existing fake runner and storage exercise the whole path. The documentation amendment dates the commit and event contract changes.

The single-parent tree, scorer hash definition, selection and plateau decisions retain their existing behavior. Defer plateau integration, UI, M6 infrastructure and private trace analysis. Use the existing fake clients and clean-room materials.

## Evidence

`orch-core::commit` already returns `ChildCommit::duplicate_route`. The server's live commit and replay paths each apply duplicate bookkeeping and emit `node-pruned`. A duplicate flag can lack a route. The emitter is lossy, and checkpointing can remove replay intents. The stored node rows already carry parent edges and canonical hashes in their attrs. See the [evidence brief](research/brief.md) and [source checks](research/verified-addenda.md).

## Design and panel

Use an orchestrator-owned, per-batch transition ledger over existing store metadata. Stable occurrence keys preserve repeated edges and make replay idempotent. Project the records to a dedicated event, then combine the durable duplicate observations with stored parent links and state hashes for offline SCC analysis. This design limits writes to the relevant batch, reuses node rows, and avoids putting graph history in every checkpoint. The [decision record](research/decision.md) compares proposals and records adopted ideas.

Opus, Sol and Grok completed the [proposal round](research/proposals/pass-1/transport.json), [refinement](research/refinement/pass-1/transport.json), and [focused follow-up](research/refinement/pass-2/transport.json). The final reviewed packet SHA-256 is `01ca21c7e1ec651217c26ddbce2cb2416f2bffa7897766fad99aebefdae344e7`. The final text incorporates the [recorded dispositions](research/refinement/dispositions.md), including retaining ordinary checkpoint behavior, appending new replay observations after a seal, and resolving an earlier unmatched verdict only after an actual matched replay. Two additional independent reviews by [Fable](research/plan-reviews/fable.md) and [Astra](research/plan-reviews/astra.md) were verified against source. See the [30 dispositions](research/plan-reviews/dispositions.md). This revision is pending focused panel confirmation of its material event, format, and recovery clarifications. Incomplete batch coverage and unmatched duplicate observations qualify report closure. Canonical hashes ignore volatile fields, and the graph omits unexplored inputs. A terminal SCC is evidence about recorded states and transitions.

The local typed store boundary already carries opaque metadata and the event envelope already supports string event names and payload bytes. There are no planned changes to `determinism-proto`, external file requests, or shared contract pins. If implementation finds an actual shared schema dependency, stop the affected work and ask the control-plane contract owner for an accepted request and usable pin through the documented cross-repository workflow.

Planning verification covered the document links, application-context digest, workspace package metadata, and a plan-only Git change inventory. The implementation and runtime gates in the handoff remain to be run.

## Work packages

1. [Capture transitions](01-transition-capture.md) defines recording and retention.
2. [Analyze the stored state-hash graph](02-offline-analysis.md) defines report semantics and validation.
3. [Amend the documentation](03-documentation.md) defines the dated contract update.
4. [Execution handoff](04-execution-handoff.md) gives the integration gates and follow-up.

---

# 01 Capture durable duplicate transitions

Instrument exact `Discard(Duplicate)` in `ExperimentRunner::commit_completed` and the existing prune-first duplicate branch in `commit_replayed` in `crates/orch-server/src/experiment.rs`. Use `ChildCommit::duplicate_route` live and `SeenMap::get` on replay. Keep the legacy prune-drop fallback, visits, pruning, tree, scorer archive, goal and plateau decisions. Use `JobResult.job_idx`, never loop position.

## Storage and validation

Add private `orch_server::transition_log`. Add local `MetadataKey::transition_batch` and `MetadataKey::transition_format` in `crates/orch-clients/src/snapshot_store.rs` for `orch/transitions/v1/{experiment_id}/{batch_seq:020}` and `orch/transitions/v1/{experiment_id}/format`. Retain both through WAL truncation. Use these proposed postcard types and a shared crate-private decoder.

| Type | Fields |
| --- | --- |
| `TransitionFormatV1` | `version: u8`, `experiment_id: String` |
| `TransitionBatchV1` | `version: u8`, `experiment_id: String`, `batch_seq: u64`, `parent: NodeId`, `observations: BTreeMap<u32, DuplicateObservation>`, `sealed: bool` |
| `DuplicateObservation` | `state_hash: StateHash`, `matched: Option<NodeId>`, `saw_unresolved: bool`. Batch and map key supply parent and occurrence identity. |

Set `TRANSITION_FORMAT_VERSION = 1`. Validate raw length before decoding, reject noncanonical round trips including trailing bytes and duplicate map keys, validate expected experiment and sequence, at most 256 entries, every index in `0..256`, and `matched.is_none() => saw_unresolved`. The parent is stored once and compared against the active batch when merging. The offline reader checks it even for an empty seal. Test wrong version, cross-experiment/sequence swaps, malformed bytes, index 256, invalid unresolved state and a 256-entry canonical round trip beside the private decoder without exposing the storage wire layout.

Use local transition limits of 512 UTF-8 bytes per full key and 16 MiB per value, from Snapshot Store API §1.5. The generic DTO and fake do not enforce those limits. The longest key allows a 471-byte experiment ID. Check both keys at the start of `start_with_metrics`, before the first I/O, and reject a longer ID as `InvalidRequest` with `transition-log-write-failed: experiment ID exceeds 471 UTF-8 bytes`. This is a storage boundary check outside the config rejection catalog. Test 512/513-byte generated keys including multibyte IDs. With fixed-width hashes, u64 IDs, at most 256 jobs, a 512-byte experiment field and postcard overhead, budget 1 KiB plus 128 bytes per observation. Assert the largest valid encoded value fits. Keep the raw 16 MiB guard on reads and writes. The existing synth response validator enforces exact `k`, and config bounds `k` to 256.

Use one fresh marker write after root creation and before the initial checkpoint. An identical marker counts as success on a fresh retry. A marker error is a reason-prefixed `start` error before checkpoint with no `RunOutcome`. Resume with a checkpoint skips marker creation. A markerless store cannot be analyzed. Test a crash at existing `BeforeCheckpointArchive` during initial checkpoint and restart over the same fakes, verifying identical marker reuse.

## Capture, CAS and event order

In `score_batch`, validate response count and each ordered `ScoreResult.node_ref` against request `states` before updating `scorer_archive_seq` or returning results. Use `DataLoss` for malformed responses and the existing generic runtime reason. Test short and reordered responses for two scorable jobs and assert no batch mutation, event or seal on both paths. On replay an abandoned or captureless slot retains its prior observation without hash reverification.

Load the batch record once at the start of capture or replay; keep the last acknowledged record and generation local to that commit. Verify recorded parent and every present scorable slot's hash before replay adoption or other per-job decisions. Record an observation before its legacy visit update and duplicate prune event, after any matched node row exists. Validate identity before persistence even when runtime replay takes a different branch. Keep one put per changed observation plus one changed seal, with a fresh get on conflict/uncertainty.

| Incoming compared with stored observation | Merge |
| --- | --- |
| Unseen job | Insert it, including into a sealed batch. A replay can classify a former regression as duplicate. |
| Same hash and unresolved | Set `saw_unresolved`; keep any matched node. |
| Same hash and matched, previously unresolved | Set first matched node and retain the diagnostic bit. |
| Same hash and matched, existing match | Retain first verified matched node. |
| Different parent or hash for the occurrence | Return semantic `DataLoss` immediately. |
| No change or seal already set | Succeed without put. Sealing preserves all observations and never clears the seal. |

Use one bounded read–merge–CAS protocol for marker, observations and seals. Create-only on absence, otherwise use the last acknowledged generation. On `FailedPrecondition` or `AlreadyExists`, recheck the existing checkpoint owner and reread. A transition-key mismatch alone is not ownership loss. Retry transient RPC errors with `RetryPolicy.retry_max` and `backoff(attempt)`, sharing one initial attempt plus the retry budget across conflict/read/put failures. Reread and merge before any retry put. After the last ambiguous put, do one confirming get and succeed only when its contents prove the requested merge already holds; never put again after that read. A confirmed read also supplies the cached generation. Do not wrap the merge or CAS in blind `retry_rpc`. Semantic decode/identity conflicts and invalid input exit outside the retry loop.

Seal immediately after `replay_commits` and before incrementing `expansions` on both paths. A seal says an incarnation completed duplicate capture. Later rebin can fail with a sealed record and a failed checkpoint. Preserve ordinary error checkpointing, WAL cutoff and simulated crash behavior. On runtime transition errors retain the terminal RPC kind, use `DataLoss` for semantic conflicts and corrupt values, and prefix with `REASON_TRANSITION_LOG_WRITE_FAILED = "transition-log-write-failed"`. In `orch-core/src/runtime_reasons.rs` add the constant and a Failed catalog entry plus prefix immediately before runtime-error. Re-export it alongside existing reasons from `experiment.rs`. In the same package add the corresponding table row and ordered FAILED bullet in `docs/runtime-terminal-reasons.md`. Ownership loss keeps its existing reason and checkpoint suppression.

Add proposed `duplicate_transition_payload` in `events.rs`. Event type `duplicate-transition`; payload has text `experiment_id`, decimal-text `parent_node_id` and optional `matched_node_id`, 64 lowercase hex digits in text `state_hash`, and unsigned `batch_seq` and `job_idx`. Durable identity is `(experiment_id, batch_seq, job_idx)`. Envelope run and producer IDs remain attribution. Merge the diagnostic bit and first verified endpoint regardless of projection delivery order. Test distinct experiments sharing a run ID and the same experiment replayed with new run/producer IDs.

| When | New events, all at the current `self.expansions` |
| --- | --- |
| Live newly persisted observation | One projection before legacy `node-pruned`, after its existing required visit write if any. |
| Replay loaded record | After owner and score/identity validation, before per-job writes, ascending job index. Emit unresolved first if stored diagnostic bit is set, then resolved if a match exists. |
| Replay per-job merge | Emit only newly added projections after confirmed persistence and before the legacy prune event. Identical repeats add zero events, unresolved-to-matched adds one resolved event, newly seen unresolved for a previously resolved key adds one unresolved event. |
| Ambiguous put without confirmation | No projection derived from the unconfirmed write. Subsequent analysis reads the bytes actually stored. |

## Fixture and failure gates

Add `crates/orch-server/tests/loop_detection.rs`. Keep integration tests on the public `load_graph` result and captured envelopes; keep exact wire/merge and synthetic corrupt-metadata tests next to the private codec. Reuse `FakeWorld`, `SharedSink` and the in-memory store. Add a test-local `SnapshotStoreClient` wrapper around `InMemorySnapshotStore` inside `SyncAdapter` to inherit `AsyncStore` and `SyncStoreAccess`. Forward create/update/get node, children/path/query, put/get/delete metadata and prune subtree. Script exact key/operation and call count using shared state, delegating unaffected operations. Cover fail-before-apply, apply then return `Unavailable`, and failed confirm reads. For runtime pre-apply exhaustion require failed outcome and missing/unsealed capture. For ambiguous exhaustion accept stored seal/observation if it actually landed, with failed outcome and no unconfirmed event. Separately use the existing checkpoint CAS ownership-loss fixture/gate. Inject a before-seal store error and force a post-seal rebin failure via a scripted scorer rejecting only L4 feature-map reload. Verify capture status and the actual failed checkpoint outcome.

For deterministic outcomes, wrap the existing fake scorer through `SyncAdapter` with a test-local `StateScorerClient` delegator that scripts score results by `node_ref` for selected slots and delegates archive/bring-up calls. Use chosen 32-byte synthetic hashes, progress and cells. Set `k=2` for crash and malformed-response fixtures, recompute effective config hash after fixture changes. Assert the actual script/branches were exercised. Use these minimum cases.

| Case | Independent expectation |
| --- | --- |
| Self | Root hash A, score child A as duplicate. Stored target is root. |
| Ancestor | Keep B from A, then score A from B. Exact SCC is A/B with both stored node IDs. |
| Cross-branch | Keep B and C from root, then score C from B. Duplicate edge is B→C and does not create a cycle alone. |
| Unresolved sibling and prune-drop | Set prune action Drop and prune the first sibling H. Second H is not scorer-duplicate but becomes a live sibling duplicate with no route. First contributes no typed duplicate, second contributes one unresolved projection. |
| Partial crash | Two scorable jobs, slot 0 a matched duplicate. Crash at existing `MidBatchCommit` before slot 1. Inspect persisted observation and no seal; resume and verify no second logical key. |
| Sealed crash | Crash at existing `AfterCommitBeforeCheckpoint` after a fixture batch with a duplicate. Assert hook and stored seal before resuming. Verify retained occurrence through checkpoint/WAL deletion. |

For fast reclassification use `max_inflight_batches=2`, disable both periodic checkpoint triggers and goal stops (`OnGoal::Continue`, no synthetic goals), first prepare distinct stored parents P and Q, then gate fake worker completion so dispatch order and commit order differ. Assert completion order from events. Crash after both commits and assert both WAL keys and the old checkpoint bound before resume. Test each row pair below with the stated live order; make H use a known cell and scores that force the regression under Q and allow retention under P.

| Dispatch seq / parent | Live commit order and verdict | WAL/ledger before restart | Replay expectation |
| --- | --- | --- | --- |
| n / P | Second, keep H | WAL present, sealed | Adopt H |
| n+1 / Q | First, discard H as regression | WAL present, empty sealed | Now duplicate H, append one matched observation and emit one resolved projection |

Separately verify an existing unresolved slot gains its first matched projection when replay produces a verified match, and an existing matched slot retains its prior endpoint. Independently arrange a deleted WAL key with a sealed record and a missing transition key below the bound followed by a sealed record. The reader flags only the missing transition key. Exercise an ordinary failure after persisting an observation and verify the final checkpoint and retained unsealed record. On an uninterrupted single-inflight normal run, all keys below the checkpoint bound are sealed, and count equals expansions and bound. Use a dedicated no-duplicate batch to prove an empty seal irrespective of its sequence.

Existing crash hooks preserve `CrashPoint::ALL` and the no-hole assertion. Metadata calls can shift operation-keyed fault draws and charged latency. Run the existing soak with defaults and diagnose any shift before changing a test expectation. Historical evidence and evidence scripts stay outside this change.

```sh
cargo test -p orch-core --test runtime_reasons
cargo test -p orch-server --lib transition_log
cargo test -p orch-server --test loop_detection --test fast_replay --test chaos_resume --test cas_ownership_loss --test m5_soak
```

---

# 02 Analyze the stored state-hash graph

Add public `orch_server::loop_analysis` in `crates/orch-server/src/loop_analysis.rs` and export it from `lib.rs`. No new crate, binary or dependency. Proposed entry points are `load_graph<S: SnapshotStoreClient>(store: &S, experiment_id: &str, config_hash: &[u8; 32], end_batch_exclusive: Option<u64>) -> Result<GraphInput, LoopAnalysisError>` and pure `analyze(input: &GraphInput) -> LoopReport`. The caller quiesces writes. The existing store interface offers no snapshot transaction.

## Public report sketch

Use named public fields with `Debug, Clone, PartialEq, Eq` for input/report value types. The loader constructs the validated inputs, and pure test fixtures can construct them directly. Reporting means returning these deterministic structures. The docs example uses debug output with assertions. No custom renderer is required.

| Type | Fields and meaning |
| --- | --- |
| `GraphInput` | `nodes: Vec<GraphNode>`, `observations: Vec<GraphObservation>`, `coverage: ScanCoverage`. Each graph node has node ID, optional parent ID, canonical hash, status and expand count; its parent supplies the tree edge. |
| `GraphObservation` | Batch seq, job index, parent ID, optional matched ID, canonical child hash, ever-unresolved bit. Exposes validated graph data without exposing wire layout. |
| `ScanCoverage` | Checkpoint status, checkpoint exclusive bound, selected exclusive bound, ordered missing and unsealed seqs, sealed batch count, node row count, and unknown-tail indicator. |
| `LoopReport` | `vertices` (state hashes and sorted node summaries), `cyclic_sccs`, `terminal_sccs`, `attractor_candidates`, `unresolved_diagnostics`, `counts` and `coverage`. |
| `Component` | Sorted member hashes, optional closed witness, `has_unresolved_outgoing`, `coverage_incomplete`. Vertex entries map members back to their realizing node IDs, status and expand counts. |
| `ObservationCounts` | Unique job keys, resolved keys, currently unresolved keys, ever-unresolved keys, and distinct traversal arcs (tree and duplicates combined). |

## Load and validate

Fetch the marker and checkpoint. Use `orch_checkpoint::decode_checkpoint` with the provided experiment ID and effective config hash. Default to `0..checkpoint.batch_seq`; accept a larger explicit bound for a known tail and reject a smaller one. Scan every key inside the bound. Missing or unsealed keys do not hide later records. Decode all observations within an unsealed batch. Records past the bound are outside this report. Query all current stored nodes by experiment, including root and Pruned rows, and decode `OrchNodeAttrsV1.synth.state_hash`. The root uses the same attrs envelope. The scan includes all current node rows and a bounded duplicate prefix, with unknown coverage beyond its bound. Normal termination checkpoints and drains live work, while replay-phase Stop can pop an intent before control handling and leave a gap. Preserve that behavior. Report its missing/unsealed capture if in range, otherwise it falls in the unknown tail.

| Condition | Outcome |
| --- | --- |
| Marker absent or version unsupported | `UnsupportedStore`. No legacy analysis or backfill. |
| Checkpoint absent | `MissingCheckpoint`. |
| Explicit bound below checkpoint bound | `BoundBelowCheckpoint`. |
| Read RPC fails other than expected key absence | `Read`. No offline retries. |
| Missing key inside transition scan | Continue and list it as missing. Present unsealed record is listed separately. |
| Invalid bytes, malformed node tree, duplicate node IDs or mismatched embedded seq/job key | `Malformed`. |
| Wrong experiment in marker, batch, checkpoint or node response | `Scope`. Config/decode mismatch is `Malformed`. |
| Absent parent or matched endpoint | `DanglingEndpoint`, including batch parent on empty/unresolved batches. |
| Matched row hash differs from the recorded child hash | `HashMismatch`. |

Validate the node-ID tree before hash normalization. Require exactly one `NodeId::ROOT` at depth zero with no parent. Every other row must point to an existing parent with checked depth plus one equal to its own depth. This rules out disconnected parent cycles and extra roots. The pure SCC traversal can process disconnected normalized fixtures.

## Normalize and report

Use the canonical state hash as the vertex. Keep all node IDs at their vertex. Add parent-child arcs and resolved duplicate arcs. A hash-alias tree edge can become a self-edge. Unresolved verdicts supply diagnostics without an invented endpoint. An eventual match still retains the earlier unresolved diagnostic.

Deduplicate arcs for traversal only. Count job keys independently of arcs. One unresolved-then-resolved key gives counts `1, 1, 0, 1` in the named job-count order, and one duplicate observation. A second resolved key on the same arc gives two duplicate observations and one traversal arc when there are no other arcs. Use an iterative SCC algorithm and sort components and vertices by canonical hash. List cycles (multi-member SCC or singleton with self-edge), every terminal SCC (no edge to another component), and terminal cyclic SCCs as observed attractor candidates. Include acyclic terminal singletons only in terminal results. Flag components with currently unresolved outgoing observations and qualify closure for scan gaps/unsealed records. All closure is relative to the recorded graph. Sampled inputs, stop budgets, pruned transitions and canonical hash aliasing can hide workload exits.

Return one closed directed witness per cyclic SCC. Start at its minimum hash. In sorted adjacency choose the first internal successor, then a deterministic BFS path back to the start. For each hop reference one original evidence item, preferring the lexicographically smallest tree `(parent NodeId, child NodeId)` and otherwise the smallest duplicate `(batch_seq,job_idx)`. Verify both the closed walk and edge provenance. No elementary cycle enumeration.

## Verification

Put separately named pure tests in the module's `#[cfg(test)] mod tests`: chain, self-loop, cyclic SCC with exit, terminal multi-state cycle, isolated singleton, disconnected components, aliases, repeated arcs, unresolved-to-resolved counters, fixed-seed permutation (same report and witnesses), and an iterative 100,000-vertex chain. Add store-validation fixtures for disconnected parent cycle, second root, empty seal with nonexistent parent, corrupt bytes, wrong experiment, missing checkpoint and pre-feature marker absence. Add a post-checkpoint tail case that includes the return only with an explicit larger bound.

In `loop_detection.rs` assert the exact hand-specified self, ancestor and cross-branch fixture outcomes in [capture](01-transition-capture.md). For the small ancestor fixture validate against the known A→B/B→A edges and expected A/B membership, independent of the analyzer. Compare event payload with the loader's validated observation and verify before/after replay projections and counters.

```sh
cargo test -p orch-server --lib loop_analysis
cargo test -p orch-server --test loop_detection -- --nocapture
```

---

# 03 Documentation amendment

After the storage and report contracts stabilize, add a Dec 10, 2026 amendment in the orchestrator-owned documentation in this checkout. Add `docs/loop-detection.md` (new) and link it from the Validation section in `README.md`. The checkout has as-built implementation notes under `.agents/plans/` and `.agents/requests/`, with no `.agents/docs/` directory. Use Exploration Orchestrator ARCHITECTURE §4 and API §6 as reference names. The dated in-repo file is the as-built amendment for those sections. Package 1 owns the reason-catalog update and its doc-sync test.

- Commit rules. Preserve prune precedence, duplicate discard, visit and mirror bookkeeping, and single-parent tree storage. Describe the additional duplicate transition, its occurrence key and unresolved-route behavior, including resolution by an actual matched duplicate during replay. Explain which transitions are represented and which outcomes produce no edge.
- Events and storage. List the event name, exact field names, payload types and durable experiment identity plus envelope attribution. Explain replay and event deduplication, and how to get an offline graph from the fake store. State that the emitter is bounded and may drop events, and that legacy node events do not carry every state hash. The store is the analysis input.
- Report contract. Define cycle, terminal SCC and observed attractor. Explain seal meaning, scan coverage, unresolved counters and witness provenance. Include a minimal fake-backed example and the exact test invocation. Explain why unobserved transitions, budget limits, prune policy and hash aliasing limit conclusions about the workload. The canonical hash ignores volatile fields and can merge states that differ in gameplay.
- Rollout. Use fresh runs. Record the lack of an old-format migration and the unchanged shared proto dependency. Defer plateau integration, Observatory UI, M6 infrastructure and private trace analysis. Use public or synthetic examples without ROM identity, RAM offsets or private paths.

Use sections Commit Rules, Events and Storage, Report Contract, and Rollout. Document and run `cargo test -p orch-server --test loop_detection -- --nocapture`. Check the field table against exact payload-key assertions for both projections in the integration test and check coverage/count examples against its expected report. No new Markdown parser or docs-sync test is needed. Where the roadmap's earlier statements differ, the dated amendment describes the as-built behavior.

---

# 04 Execution handoff

Use `feat/loop-detection`. Check the [overview](00-overview.md) status before implementation. In the implementation session, run `bn prime` and locate or create the governing issue through `bn` following that session’s authorization and the repository workflow. Recheck `bn list` before creating a governing issue. If none exists, use `bn create "Capture duplicate transitions and analyze loops"` and claim the returned issue. Run `test -d ../control-plane/crates/determinism-proto && cargo metadata --format-version 1 >/dev/null` before editing source.

| Order | Package | Verification |
| --- | --- | --- |
| 1 | [Capture transitions](01-transition-capture.md) | Verify the typed storage/event contract and live/replay behavior using the existing server fakes. |
| 2 | [Analyze a run](02-offline-analysis.md) | Verify report semantics on fixtures and a graph produced by the fake runner. Analysis fixtures can proceed alongside package 1 once the read contract is fixed. |
| 3 | [Document the amendment](03-documentation.md) | Confirm the dated amendment matches the implemented event payload, storage coverage, and report. |

Run the integration gates from the repository root with the sibling control-plane checkout in place.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test -p orch-core core_validation
cargo test --workspace --all-features
cargo test -p orch-server --test seed_gate
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
git diff --check
```

CI runs seed and full-workspace gates on x86_64 and aarch64. The Tier-2 smoke uses its old reduced lattice. New capture-phase crash coverage comes from the targeted fake fixture with the existing hooks and the unchanged in-process lattice.

## Baseline parity

Create proposed test-only `crates/orch-server/tests/loop_parity.rs` using only pre-existing runner, attrs, and fake APIs so the identical file runs on the pinned base. Model its paused-clock harness on `seed_gate.rs`, with `GridWorld::three_room()`, `runner_config(0x5EED)` and the same sink. Print stable ordered legacy event tuples `(ts_logical,event_type,payload)` with only `duplicate-transition` removed, and stable ordered node tuples `(id,parent,hash,status,visit_count,expand_count,score,cell)`. Print tagged lines `PARITY_NODE` and `PARITY_EVENT` and a separate `PARITY_NEW_EVENTS` count. Legacy stall and escalation events are part of the compared stream. Keep `plateau_ladder` passing. A dedicated scripted loop fixture separately guarantees at least one new event before filtering.

Create a scratch worktree under the same workspace parent layout as the repo so the relative control-plane dependency resolves. Copy only the test harness to that checkout. Run these commands during implementation, substituting the chosen sibling checkout path in `baseline_dir`.

```sh
baseline_dir=../exploration-orchestrator-loop-baseline
parity_logs=$(mktemp -d)
git worktree add --detach "$baseline_dir" 6f5475345bbd845a1e1f2859fb6dbb2a3730bde5
cp -f crates/orch-server/tests/loop_parity.rs "$baseline_dir/crates/orch-server/tests/loop_parity.rs"
cargo test --manifest-path "$baseline_dir/Cargo.toml" -p orch-server --test loop_parity -- --nocapture > "$parity_logs/loop-parity-base.log"
cargo test -p orch-server --test loop_parity -- --nocapture > "$parity_logs/loop-parity-branch.log"
rg '^PARITY_(NODE|EVENT) ' "$parity_logs/loop-parity-base.log" > "$parity_logs/loop-parity-base.txt"
rg '^PARITY_(NODE|EVENT) ' "$parity_logs/loop-parity-branch.log" > "$parity_logs/loop-parity-branch.txt"
diff -u "$parity_logs/loop-parity-base.txt" "$parity_logs/loop-parity-branch.txt"
cargo test -p orch-server --test plateau_ladder
```

Require nonempty transcripts and equality. Use the historical seed-gate evidence for context only. Record new gate output in the PR evidence and clean up the scratch checkout following verification.

Done means the fake-backed runner records a recoverable occurrence for each matched duplicate in scope and emits its documented transition event, the offline reader reports the expected state membership and closure, and all integration gates pass. Review `git diff origin/main...HEAD` in full before publication, including fixtures, for ROM identity, RAM offsets, private paths and secrets. Use synthetic hashes and IDs. In the implementation session, commit the verified changes on the feature branch, confirm a clean worktree and a nonempty base-to-HEAD diff, then invoke `$review-gauntlet`. If the skill is unavailable, preserve the verified commit and report the missing review gate to Matt. After both gauntlet checkpoints pass, open the PR for Matt. Link the fake-backed evidence and follow the repo's issue and session close instructions in that session.

Track plateau integration as the next separate change. Observatory UI, M6 infrastructure and private trace analysis remain deferred.

crates/orch-server/src/experiment.rs
2309     async fn score_batch(
2310         &mut self,
2311         client_batch_id: String,
2312         states: Vec<StateInput>,
2313     ) -> ClientResult<Vec<ScoreResult>> {
2314         let scorer = self.scorer.clone();
2315         let request = ScoreBatchRequest {
2316             experiment_id: self.cfg.experiment_id.clone(),
2317             states,
2318             archive_update: ArchiveUpdateMode::ScoreOnly,
2319             client_batch_id,
2320             return_decoded: !self.cfg.config.decoded_features.is_empty(),
2321         };
2322         let response = retry_rpc(&self.retry, || scorer.score_batch(request.clone())).await?;
2323         self.scorer_archive_seq = response.archive_seq;
2324         Ok(response.results)
2325     }

crates/orch-server/src/service.rs
249         let run_id = if request.run_id.is_empty() {
250             request.experiment_id.clone()
251         } else {
252             request.run_id.clone()
253         };
254         let window_n = effective.plateau.window_n;
255         let runner_config = RunnerConfig {
256             experiment_id: request.experiment_id.clone(),
257             run_id,
258             producer_id: self.producer_id.clone(),
259             config_hash: config_hash(&effective),
260             config: effective,
261         };

crates/orch-sched/src/retry.rs
110 /// Same exponential backoff for non-job RPCs (synth/store/scorer). The
111 /// closure re-issues the identical request each attempt; idempotency comes
112 /// from the callee's contract (batch-id dedup, idempotent CreateNode).
113 /// CAS'd PutMetadata is NOT generation-re-read between attempts — safe on
114 /// the fakes, an M6 adapter concern against a real store.
115 pub async fn retry_rpc<T, F, Fut>(policy: &RetryPolicy, mut call: F) -> ClientResult<T>
116 where
117     F: FnMut() -> Fut,
118     Fut: Future<Output = ClientResult<T>>,
119 {
120     let mut attempt: u32 = 0;
121     loop {
122         match call().await {
123             Ok(value) => return Ok(value),
124             Err(error) if !is_retryable(&error) => return Err(error),
125             Err(error) if attempt >= policy.retry_max => return Err(error),
126             Err(_) => {
127                 tokio::time::sleep(policy.backoff(attempt)).await;
128                 attempt += 1;
129             }
130         }
131     }
132 }

crates/orch-fakes/src/snapshot_store.rs
356     fn put_metadata(&mut self, request: PutMetadataRequest) -> ClientResult<PutMetadataResponse> {
357         self.decide_fault("put_metadata", request_identity(&request), 0)?;
358         let current_generation = self
359             .metadata
360             .get(&request.key)
361             .map(|entry| entry.generation);
362         check_metadata_expectation(current_generation, request.expected_generation, true)?;
363 
364         let generation = MetadataGeneration::new(
365             current_generation
366                 .map_or(Some(1), |generation| generation.get().checked_add(1))
367                 .ok_or_else(|| {
368                     ClientError::new(ClientErrorKind::Internal, "metadata generation overflow")
369                 })?,
370         );
371         self.metadata.insert(
372             request.key,
373             MetadataEntry {
374                 value: request.value,
375                 generation,
376             },
377         );
378         Ok(PutMetadataResponse { generation })
379     }
380 
381     fn get_metadata(&self, request: GetMetadataRequest) -> ClientResult<GetMetadataResponse> {
382         self.decide_fault("get_metadata", request_identity(&request), 0)?;
383         let entry = self
384             .metadata
385             .get(&request.key)
386             .ok_or_else(|| ClientError::new(ClientErrorKind::NotFound, "metadata not found"))?;
387         Ok(GetMetadataResponse {
388             value: entry.value.clone(),
389             generation: entry.generation,
390         })
391     }

crates/orch-fakes/src/snapshot_store.rs
587 fn check_metadata_expectation(
588     current: Option<MetadataGeneration>,
589     expected: MetadataExpectation,
590     allow_create_only: bool,
591 ) -> ClientResult<()> {
592     match expected {
593         MetadataExpectation::Unconditional => Ok(()),
594         MetadataExpectation::CreateOnly if allow_create_only && current.is_none() => Ok(()),
595         MetadataExpectation::CreateOnly if allow_create_only => Err(metadata_generation_conflict()),
596         MetadataExpectation::CreateOnly => Err(ClientError::new(
597             ClientErrorKind::FailedPrecondition,
598             "create-only expectation is invalid for delete",
599         )),
600         MetadataExpectation::Generation(expected) if current == Some(expected) => Ok(()),
601         MetadataExpectation::Generation(_) => Err(metadata_generation_conflict()),
602     }
603 }
604 
605 fn metadata_generation_conflict() -> ClientError {
606     ClientError::new(
607         ClientErrorKind::FailedPrecondition,
608         "metadata generation conflict",
609     )
610 }

crates/orch-server/tests/chaos_resume.rs
151 async fn crash_lattice_resumes_bit_identically_at_every_point() {
152     let seeds = chaos_seeds();
153     let mut references = std::collections::BTreeMap::new();
154     for &seed in &seeds {
155         references.insert(seed, uninterrupted_run(seed).await);
156     }
157 
158     let mut total_crashes = 0u32;
159     for point in CrashPoint::ALL {
160         for &seed in &seeds {
161             let (reference_hash, reference_outcome) = &references[&seed];
162             let (hash, outcome, crashes) = chaos_run(seed, point).await;
163             assert!(
164                 crashes > 0,
165                 "crash point {point:?} was never reached for seed {seed:#x} — lattice hole"
166             );
167             total_crashes += crashes;
168             assert_eq!(
169                 &hash, reference_hash,
170                 "det-mode final tree diverged after crashes at {point:?} seed {seed:#x}"
171             );
172             assert_eq!(outcome.nodes, reference_outcome.nodes);
173             assert_eq!(outcome.goal_nodes, reference_outcome.goal_nodes);
174         }
175     }
176     assert!(total_crashes >= CrashPoint::ALL.len() as u32 * seeds.len() as u32);

crates/orch-server/src/experiment.rs
1870             if index > 0 && index == scorable.len() / 2 {
1871                 self.crash_check(CrashPoint::MidBatchCommit)?;
1872             }
1873             let capture = job.capture.as_ref().expect("scorable");
1874             let hash = result.state_hash;
