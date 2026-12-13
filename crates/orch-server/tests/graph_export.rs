#[allow(dead_code)]
#[path = "support/loop_fixture.rs"]
mod loop_fixture;
mod support;
use loop_fixture::{ScriptedScorer, Verdict};
use orch_clients::snapshot_store::{GetNodeRequest, SnapshotStoreClient};
use orch_core::types::{NodeId, OnGoal};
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
            for node in &graph.nodes {
                let original = store
                    .get_node(GetNodeRequest {
                        experiment_id: cfg.experiment_id.clone(),
                        node_id: NodeId(node.id),
                    })
                    .unwrap()
                    .node;
                assert_eq!(node.snapshot_ref, Some(Hex32(original.snapshot_ref.0)));
                assert_eq!(
                    node.input_log_ref,
                    original.input_log_id.map(|id| Hex32(*id.as_bytes()))
                );
            }
            let root = graph.nodes.iter().find(|n| n.id == 0).unwrap();
            let returned = graph
                .edges
                .iter()
                .find(|e| {
                    e.kind == EdgeKind::Duplicate && e.batch_seq == Some(1) && e.job_idx == Some(0)
                })
                .unwrap();
            assert_eq!(returned.to, Some(0));
            assert_eq!(returned.state_hash, root.state_hash);
            assert_ne!(returned.from, 0);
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
            let report = LoopReportV1::from_graph(&graph).unwrap();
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
    let dto = LoopReportV1::from_graph(&g).unwrap();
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
    x["coverage"]["missing_batches"] = json!([1]);
    x["coverage"]["sealed_batch_count"] = json!(1);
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
    for (case, x) in variants.into_iter().enumerate() {
        assert!(
            ExplorationGraphV1::parse(&serde_json::to_vec(&x).unwrap()).is_err(),
            "malformed case {case}: {x}"
        );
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

#[test]
fn attribute_nesting_preserves_writer_reader_roundtrips() {
    for depth in [119, 120, 121, 150] {
        let mut graph = golden();
        let mut value = Json::Null;
        for _ in 1..depth {
            value = Json::Array(vec![value]);
        }
        graph.nodes[0].attrs.insert("nested".into(), value);
        if depth <= 120 {
            let bytes = graph.bytes().unwrap();
            assert_eq!(ExplorationGraphV1::parse(&bytes).unwrap(), graph);
        } else {
            assert!(graph.bytes().is_err());
        }
    }
}

#[test]
fn schema_records_require_named_object_fields() {
    let base: Value =
        serde_json::from_slice(include_bytes!("fixtures/graph-v1/corridor.json")).unwrap();
    let mut variants = Vec::new();
    let mut g = base.clone();
    let n = &g["nodes"][0];
    g["nodes"][0] = json!([
        n["id"],
        n["parent"],
        n["depth"],
        n["state_hash"],
        n["snapshot_ref"],
        n["input_log_ref"],
        n["status"],
        n["expand_count"],
        n["attrs"]
    ]);
    variants.push(g);
    let mut g = base.clone();
    let e = &g["edges"][0];
    g["edges"][0] = json!([
        e["kind"],
        e["from"],
        e["to"],
        e["state_hash"],
        e["label"],
        e["batch_seq"],
        e["job_idx"],
        e["saw_unresolved"]
    ]);
    variants.push(g);
    let mut g = base.clone();
    let c = &g["coverage"];
    g["coverage"] = json!([
        c["checkpoint_status"],
        c["checkpoint_end_exclusive"],
        c["end_batch_exclusive"],
        c["missing_batches"],
        c["unsealed_batches"],
        c["sealed_batch_count"],
        c["node_row_count"],
        c["unknown_tail"]
    ]);
    variants.push(g);
    let mut g = base;
    g["selection_log"] = json!([[0, 0, null, {}]]);
    variants.push(g);
    for graph in variants {
        assert!(ExplorationGraphV1::parse(&serde_json::to_vec(&graph).unwrap()).is_err());
    }
}

#[test]
fn nesting_bound_applies_to_container_leaves_and_selection_records() {
    for depth in [120, 121] {
        let mut value = Json::Array(vec![]);
        for _ in 1..depth {
            value = Json::Array(vec![value]);
        }
        let mut graph = golden();
        graph.selection_log = Some(vec![SelectionRecordV1 {
            seq: 0,
            node_id: 0,
            label: None,
            attrs: std::collections::BTreeMap::from([("nested".into(), value)]),
        }]);
        if depth == 120 {
            assert_eq!(
                ExplorationGraphV1::parse(&graph.bytes().unwrap()).unwrap(),
                graph
            );
        } else {
            assert!(graph.bytes().is_err());
        }
    }
}

#[test]
fn version_gate_precedes_payload_rules_and_job_keys_are_unambiguous() {
    let future = br#"{"schema":"exploration-graph","schema_version":2,"future":1.5}"#;
    assert_eq!(
        ExplorationGraphV1::parse(future).unwrap_err().0,
        "invalid schema version"
    );
    let mut graph: Value =
        serde_json::from_slice(include_bytes!("fixtures/graph-v1/corridor.json")).unwrap();
    graph["edges"][1]["batch_seq"] = json!(0);
    graph["edges"][1]["job_idx"] = json!(0);
    assert_eq!(
        ExplorationGraphV1::parse(&serde_json::to_vec(&graph).unwrap())
            .unwrap_err()
            .0,
        "invalid duplicate job provenance"
    );
}

#[test]
fn enum_records_require_named_objects_too() {
    let base: Value =
        serde_json::from_slice(include_bytes!("fixtures/graph-v1/corridor.json")).unwrap();
    let mut source = base.clone();
    source["source"] = json!([
        "store",
        base["source"]["experiment_id"],
        base["source"]["config_hash"]
    ]);
    let mut edge = base.clone();
    edge["edges"][0]["label"] = json!(["choice", "synthetic"]);
    let mut selection = base;
    selection["selection_log"] =
        json!([{ "seq":0,"node_id":0,"label":["choice","synthetic"],"attrs":{} }]);
    for graph in [source, edge, selection] {
        assert!(ExplorationGraphV1::parse(&serde_json::to_vec(&graph).unwrap()).is_err());
    }
}

#[test]
fn enum_codecs_accept_only_strings() {
    let base: Value =
        serde_json::from_slice(include_bytes!("fixtures/graph-v1/corridor.json")).unwrap();
    let mut status = base.clone();
    status["nodes"][0]["status"] = json!({"frontier":null});
    let mut checkpoint = base.clone();
    checkpoint["coverage"]["checkpoint_status"] = json!({"stopped":null});
    let mut edge = base;
    edge["edges"][0]["kind"] = json!({"tree":null});
    let mut basis: Value =
        serde_json::from_slice(include_bytes!("fixtures/graph-v1/stay.json")).unwrap();
    basis["source"]["hash_basis"] = json!({"proj_hash":null});
    for graph in [status, checkpoint, edge, basis] {
        assert!(ExplorationGraphV1::parse(&serde_json::to_vec(&graph).unwrap()).is_err());
    }
}
