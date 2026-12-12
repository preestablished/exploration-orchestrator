//! Offline graph tools. All inputs must remain quiescent for the entire read.
#![forbid(unsafe_code)]
use orch_server::{
    graph_export::export_graph,
    graph_schema::{ExplorationGraphV1, GraphError, Hex32, TraceHashBasis},
    loop_analysis::analyze,
    report_json::LoopReportV1,
    trace_import::import_trace,
};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, BufReader, Write},
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, Failure>;
struct Failure {
    code: i32,
    category: String,
}
fn input(s: impl Into<String>) -> Failure {
    Failure {
        code: 2,
        category: s.into(),
    }
}
fn runtime(_: impl std::fmt::Debug) -> Failure {
    Failure {
        code: 1,
        category: "I/O or store input error".into(),
    }
}
impl From<GraphError> for Failure {
    fn from(e: GraphError) -> Self {
        input(e.0)
    }
}
fn help() {
    println!("orch-graph export --state-dir <dir> --experiment <id> --config-hash <hex64> --out <graph.json> [--end-batch-exclusive <u64>]\norch-graph analyze <graph.json> [--out <report.json>]\norch-graph import-trace --rows <rows.jsonl> --out <graph.json> [--hash proj_hash|feat_digest|wram_digest] [--collapse-runs]\nExport requires a stopped/quiesced persisted simulation journal. Production store transport is not provided.\nTrace scan completeness does not establish possible-input coverage. Uncollapsed same-hash frames can witness staying; collapse runs to require departure and return for a cycle.");
}
fn flags<'a>(
    args: &'a [String],
    allowed: &[&str],
    boolean: &[&str],
) -> Result<BTreeMap<&'a str, &'a str>> {
    let mut result = BTreeMap::new();
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        if !allowed.contains(&flag.as_str()) {
            return Err(input("invalid arguments"));
        }
        let value = if boolean.contains(&flag.as_str()) {
            ""
        } else {
            it.next()
                .filter(|v| !v.starts_with("--"))
                .ok_or_else(|| input("missing argument value"))?
        };
        if result.insert(flag.as_str(), value).is_some() {
            return Err(input("repeated argument"));
        }
    }
    Ok(result)
}
fn required<'a>(m: &BTreeMap<&str, &'a str>, key: &str) -> Result<&'a str> {
    m.get(key)
        .copied()
        .ok_or_else(|| input("missing required argument"))
}
fn resolved_output(out: &Path) -> Result<PathBuf> {
    if out.exists() {
        return out.canonicalize().map_err(runtime);
    }
    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()
        .map_err(runtime)?;
    Ok(parent.join(out.file_name().ok_or_else(|| input("invalid output"))?))
}
fn aliases(a: &Path, b: &Path) -> bool {
    if let (Ok(a), Ok(b)) = (a.canonicalize(), b.canonicalize()) {
        if a == b {
            return true;
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let (Ok(a), Ok(b)) = (fs::metadata(a), fs::metadata(b)) {
            return a.dev() == b.dev() && a.ino() == b.ino();
        }
    }
    false
}
fn reject_alias(out: &Path, input_path: &Path) -> Result<()> {
    if aliases(out, input_path) {
        Err(input("output aliases input"))
    } else {
        Ok(())
    }
}
fn protect_store(out: &Path, dir: &Path) -> Result<()> {
    let root = dir.canonicalize().map_err(runtime)?;
    // Also inspect the resolved parent: replacing a symlink within the source mutates its inventory.
    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()
        .map_err(runtime)?;
    if parent.starts_with(&root) || resolved_output(out)?.starts_with(&root) {
        return Err(input("output is inside source store"));
    }
    let mut dirs = vec![root];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).map_err(runtime)? {
            let entry = entry.map_err(runtime)?;
            let p = entry.path();
            if entry.file_type().map_err(runtime)?.is_dir() {
                dirs.push(p);
            } else if aliases(out, &p) {
                return Err(input("output aliases source artifact"));
            }
        }
    }
    Ok(())
}
struct Temporary(PathBuf);
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
fn publish(out: &Path, bytes: &[u8]) -> Result<()> {
    let mut attempt = 0u64;
    let (temp, mut f) = loop {
        let p = out.with_file_name(format!(".orch-graph-{}-{attempt}.tmp", std::process::id()));
        match fs::OpenOptions::new().write(true).create_new(true).open(&p) {
            Ok(f) => break (Temporary(p), f),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                attempt = attempt.checked_add(1).ok_or_else(|| runtime(()))?
            }
            Err(e) => return Err(runtime(e)),
        }
    };
    f.write_all(bytes)
        .and_then(|()| f.flush())
        .and_then(|()| f.sync_all())
        .map_err(runtime)?;
    fs::rename(&temp.0, out).map_err(runtime)
}
fn run(args: &[String]) -> Result<()> {
    let Some(command) = args.first() else {
        return Err(input("missing command"));
    };
    if ["--help", "-h", "help"].contains(&command.as_str())
        || args.get(1).is_some_and(|a| a == "--help")
    {
        help();
        return Ok(());
    }
    match command.as_str() {
        "import-trace" => {
            let f = flags(
                &args[1..],
                &["--rows", "--out", "--hash", "--collapse-runs"],
                &["--collapse-runs"],
            )?;
            let rows = Path::new(required(&f, "--rows")?);
            let out = Path::new(required(&f, "--out")?);
            reject_alias(out, rows)?;
            let basis = match f.get("--hash").copied().unwrap_or("proj_hash") {
                "proj_hash" => TraceHashBasis::ProjHash,
                "feat_digest" => TraceHashBasis::FeatDigest,
                "wram_digest" => TraceHashBasis::WramDigest,
                _ => return Err(input("invalid hash basis")),
            };
            let graph = import_trace(
                BufReader::new(fs::File::open(rows).map_err(runtime)?),
                basis,
                f.contains_key("--collapse-runs"),
            )?;
            publish(out, &graph.bytes()?)
        }
        "analyze" => {
            let file = args
                .get(1)
                .filter(|s| !s.starts_with("--"))
                .ok_or_else(|| input("missing graph"))?;
            let f = flags(&args[2..], &["--out"], &[])?;
            if let Some(out) = f.get("--out") {
                reject_alias(Path::new(out), Path::new(file))?;
            }
            let graph = ExplorationGraphV1::parse(&fs::read(file).map_err(runtime)?)?;
            let report =
                LoopReportV1::from_report(&graph, &analyze(&graph.to_graph_input()?))?.bytes()?;
            if let Some(out) = f.get("--out") {
                publish(Path::new(out), &report)
            } else {
                io::stdout().lock().write_all(&report).map_err(runtime)
            }
        }
        "export" => {
            let f = flags(
                &args[1..],
                &[
                    "--state-dir",
                    "--experiment",
                    "--config-hash",
                    "--out",
                    "--end-batch-exclusive",
                ],
                &[],
            )?;
            let dir = Path::new(required(&f, "--state-dir")?);
            let out = Path::new(required(&f, "--out")?);
            let experiment = required(&f, "--experiment")?;
            let config = Hex32::parse(required(&f, "--config-hash")?)?;
            let end = f
                .get("--end-batch-exclusive")
                .map(|s| s.parse())
                .transpose()
                .map_err(|_| input("invalid batch bound"))?;
            protect_store(out, dir)?;
            let (world, stats) =
                orch_simstate::world::PersistentServices::reload_readonly(dir).map_err(runtime)?;
            if stats.truncated_bytes != 0 {
                return Err(runtime(()));
            }
            let graph =
                export_graph(world.store.inner(), experiment, &config.0, end).map_err(runtime)?;
            publish(out, &graph.bytes()?)
        }
        _ => Err(input("unknown command")),
    }
}
fn main() {
    if let Err(e) = run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("orch-graph: {}", e.category);
        std::process::exit(e.code);
    }
}
