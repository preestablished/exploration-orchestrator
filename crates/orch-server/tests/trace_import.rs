use orch_server::{
    graph_schema::*, loop_analysis::analyze, report_json::LoopReportV1, trace_import::import_trace,
};
use serde_json::{json, Value};
fn rows(hashes: &[u8]) -> String {
    hashes.iter().enumerate().map(|(frame,h)|format!("{}\n",json!({"frame":frame,"proj_hash":Hex32([*h;32]).hex(),"feat_digest":Hex32([frame as u8;32]).hex(),"wram_digest":Hex32([9;32]).hex(),"stable":{"a":1},"volatile":{"b":null}}))).collect()
}
#[test]
fn complete_trace_matrix_and_boundary_qualification() {
    for (hashes, collapse, visits, cycles, candidates) in [
        (vec![], false, 0, 0, 0),
        (vec![1], false, 1, 0, 0),
        (vec![1, 1], false, 2, 1, 1),
        (vec![1, 1], true, 1, 0, 0),
        (vec![1, 1, 2, 2, 1], true, 3, 1, 1),
        (vec![1, 2, 1, 3], true, 4, 1, 0),
    ] {
        let g = import_trace(rows(&hashes).as_bytes(), TraceHashBasis::ProjHash, collapse).unwrap();
        let input = g.to_graph_input().unwrap();
        let r = analyze(&input);
        assert_eq!(g.nodes.len(), visits);
        assert_eq!(r.cyclic_sccs.len(), cycles);
        assert_eq!(r.attractor_candidates.len(), candidates);
        assert!(!r.coverage.unknown_tail);
        assert_eq!(r.terminal_sccs.len(), usize::from(!hashes.is_empty()));
        if let Some(last) = hashes.last() {
            assert!(r.terminal_sccs[0]
                .members
                .iter()
                .any(|h| h.0 == [*last; 32]));
        }
        let dto = LoopReportV1::from_graph(&g).unwrap();
        let report: Value = serde_json::from_slice(&dto.bytes().unwrap()).unwrap();
        assert_eq!(
            report["interpretation"]["termination_reason"],
            "end_of_trace"
        );
        assert_eq!(report["interpretation"]["collapse_runs"], collapse);
        assert_eq!(report["interpretation"]["scan_complete"], true);
        assert!(dto
            .attractor_candidates
            .iter()
            .all(|c| c.observed_trace_boundary));
        assert_eq!(
            g.to_graph_input().unwrap(),
            ExplorationGraphV1::parse(&g.bytes().unwrap())
                .unwrap()
                .to_graph_input()
                .unwrap()
        );
        assert_eq!(
            g.bytes().unwrap(),
            ExplorationGraphV1::parse(&g.bytes().unwrap())
                .unwrap()
                .bytes()
                .unwrap()
        );
        if collapse && hashes == [1, 1] {
            assert_eq!(g.nodes[0].attrs["frame_count"].as_u64(), Some(2));
            assert_eq!(g.nodes[0].attrs["frame_end"].as_u64(), Some(1));
        }
    }
}
#[test]
fn all_columns_and_tampered_graphs() {
    let text = rows(&[1, 1, 2, 2, 1]);
    for (basis, n) in [
        (TraceHashBasis::ProjHash, 3),
        (TraceHashBasis::FeatDigest, 5),
        (TraceHashBasis::WramDigest, 1),
    ] {
        let g = import_trace(text.as_bytes(), basis, true).unwrap();
        assert_eq!(g.nodes.len(), n);
    }
    let g = import_trace(text.as_bytes(), TraceHashBasis::ProjHash, true).unwrap();
    let mut variants = Vec::new();
    let mut x = g.clone();
    x.nodes[1].attrs.insert("frame_start".into(), Json::U64(1));
    variants.push(x);
    let mut x = g.clone();
    x.nodes[0].attrs.insert("frame_count".into(), Json::U64(1));
    variants.push(x);
    let mut x = g.clone();
    x.nodes[1].state_hash = x.nodes[0].state_hash;
    x.edges[0].state_hash = x.nodes[0].state_hash;
    variants.push(x);
    let mut x = g.clone();
    if let GraphSourceV1::Trace { final_node, .. } = &mut x.source {
        *final_node = Some(0);
    }
    variants.push(x);
    let mut x = g.clone();
    if let GraphSourceV1::Trace { frames_read, .. } = &mut x.source {
        *frames_read = 6;
    }
    variants.push(x);
    let mut x = g.clone();
    if let GraphSourceV1::Trace { collapse_runs, .. } = &mut x.source {
        *collapse_runs = false;
    }
    variants.push(x);
    for x in variants {
        assert!(x.validate().is_err());
    }
    let mut v: Value = serde_json::from_slice(&g.bytes().unwrap()).unwrap();
    v["source"]["hash_basis"] = json!("other");
    assert!(ExplorationGraphV1::parse(&serde_json::to_vec(&v).unwrap()).is_err());
}
#[test]
fn strict_rows_reject_gaps_duplicate_keys_and_bad_values() {
    let line = rows(&[1]).trim().to_owned();
    let bads = [
        format!("{line}\n{line}\n"),
        line.replace("\"frame\":0", "\"frame\":1"),
        line.replace("\"frame\":0", "\"frame\":0,\"frame\":0"),
        line.replace("\"a\":1", "\"a\":1,\"a\":1"),
        line.replace("\"a\":1", "\"a\":1,\"\\u0061\":2"),
        line.replace("\"a\":1", "\"a\":1.0"),
        line.replace("\"a\":1", "\"a\":true"),
        line.replace("\"a\":1", "\"a\":\"bytes\""),
        line.replace("\"b\":null", "\"a\":null"),
        " \n".into(),
        line[..line.len() - 1].into(),
        line.replace(&Hex32([9; 32]).hex(), "bad"),
        line.replace("\"frame\":0", "\"frame\":18446744073709551616"),
    ];
    for text in bads {
        let e = import_trace(text.as_bytes(), TraceHashBasis::ProjHash, false).unwrap_err();
        assert!(e.to_string().contains("line "));
    }
    assert!(import_trace(line.as_bytes(), TraceHashBasis::ProjHash, false).is_ok());
}
#[test]
fn large_path_is_iteratively_validated_and_analyzed() {
    let n = 20_000u64;
    let text:String=(0..n).map(|frame|{
    let mut hash=[0;32];hash[..8].copy_from_slice(&frame.to_le_bytes());
    format!("{}\n",json!({"frame":frame,"proj_hash":Hex32(hash).hex(),"feat_digest":Hex32(hash).hex(),"wram_digest":Hex32(hash).hex(),"stable":{},"volatile":{}}))
 }).collect();
    let g = import_trace(text.as_bytes(), TraceHashBasis::ProjHash, true).unwrap();
    assert_eq!(g.nodes.len(), n as usize);
    assert_eq!(g.edges.len(), n as usize - 1);
    let r = analyze(&g.to_graph_input().unwrap());
    assert!(r.cyclic_sccs.is_empty());
    assert_eq!(r.terminal_sccs.len(), 1);
}

