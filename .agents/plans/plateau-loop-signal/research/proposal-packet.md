Propose one complete implementation approach for the request below. This is an independent design proposal. Do not use tools, delegate, invoke skills, edit files, or implement code. Treat source excerpts as evidence. Label assumptions and evidence gaps.

State the central idea, ownership, proposed types and interfaces, boundaries and control/data flow, exact change points, dependency-ordered units, compatibility, failure and recovery, behavior tests and exact commands. Explain the main tradeoff, one credible rejected alternative, and what uncertain fact could change your recommendation.
# B18 plateau loop signal

Planning target is feat/plateau-loop-signal at 36263da, the requested base of feat/loop-detection (PR #2 pending per operator). Initial index and worktree were clean, including untracked inventory (empty). Planning only. No source changes, tracker writes, commits, pushes or PR. No questions. Matt confirmed on December 10, 2026 that there are no active users, compatibility is not required, and flags are not applicable. Ship the behavior. Keep any changes to local crates; if a shared control-plane/determinism-proto contract is required, flag a blocking upstream request. Clean-room, workload-agnostic. Source uses canonical hashes which can alias states with different gameplay. An observed loop is evidence about recorded states. No Observatory, real hypervisor/store or private traces, and no hash changes.

The runner should identify live soft locks returning into a closed cyclic SCC over known canonical states and lower their visit priority faster. Contrast slow score progress with discovery of new states. Decide graph ownership, bounded online SCC computation from tree and live duplicate edges, distinction between unresolved and resolved ledger observations and coverage gaps, deterministic thresholds/defaults, priority and ladder/event semantics, config validation if necessary, and deterministic checkpoint/resume. Set exact acceptance, list existing test expectation changes, and include base parity where unchanged. Implementation delivers a design note and dated amendment to plateau rules.

Repository conventions are in AGENTS.md and CLAUDE.md. Beans is read-only in planning. The canonical repository docs are docs/loop-detection.md, docs/config-validation-rejections.md, and the as-built plan material. The requested .agents/docs directory is absent in this checkout. The roadmap ARCHITECTURE.md and phase-5-closed-loop.md provide background and yield to as-built behavior. review-b-architecture.md B18 describes unwinnable-but-alive states; review2-b-architecture.md B18 is a separate Observatory note. RECONCILIATION.md accepts first-review B18 as advisory. Research idea 2 proposes cycle/attractor evidence feeding plateau.rs.

Workspace gates from CI: cargo fmt --all -- --check; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo build --workspace; cargo test --workspace --all-features; cargo test -p orch-server --test seed_gate; TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture; cargo test -p orch-server --test plateau_ladder. Existing loop_parity, loop_detection, fast_replay, chaos_resume and pause_resume suites are useful fakes. Shared wire config is converted in orch-server/src/config.rs; favor local defaults if appropriate.

## Numbered source evidence

### docs/loop-detection.md (1–110)

```text
     1	# Loop detection
     2	
     3	Dec 10, 2026 amendment to Exploration Orchestrator ARCHITECTURE §4 and API §6.
     4	
     5	## Commit Rules
     6	
     7	Pruning takes precedence over duplicate discard. The runner keeps its existing
     8	visit and cell-mirror bookkeeping, scorer archive updates, and single-parent
     9	tree. Kept children and children retained by the exhausted prune policy get
    10	parent-child edges from their stored node rows. A prune-drop, regression, or
    11	job without a capture adds no edge.
    12	
    13	A duplicate discard also records an observation from the expanded parent to
    14	the existing node with the same canonical child hash. Each occurrence has the
    15	key `(experiment_id, batch_seq, job_idx)`, using the dispatch sequence and
    16	original job slot. A duplicate with no verified route records the child hash
    17	and an unresolved diagnostic. It contributes no traversal arc until replay
    18	actually matches it to a stored node. The first verified endpoint remains
    19	authoritative and a later match preserves the earlier unresolved diagnostic.
    20	
    21	## Events and Storage
    22	
    23	The `duplicate-transition` event carries these payload fields.
    24	
    25	| Field | Payload type | Meaning |
    26	| --- | --- | --- |
    27	| `experiment_id` | Text | Durable experiment identity |
    28	| `parent_node_id` | Decimal text | Node from which the burst was run |
    29	| `matched_node_id` | Decimal text, optional | Verified target node, omitted for an unresolved projection |
    30	| `state_hash` | Text | Canonical child hash as 64 lowercase hexadecimal digits |
    31	| `batch_seq` | Unsigned integer | Dispatch sequence |
    32	| `job_idx` | Unsigned integer | Original job slot |
    33	
    34	The envelope's run and producer IDs attribute an emission to its session.
    35	The logical timestamp follows the expansion counter. Replay can emit an
    36	occurrence again, including both the unresolved and resolved projections for
    37	the same key. Deduplicate by the occurrence key, retain the sole resolved
    38	endpoint, and OR the presence of unresolved projections. Conflicting resolved
    39	endpoints indicate corrupt projections. Merge order has no effect.
    40	
    41	The event emitter has a bounded buffer and may drop events. Legacy node events
    42	carry only part of the state information. Offline analysis reads snapshot-store
    43	node rows and the orchestrator's transition metadata. Per-batch records and
    44	the experiment's format marker survive WAL truncation. A seal means one
    45	incarnation finished duplicate capture for that batch. Replay can append
    46	observations to an already sealed batch.
    47	
    48	## Report Contract
    49	
    50	`load_graph` takes a quiesced store, the experiment ID, the effective config
    51	hash, and an optional exclusive batch bound. It reads all current node rows and
    52	scans duplicate batches from zero to the checkpoint bound by default. A larger
    53	explicit bound includes a known post-checkpoint tail. Missing keys and present
    54	unsealed records are reported separately, and either can precede other
    55	records included in the scan. The report retains an unknown-tail indicator
    56	because the store provides no independent complete-run bound.
    57	
    58	`analyze` groups node rows by canonical hash and combines tree arcs with
    59	resolved duplicate arcs. A cyclic strongly connected component (SCC) has
    60	multiple mutually reachable hashes or a singleton with a self-edge. A
    61	terminal SCC has no recorded arc to another component. A terminal cyclic SCC
    62	is an observed attractor candidate. Currently unresolved departures flag
    63	their components separately from scan coverage. A cycle witness is a closed
    64	directed walk with evidence for every hop, preferring the smallest tree edge
    65	by node IDs and then the smallest duplicate occurrence key.
    66	
    67	The report counts unique job keys, resolved keys, currently unresolved keys,
    68	and keys that were ever unresolved. A key that gains a match still counts as
    69	ever unresolved. Traversal arcs are counted separately because several job
    70	keys, or a tree edge and a duplicate observation, can share an arc.
    71	
    72	In the fake-backed ancestor fixture, the runner keeps B from A and later
    73	records B→A. Once the runner has stopped, inspect the shared fake store with
    74	the experiment ID and effective config hash saved before starting it.
    75	
    76	```rust
    77	use orch_server::loop_analysis::{analyze, load_graph};
    78	
    79	let store = world.store.service();
    80	let store = store.lock().await;
    81	let input = load_graph(&*store, &experiment_id, &config_hash, None)?;
    82	let report = analyze(&input);
    83	println!("{report:#?}");
    84	```
    85	
    86	The `ancestor_return_reports_a_two_state_cycle` test asserts two sealed
    87	batches, one resolved duplicate, and two distinct arcs. It checks both members,
    88	their node IDs, and the provenance of A→B and B→A before printing the report.
    89	
    90	```sh
    91	cargo test -p orch-server --test loop_detection -- --nocapture
    92	```
    93	
    94	Closure describes recorded transitions. Unexplored inputs, budget limits and
    95	prune policy can hide exits. The canonical hash ignores volatile fields and
    96	can group states that differ in gameplay.
    97	
    98	## Rollout
    99	
   100	Use fresh runs. Stores without the transition format marker require a new
   101	run for offline analysis. This release includes no migration and uses the
   102	existing shared proto dependency. Plateau integration, Observatory UI, M6
   103	infrastructure, and private trace analysis remain deferred.
```

### crates/orch-core/src/plateau.rs (124–255)

```text
   124	pub struct StallObservation {
   125	    pub observation_index: u64,
   126	    pub score: Score,
   127	    pub best_score: Score,
   128	    pub improved: bool,
   129	    pub observations_since_improvement: u64,
   130	    pub completed_stall_windows: u64,
   131	    pub stalled: bool,
   132	    pub completed_new_window: bool,
   133	}
   134	
   135	#[derive(Clone, Debug, PartialEq)]
   136	pub struct StallDetector {
   137	    window_n: u32,
   138	    epsilon_s: f64,
   139	    observations: u64,
   140	    best_score: Option<Score>,
   141	    observations_since_improvement: u64,
   142	    completed_stall_windows: u64,
   143	}
   144	
   145	impl StallDetector {
   146	    #[must_use]
   147	    pub const fn new(window_n: u32, epsilon_s: f64) -> Self {
   148	        Self {
   149	            window_n,
   150	            epsilon_s,
   151	            observations: 0,
   152	            best_score: None,
   153	            observations_since_improvement: 0,
   154	            completed_stall_windows: 0,
   155	        }
   156	    }
   157	
   158	    #[must_use]
   159	    pub const fn from_knobs(knobs: &PlateauKnobs) -> Self {
   160	        Self::new(knobs.window_n, knobs.epsilon_s)
   161	    }
   162	
   163	    #[must_use]
   164	    pub const fn observations(&self) -> u64 {
   165	        self.observations
   166	    }
   167	
   168	    #[must_use]
   169	    pub const fn best_score(&self) -> Option<Score> {
   170	        self.best_score
   171	    }
   172	
   173	    #[must_use]
   174	    pub const fn observations_since_improvement(&self) -> u64 {
   175	        self.observations_since_improvement
   176	    }
   177	
   178	    #[must_use]
   179	    pub const fn completed_stall_windows(&self) -> u64 {
   180	        self.completed_stall_windows
   181	    }
   182	
   183	    pub fn reset(&mut self) {
   184	        self.observations = 0;
   185	        self.best_score = None;
   186	        self.observations_since_improvement = 0;
   187	        self.completed_stall_windows = 0;
   188	    }
   189	
   190	    /// Reconstructs a detector from checkpointed counters (resume path).
   191	    #[must_use]
   192	    pub const fn restore(
   193	        knobs: &PlateauKnobs,
   194	        observations: u64,
   195	        best_score: Option<Score>,
   196	        observations_since_improvement: u64,
   197	        completed_stall_windows: u64,
   198	    ) -> Self {
   199	        Self {
   200	            window_n: knobs.window_n,
   201	            epsilon_s: knobs.epsilon_s,
   202	            observations,
   203	            best_score,
   204	            observations_since_improvement,
   205	            completed_stall_windows,
   206	        }
   207	    }
   208	
   209	    pub fn observe(&mut self, score: Score) -> StallObservation {
   210	        self.observations = self.observations.saturating_add(1);
   211	        let observation_index = self.observations - 1;
   212	        let mut improved = false;
   213	
   214	        match self.best_score {
   215	            Some(best_score) if score.get() > best_score.get() + self.epsilon_s => {
   216	                self.best_score = Some(score);
   217	                self.observations_since_improvement = 0;
   218	                self.completed_stall_windows = 0;
   219	                improved = true;
   220	            }
   221	            Some(_) => {
   222	                self.observations_since_improvement =
   223	                    self.observations_since_improvement.saturating_add(1);
   224	                self.completed_stall_windows = if self.window_n == 0 {
   225	                    0
   226	                } else {
   227	                    self.observations_since_improvement / u64::from(self.window_n)
   228	                };
   229	            }
   230	            None => {
   231	                self.best_score = Some(score);
   232	                improved = true;
   233	            }
   234	        }
   235	
   236	        let completed_new_window = !improved
   237	            && self.window_n > 0
   238	            && self.observations_since_improvement > 0
   239	            && self
   240	                .observations_since_improvement
   241	                .is_multiple_of(u64::from(self.window_n));
   242	        let best_score = self.best_score.expect("best score is set after observe");
   243	
   244	        StallObservation {
   245	            observation_index,
   246	            score,
   247	            best_score,
   248	            improved,
   249	            observations_since_improvement: self.observations_since_improvement,
   250	            completed_stall_windows: self.completed_stall_windows,
   251	            stalled: self.completed_stall_windows > 0,
   252	            completed_new_window,
   253	        }
   254	    }
   255	}
```

### crates/orch-core/src/plateau.rs (276–400)

```text
   276	pub struct EscalationSnapshot {
   277	    pub level: EscalationLevel,
   278	    pub burst_len_factor: f64,
   279	    pub temp_factor: f64,
   280	    pub l3_override: Option<L3Override>,
   281	    pub l4_rebin: Option<L4Rebin>,
   282	}
   283	
   284	#[derive(Clone, Debug, PartialEq)]
   285	pub struct EscalationLadder {
   286	    knobs: EscalationKnobs,
   287	    level: EscalationLevel,
   288	    feature_map_version: u32,
   289	}
   290	
   291	impl EscalationLadder {
   292	    #[must_use]
   293	    pub const fn new(knobs: EscalationKnobs) -> Self {
   294	        Self {
   295	            knobs,
   296	            level: EscalationLevel::L0,
   297	            feature_map_version: 0,
   298	        }
   299	    }
   300	
   301	    #[must_use]
   302	    pub const fn from_knobs(knobs: &PlateauKnobs) -> Self {
   303	        Self::new(knobs.ladder)
   304	    }
   305	
   306	    /// Reconstructs a ladder from a checkpointed level and feature-map
   307	    /// version (resume path).
   308	    #[must_use]
   309	    pub const fn restore(
   310	        knobs: EscalationKnobs,
   311	        level: EscalationLevel,
   312	        feature_map_version: u32,
   313	    ) -> Self {
   314	        Self {
   315	            knobs,
   316	            level,
   317	            feature_map_version,
   318	        }
   319	    }
   320	
   321	    #[must_use]
   322	    pub const fn level(&self) -> EscalationLevel {
   323	        self.level
   324	    }
   325	
   326	    #[must_use]
   327	    pub const fn feature_map_version(&self) -> u32 {
   328	        self.feature_map_version
   329	    }
   330	
   331	    #[must_use]
   332	    pub fn snapshot(&self) -> EscalationSnapshot {
   333	        EscalationSnapshot {
   334	            level: self.level,
   335	            burst_len_factor: if self.level.includes(EscalationLevel::L1) {
   336	                self.knobs.burst_len_factor
   337	            } else {
   338	                1.0
   339	            },
   340	            temp_factor: if self.level.includes(EscalationLevel::L2) {
   341	                self.knobs.temp_factor
   342	            } else {
   343	                1.0
   344	            },
   345	            l3_override: self
   346	                .level
   347	                .includes(EscalationLevel::L3)
   348	                .then_some(L3Override {
   349	                    macro_weight_hot: self.knobs.macro_weight_hot,
   350	                    backtrack: BacktrackKnobs {
   351	                        kappa: self.knobs.backtrack_kappa,
   352	                        depth_quantile: self.knobs.backtrack_depth_quantile,
   353	                    },
   354	                }),
   355	            l4_rebin: self.level.includes(EscalationLevel::L4).then_some(L4Rebin {
   356	                feature_map_version: self.feature_map_version,
   357	                radius_factor: self.knobs.radius_factor,
   358	            }),
   359	        }
   360	    }
   361	
   362	    pub fn reset_for_improvement(&mut self) {
   363	        self.level = EscalationLevel::L0;
   364	    }
   365	
   366	    pub fn apply_stall_observation(&mut self, observation: StallObservation) -> EscalationSnapshot {
   367	        if observation.improved {
   368	            self.reset_for_improvement();
   369	        } else if observation.completed_new_window {
   370	            self.set_completed_stall_windows(observation.completed_stall_windows);
   371	        }
   372	        self.snapshot()
   373	    }
   374	
   375	    pub fn advance_one_stall_window(&mut self) -> EscalationSnapshot {
   376	        let next = self.level.get().saturating_add(1);
   377	        self.set_level(EscalationLevel::from_capped_u32(next));
   378	        self.snapshot()
   379	    }
   380	
   381	    pub fn set_completed_stall_windows(
   382	        &mut self,
   383	        completed_stall_windows: u64,
   384	    ) -> EscalationSnapshot {
   385	        let capped = completed_stall_windows.min(u64::from(self.knobs.max_level.get()));
   386	        let level = EscalationLevel::from_capped_u32(u32::try_from(capped).unwrap_or(u32::MAX));
   387	        self.set_level(level);
   388	        self.snapshot()
   389	    }
   390	
   391	    fn set_level(&mut self, requested: EscalationLevel) {
   392	        let next = self.level.max(requested.min(self.knobs.max_level));
   393	        if self.level < EscalationLevel::L4 && next >= EscalationLevel::L4 {
   394	            self.feature_map_version = self.feature_map_version.saturating_add(1);
   395	        }
   396	        self.level = next;
   397	    }
   398	}
   399	
   400	#[cfg(test)]
```

### crates/orch-server/src/experiment.rs (765–1003)

```text
   765	    async fn resume(
   766	        &mut self,
   767	        checkpoint: CheckpointV1,
   768	        generation: MetadataGeneration,
   769	    ) -> ClientResult<()> {
   770	        self.ckpt_generation = Some(generation);
   771	        self.checkpointed_batch_seq = checkpoint.batch_seq;
   772	
   773	        // Step 2: replay the WAL.
   774	        let intents = self.load_wal_entries(&checkpoint).await?;
   775	
   776	        // Step 3: rebuild the tree from QueryNodes (adopt ALL committed
   777	        // nodes; ids are dense, CREATED_AT order == id order) and recompute
   778	        // the id counter from the store.
   779	        let store = self.store.clone();
   780	        let query = QueryNodesRequest {
   781	            experiment_id: self.cfg.experiment_id.clone(),
   782	            statuses: Vec::new(),
   783	            min_progress: None,
   784	            max_progress: None,
   785	            min_novelty: None,
   786	            min_depth: None,
   787	            max_depth: None,
   788	            created_after: None,
   789	            updated_after: None,
   790	            order_by: OrderBy::CreatedAt,
   791	            limit: None,
   792	        };
   793	        let mut nodes = retry_rpc(&self.retry, || store.query_nodes(query.clone()))
   794	            .await?
   795	            .nodes;
   796	        nodes.sort_by_key(|node| node.node_id);
   797	        if nodes.is_empty() || nodes[0].node_id != NodeId::ROOT {
   798	            return Err(ClientError::new(
   799	                ClientErrorKind::DataLoss,
   800	                "checkpoint exists but the store has no root node",
   801	            ));
   802	        }
   803	
   804	        let mut decoded: Vec<(NodeMeta, OrchNodeAttrsV1)> = Vec::with_capacity(nodes.len());
   805	        for node in nodes {
   806	            let attrs = decode_node_attrs(&node.attrs)?;
   807	            decoded.push((node, attrs));
   808	        }
   809	
   810	        let weights: BTreeMap<NodeId, FrontierEntry> = checkpoint
   811	            .frontier
   812	            .iter()
   813	            .map(|entry| (entry.node, *entry))
   814	            .collect();
   815	
   816	        // Tree rebuild with dense id verification.
   817	        let root_payload = payload_from_store(&decoded[0].0, &decoded[0].1);
   818	        let mut tree = Tree::from_root(root_payload);
   819	        for (meta, attrs) in decoded.iter().skip(1) {
   820	            let parent = meta.parent_node_id.ok_or_else(|| {
   821	                ClientError::new(ClientErrorKind::DataLoss, "non-root node without parent")
   822	            })?;
   823	            let assigned = tree
   824	                .insert_child(parent, payload_from_store(meta, attrs))
   825	                .map_err(|error| {
   826	                    ClientError::new(
   827	                        ClientErrorKind::DataLoss,
   828	                        format!("tree rebuild failed: {error:?}"),
   829	                    )
   830	                })?;
   831	            if assigned != meta.node_id {
   832	                return Err(ClientError::new(
   833	                    ClientErrorKind::DataLoss,
   834	                    format!(
   835	                        "store node ids are not dense: expected {} got {}",
   836	                        meta.node_id.get(),
   837	                        assigned.get()
   838	                    ),
   839	                ));
   840	            }
   841	        }
   842	
   843	        // Statuses, weights, mirrors, frontier membership.
   844	        let mut frontier = Frontier::new();
   845	        let mut mirror = CellMirror::from_sorted_counts(checkpoint.cell_mirror.clone());
   846	        let mut seen = SeenMap::new();
   847	        for (hash, node) in &checkpoint.seen {
   848	            seen.insert(*hash, *node);
   849	        }
   850	        let checkpoint_seen: BTreeSet<_> = checkpoint.seen.iter().map(|(hash, _)| *hash).collect();
   851	        let mut post_checkpoint = Vec::new();
   852	        let mut streaks = Vec::new();
   853	
   854	        for (meta, attrs) in &decoded {
   855	            let id = meta.node_id;
   856	            // Post-checkpoint nodes: catch the mirrors up from their attrs.
   857	            if !checkpoint_seen.contains(&attrs.synth.state_hash)
   858	                && seen.get(attrs.synth.state_hash).is_none()
   859	            {
   860	                seen.insert(attrs.synth.state_hash, id);
   861	                mirror.bump(attrs.synth.cell_key);
   862	                if id != NodeId::ROOT {
   863	                    post_checkpoint.push(CommittedState {
   864	                        state_hash: attrs.synth.state_hash,
   865	                        cell_key: attrs.synth.cell_key,
   866	                    });
   867	                }
   868	            }
   869	            match meta.status {
   870	                NodeStatus::Frontier => {
   871	                    frontier.insert(id).ok();
   872	                    if let Some(entry) = weights.get(&id) {
   873	                        for _ in 0..entry.visits {
   874	                            tree.increment_visits(id).ok();
   875	                        }
   876	                        streaks.push((id, u32::from(entry.consecutive_all_dup)));
   877	                    }
   878	                    // Post-checkpoint FRONTIER rows keep default weights.
   879	                }
   880	                NodeStatus::Goal => {
   881	                    tree.mark_goal(id).ok();
   882	                    if !self.goal_nodes.contains(&id) {
   883	                        self.goal_nodes.push(id);
   884	                    }
   885	                }
   886	                NodeStatus::Expanded => {
   887	                    tree.mark_expanded(id).ok();
   888	                }
   889	                NodeStatus::Pruned => {
   890	                    tree.mark_pruned(id).ok();
   891	                }
   892	            }
   893	            self.runtimes.insert(
   894	                id,
   895	                NodeRuntime {
   896	                    snapshot: meta.snapshot_ref,
   897	                    class: attrs.determinism_class.clone(),
   898	                },
   899	            );
   900	            if let (Some(parent), Some(burst)) =
   901	                (meta.parent_node_id, attrs.synth.created_by_burst.as_ref())
   902	            {
   903	                self.node_bursts.insert((parent, burst.burst.burst_id), id);
   904	            }
   905	        }
   906	        self.commit_state = CommitState::from_parts(tree, frontier, mirror, seen, &streaks);
   907	        self.goal_nodes.sort_unstable();
   908	        for goal in &checkpoint.goal_nodes {
   909	            if !self.goal_nodes.contains(goal) {
   910	                self.goal_nodes.push(*goal);
   911	            }
   912	        }
   913	        self.goal_nodes.sort_unstable();
   914	
   915	        // Step 5: RestoreArchive + seq assert + ReplayCommits over the
   916	        // post-checkpoint committed nodes.
   917	        let scorer = self.scorer.clone();
   918	        let restore_request = RestoreArchiveRequest {
   919	            experiment_id: self.cfg.experiment_id.clone(),
   920	            checkpoint_id: checkpoint.scorer_checkpoint_id.clone(),
   921	            archive_ref: checkpoint.scorer_archive_ref.clone(),
   922	        };
   923	        let restored = retry_rpc(&self.retry, || {
   924	            scorer.restore_archive(restore_request.clone())
   925	        })
   926	        .await?;
   927	        if restored.archive_seq != checkpoint.scorer_archive_seq {
   928	            return Err(ClientError::new(
   929	                ClientErrorKind::FailedPrecondition,
   930	                format!(
   931	                    "{REASON_ARCHIVE_SEQ_MISMATCH}: restore returned {} expected {}",
   932	                    restored.archive_seq, checkpoint.scorer_archive_seq
   933	                ),
   934	            ));
   935	        }
   936	        self.scorer_archive_seq = restored.archive_seq;
   937	        // Post-checkpoint states may be replayed again when their WAL batch
   938	        // re-commits below; ReplayCommits is idempotent (seen-set inserts),
   939	        // which the scorer contract guarantees and the fakes implement.
   940	        self.pending_scorer_commits = post_checkpoint;
   941	        self.replay_pending_commits().await?;
   942	
   943	        // Step 6: synth fingerprint assert (bring-up already ran).
   944	        if checkpoint.synth_config_fingerprint != [0u8; 32] {
   945	            self.fingerprint = Some(ConfigFingerprint::new(checkpoint.synth_config_fingerprint));
   946	        }
   947	
   948	        // Step 7: queue WAL replays; batch_seq advances past the checkpoint
   949	        // and every replayed seq (fresh batches never reuse a replayed
   950	        // client_batch_id).
   951	        // load_wal_entries already finished any interrupted truncation, so
   952	        // every loaded intent is at or above checkpoint.batch_seq and
   953	        // replayable.
   954	        debug_assert!(intents
   955	            .iter()
   956	            .all(|intent| intent.seq >= checkpoint.batch_seq));
   957	        let mut next_seq = checkpoint.batch_seq;
   958	        for intent in &intents {
   959	            next_seq = next_seq.max(intent.seq + 1);
   960	        }
   961	        self.batch_seq = next_seq;
   962	        self.wal_floor = intents
   963	            .first()
   964	            .map_or(checkpoint.batch_seq, |intent| intent.seq);
   965	        self.replay_queue = intents.into();
   966	
   967	        self.expansions = checkpoint.expansions;
   968	        self.guest_instructions_used = checkpoint.budgets_used.guest_instructions;
   969	        self.best_score = checkpoint.plateau.best_score;
   970	        let knobs = PlateauKnobs::from_plateau_config(&self.cfg.config.plateau);
   971	        self.stall = StallDetector::restore(
   972	            &knobs,
   973	            checkpoint.plateau.observations,
   974	            checkpoint
   975	                .plateau
   976	                .best_score
   977	                .and_then(|value| Score::new(value).ok()),
   978	            checkpoint.plateau.observations_since_improvement,
   979	            checkpoint.plateau.completed_stall_windows,
   980	        );
   981	        self.ladder = EscalationLadder::restore(
   982	            knobs.ladder,
   983	            EscalationLevel::from_capped_u32(checkpoint.plateau.level),
   984	            checkpoint.feature_map_version,
   985	        );
   986	        // Durable PAUSED survives the restart: the loop parks until Resume.
   987	        self.status = match checkpoint.status {
   988	            ExperimentState::Paused => ExperimentState::Paused,
   989	            _ => ExperimentState::Running,
   990	        };
   991	        Ok(())
   992	    }
   993	
   994	    /// Loads surviving WAL entries.
   995	    ///
   996	    /// Entries at or above `checkpoint.batch_seq` are the replayable window
   997	    /// (contiguous: dispatch writes them in seq order and only checkpoints
   998	    /// truncate). Entries *below* it are covered by the checkpoint; a crash
   999	    /// inside the ascending truncation loop leaves them as one contiguous
  1000	    /// segment ending at `batch_seq - 1`, so scanning downward from there
  1001	    /// until the first miss finds and deletes every stale survivor — no
  1002	    /// matter where in the (up to `every_commits`-wide) window the crash
  1003	    /// landed.
```

### crates/orch-server/src/experiment.rs (1336–1388)

```text
  1336	    fn build_intent(&mut self) -> ClientResult<Option<ExpansionIntent>> {
  1337	        let snapshot = self.ladder.snapshot();
  1338	        let knobs = PlateauKnobs::from_plateau_config(&self.cfg.config.plateau);
  1339	        let mut selection = self.cfg.config.selection.clone();
  1340	        selection.temperature *= snapshot.temp_factor;
  1341	        let backtrack = snapshot.l3_override.map(|l3| l3.backtrack);
  1342	
  1343	        let mut rng = DeterministicRng::selection(self.cfg.config.seed, self.batch_seq);
  1344	        self.policy.set_total_expansions(self.expansions);
  1345	        let choice = {
  1346	            let context = PolicyContext::new(
  1347	                &self.commit_state.tree,
  1348	                &self.commit_state.frontier,
  1349	                &self.commit_state.cell_mirror,
  1350	                &knobs,
  1351	                &selection,
  1352	            )
  1353	            .with_backtrack(backtrack);
  1354	            match self.policy.select(&context, &mut rng) {
  1355	                Ok(choice) => choice,
  1356	                Err(PolicyError::EmptyCandidateSet) => return Ok(None),
  1357	                Err(error) => {
  1358	                    return Err(ClientError::new(
  1359	                        ClientErrorKind::Internal,
  1360	                        format!("selection failed: {error}"),
  1361	                    ))
  1362	                }
  1363	            }
  1364	        };
  1365	
  1366	        let base_len = f64::from(self.cfg.config.burst.base_burst_len_frames);
  1367	        let length_hint = (base_len * snapshot.burst_len_factor)
  1368	            .min(f64::from(self.cfg.config.burst.max_burst_len_frames.max(1)))
  1369	            .max(1.0) as u32;
  1370	        let overrides = snapshot
  1371	            .l3_override
  1372	            .map(|l3| format!("generator_mix:\n  macro: {}\n", l3.macro_weight_hot).into_bytes())
  1373	            .unwrap_or_default();
  1374	
  1375	        Ok(Some(ExpansionIntent {
  1376	            seq: self.batch_seq,
  1377	            node: choice.selected,
  1378	            burst_seed: derive_synth_request_seed(self.cfg.config.seed, self.batch_seq),
  1379	            knobs: IntentKnobs {
  1380	                k: self.cfg.config.burst.k_per_expansion,
  1381	                length_hint_frames: length_hint,
  1382	                escalation_level: snapshot.level.get(),
  1383	                config_overrides_yaml: overrides,
  1384	            },
  1385	            client_batch_id: format!("b{}", self.batch_seq),
  1386	        }))
  1387	    }
  1388	
```

### crates/orch-server/src/experiment.rs (1750–1802)

```text
  1750	                "node-pruned",
  1751	                events::node_pruned_payload(done.parent, PruneReason::FrontierEvict, None),
  1752	            );
  1753	        }
  1754	
  1755	        self.replay_pending_commits().await?;
  1756	        transition
  1757	            .seal(&self.store, &self.retry, self.ckpt_generation)
  1758	            .await?;
  1759	
  1760	        self.expansions += 1;
  1761	        self.commits_since_checkpoint += 1;
  1762	        self.emitter.emit(
  1763	            ts,
  1764	            "batch-completed",
  1765	            events::batch_completed_payload(
  1766	                done.seq,
  1767	                done.parent,
  1768	                committed_count,
  1769	                discarded_count,
  1770	            ),
  1771	        );
  1772	
  1773	        // Plateau observation on the batch's best committed score (or the
  1774	        // parent's when nothing committed — still an observation).
  1775	        let observed = best_committed
  1776	            .map(|(_, score)| score)
  1777	            .unwrap_or_else(|| parent_score(&self.commit_state, done.parent));
  1778	        let observed_node = best_committed.map_or(done.parent, |(node, _)| node);
  1779	        self.observe_score(observed_node, observed);
  1780	        self.maybe_rebin().await?;
  1781	
  1782	        if let Some(goal) = outcome.goal_node {
  1783	            if !self.goal_nodes.contains(&goal) {
  1784	                self.goal_nodes.push(goal);
  1785	            }
  1786	            let score = self
  1787	                .commit_state
  1788	                .tree
  1789	                .get(goal)
  1790	                .map(|record| record.score.get())
  1791	                .unwrap_or_default();
  1792	            self.emitter.emit(
  1793	                ts,
  1794	                "goal-reached",
  1795	                events::goal_reached_payload(goal, score),
  1796	            );
  1797	            return Ok(Some(goal));
  1798	        }
  1799	        Ok(None)
  1800	    }
  1801	
  1802	    /// Re-dispatches a surviving WAL intent. The WAL entry already exists;
```

### crates/orch-server/src/experiment.rs (1888–2000)

```text
  1888	                            fb_meta: None,
  1889	                        }
  1890	                    })
  1891	                    .collect(),
  1892	            )
  1893	            .await?
  1894	        };
  1895	
  1896	        self.crash_check(CrashPoint::BeforeCommitOwnerCheck)?;
  1897	        self.ensure_checkpoint_owner("node-commit").await?;
  1898	        let mut transition = BatchCapture::load(
  1899	            &self.store,
  1900	            &self.retry,
  1901	            &self.cfg.experiment_id,
  1902	            done.seq,
  1903	            done.parent,
  1904	            scorable
  1905	                .iter()
  1906	                .zip(&results)
  1907	                .map(|(job, result)| (job.job_idx, result.state_hash)),
  1908	        )
  1909	        .await?;
  1910	
  1911	        for (&index, observation) in transition.observations() {
  1912	            if observation.saw_unresolved {
  1913	                self.emit_duplicate_transition(&done, index, observation.state_hash, None);
  1914	            }
  1915	            if let Some(matched) = observation.matched {
  1916	                self.emit_duplicate_transition(&done, index, observation.state_hash, Some(matched));
  1917	            }
  1918	        }
  1919	
  1920	        let rules = CommitRules::from_config(&self.cfg.config);
  1921	        let parent = done.parent;
  1922	        let parent_score_value = parent_score(&self.commit_state, parent);
  1923	        let ts = self.expansions;
  1924	        let mut committed_count = 0u64;
  1925	        let mut discarded_count = 0u64;
  1926	        let mut best_committed: Option<(NodeId, f64)> = None;
  1927	        let mut goal_node: Option<NodeId> = None;
  1928	        let mut all_duplicate = !scorable.is_empty();
  1929	
  1930	        for (index, (job, result)) in scorable.iter().zip(&results).enumerate() {
  1931	            if index > 0 && index == scorable.len() / 2 {
  1932	                self.crash_check(CrashPoint::MidBatchCommit)?;
  1933	            }
  1934	            let capture = job.capture.as_ref().expect("scorable");
  1935	            let hash = result.state_hash;
  1936	            let cell = result.novelty_detail.cell_key;
  1937	
  1938	            // Adoption: this exact child row already exists (same parent,
  1939	            // same producing burst, same state hash).
  1940	            if let Some(&existing) = self.node_bursts.get(&(parent, job.burst.burst.burst_id)) {
  1941	                let adopted = self.commit_state.tree.get(existing).is_some_and(|record| {
  1942	                    record.parent == Some(parent) && record.state_hash == hash
  1943	                });
  1944	                if adopted {
  1945	                    all_duplicate = false;
  1946	                    committed_count += 1;
  1947	                    self.pending_scorer_commits.push(CommittedState {
  1948	                        state_hash: hash,
  1949	                        cell_key: cell,
  1950	                    });
  1951	                    let record = self
  1952	                        .commit_state
  1953	                        .tree
  1954	                        .get(existing)
  1955	                        .expect("adopted node in tree");
  1956	                    if best_committed.is_none_or(|(_, best)| record.score.get() > best) {
  1957	                        best_committed = Some((existing, record.score.get()));
  1958	                    }
  1959	                    if record.goal && goal_node.is_none() {
  1960	                        goal_node = Some(existing);
  1961	                    }
  1962	                    continue;
  1963	                }
  1964	            }
  1965	
  1966	            let prune = result.prune || job.verdict == JobVerdict::GuestHang;
  1967	            let duplicate = self.commit_state.seen.get(hash).is_some();
  1968	            let novelty =
  1969	                Novelty::new(self.commit_state.cell_mirror.novelty(cell)).map_err(|error| {
  1970	                    ClientError::new(ClientErrorKind::Internal, format!("novelty: {error}"))
  1971	                })?;
  1972	            let payload = NodePayload::new(
  1973	                capture.snapshot,
  1974	                result.progress_score,
  1975	                novelty,
  1976	                cell,
  1977	                hash,
  1978	                result.stage,
  1979	                capture.frame_counter,
  1980	            );
  1981	
  1982	            if prune {
  1983	                all_duplicate = false;
  1984	                match rules.prune_action {
  1985	                    orch_core::types::PruneAction::Drop => {
  1986	                        discarded_count += 1;
  1987	                    }
  1988	                    orch_core::types::PruneAction::Exhausted => {
  1989	                        let node_id = self
  1990	                            .commit_state
  1991	                            .tree
  1992	                            .insert_child(parent, payload)
  1993	                            .map_err(|error| {
  1994	                                ClientError::new(
  1995	                                    ClientErrorKind::Internal,
  1996	                                    format!("replay insert failed: {error:?}"),
  1997	                                )
  1998	                            })?;
  1999	                        self.commit_state.ensure_tracking(node_id);
  2000	                        self.commit_state.tree.mark_pruned(node_id).ok();
```

### crates/orch-server/src/experiment.rs (2166–2280)

```text
  2166	                "node-pruned",
  2167	                events::node_pruned_payload(parent, PruneReason::FrontierEvict, None),
  2168	            );
  2169	        }
  2170	
  2171	        self.replay_pending_commits().await?;
  2172	        transition
  2173	            .seal(&self.store, &self.retry, self.ckpt_generation)
  2174	            .await?;
  2175	        self.expansions += 1;
  2176	        self.commits_since_checkpoint += 1;
  2177	        self.emitter.emit(
  2178	            ts,
  2179	            "batch-completed",
  2180	            events::batch_completed_payload(done.seq, parent, committed_count, discarded_count),
  2181	        );
  2182	        let observed = best_committed
  2183	            .map(|(_, score)| score)
  2184	            .unwrap_or_else(|| parent_score(&self.commit_state, parent));
  2185	        let observed_node = best_committed.map_or(parent, |(node, _)| node);
  2186	        self.observe_score(observed_node, observed);
  2187	        self.maybe_rebin().await?;
  2188	
  2189	        if let Some(goal) = goal_node {
  2190	            if !self.goal_nodes.contains(&goal) {
  2191	                self.goal_nodes.push(goal);
  2192	            }
  2193	            let score = self
  2194	                .commit_state
  2195	                .tree
  2196	                .get(goal)
  2197	                .map(|record| record.score.get())
  2198	                .unwrap_or_default();
  2199	            self.emitter.emit(
  2200	                ts,
  2201	                "goal-reached",
  2202	                events::goal_reached_payload(goal, score),
  2203	            );
  2204	            return Ok(Some(goal));
  2205	        }
  2206	        Ok(None)
  2207	    }
  2208	
  2209	    fn register_committed_child(
  2210	        &mut self,
  2211	        node_id: NodeId,
  2212	        job: &JobResult,
  2213	        _hash: orch_core::types::StateHash,
  2214	        _cell: orch_core::types::CellKey,
  2215	    ) {
  2216	        let capture = job.capture.as_ref().expect("scorable");
  2217	        self.runtimes.insert(
  2218	            node_id,
  2219	            NodeRuntime {
  2220	                snapshot: capture.snapshot,
  2221	                class: capture.determinism_class.clone(),
  2222	            },
  2223	        );
  2224	        // register_committed_child parent context: the tree row itself.
  2225	        if let Some(record) = self.commit_state.tree.get(node_id) {
  2226	            if let Some(parent) = record.parent {
  2227	                self.node_bursts
  2228	                    .insert((parent, job.burst.burst.burst_id), node_id);
  2229	            }
  2230	        }
  2231	    }
  2232	
  2233	    fn observe_score(&mut self, node: NodeId, score_value: f64) {
  2234	        let ts = self.expansions;
  2235	        let previous_best = self.best_score;
  2236	        let previous_level = self.ladder.level();
  2237	        let Ok(score) = Score::new(score_value) else {
  2238	            return;
  2239	        };
  2240	        let observation = self.stall.observe(score);
  2241	        if observation.improved
  2242	            && previous_best.is_none_or(|best| observation.best_score.get() > best)
  2243	        {
  2244	            self.best_node = Some(node);
  2245	            self.emitter.emit(
  2246	                ts,
  2247	                "best-score-improved",
  2248	                events::best_score_improved_payload(
  2249	                    node,
  2250	                    observation.best_score.get(),
  2251	                    previous_best.unwrap_or(0.0),
  2252	                ),
  2253	            );
  2254	        }
  2255	        self.best_score = Some(observation.best_score.get());
  2256	        if observation.completed_new_window {
  2257	            self.emitter.emit(
  2258	                ts,
  2259	                "stall-detected",
  2260	                events::stall_detected_payload(
  2261	                    observation.observations_since_improvement,
  2262	                    self.cfg.config.plateau.window_n,
  2263	                ),
  2264	            );
  2265	        }
  2266	        let snapshot = self.ladder.apply_stall_observation(observation);
  2267	        if snapshot.level != previous_level {
  2268	            self.emitter.emit(
  2269	                ts,
  2270	                "escalation-changed",
  2271	                events::escalation_changed_payload(snapshot.level.get(), previous_level.get()),
  2272	            );
  2273	        }
  2274	    }
  2275	
  2276	    /// L4 re-bin: recompile the coarsened map, reload it on the scorer with
  2277	    /// `rebin = true`, and reset the selection-side cell mirror. One-way
  2278	    /// within an experiment; SeenMap persists; the version rides the
  2279	    /// checkpoint.
  2280	    async fn maybe_rebin(&mut self) -> ClientResult<()> {
```

### crates/orch-server/src/experiment.rs (2414–2458)

```text
  2414	    async fn record_duplicate(
  2415	        &mut self,
  2416	        transition: &mut BatchCapture,
  2417	        done: &BatchResult,
  2418	        index: u32,
  2419	        hash: orch_core::types::StateHash,
  2420	        route: Option<NodeId>,
  2421	    ) -> ClientResult<()> {
  2422	        for matched in transition
  2423	            .record(
  2424	                &self.store,
  2425	                &self.retry,
  2426	                self.ckpt_generation,
  2427	                index,
  2428	                hash,
  2429	                route,
  2430	            )
  2431	            .await?
  2432	        {
  2433	            self.emit_duplicate_transition(done, index, hash, matched);
  2434	        }
  2435	        Ok(())
  2436	    }
  2437	
  2438	    fn emit_duplicate_transition(
  2439	        &mut self,
  2440	        done: &BatchResult,
  2441	        job_idx: u32,
  2442	        hash: orch_core::types::StateHash,
  2443	        matched: Option<NodeId>,
  2444	    ) {
  2445	        self.emitter.emit(
  2446	            self.expansions,
  2447	            "duplicate-transition",
  2448	            events::duplicate_transition_payload(
  2449	                &self.cfg.experiment_id,
  2450	                done.parent,
  2451	                matched,
  2452	                hash,
  2453	                done.seq,
  2454	                job_idx,
  2455	            ),
  2456	        );
  2457	    }
  2458	
```

### crates/orch-server/src/experiment.rs (2514–2552)

```text
  2514	    fn effective_checkpoint_seq(&self) -> u64 {
  2515	        self.replay_queue
  2516	            .front()
  2517	            .map_or(self.batch_seq, |intent| intent.seq)
  2518	    }
  2519	
  2520	    async fn maybe_checkpoint(&mut self) -> ClientResult<()> {
  2521	        let cadence = &self.cfg.config.checkpoint;
  2522	        let due_commits =
  2523	            cadence.every_commits > 0 && self.commits_since_checkpoint >= cadence.every_commits;
  2524	        let due_time = cadence.every_seconds > 0
  2525	            && self.last_checkpoint_at.elapsed()
  2526	                >= Duration::from_secs(u64::from(cadence.every_seconds));
  2527	        if due_commits || due_time {
  2528	            self.checkpoint().await?;
  2529	        }
  2530	        Ok(())
  2531	    }
  2532	
  2533	    async fn checkpoint(&mut self) -> ClientResult<()> {
  2534	        // Lockstep: the C stage scores serially in this task, so there are
  2535	        // no in-flight ScoreBatch calls here by construction (drain happened
  2536	        // upstream for pause/stop paths).
  2537	        let checkpoint_id = format!("ckpt-{}", self.expansions);
  2538	        self.crash_check(CrashPoint::BeforeCheckpointArchive)?;
  2539	        self.replay_pending_commits().await?;
  2540	        let scorer = self.scorer.clone();
  2541	        let archive_request = CheckpointArchiveRequest {
  2542	            experiment_id: self.cfg.experiment_id.clone(),
  2543	            checkpoint_id: checkpoint_id.clone(),
  2544	        };
  2545	        let mut archive = retry_rpc(&self.retry, || {
  2546	            scorer.checkpoint_archive(archive_request.clone())
  2547	        })
  2548	        .await?;
  2549	        if archive.archive_seq != self.scorer_archive_seq {
  2550	            // A straggler landed: re-issue with the same id (idempotent by
  2551	            // overwrite).
  2552	            archive = retry_rpc(&self.retry, || {
```

### crates/orch-server/src/experiment.rs (2638–2721)

```text
  2638	    fn build_checkpoint(
  2639	        &self,
  2640	        checkpoint_id: &str,
  2641	        archive_ref: &str,
  2642	        archive_seq: u64,
  2643	    ) -> ClientResult<CheckpointV1> {
  2644	        let mut frontier_entries = Vec::new();
  2645	        for id in self.commit_state.frontier.deterministic_entries() {
  2646	            let record = self.commit_state.tree.get(id).ok_or_else(|| {
  2647	                ClientError::new(ClientErrorKind::Internal, "frontier node missing from tree")
  2648	            })?;
  2649	            frontier_entries.push(FrontierEntry {
  2650	                node: id,
  2651	                visits: record.visits,
  2652	                exhausted: record.exhausted,
  2653	                consecutive_all_dup: u16::try_from(
  2654	                    self.commit_state.all_duplicate_streak(id).unwrap_or(0),
  2655	                )
  2656	                .unwrap_or(u16::MAX),
  2657	            });
  2658	        }
  2659	        let seen = self.commit_state.seen.sorted_entries();
  2660	
  2661	        let knobs = PlateauKnobs::from_plateau_config(&self.cfg.config.plateau);
  2662	        Ok(CheckpointV1 {
  2663	            version: orch_checkpoint::CHECKPOINT_VERSION,
  2664	            experiment_id: self.cfg.experiment_id.clone(),
  2665	            config_hash: self.cfg.config_hash,
  2666	            last_committed_node: NodeId::new(
  2667	                self.commit_state.tree.next_id().get().saturating_sub(1),
  2668	            ),
  2669	            batch_seq: self.effective_checkpoint_seq(),
  2670	            expansions: self.expansions,
  2671	            budgets_used: BudgetsUsed {
  2672	                nodes: self.commit_state.tree.len() as u64,
  2673	                wall_clock_s: self.started_at.elapsed().as_secs(),
  2674	                guest_instructions: self.guest_instructions_used,
  2675	                expansions: self.expansions,
  2676	            },
  2677	            rng: RngCheckpoint {
  2678	                seed: self.cfg.config.seed,
  2679	            },
  2680	            frontier: frontier_entries,
  2681	            scorer_archive_ref: archive_ref.to_owned(),
  2682	            scorer_archive_seq: archive_seq,
  2683	            scorer_checkpoint_id: checkpoint_id.to_owned(),
  2684	            feature_map_version: self.ladder.feature_map_version(),
  2685	            feature_map_hash: self.bringup.feature_map_hash,
  2686	            scoring_program_hash: self.bringup.scoring_program_hash,
  2687	            synth_config_fingerprint: self
  2688	                .fingerprint
  2689	                .map_or([0u8; 32], ConfigFingerprint::into_bytes),
  2690	            cell_mirror: self.commit_state.cell_mirror.sorted_counts(),
  2691	            seen,
  2692	            // knobs_in_effect is deliberately write-only: resume re-derives
  2693	            // knobs from the config (pinned by config_hash), and the copy in
  2694	            // the checkpoint exists for forensics — a checkpoint must be
  2695	            // interpretable without the config document (review suggestion,
  2696	            // documented rather than dropped to keep the golden format).
  2697	            plateau: PlateauCheckpoint {
  2698	                best_score: self.best_score,
  2699	                observations: self.stall.observations(),
  2700	                observations_since_improvement: self.stall.observations_since_improvement(),
  2701	                completed_stall_windows: self.stall.completed_stall_windows(),
  2702	                level: self.ladder.level().get(),
  2703	                knobs_in_effect: PlateauKnobsInEffect {
  2704	                    window_n: knobs.window_n,
  2705	                    epsilon_s: knobs.epsilon_s,
  2706	                    burst_len_factor: knobs.ladder.burst_len_factor,
  2707	                    temp_factor: knobs.ladder.temp_factor,
  2708	                    macro_weight_hot: knobs.ladder.macro_weight_hot,
  2709	                    backtrack_kappa: knobs.ladder.backtrack_kappa,
  2710	                    backtrack_depth_quantile: knobs.ladder.backtrack_depth_quantile,
  2711	                    radius_factor: knobs.ladder.radius_factor,
  2712	                    max_level: knobs.ladder.max_level.get(),
  2713	                },
  2714	            },
  2715	            goal_nodes: self.goal_nodes.clone(),
  2716	            status: self.status,
  2717	        })
  2718	    }
  2719	}
  2720	
  2721	// ── helpers ─────────────────────────────────────────────────────────────────
```
