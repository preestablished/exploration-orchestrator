Improve this selected implementation design while preserving the user's outcome and constraints. Trace it as a coding agent would. Identify concrete corrections to ownership, interfaces, sequencing, compatibility, error/recovery, observability, or verification. Prefer a smaller coherent correction. Propose another architecture only if evidence shows this one cannot satisfy a hard constraint. Do not implement, use tools, delegate, invoke skills, or edit files. All evidence is in this packet; identify gaps instead of inventing facts.

Map every explicit requirement to a plan location and acceptance criterion; flag missing coverage. Return findings with priority (blocking/improvement), plan location, supporting source evidence or evidence gap, implementing-agent failure mode, and proposed correction. Omit style-only preferences. If no material findings exist, say No material findings after the coverage map.

The selected storage design uses per-batch generic metadata because a decision journal changes commit ownership and a cumulative checkpoint grows and rewrites history. Stored node rows already supply tree edges and hashes, so the offline library reads stored graphs only. Validate this rationale and confirm any shared dependency claims against the embedded evidence.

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

Incomplete batch coverage and unmatched duplicate observations qualify report closure. Canonical hashes ignore volatile fields, and the graph omits unexplored inputs. A terminal SCC is evidence about recorded states and transitions.

The local typed store boundary already carries opaque metadata and the event envelope already supports string event names and payload bytes. There are no planned changes to `determinism-proto`, external file requests, or shared contract pins. If implementation finds an actual shared schema dependency, stop the affected work and ask the control-plane contract owner for an accepted request and usable pin through the documented cross-repository workflow.

## Work packages

1. [Capture transitions](01-transition-capture.md) defines recording and retention.
2. [Analyze the stored state-hash graph](02-offline-analysis.md) defines report semantics and validation.
3. [Amend the documentation](03-documentation.md) defines the dated contract update.
4. [Execution handoff](04-execution-handoff.md) gives the integration gates and follow-up.

---

# 01 Capture durable duplicate transitions

Capture commit rule 1 outcomes on both server paths. Use `ChildCommit::duplicate_route` in `ExperimentRunner::commit_completed` and the route from `SeenMap` in `commit_replayed`. Filter the live path on the exact `CommitDisposition::Discard(DiscardReason::Duplicate)`. The legacy reason fallback also catches prune-drop. Preserve its existing counters and telemetry, including its attribution, separately from the new typed transition. Preserve prune precedence, duplicate visits, scorer updates, regression, goals, tree structure, selection and plateau observations.

## Owned storage and event formats

Add `crates/orch-server/src/transition_log.rs` (new) and register the module in `crates/orch-server/src/lib.rs`. Use existing `orch-clients` metadata operations, postcard and retry facilities. Add `MetadataKey::transition_batch` (proposed) in `crates/orch-clients/src/snapshot_store.rs`, with key `orch/transitions/v1/{experiment_id}/{batch_seq:020}`. Add a format marker at `orch/transitions/v1/{experiment_id}/format` (proposed) on fresh initialization before the initial checkpoint. Keep the marker and batch records through WAL truncation and resume.

- Proposed `DuplicateObservation` fields are `batch_seq: u64`, `job_idx: u32`, `parent: NodeId`, `matched: Option<NodeId>`, and `state_hash: StateHash`. A missing route preserves a duplicate verdict for diagnostics and contributes no graph edge. Never synthesize a node or fail a valid run on an absent match.
- Proposed `TransitionBatchV1` fields are schema version, batch sequence, parent, observations keyed by job index, and a sealed flag. Use a deterministic encoding, check key/value identity on read, and reject unsupported versions. Include an empty sealed record for a completed batch without duplicates. Decode and enforce the 16 MiB metadata value limit before issuing writes. Per-value growth is bounded by job count.
- In `crates/orch-server/src/events.rs`, add `duplicate_transition_payload` (proposed) for `duplicate-transition`. Include `parent_node_id` and `matched_node_id` as decimal text, `state_hash` as 64 lowercase hex digits, and `batch_seq` plus `job_idx` as unsigned integers. Omit `matched_node_id` for an unresolved observation. The envelope supplies run identity. Preserve the legacy event and its payload. A consumer identifies a logical event by run and occurrence key. Event delivery is best effort through the existing bounded emitter.

## Write and replay order

