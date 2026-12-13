#[path = "../../../crates/orch-server/tests/support/mod.rs"]
mod support;
use orch_server::{
    experiment::ExperimentRunner, graph_export::export_graph, graph_schema::*,
    loop_analysis::load_graph, report_json::LoopReportV1,
};
use orch_simstate::{journal::JOURNAL_FILE, world::PersistentServices};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::Path,
    process::{Command, Output},
};
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_orch-graph"))
        .args(args)
        .output()
        .unwrap()
}
fn inventory(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, m: &mut BTreeMap<String, Vec<u8>>) {
        for e in fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(root, &p, m);
            } else {
                m.insert(
                    p.strip_prefix(root).unwrap().to_str().unwrap().into(),
                    fs::read(p).unwrap(),
                );
            }
        }
    }
    let mut m = BTreeMap::new();
    walk(dir, dir, &mut m);
    m
}
#[tokio::test(start_paused = true)]
async fn quiesced_journal_export_analyze_and_rejections_are_nonmutating() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("store");
    fs::create_dir(&dir).unwrap();
    let world = PersistentServices::create(&dir).unwrap().into_world();
    let mut cfg = support::runner_config(0x5eed);
    cfg.config.budgets.max_expansions = 32;
    cfg.config.on_goal = orch_core::types::OnGoal::Continue;
    cfg.config_hash = support::config_hash(&cfg.config);
    let (runner, _, _) = ExperimentRunner::start(
        cfg.clone(),
        support::sources(),
        world.hypervisor.clone(),
        world.scorer.clone(),
        world.store.clone(),
        world.synth.clone(),
        support::SharedSink::default(),
        None,
    )
    .await
    .unwrap();
    runner.run().await.unwrap();
    drop(world);
    let before = inventory(&dir);
    let out = temp.path().join("graph.json");
    let dir_s = dir.to_str().unwrap();
    let out_s = out.to_str().unwrap();
    let config = Hex32(cfg.config_hash).hex();
    let export = |dest: &str| {
        run(&[
            "export",
            "--state-dir",
            dir_s,
            "--experiment",
            &cfg.experiment_id,
            "--config-hash",
            &config,
            "--out",
            dest,
        ])
    };
    let result = export(out_s);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stdout.is_empty());
    assert!(result.stderr.is_empty());
    let first = fs::read(&out).unwrap();
    assert!(export(out_s).status.success());
    assert_eq!(first, fs::read(&out).unwrap());
    assert_eq!(before, inventory(&dir));
    let (w, stats) = PersistentServices::reload_readonly(&dir).unwrap();
    assert_eq!(stats.truncated_bytes, 0);
    let graph = export_graph(w.store.inner(), &cfg.experiment_id, &cfg.config_hash, None).unwrap();
    assert_eq!(first, graph.bytes().unwrap());
    let input = load_graph(w.store.inner(), &cfg.experiment_id, &cfg.config_hash, None).unwrap();
    assert!(
        !input.observations.is_empty(),
        "fixture must exercise duplicate serialization"
    );
    let expected = LoopReportV1::from_graph(&graph).unwrap().bytes().unwrap();
    let r = run(&["analyze", out_s]);
    assert!(r.status.success());
    assert_eq!(r.stdout, expected);
    let report = temp.path().join("report.json");
    let r = run(&["analyze", out_s, "--out", report.to_str().unwrap()]);
    assert!(r.status.success());
    assert!(r.stdout.is_empty());
    assert_eq!(expected, fs::read(report).unwrap());
    for dest in [dir.join("new.json"), dir.join(JOURNAL_FILE)] {
        let r = export(dest.to_str().unwrap());
        assert_eq!(r.status.code(), Some(2));
        assert!(r.stdout.is_empty());
        assert_eq!(before, inventory(&dir));
    }
    #[cfg(unix)]
    {
        let link = temp.path().join("store-link");
        std::os::unix::fs::symlink(&dir, &link).unwrap();
        let r = export(link.join("new.json").to_str().unwrap());
        assert_eq!(r.status.code(), Some(2));
        let hard = temp.path().join("journal-link");
        fs::hard_link(dir.join(JOURNAL_FILE), &hard).unwrap();
        let r = export(hard.to_str().unwrap());
        assert_eq!(r.status.code(), Some(2));
        assert_eq!(before, inventory(&dir));
    }
    fs::OpenOptions::new()
        .append(true)
        .open(dir.join(JOURNAL_FILE))
        .unwrap()
        .write_all(&[1, 2, 3])
        .unwrap();
    let torn = inventory(&dir);
    let r = export(out_s);
    assert_eq!(r.status.code(), Some(1));
    assert!(r.stdout.is_empty());
    assert_eq!(torn, inventory(&dir));
    assert_eq!(first, fs::read(&out).unwrap());
    // Corrupt a mid-file payload, then assert no repair and no source excerpt/path.
    let mut bad = before[JOURNAL_FILE].clone();
    let first_len = u32::from_le_bytes(bad[..4].try_into().unwrap()) as usize;
    let second = 12 + first_len;
    bad[second + 12] ^= 1;
    fs::write(dir.join(JOURNAL_FILE), bad).unwrap();
    let corrupt = inventory(&dir);
    let r = export(out_s);
    assert_eq!(r.status.code(), Some(1));
    assert!(r.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&r.stderr).contains(dir_s));
    assert_eq!(corrupt, inventory(&dir));
    assert_eq!(first, fs::read(&out).unwrap());
}
#[test]
fn trace_cli_bytes_failures_and_aliases() {
    let d = tempfile::tempdir().unwrap();
    let rows = d.path().join("rows.jsonl");
    let graph = d.path().join("graph.json");
    let report = d.path().join("report.json");
    let text:String=[1,1,2,2,1].into_iter().enumerate().map(|(i,h)|format!("{}\n",serde_json::json!({"frame":i,"proj_hash":Hex32([h;32]).hex(),"feat_digest":Hex32([i as u8;32]).hex(),"wram_digest":Hex32([0;32]).hex(),"stable":{},"volatile":{}}))).collect();
    fs::write(&rows, &text).unwrap();
    let rs = rows.to_str().unwrap();
    let gs = graph.to_str().unwrap();
    for collapse in [false, true] {
        for basis in ["proj_hash", "feat_digest", "wram_digest"] {
            let mut args = vec!["import-trace", "--rows", rs, "--out", gs, "--hash", basis];
            if collapse {
                args.push("--collapse-runs");
            }
            assert!(run(&args).status.success());
            let bytes = fs::read(&graph).unwrap();
            assert!(run(&args).status.success());
            assert_eq!(bytes, fs::read(&graph).unwrap());
            let r = run(&["analyze", gs, "--out", report.to_str().unwrap()]);
            assert!(r.status.success());
            assert!(r.stdout.is_empty());
            assert_eq!(fs::read(&report).unwrap(), run(&["analyze", gs]).stdout);
        }
    }
    let before = fs::read(&graph).unwrap();
    fs::write(&rows, "{\"frame\":0,\"frame\":0}\n").unwrap();
    let r = run(&["import-trace", "--rows", rs, "--out", gs]);
    assert_eq!(r.status.code(), Some(2));
    assert!(r.stdout.is_empty());
    assert!(String::from_utf8_lossy(&r.stderr).contains("line 1"));
    assert_eq!(before, fs::read(&graph).unwrap());
    for args in [
        vec!["import-trace", "--rows", rs, "--out", rs],
        vec!["analyze", gs, "--out", gs],
        vec!["analyze", gs, "--out"],
        vec!["analyze", gs, "--unknown", "x"],
        vec!["analyze", gs, "--out", rs, "--out", rs],
    ] {
        assert_eq!(run(&args).status.code(), Some(2));
    }
    fs::write(
        &rows,
        b"{\"schema\":\"exploration-graph\",\"schema_version\":99}",
    )
    .unwrap();
    let r = run(&["analyze", rs, "--out", gs]);
    assert_eq!(r.status.code(), Some(2));
    assert_eq!(before, fs::read(&graph).unwrap());
    assert!(!fs::read_dir(d.path()).unwrap().any(|e| e
        .unwrap()
        .file_name()
        .to_string_lossy()
        .starts_with(".orch-graph")));
}