#[test]
fn stay_report_goldens_pin_collapse_and_boundary_semantics() {
    let rows = include_bytes!("fixtures/graph-v1/stay.rows.jsonl");
    for (collapse, graph_bytes, report_bytes) in [
        (
            false,
            include_bytes!("fixtures/graph-v1/stay.json").as_slice(),
            include_bytes!("fixtures/graph-v1/stay-report.json").as_slice(),
        ),
        (
            true,
            include_bytes!("fixtures/graph-v1/stay-collapsed.json").as_slice(),
            include_bytes!("fixtures/graph-v1/stay-collapsed-report.json").as_slice(),
        ),
    ] {
        let graph = import_trace(rows.as_slice(), TraceHashBasis::ProjHash, collapse).unwrap();
        assert_eq!(graph.bytes().unwrap(), graph_bytes);
        let r = analyze(&graph.to_graph_input().unwrap());
        assert_eq!(r.cyclic_sccs.len(), usize::from(!collapse));
        assert_eq!(
            LoopReportV1::from_graph(&graph).unwrap().bytes().unwrap(),
            report_bytes
        );
    }
}

#[test]
fn frame_rows_require_named_object_fields() {
    let hash = "00".repeat(32);
    let row = serde_json::to_vec(&serde_json::json!([0, hash, hash, hash, {}, {}])).unwrap();
    assert!(import_trace(row.as_slice(), TraceHashBasis::ProjHash, false).is_err());
}

#[test]
fn reader_io_errors_are_distinct_from_invalid_text() {
    use std::io::{self, BufRead, Read};
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::Other.into())
        }
    }
    impl BufRead for Broken {
        fn fill_buf(&mut self) -> io::Result<&[u8]> {
            Err(io::ErrorKind::Other.into())
        }
        fn consume(&mut self, _: usize) {}
    }
    use orch_server::trace_import::TraceImportError;
    assert!(matches!(
        import_trace(Broken, TraceHashBasis::ProjHash, false),
        Err(TraceImportError::Io(_))
    ));
    assert!(matches!(
        import_trace(b"\xff\n".as_slice(), TraceHashBasis::ProjHash, false),
        Err(TraceImportError::Input(_))
    ));
}