1. Within the existing owner-checked per-child path, persist the observation once the parent and any matched endpoint exist in the store, before the legacy duplicate visit write and before the new event. Use `done.seq` and `job.job_idx`. Do not key by edge or arrival position. A store-committed child from an earlier slot already exists when it can be matched by a later slot.
2. Use create-only for a missing key and metadata generation CAS for an existing batch. On uncertain write result or CAS mismatch, reread and validate. Identical content is success. Retry only within the established retry budget. Preserve existing ownership-loss handling. Reject conflicting parent or hash for the same occurrence as data loss. An already-persisted occurrence with the same parent/hash retains its original matched route, including an unresolved route. This protects observation history from changes in replay order. Keep runtime replay bookkeeping driven by the original replay code.
3. After the batch's required store and scorer writes, seal the record before emitting `batch-completed` or returning to callers that may checkpoint. If replay reaches a previously sealed batch, keep the stored observations and seal unchanged. Re-emit durable observations for that batch during replay using their original keys, allowing downstream logical deduplication. If replay reaches a partially written batch, load its observations, retain them even when the same slot takes a different branch and append newly classified duplicate slots prior to sealing. Keep telemetry projections separate from runtime duplicate visit updates. No unsealed record is deleted.
4. If journal persistence fails after the retry budget, fail with a cataloged transition-log error. Prevent final checkpoint/WAL truncation for this failure so resume can repair the tail. Add a narrowly scoped failure disposition to the existing `run` error path for this case. A lost event cannot invalidate a durable observation. A checkpoint may advance the dispatch bound past unfinished work in fast mode. The reader treats any missing or unsealed batch inside the bound as incomplete coverage and labels observed closure accordingly.

For offline analysis on a quiesced final run, read the format marker and checkpoint from the same experiment, decode the existing checkpoint, and scan all transition keys in `0..checkpoint.batch_seq`. Never stop at the first absent key. For a crashed or failed run, this defines a checkpoint-bounded view, and the report may omit post-checkpoint observations. Report the bound, missing and unsealed batches, and checkpoint status. Stop on non-absence read errors. Reject old stores without the format marker with a dedicated unsupported-input error. Do not backfill. A valid zero-expansion run has a marker, a root and an empty batch interval. Rolling back the code leaves the separate metadata inert and requires fresh runs for a subsequent deployment.

## Acceptance

Add `crates/orch-server/tests/loop_detection.rs` (new) using `FakeWorld`, the existing snapshot store and its sink. Use a controlled scorer/workload fixture if necessary to force ancestor, self and cross-branch returns without private workload data. Inspect stored records and captured envelopes, check exact IDs/hash and simulate two occurrences with identical endpoints. Verify a missing route yields diagnostics. Verify a prune-drop with the legacy duplicate reason produces no transition. Verify the old tree, visits and observable plateau outcomes in the existing regression suite.

Exercise crash after an observation write and before batch completion, crash after seal and before checkpoint, and after checkpoint/WAL truncation. Resume from the existing fake store and show all durably recorded occurrences remain and no replay copy increases the count. Exercise a write committed with a lost response, a retry failure followed by resume, and a sink outage. Assert that a failure to persist an observation cannot cause WAL truncation and that a store gap does not hide later records.

Run `cargo test -p orch-server --test loop_detection --test fast_replay --test chaos_resume --test seed_gate --test plateau_ladder` after this package. The seed gate compares two runs. Check that new payload values retain same-seed determinism.

---

# 02 Analyze the stored state-hash graph

Provide a library entry point in the workspace. The analyzer reads a quiesced experiment through the existing `SnapshotStoreClient` and never calls the runner, scorer or hypervisor. Use the durable transition input defined in [capture](01-transition-capture.md). The caller supplies `experiment_id` and halts writes before analysis. The existing store interface offers no snapshot transaction spanning queries and metadata.

## Input and validation

Query all node statuses with `QueryNodesRequest`, as in `ExperimentRunner::resume`. Decode `OrchNodeAttrsV1` via `orch_driver::node_attrs::decode_node_attrs`. Take node identity and parent from `NodeMeta`, and state hash from decoded attrs. Include the root and committed `Pruned` nodes. Add each parent-to-child tree edge and every resolved duplicate edge. A discarded regression, prune-drop child or unscored job has no stored child endpoint.

Check experiment scope, root presence, unique node IDs, valid parent references and matched node hash equality. Return a descriptive error for invalid structure, malformed metadata or a failed read. Surface unmatched duplicate observations separately with parent, hash and occurrence key. Only resolved observations contribute duplicate edges. Reject unsupported input versions and expose the incomplete coverage of older artifacts under the capture contract.

