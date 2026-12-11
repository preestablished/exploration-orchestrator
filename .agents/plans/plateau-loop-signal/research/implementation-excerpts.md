
### crates/orch-server/src/transition_log.rs (27–50)

```text
    27	#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    28	pub(crate) struct TransitionFormatV1 {
    29	    pub version: u8,
    30	    pub experiment_id: String,
    31	}
    32	
    33	#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    34	pub(crate) struct TransitionBatchV1 {
    35	    pub version: u8,
    36	    pub experiment_id: String,
    37	    pub batch_seq: u64,
    38	    pub parent: NodeId,
    39	    pub observations: BTreeMap<u32, DuplicateObservation>,
    40	    pub sealed: bool,
    41	}
    42	
    43	#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    44	pub(crate) struct DuplicateObservation {
    45	    pub state_hash: StateHash,
    46	    pub matched: Option<NodeId>,
    47	    pub saw_unresolved: bool,
    48	}
    49	
    50	#[derive(Debug, PartialEq, Eq)]
```

### crates/orch-server/src/transition_log.rs (391–450)

```text
   391	    pub fn observations(&self) -> &BTreeMap<u32, DuplicateObservation> {
   392	        self.stored
   393	            .as_ref()
   394	            .map_or(&self.empty.observations, |(batch, _)| &batch.observations)
   395	    }
   396	
   397	    pub fn verify(&self, index: u32, hash: StateHash) -> ClientResult<()> {
   398	        verify_observation(self.observations(), index, hash).map_err(write_error)
   399	    }
   400	
   401	    pub async fn record(
   402	        &mut self,
   403	        store: &impl AsyncStore,
   404	        retry: &RetryPolicy,
   405	        owner: Option<MetadataGeneration>,
   406	        index: u32,
   407	        hash: StateHash,
   408	        matched: Option<NodeId>,
   409	    ) -> ClientResult<Vec<Option<NodeId>>> {
   410	        self.verify(index, hash)?;
   411	        let previous = self.observations().get(&index);
   412	        let emit_unresolved = matched.is_none() && !previous.is_some_and(|obs| obs.saw_unresolved);
   413	        let emit_match = matched.is_some() && previous.and_then(|obs| obs.matched).is_none();
   414	        self.merge(store, retry, owner, |batch| {
   415	            verify_observation(&batch.observations, index, hash)?;
   416	            let observation = batch
   417	                .observations
   418	                .entry(index)
   419	                .or_insert(DuplicateObservation {
   420	                    state_hash: hash,
   421	                    matched,
   422	                    saw_unresolved: matched.is_none(),
   423	                });
   424	            observation.saw_unresolved |= matched.is_none();
   425	            observation.matched = observation.matched.or(matched);
   426	            Ok(())
   427	        })
   428	        .await?;
   429	        let mut projections = Vec::new();
   430	        if emit_unresolved {
   431	            projections.push(None);
   432	        }
   433	        if emit_match {
   434	            projections.push(self.observations()[&index].matched);
   435	        }
   436	        Ok(projections)
   437	    }
   438	
   439	    pub async fn seal(
   440	        &mut self,
   441	        store: &impl AsyncStore,
   442	        retry: &RetryPolicy,
   443	        owner: Option<MetadataGeneration>,
   444	    ) -> ClientResult<()> {
   445	        self.merge(store, retry, owner, |batch| {
   446	            batch.sealed = true;
   447	            Ok(())
   448	        })
   449	        .await
   450	    }
```

### crates/orch-core/src/policy/mod.rs (64–102)

