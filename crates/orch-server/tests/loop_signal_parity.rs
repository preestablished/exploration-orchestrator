//! Common chronological transcript fixture for the pinned base and branch.

#[allow(dead_code)]
#[path = "support/loop_fixture.rs"]
mod loop_fixture;
mod support;

use loop_fixture::{ScriptedScorer, Verdict};
use orch_checkpoint::{decode_checkpoint, ExperimentState};
use orch_clients::{
    input_synth::*,
    observatory::{EventEnvelope, EventSink, PayloadValue},
    snapshot_store::{
        GetMetadataRequest, MetadataKey, OrderBy, QueryNodesRequest, SnapshotStoreClient,
    },
    ClientResult,
};
use orch_core::types::{OnGoal, PolicyKind};
use orch_driver::node_attrs::decode_node_attrs;
use orch_fakes::{grid::GridWorld, synth::FakeSynth};
use orch_sched::ports::SyncAdapter;
use orch_server::experiment::ExperimentRunner;
use std::{
    fmt::Write as _,
    sync::{Arc, Mutex},
};
use support::{config_hash, runner_config, sources, FakeWorld, EXPERIMENT_ID};

#[derive(Default)]
struct Trace {
    lines: Vec<String>,
    proposals: u64,
    completions: u64,
    level: u64,
    acknowledged: u64,
}

#[derive(Clone, Default)]
struct Sink(Arc<Mutex<Trace>>);

impl EventSink for Sink {
    fn emit(&mut self, envelope: EventEnvelope) -> ClientResult<()> {
        let mut trace = self.0.lock().unwrap();
        if envelope.event_type == "escalation-changed" {
            let PayloadValue::U64(level) = envelope.payload["level"] else {
                panic!("missing escalation level");
            };
            trace.level = level;
        }
        if envelope.event_type == "batch-completed" {
            assert_eq!(
                envelope.payload["batch_seq"],
                PayloadValue::U64(trace.completions)
            );
            trace.completions += 1;
            assert_eq!(trace.completions, trace.proposals);
        }
        trace.lines.push(format!(
            "PARITY_EVENT {} {} {:?}",
            envelope.ts_logical, envelope.event_type, envelope.payload
        ));
        trace.acknowledged = envelope.seq;
        Ok(())
    }

    fn acked_seq(&self) -> ClientResult<u64> {
        Ok(self.0.lock().unwrap().acknowledged)
    }
}

struct RecordingSynth(FakeSynth, Sink);

impl InputSynthClient for RecordingSynth {
    fn load_macro_pack(
        &mut self,
        request: LoadMacroPackRequest,
    ) -> ClientResult<LoadMacroPackResponse> {
        self.0.load_macro_pack(request)
    }

    fn health(&self, request: HealthRequest) -> ClientResult<HealthResponse> {
        self.0.health(request)
    }

    fn mine_macros(&mut self, request: MineMacrosRequest) -> ClientResult<MineMacrosResponse> {
        self.0.mine_macros(request)
    }

    fn propose_bursts(
        &mut self,
        request: ProposeBurstsRequest,
    ) -> ClientResult<ProposeBurstsResponse> {
        let response = self.0.propose_bursts(request.clone())?;
        let mut trace = self.1 .0.lock().unwrap();
        let mut overrides = String::new();
        for byte in &request.config_overrides_yaml {
            write!(overrides, "{byte:02x}").unwrap();
        }
        let line = format!(
            "PARITY_INTENT {} {} {} {} {} {} {}",
            trace.proposals,
            request.node_context.node_id.get(),
            request.length_hint.get(),
            request.k,
            request.seed,
            trace.level,
            if overrides.is_empty() {
                "-"
            } else {
                &overrides
            }
        );
        trace.lines.push(line);
        trace.proposals += 1;
        Ok(response)
    }
}

#[tokio::test(start_paused = true)]
async fn flat_score_new_states_base_parity() {
    transcript(false).await;
}

#[tokio::test(start_paused = true)]
async fn recorded_loop_prefix_parity() {
    transcript(true).await;
}

