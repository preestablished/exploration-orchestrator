#[allow(dead_code)]
#[path = "support/loop_fixture.rs"]
mod loop_fixture;
mod support;
use loop_fixture::{ScriptedScorer, Verdict};
use orch_core::types::OnGoal;
use orch_fakes::grid::GridWorld;
use orch_sched::ports::SyncAdapter;
use orch_server::{
    experiment::ExperimentRunner,
    graph_export::export_graph,
    graph_schema::*,
    loop_analysis::{analyze, load_graph},
    report_json::LoopReportV1,
};
use serde_json::{json, Value};
use support::{config_hash, runner_config, sources, FakeWorld, SharedSink};

#[tokio::test(start_paused = true)]
async fn runner_store_roundtrip_preserves_every_fact_and_provenance() {
    for unresolved in [false, true] {
        let world = FakeWorld::new(GridWorld::three_room());
        let mut cfg = runner_config(0x5eed);
        cfg.config.burst.k_per_expansion = 2;
        cfg.config.budgets.max_expansions = 2;
        cfg.config.on_goal = OnGoal::Continue;
        cfg.config.selection.max_visits_per_node = 1;
        cfg.config_hash = config_hash(&cfg.config);
        let scorer = ScriptedScorer {
            inner: world.scorer.service().lock().await.clone(),
            script: [
                ("0", Verdict::keep(1, 0.0)),
                ("b0-j0", Verdict::keep(2, 10.0)),
                ("b0-j1", Verdict::duplicate(if unresolved { 3 } else { 1 })),
                ("b1-j0", Verdict::duplicate(1)),
                ("b1-j1", Verdict::duplicate(if unresolved { 3 } else { 1 })),
            ]
            .into_iter()
            .collect(),
            malformed: None,
            reject_rebin: false,
        };
        let (runner, _, _) = ExperimentRunner::start(
            cfg.clone(),
            sources(),
            world.hypervisor.clone(),
            SyncAdapter::new(scorer),
            world.store.clone(),
            world.synth.clone(),
            SharedSink::default(),
            None,
        )
        .await
        .unwrap();
        runner.run().await.unwrap();
        let handle = world.store.service();
        let store = handle.lock().await;
        for bound in [None, Some(4)] {
            let original =
                load_graph(&*store, &cfg.experiment_id, &cfg.config_hash, bound).unwrap();
            let graph = export_graph(&*store, &cfg.experiment_id, &cfg.config_hash, bound).unwrap();
            let bytes = graph.bytes().unwrap();
            assert_eq!(
                bytes,
                export_graph(&*store, &cfg.experiment_id, &cfg.config_hash, bound)
                    .unwrap()
                    .bytes()
                    .unwrap()
            );
            let roundtrip = ExplorationGraphV1::parse(&bytes)
                .unwrap()
                .to_graph_input()
                .unwrap();
            assert_eq!(original, roundtrip);
            assert_eq!(analyze(&original), analyze(&roundtrip));
            assert!(graph.nodes.iter().all(|n| n.snapshot_ref.is_some()));
            assert!(graph
                .nodes
                .iter()
                .filter(|n| n.parent.is_some())
                .all(|n| n.input_log_ref.is_some()));
            assert!(graph
                .edges
                .iter()
                .filter(|e| e.kind == EdgeKind::Tree)
                .all(|e| e.label.is_some() && e.batch_seq.is_some() && e.job_idx.is_some()));
            assert!(graph
                .edges
                .iter()
                .filter(|e| e.kind == EdgeKind::Duplicate)
                .all(|e| e.label.is_some()));
            assert_eq!(
                original.observations.iter().any(|o| o.matched.is_none()),
                unresolved
            );
            if bound.is_some() {
                assert_eq!(graph.coverage.missing_batches, vec![2, 3]);
            }
            let report = LoopReportV1::from_report(&graph, &analyze(&original)).unwrap();
            assert!(report.interpretation.termination_reason.is_none());
            assert!(report.interpretation.collapse_runs.is_none());
        }
    }
}
fn golden() -> ExplorationGraphV1 {
    ExplorationGraphV1::parse(include_bytes!("fixtures/graph-v1/corridor.json")).unwrap()
}
#[test]
fn schema_and_report_goldens() {
    let g = golden();
    assert_eq!(
        g.bytes().unwrap(),
        include_bytes!("fixtures/graph-v1/corridor.json")
    );
    let r = analyze(&g.to_graph_input().unwrap());
    assert_eq!(r.cyclic_sccs.len(), 1);
    assert_eq!(r.unresolved_diagnostics.len(), 1);
    assert_eq!(r.counts.unique_job_keys, 2);
    assert_eq!(r.counts.resolved_keys, 1);
    assert_eq!(r.attractor_candidates.len(), 1);
    assert!(r.attractor_candidates[0].has_unresolved_outgoing);
    let dto = LoopReportV1::from_report(&g, &r).unwrap();
    if std::env::var_os("WRITE_SYNTHETIC_REPORT_GOLDEN").is_some() {
        std::fs::write(
            "tests/fixtures/graph-v1/corridor-report.json",
            dto.bytes().unwrap(),
        )
        .unwrap();
    }
    assert_eq!(
        dto.bytes().unwrap(),
        include_bytes!("fixtures/graph-v1/corridor-report.json")
    );
}
#[test]
fn checked_conversion_rejects_malformed_documents() {
    let base: Value =
        serde_json::from_slice(include_bytes!("fixtures/graph-v1/corridor.json")).unwrap();
    let mut variants = Vec::new();
    let mut push = |v| variants.push(v);
    let mut x = base.clone();
    x["schema_version"] = json!(2);
    push(x);
    let mut x = base.clone();
    x["nodes"][1]["id"] = json!(0);
    push(x);
    let mut x = base.clone();
    x["nodes"][1]["parent"] = json!(99);
    push(x);
    let mut x = base.clone();
    x["nodes"][1]["depth"] = json!(0);
    push(x);
    let mut x = base.clone();
    x["nodes"][1]["state_hash"] = json!("bad");
    push(x);
    let mut x = base.clone();
    x["nodes"][1]["status"] = json!("other");
    push(x);
    let mut x = base.clone();
    x["edges"][0]["state_hash"] = json!(Hex32([9; 32]).hex());
    push(x);
    let mut x = base.clone();
    x["edges"][1]["to"] = json!(99);
    push(x);
    let mut x = base.clone();
    x["edges"][2]["job_idx"] = json!(0);
    push(x);
    let mut x = base.clone();
    x["coverage"]["sealed_batch_count"] = json!(99);
    push(x);
    let mut x = base.clone();
    x["coverage"]["missing_batches"] = json!([0]);
    push(x);
    let mut x = base.clone();
    x["nodes"][0]["attrs"] = json!({"float":1.1});
    push(x);
    let mut x = base.clone();
    x["nodes"][0]["extra"] = json!(1);
    push(x);
    let mut x = base.clone();
    x["edges"].as_array_mut().unwrap().remove(0);
    push(x);
    for x in variants {
        assert!(ExplorationGraphV1::parse(&serde_json::to_vec(&x).unwrap()).is_err());
    }
    for text in [
        r#"{"schema_version":1,"schema_version":1}"#,
        r#"{"attrs":{"a":1,"a":1}}"#,
        r#"{"selection_log":[{"attrs":{"a":1,"\u0061":2}}]}"#,
        r#"{"source":{"kind":"store","kind":"trace"}}"#,
    ] {
        assert!(parse_strict::<Json>(text.as_bytes()).is_err());
    }
}