```text
    64	pub struct PolicyContext<'a> {
    65	    pub tree: &'a Tree,
    66	    pub frontier: &'a Frontier,
    67	    pub mirror: &'a CellMirror,
    68	    pub plateau: &'a PlateauKnobs,
    69	    pub selection: &'a SelectionConfig,
    70	    /// L3 escalation: shallow candidates (depth at or below the configured
    71	    /// quantile of frontier depths) get a `kappa * novelty` priority bonus.
    72	    pub backtrack: Option<BacktrackKnobs>,
    73	}
    74	
    75	impl<'a> PolicyContext<'a> {
    76	    #[must_use]
    77	    pub const fn new(
    78	        tree: &'a Tree,
    79	        frontier: &'a Frontier,
    80	        mirror: &'a CellMirror,
    81	        plateau: &'a PlateauKnobs,
    82	        selection: &'a SelectionConfig,
    83	    ) -> Self {
    84	        Self {
    85	            tree,
    86	            frontier,
    87	            mirror,
    88	            plateau,
    89	            selection,
    90	            backtrack: None,
    91	        }
    92	    }
    93	
    94	    /// Applies the L3 backtrack bonus during candidate scoring.
    95	    #[must_use]
    96	    pub const fn with_backtrack(mut self, backtrack: Option<BacktrackKnobs>) -> Self {
    97	        self.backtrack = backtrack;
    98	        self
    99	    }
   100	
   101	    pub fn candidate_snapshots(&self) -> PolicyResult<Vec<CandidateSnapshot>> {
   102	        candidate_snapshots(self)
```

### crates/orch-core/src/policy/mod.rs (208–241)

```text
   208	            .tree
   209	            .get(id)
   210	            .expect("frontier candidates exist in tree");
   211	        let novelty = context.mirror.novelty(record.cell);
   212	        ensure_finite("candidate.novelty", novelty)?;
   213	
   214	        let terms = PriorityTerms::new(
   215	            normalized_scores[index],
   216	            novelty,
   217	            visit_penalty(record.visits)?,
   218	            depth_penalty(record.depth)?,
   219	        );
   220	        let mut priority = terms.weighted_priority(context.selection)?;
   221	        if let Some((kappa, cutoff_depth)) = backtrack_cutoff {
   222	            if record.depth <= cutoff_depth {
   223	                priority += kappa * novelty;
   224	                ensure_finite("priority.backtrack", priority)?;
   225	            }
   226	        }
   227	        snapshots.push(CandidateSnapshot {
   228	            id,
   229	            parent: record.parent,
   230	            depth: record.depth,
   231	            visits: record.visits,
   232	            children: record.children,
   233	            cell: record.cell,
   234	            stage: record.stage,
   235	            raw_score: raw_scores[index],
   236	            priority,
   237	            priority_terms: terms,
   238	        });
   239	    }
   240	
   241	    Ok(snapshots)
```

### crates/orch-core/src/policy/ucb.rs (73–88)

```text
    73	pub(crate) fn ucb_value(
    74	    candidate: &CandidateSnapshot,
    75	    total_expansions: u64,
    76	    ucb_c: f64,
    77	) -> PolicyResult<f64> {
    78	    validate_ucb_c(ucb_c)?;
    79	    ensure_finite("candidate.priority", candidate.priority)?;
    80	
    81	    let effective_total = total_expansions.max(2) as f64;
    82	    let visit_denominator = u64::from(candidate.visits).saturating_add(1) as f64;
    83	    let exploration = ucb_c * libm::sqrt(libm::log(effective_total) / visit_denominator);
    84	    ensure_finite("ucb.exploration", exploration)?;
    85	
    86	    let value = candidate.priority + exploration;
    87	    ensure_finite("ucb.value", value)?;
    88	    Ok(value)
```

### crates/orch-checkpoint/src/lib.rs (155–200)

