//! Offline graph tools. All inputs must remain quiescent for the entire read.
#![forbid(unsafe_code)]
use orch_server::{
    graph_export::export_graph,
    graph_schema::{ExplorationGraphV1, GraphError, Hex32, TraceHashBasis},
    report_json::LoopReportV1,
    trace_import::{import_trace, TraceImportError},
};
use std::{
    collections::BTreeMap,
    ffi::{OsStr, OsString},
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
impl From<TraceImportError> for Failure {
    fn from(e: TraceImportError) -> Self {
        match e {
            TraceImportError::Input(e) => input(e.0),
            TraceImportError::Io(e) => runtime(e),
        }
    }
}
impl From<GraphError> for Failure {
    fn from(e: GraphError) -> Self {
        input(e.0)
    }
}
fn help() -> Result<()> {
    let mut stdout = io::stdout().lock();
    writeln!(stdout,"orch-graph export --state-dir <dir> --experiment <id> --config-hash <hex64> --out <graph.json> [--end-batch-exclusive <u64>]\norch-graph analyze <graph.json> [--out <report.json>]\norch-graph import-trace --rows <rows.jsonl> --out <graph.json> [--hash proj_hash|feat_digest|wram_digest] [--collapse-runs]\nExport requires a stopped/quiesced persisted simulation journal. Production store transport is not provided.\nTrace scan completeness does not establish possible-input coverage. Uncollapsed same-hash frames can witness staying; collapse runs to require departure and return for a cycle.").and_then(|()| stdout.flush()).map_err(runtime)
}
fn text(value: &OsStr) -> Result<&str> {
    value.to_str().ok_or_else(|| input("invalid arguments"))
}
fn flags<'a>(
    args: &'a [OsString],
    allowed: &[&str],
    boolean: &[&str],
) -> Result<BTreeMap<&'a str, &'a OsStr>> {
    let mut result = BTreeMap::new();
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let flag = text(arg)?;
        if !allowed.contains(&flag) {
            return Err(input("invalid arguments"));
        }
        let value = if boolean.contains(&flag) {
            OsStr::new("")
        } else {
            it.next()
                .map(|v| v.as_os_str())
                .filter(|v| !v.as_encoded_bytes().starts_with(b"--"))
                .ok_or_else(|| input("missing argument value"))?
        };
        if result.insert(flag, value).is_some() {
            return Err(input("repeated argument"));
        }
    }
    Ok(result)
}
fn required<'a>(m: &BTreeMap<&str, &'a OsStr>, key: &str) -> Result<&'a OsStr> {
    m.get(key)
        .copied()
        .ok_or_else(|| input("missing required argument"))
}
fn destination(out: &Path) -> Result<PathBuf> {
    let spelling = out.as_os_str().as_encoded_bytes();
    if spelling.ends_with(b"/") || spelling.ends_with(b"/.") {
        return Err(input("invalid output"));
    }
    #[cfg(windows)]
    if spelling.ends_with(b"\\") || spelling.ends_with(b"\\.") {
        return Err(input("invalid output"));
    }
    match fs::metadata(out) {
        Ok(m) if !m.is_file() => return Err(input("invalid output")),
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            if fs::symlink_metadata(out).is_ok() {
                return Err(input("invalid output"));
            }
        }
        Err(e) => return Err(runtime(e)),
    }
    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    Ok(parent
        .canonicalize()
        .map_err(runtime)?
        .join(out.file_name().ok_or_else(|| input("invalid output"))?))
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
    // destination has already pinned the canonical parent. Check symlink targets too.
    let parent = out.parent().ok_or_else(|| input("invalid output"))?;
    if parent.starts_with(&root) || out.canonicalize().is_ok_and(|p| p.starts_with(&root)) {
        return Err(input("output is inside source store"));
    }
    let mut dirs = vec![root];
    while let Some(dir) = dirs.pop() {
        // Alternate mounts may give the same source directory a different canonical path.
        if aliases(parent, &dir) {
            return Err(input("output is inside source store"));
        }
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
struct Temporary {
    dir: PathBuf,
    file: Option<PathBuf>,
}
impl Drop for Temporary {
    fn drop(&mut self) {
        if let Some(path) = &self.file {
            let _ = fs::remove_file(path);
        }
        let _ = fs::remove_dir(&self.dir);
    }
}
fn publish(out: &Path, bytes: &[u8]) -> Result<()> {
    let mut attempt = 0u64;
    let (mut temp, mut f) = loop {
        let dir = out.with_file_name(format!(
            ".orch-graph-stage-{}-{attempt}",
            std::process::id()
        ));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(&dir) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                attempt = attempt.checked_add(1).ok_or_else(|| runtime(()))?;
                continue;
            }
            Err(e) => return Err(runtime(e)),
        }
        let mut temp = Temporary { dir, file: None };
        // A filesystem may equate distinct spellings. Rows stay in a separate namespace.
        if out.is_dir() {
            attempt = attempt.checked_add(1).ok_or_else(|| runtime(()))?;
            continue;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&temp.dir, fs::Permissions::from_mode(0o700)).map_err(runtime)?;
        }
        let path = temp.dir.join("rows.tmp");
        temp.file = Some(path.clone());
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(runtime)?;
        break (temp, file);
    };
    f.write_all(bytes)
        .and_then(|()| f.flush())
        .and_then(|()| f.sync_all())
        .map_err(runtime)?;
    fs::rename(temp.file.as_ref().expect("temporary is armed"), out).map_err(runtime)?;
    temp.file = None;
    Ok(())
}
fn run(args: &[OsString]) -> Result<()> {
    let Some(command) = args.first() else {
        return Err(input("missing command"));
    };
    let command = text(command)?;
    if (args.len() == 1 && ["--help", "-h", "help"].contains(&command))
        || (args.len() == 2
            && ["export", "analyze", "import-trace"].contains(&command)
            && args[1]
                .to_str()
                .is_some_and(|a| ["--help", "-h"].contains(&a)))
    {
        return help();
    }
    match command {
        "import-trace" => {
            let f = flags(
                &args[1..],
                &["--rows", "--out", "--hash", "--collapse-runs"],
                &["--collapse-runs"],
            )?;
            let rows = Path::new(required(&f, "--rows")?);
            let out = Path::new(required(&f, "--out")?);
            let basis = match f
                .get("--hash")
                .copied()
                .map(text)
                .transpose()?
                .unwrap_or("proj_hash")
            {
                "proj_hash" => TraceHashBasis::ProjHash,
                "feat_digest" => TraceHashBasis::FeatDigest,
                "wram_digest" => TraceHashBasis::WramDigest,
                _ => return Err(input("invalid hash basis")),
            };
            let out = destination(out)?;
            reject_alias(&out, rows)?;
            let graph = import_trace(
                BufReader::new(fs::File::open(rows).map_err(runtime)?),
                basis,
                f.contains_key("--collapse-runs"),
            )?;
            publish(&out, &graph.bytes()?)
        }
        "analyze" => {
            let file = Path::new(
                args.get(1)
                    .filter(|s| !s.as_encoded_bytes().starts_with(b"--"))
                    .ok_or_else(|| input("missing graph"))?,
            );
            let f = flags(&args[2..], &["--out"], &[])?;
            let out = f
                .get("--out")
                .map(|p| destination(Path::new(p)))
                .transpose()?;
            if let Some(out) = &out {
                reject_alias(out, Path::new(file))?;
            }
            let graph = ExplorationGraphV1::parse(&fs::read(file).map_err(runtime)?)?;
            let report = LoopReportV1::from_graph(&graph)?.bytes()?;
            if let Some(out) = &out {
                publish(out, &report)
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
            let experiment = text(required(&f, "--experiment")?)?;
            let config = Hex32::parse(text(required(&f, "--config-hash")?)?)?;
            let end = f
                .get("--end-batch-exclusive")
                .map(|s| {
                    text(s)?
                        .parse::<u64>()
                        .map_err(|_| input("invalid batch bound"))
                })
                .transpose()?;
            let out = destination(out)?;
            protect_store(&out, dir)?;
            let (world, stats) =
                orch_simstate::world::PersistentServices::reload_readonly(dir).map_err(runtime)?;
            if stats.truncated_bytes != 0 {
                return Err(runtime(()));
            }
            let graph =
                export_graph(world.store.inner(), experiment, &config.0, end).map_err(runtime)?;
            publish(&out, &graph.bytes()?)
        }
        _ => Err(input("unknown command")),
    }
}
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let Err(e) = run(&args) {
        let _ = writeln!(io::stderr().lock(), "orch-graph: {}", e.category);
        std::process::exit(e.code);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn temporary_destination_is_published_and_kept() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir
            .path()
            .join(format!(".orch-graph-{}-0.tmp", std::process::id()));
        assert!(publish(&out, b"complete\n").is_ok());
        assert_eq!(fs::read(&out).unwrap(), b"complete\n");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
        let out = dir
            .path()
            .join(format!(".orch-graph-stage-{}-0", std::process::id()));
        assert!(publish(&out, b"complete\n").is_ok());
        assert_eq!(fs::read(&out).unwrap(), b"complete\n");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }
}