#[cfg(unix)]
#[test]
fn non_unicode_arguments_have_sanitized_usage_errors() {
    use std::os::unix::ffi::OsStringExt;
    let result = Command::new(env!("CARGO_BIN_EXE_orch-graph"))
        .arg(std::ffi::OsString::from_vec(
            b"private-argument-\xff".to_vec(),
        ))
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert_eq!(result.stderr, b"orch-graph: invalid arguments\n");
}

#[test]
fn help_requires_a_known_command() {
    assert_eq!(run(&["improt-trace", "--help"]).status.code(), Some(2));
    assert!(run(&["import-trace", "--help"]).status.success());
}

#[test]
fn directory_only_output_spelling_preserves_existing_files() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("rows");
    let rows = dir.path().join("empty.rows");
    fs::write(&out, b"old").unwrap();
    fs::write(&rows, b"").unwrap();
    for suffix in ["/.", "/"] {
        let spelling = format!("{}{suffix}", out.display());
        let result = run(&[
            "import-trace",
            "--rows",
            rows.to_str().unwrap(),
            "--out",
            &spelling,
        ]);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert_eq!(fs::read(&out).unwrap(), b"old");
    }
}

#[test]
fn usage_validation_precedes_filesystem_access() {
    assert_eq!(
        run(&[
            "import-trace",
            "--rows",
            "absent-input",
            "--out",
            "absent-output-parent/graph.json",
            "--hash",
            "bogus"
        ])
        .status
        .code(),
        Some(2)
    );
    assert_eq!(
        run(&[
            "export",
            "--state-dir",
            "absent-store",
            "--experiment",
            "synthetic",
            "--config-hash",
            "zz",
            "--out",
            "absent-output-parent/graph.json"
        ])
        .status
        .code(),
        Some(2)
    );
}