```text
   155	            Self::Mismatch(detail) => write!(formatter, "checkpoint mismatch: {detail}"),
   156	        }
   157	    }
   158	}
   159	
   160	impl std::error::Error for CheckpointError {}
   161	
   162	pub fn encode_checkpoint(checkpoint: &CheckpointV1) -> Result<Vec<u8>, CheckpointError> {
   163	    if checkpoint.version != CHECKPOINT_VERSION {
   164	        return Err(CheckpointError::Encode(format!(
   165	            "unsupported checkpoint version {}",
   166	            checkpoint.version
   167	        )));
   168	    }
   169	    validate_sorted(checkpoint).map_err(CheckpointError::Encode)?;
   170	    postcard::to_allocvec(checkpoint).map_err(|error| CheckpointError::Encode(error.to_string()))
   171	}
   172	
   173	/// Decodes and verifies version + experiment id + config hash.
   174	pub fn decode_checkpoint(
   175	    bytes: &[u8],
   176	    expected_experiment_id: &str,
   177	    expected_config_hash: &[u8; 32],
   178	) -> Result<CheckpointV1, CheckpointError> {
   179	    let checkpoint: CheckpointV1 =
   180	        postcard::from_bytes(bytes).map_err(|error| CheckpointError::Decode(error.to_string()))?;
   181	    if checkpoint.version != CHECKPOINT_VERSION {
   182	        return Err(CheckpointError::Mismatch(format!(
   183	            "checkpoint version {} != supported {CHECKPOINT_VERSION}",
   184	            checkpoint.version
   185	        )));
   186	    }
   187	    if checkpoint.experiment_id != expected_experiment_id {
   188	        return Err(CheckpointError::Mismatch(format!(
   189	            "checkpoint experiment '{}' != requested '{expected_experiment_id}'",
   190	            checkpoint.experiment_id
   191	        )));
   192	    }
   193	    if checkpoint.config_hash != *expected_config_hash {
   194	        return Err(CheckpointError::Mismatch(
   195	            "checkpoint config_hash does not match the supplied config".to_owned(),
   196	        ));
   197	    }
   198	    validate_sorted(&checkpoint).map_err(CheckpointError::Decode)?;
   199	    Ok(checkpoint)
   200	}
```

### crates/orch-server/tests/plateau_ladder.rs (64–109)

```text
    64	async fn ladder_unsticks_the_corridor_and_the_control_fails_the_budget() {
    65	    let seed = 0x001A_DDE4;
    66	
    67	    // Both arms share the budget; the assertion is the *relative* gap, not
    68	    // a co-tuned cliff (review finding): the ladder run must reach the goal
    69	    // inside the budget the control exhausts, with clear headroom.
    70	    let (control, _) = run_corridor(seed, 0).await;
    71	    assert_ne!(
    72	        control.state,
    73	        ExperimentState::GoalReached,
    74	        "max_level=0 control must fail the budget: {control:?}"
    75	    );
    76	
    77	    let (ladder, sink) = run_corridor(seed, 4).await;
    78	    assert_eq!(
    79	        ladder.state,
    80	        ExperimentState::GoalReached,
    81	        "ladder run must unstick: {ladder:?}"
    82	    );
    83	    // Headroom: the ladder solved with at least 15% of the shared budget
    84	    // unspent, so the pass/fail gap is not a single-expansion cliff (the
    85	    // control side carries the same margin by construction).
    86	    let budget = corridor_config(seed, 4).config.budgets.max_expansions;
    87	    assert!(
    88	        ladder.expansions * 100 <= budget * 85,
    89	        "ladder must clear the budget with headroom: {} of {budget}",
    90	        ladder.expansions
    91	    );
    92	
    93	    // Escalation assertions (review finding: `contains(&1)` alone was
    94	    // weaker than the claimed L0 -> L1 -> ... path). Levels reset to L0 on
    95	    // improvement, so the raw sequence legitimately restarts; within a
    96	    // stall episode each escalation climbs exactly one level.
    97	    let levels: Vec<u64> = {
    98	        let sink = sink.0.lock().expect("sink");
    99	        sink.events_of_type("escalation-changed")
   100	            .iter()
   101	            .map(
   102	                |event| match event.payload.get("level").expect("level field") {
   103	                    orch_clients::observatory::PayloadValue::U64(level) => *level,
   104	                    other => panic!("unexpected level payload: {other:?}"),
   105	                },
   106	            )
   107	            .collect()
   108	    };
   109	    assert!(
```