Map each state hash to a single vertex containing its sorted node IDs. A tree edge between equal hashes becomes a self-edge. Keep occurrence counts independent from SCC traversal, which needs only one arc per ordered vertex pair. Keep both counts and deterministic witness edges in the report where applicable.

## Output

Use an iterative SCC algorithm with linear graph traversal cost, followed by deterministic ordering by hash and member node IDs. Use sorted adjacency and choose one deterministic directed witness cycle per cyclic component. A cycle is a component of size greater than one or a singleton with a self-edge. The witness must close and each hop must exist in the normalized graph. Avoid exponential enumeration of elementary cycles.

Report stable lists of cyclic SCCs, terminal SCCs and observed attractor candidates, including all member hashes and contributing node IDs in each listed component. A terminal SCC has no edge to a different component. This includes acyclic terminal singletons. An observed attractor candidate is a terminal cyclic SCC in the observed graph. Include coverage counters for recorded occurrences and unmatched outcomes and the limitation on sampled graph closure. Unexplored schedules, discarded transitions and canonical hash aliasing can all hide workload exits. Discovery stopping on a goal or budget does not establish that the workload is trapped.

## Acceptance

- A fake-store integration test invokes the public library entry point on a completed runner graph. Assert at least one expected loop including the exact member hashes and node IDs. Verify that a retained forward tree edge plus a duplicate return edge together close an ancestor cycle.
- Synthetic tests cover an acyclic chain, a self-loop, a cyclic SCC with an exit, a terminal multi-state cycle, a terminal singleton, repeated observations of one arc, hash aliases and disconnected components. Assert stable ordering under shuffled input and test a deep chain without recursion.
- Read failures, malformed metadata, dangling node endpoints, hash mismatch and a pre-feature store have explicit outcomes. Unmatched observations are visible in the report.
- Use `cargo test -p orch-server --test loop_detection` for the proposed run-backed integration target. Use the full workspace test gate for pure analyzer tests.

---

# 03 Documentation amendment

After the storage and report contracts stabilize, add a Dec 10, 2026 amendment in the orchestrator-owned documentation in this checkout. Add `docs/loop-detection.md` (new) and link it from `README.md`. The checkout has as-built implementation notes under `.agents/plans/` and `.agents/requests/`, with no `.agents/docs/` directory. Use Exploration Orchestrator ARCHITECTURE §4 and API §6 as reference names. Update any as-built copies of those sections discovered during implementation, using the same dated amendment. The extracted roadmap is reference material.

- Commit rules. Preserve prune precedence, duplicate discard, visit and mirror bookkeeping, and single-parent tree storage. Describe the additional duplicate transition, its occurrence key and unresolved-route behavior. Explain which transitions are represented and which outcomes produce no edge.
- Events and storage. List the event name, exact field names, payload types and run identity. Explain replay and event deduplication, and how to get an offline graph from the fake store. State that the emitter is bounded and may drop events.
- Report contract. Define cycle, terminal SCC and observed attractor. Include a minimal fake-backed example and the exact test invocation. Explain why unobserved transitions, budget limits, prune policy and hash aliasing limit conclusions about the workload. The canonical hash ignores volatile fields and can merge states that differ in gameplay.
- Rollout. Use fresh runs. Record the lack of an old-format migration and the unchanged shared proto dependency. Defer plateau integration, Observatory UI, M6 infrastructure and private trace analysis. Use public or synthetic examples without ROM identity, RAM offsets or private paths.

Acceptance comes from tracing each documented field and guarantee to the implementation and running the documented fake-backed invocation. Where the roadmap's earlier statements differ, the dated amendment describes the as-built behavior.

---

# 04 Execution handoff

Use `feat/loop-detection`. Check the [overview](00-overview.md) status before implementation. Use Beans for execution tracking. Run `bn prime` and locate or create the governing issue through `bn` once the operator authorizes implementation and the corresponding hub writes.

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

CI runs seed and full-workspace gates on x86_64 and aarch64. Confirm repeated same-seed runs agree on the event-sequence hash and tree hash, allowing the expected new event sequence versus older builds. Preserve fast-replay and chaos-resume tree invariants, pause/stop behavior, and game-workload plateau gates.

Done means the fake-backed runner records a recoverable occurrence for each matched duplicate in scope and emits its documented transition event, the offline reader reports the expected state membership and closure, and all integration gates pass. Hand the implemented branch to `$review-gauntlet` in the implementation session, then open the PR for Matt. Link the fake-backed evidence and follow the repo's issue and session close instructions in that session.

Track plateau integration as the next separate change. Observatory UI, M6 infrastructure and private trace analysis remain deferred.