#[cfg(unix)]
#[test]
fn non_unicode_filesystem_operands_are_supported() {
    use std::os::unix::ffi::OsStringExt;
    let dir = tempfile::tempdir().unwrap();
    let rows = dir
        .path()
        .join(std::ffi::OsString::from_vec(b"rows-\xff.jsonl".to_vec()));
    let graph = dir
        .path()
        .join(std::ffi::OsString::from_vec(b"graph-\xff.json".to_vec()));
    fs::write(&rows, b"").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_orch-graph"))
        .args(["import-trace", "--rows"])
        .arg(rows)
        .arg("--out")
        .arg(&graph)
        .output()
        .unwrap();
    assert!(result.status.success());
    assert!(result.stderr.is_empty());
    let result = Command::new(env!("CARGO_BIN_EXE_orch-graph"))
        .arg("analyze")
        .arg(graph)
        .output()
        .unwrap();
    assert!(result.status.success());
    assert!(result.stderr.is_empty());
    assert!(serde_json::from_slice::<serde_json::Value>(&result.stdout).is_ok());
}

#[cfg(target_os = "linux")]
#[test]
fn help_io_failures_do_not_panic() {
    let result = Command::new(env!("CARGO_BIN_EXE_orch-graph"))
        .arg("--help")
        .stdout(fs::File::options().write(true).open("/dev/full").unwrap())
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(result.stderr, b"orch-graph: I/O or store input error\n");
}

#[cfg(unix)]
#[test]
fn private_staging_works_with_a_restrictive_umask() {
    let dir = tempfile::tempdir().unwrap();
    let rows = dir.path().join("empty.rows");
    let out = dir.path().join("graph.json");
    fs::write(&rows, b"").unwrap();
    let result = Command::new("sh")
        .args(["-c", r#"umask 0100; exec "$@""#, "sh"])
        .arg(env!("CARGO_BIN_EXE_orch-graph"))
        .args(["import-trace", "--rows"])
        .arg(rows)
        .arg("--out")
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(ExplorationGraphV1::parse(&fs::read(out).unwrap()).is_ok());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}

#[cfg(target_os = "linux")]
#[test]
fn reader_and_diagnostic_io_failures_keep_exit_one() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("graph.json");
    let result = Command::new(env!("CARGO_BIN_EXE_orch-graph"))
        .args(["import-trace", "--rows"])
        .arg(dir.path())
        .arg("--out")
        .arg(&out)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(result.stderr, b"orch-graph: I/O or store input error\n");
    assert!(!out.exists());
    let full = fs::File::options().write(true).open("/dev/full").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_orch-graph"))
        .arg("--help")
        .stdout(full.try_clone().unwrap())
        .stderr(full)
        .status()
        .unwrap();
    assert_eq!(result.code(), Some(1));
}