async fn transcript(qualifying: bool) {
    let mut cfg = runner_config(0x5EED);
    cfg.config.burst.k_per_expansion = 16;
    cfg.config.burst.base_burst_len_frames = 120;
    cfg.config.burst.max_burst_len_frames = 600;
    cfg.config.budgets.max_expansions = 6;
    cfg.config.on_goal = OnGoal::Continue;
    cfg.config.selection.policy = PolicyKind::Ucb;
    cfg.config.selection.ucb_c = 0.0;
    cfg.config.selection.beta = 0.0;
    cfg.config.selection.gamma = 0.0;
    cfg.config.selection.delta = 0.0;
    cfg.config.plateau.window_n = 10;
    cfg.config.plateau.ladder.max_level = 4;
    cfg.config.checkpoint.every_seconds = u32::MAX;
    cfg.config_hash = config_hash(&cfg.config);

    let root = if qualifying { 200 } else { 1 };
    let mut script = std::collections::BTreeMap::from([("0", Verdict::keep(root, 0.0))]);
    for batch in 0..6 {
        for slot in 0..16 {
            let verdict = if !qualifying {
                Verdict::keep(root + 1 + batch * 16 + slot, 0.0)
            } else if batch == 0 && slot == 0 {
                Verdict::keep(root + 1, 1.0)
            } else if batch == 0 {
                Verdict::duplicate(root)
            } else {
                Verdict::duplicate(root + 1)
            };
            let name: &'static str = Box::leak(format!("b{batch}-j{slot}").into_boxed_str());
            script.insert(name, verdict);
        }
    }
    let grid = GridWorld::three_room();
    let world = FakeWorld::new(grid);
    let scorer = SyncAdapter::new(ScriptedScorer {
        inner: world.scorer.service().lock().await.clone(),
        script,
        malformed: None,
        reject_rebin: false,
    });
    let sink = Sink::default();
    let (runner, _, _) = ExperimentRunner::start(
        cfg.clone(),
        sources(),
        world.hypervisor.clone(),
        scorer,
        world.store.clone(),
        SyncAdapter::new(RecordingSynth(FakeSynth::new(), sink.clone())),
        sink.clone(),
        None,
    )
    .await
    .unwrap();
    let outcome = runner.run().await.unwrap();
    assert_eq!(
        outcome.state,
        ExperimentState::BudgetExhausted,
        "{outcome:?}"
    );
    {
        let trace = sink.0.lock().unwrap();
        assert_eq!((trace.proposals, trace.completions), (6, 6));
        for line in &trace.lines {
            println!("{line}");
        }
    }

    let service = world.store.service();
    let store = service.lock().await;
    let metadata = store
        .get_metadata(GetMetadataRequest {
            key: MetadataKey::checkpoint(EXPERIMENT_ID),
        })
        .unwrap();
    let checkpoint = decode_checkpoint(&metadata.value, EXPERIMENT_ID, &cfg.config_hash).unwrap();
    println!(
        "PARITY_CKPT {} {} {}",
        checkpoint.batch_seq, checkpoint.plateau.level, checkpoint.feature_map_version
    );
    let mut nodes = store
        .query_nodes(QueryNodesRequest {
            experiment_id: EXPERIMENT_ID.into(),
            statuses: Vec::new(),
            min_progress: None,
            max_progress: None,
            min_novelty: None,
            min_depth: None,
            max_depth: None,
            created_after: None,
            updated_after: None,
            order_by: OrderBy::CreatedAt,
            limit: None,
        })
        .unwrap()
        .nodes;
    nodes.sort_by_key(|node| node.node_id);
    for node in nodes {
        let attrs = decode_node_attrs(&node.attrs).unwrap();
        println!(
            "PARITY_NODE {:?}",
            (
                node.node_id,
                node.parent_node_id,
                attrs.synth.state_hash,
                node.status,
                node.visit_count,
                node.expand_count,
                node.progress_score,
                attrs.synth.cell_key
            )
        );
    }
}
