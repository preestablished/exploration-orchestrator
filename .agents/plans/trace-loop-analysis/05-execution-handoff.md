# 05 — Execution handoff and exact verification gates

Planning only: none of the implementation commands or tests below ran in this session. A later explicitly authorized implementation session owns source changes, tracker claims, commits and publication. The two existing beans remain open; ekb2 remains blocked. No plan is registered in the shared hub during this no-commit/no-push session.

## CLI contracts

The fixed runner commands remain unchanged. The export command's concrete source flags are also pinned here:

```text
refwork-verify frame-export --rom <cartridge-file> --map <feature-map.yaml> --padlog <padlog> --out <rows.jsonl> [--frames <n>]
orch-graph export --state-dir <dir> --experiment <id> --config-hash <hex64> --out <graph.json> [--end-batch-exclusive <u64>]
orch-graph analyze <graph.json> [--out <report.json>]
orch-graph import-trace --rows <rows.jsonl> --out <graph.json> [--hash proj_hash|feat_digest|wram_digest] [--collapse-runs]
```

No `--summary` extension is planned. Preserve frame-export's six-key rows and one-line four-key summary exactly as 01 specifies. Retain and externally bind the summary to its rows for projection provenance. Store exports preserve their scorer-assigned identities; the concrete simulation store uses fake grid hashes, while trace proj_hash uses the actual canonical projection.

## Package sequence and stop/go gates

| Order | PR / owner | Files and contract | Required evidence |
| --- | --- | --- | --- |
| 1 | Both / implementing agents | 01 row/projection and 03 graph/report contracts | Freeze v1 shapes/encodings before consuming them; no runtime private fixtures |
| 2 | A / reference-workload-muj9 | 01 A0, projection.rs + canonical_projection test | Actual pinned-scorer differential run and literal normal-CI vectors |
| 3 | A / reference-workload-muj9 | 02 exporter/parser/docs/tests/example | A1 chain/output determinism, A2 exact values, A3 failure/privacy; complete RW CI |
| 4 | B / exploration-orchestrator-d6ap | 03 B0 read-only journal fix, shared scan, graph DTO, conversion/docs/goldens | B0 no-mutation inspection and resume regressions; B1 parity/bytes, B2 invalid-input rejection |
| 5 | B / exploration-orchestrator-d6ap | 04 trace/report modules + bins/orch-graph | B3 complete trace and qualified SCCs; complete EO CI |
| 6 | Both | Two actual CLIs and synthetic bundle | B4 cross-repo smoke, exact per-repo matrix and semantic assertions below |

After contract freeze, PR B can develop against synthetic JSONL while PR A develops the exporter; they do not share source files or build dependencies. A0 blocks acceptance of canonical rows. Final B4 waits for PR A binary/output evidence and PR B CLI evidence. Merge/package order is A then B, although either repository's independent CI can run first. Keep exactly two implementation PRs. Reference-workload's checkout is read-only throughout this planning session; a later executor needs a writable implementation checkout before PR A.

Record actual source and sibling dependency SHAs at execution start. The plan pins source facts in research/brief.md, not released library dependencies. If origin/main changed the canonical formula, loader or CLI contracts, refresh affected evidence and re-review material changes before coding to stale assumptions. Use bn prime and existing beans for execution status; do not create markdown task tracking or mark implementation beans closed for this plan. No new external request is necessary. If a third-repo change becomes necessary, stop that package, record the observed mismatch and ask Matt for the scoped decision; do not silently add CI checkouts.

## Targeted commands (new test/example targets are proposed)

From a writable reference-workload implementation root, with STATE_SCORER_REPO set to the read-only scorer checkout at the pinned revision:

```sh
cargo test --locked -p refwork-verify --test canonical_projection differential_against_pinned_scorer -- --ignored --exact --nocapture
cargo test --locked -p refwork-verify --test canonical_projection
cargo test --locked -p refwork-verify --test frame_export
cargo test --locked -p refwork-verify --test integration
```

The first command is opt-in A0. It must verify STATE_SCORER_REPO is exactly 64b9084d7bc6628651a2cc15cc0852d130e41f78, and use a separate scratch oracle project/target. It must not mutate the scorer checkout. If absent or mismatched, it fails rather than skipping. Commit only synthetic cases/provenance and literal goldens. Normal CI never needs the scorer checkout.

From exploration-orchestrator:

```sh
cargo test -p orch-simstate
cargo test -p orch-server --test graph_export
cargo test -p orch-server --test trace_import
cargo test -p orch-server --test loop_detection -- --nocapture
cargo test -p orch-graph
```

These targeted commands are not substitutes for the complete commands below.

## Cross-repository B4 recipe

B4 is mandatory joint pre-merge acceptance outside repository CI. Run both actual binaries at the candidate PR revisions and record both commit SHAs, command results, row/summary/graph/report digests and A0 evidence with the PR handoff. Existing workflows do not provide both implementation repos; ordinary CI exercises repository-local synthetic tests only. B4 adds no checkout requirement or workflow edit.

Proposed RW example frame_export_fixture accepts one output directory and generates a synthetic cartridge.bin, feature-map.yaml and trace.padlog, using xtask::build_synth_rom. Generate more than one frame, one stable feature from an unchanged synthetic field, and a volatile synthetic frame counter that changes during replay. Derive fixture coordinates from the synthetic program; never copy an operator map. Assert a single projected hash while decoded-feature and full-RAM hashes vary. A per-frame-changing stable feature would prevent the intended projection collapse because canonical hashing ignores discretization. This fixture demonstrates a coarse repeated projection with changing finer data; B3 separately proves departure/return cycles. It produces no operator data and no success rows itself. Use a non-existing scratch path as TRACE_FIXTURE_DIR; both sessions must refer to that same path through the environment variable. Do not write an absolute example path into committed docs.

Run from reference-workload (bash):

```sh
set -euo pipefail
cargo run --locked -p refwork-verify --example frame_export_fixture -- "$TRACE_FIXTURE_DIR"
cargo build --locked -p refwork-verify
unset REFWORK_NONDET_TEST
./target/debug/refwork-verify frame-export --rom "$TRACE_FIXTURE_DIR/cartridge.bin" --map "$TRACE_FIXTURE_DIR/feature-map.yaml" --padlog "$TRACE_FIXTURE_DIR/trace.padlog" --out "$TRACE_FIXTURE_DIR/rows.jsonl" > "$TRACE_FIXTURE_DIR/summary.json"
./target/debug/refwork-verify frame-export --rom "$TRACE_FIXTURE_DIR/cartridge.bin" --map "$TRACE_FIXTURE_DIR/feature-map.yaml" --padlog "$TRACE_FIXTURE_DIR/trace.padlog" --out "$TRACE_FIXTURE_DIR/rows-again.jsonl" > "$TRACE_FIXTURE_DIR/summary-again.json"
./target/debug/refwork-verify double-run --rom "$TRACE_FIXTURE_DIR/cartridge.bin" --script "$TRACE_FIXTURE_DIR/trace.padlog" --report "$TRACE_FIXTURE_DIR/double-run.json" > /dev/null
cmp "$TRACE_FIXTURE_DIR/rows.jsonl" "$TRACE_FIXTURE_DIR/rows-again.jsonl"
cmp "$TRACE_FIXTURE_DIR/summary.json" "$TRACE_FIXTURE_DIR/summary-again.json"
python3 - <<'PYTHON'
import json, os
from pathlib import Path
p = Path(os.environ["TRACE_FIXTURE_DIR"])
lines = (p / "summary.json").read_text().splitlines()
assert len(lines) == 1
s = json.loads(lines[0]); d = json.loads((p / "double-run.json").read_text())
rows = [json.loads(line) for line in (p / "rows.jsonl").read_text().splitlines()]
assert s["schema_version"] == 1 and s["chain_hash"] == d["chain_a"]
assert s["frames"] == len(rows) and rows
assert s["projection"].startswith("determinism.state-scorer.canonical.v1:")
assert [r["frame"] for r in rows] == list(range(len(rows)))
assert len(rows) > 1
assert len({r["proj_hash"] for r in rows}) == 1
assert len({r["feat_digest"] for r in rows}) > 1
assert len({r["wram_digest"] for r in rows}) > 1
PYTHON
```

Run from exploration-orchestrator (bash):

```sh
set -euo pipefail
cargo build -p orch-graph
for basis in proj_hash feat_digest wram_digest; do
  ./target/debug/orch-graph import-trace --rows "$TRACE_FIXTURE_DIR/rows.jsonl" --out "$TRACE_FIXTURE_DIR/$basis.graph.json" --hash "$basis" --collapse-runs
  ./target/debug/orch-graph import-trace --rows "$TRACE_FIXTURE_DIR/rows.jsonl" --out "$TRACE_FIXTURE_DIR/$basis.again.graph.json" --hash "$basis" --collapse-runs
  cmp "$TRACE_FIXTURE_DIR/$basis.graph.json" "$TRACE_FIXTURE_DIR/$basis.again.graph.json"
  ./target/debug/orch-graph analyze "$TRACE_FIXTURE_DIR/$basis.graph.json" --out "$TRACE_FIXTURE_DIR/$basis.report.json"
  ./target/debug/orch-graph analyze "$TRACE_FIXTURE_DIR/$basis.graph.json" --out "$TRACE_FIXTURE_DIR/$basis.again.report.json"
  cmp "$TRACE_FIXTURE_DIR/$basis.report.json" "$TRACE_FIXTURE_DIR/$basis.again.report.json"
done
python3 - <<'PYTHON'
import json, os
from pathlib import Path
p = Path(os.environ["TRACE_FIXTURE_DIR"])
rows = [json.loads(line) for line in (p / "rows.jsonl").read_text().splitlines()]
for basis in ("proj_hash", "feat_digest", "wram_digest"):
    g = json.loads((p / (basis + ".graph.json")).read_text())
    r = json.loads((p / (basis + ".report.json")).read_text())
    visits = 1 + sum(a[basis] != b[basis] for a, b in zip(rows, rows[1:]))
    assert g["source"]["hash_basis"] == basis and len(g["nodes"]) == visits
    assert g["source"]["collapse_runs"] is True
    assert g["source"]["frames_read"] == len(rows)
    assert g["source"]["visit_count"] == visits
    if basis == "proj_hash":
        assert 1 <= visits < len(rows)
    else:
        assert visits > 1
    assert g["coverage"]["unknown_tail"] is False
    assert g["source"]["scan_complete"] is True
    cursor = 0
    for i, node in enumerate(g["nodes"]):
        attrs = node["attrs"]
        assert node["id"] == i and node["parent"] == (i - 1 if i else None)
        assert attrs["frame_start"] == cursor
        assert attrs["frame_count"] == attrs["frame_end"] - cursor + 1
        assert attrs["frame_count"] > 0
        assert all(row[basis] == node["state_hash"] for row in rows[cursor:attrs["frame_end"] + 1])
        cursor = attrs["frame_end"] + 1
    assert cursor == len(rows)
    assert g["nodes"][-1]["attrs"]["frame_end"] == len(rows) - 1
    assert r["coverage"] == g["coverage"]
    assert len(r["terminal_sccs"]) == 1
    assert g["nodes"][-1]["state_hash"] in r["terminal_sccs"][0]["members"]
    assert all(c["observed_trace_boundary"] for c in r["attractor_candidates"])
    assert r["interpretation"]["termination_reason"] == "end_of_trace"
    assert r["interpretation"]["collapse_runs"] is True
    assert r["interpretation"]["possible_input_coverage"] == "not_established"
    assert r["interpretation"]["trace_boundary"]["final_node"] == g["nodes"][-1]["id"]
PYTHON
```

Explicit A/B/A and exit cases in B3 prove cycle semantics; the smoke cartridge need not deliberately visit a cycle. A separate orch-graph CLI test creates a quiesced simulation journal with real existing PersistentServices, runs export twice, compares output bytes/golden and asserts unchanged journal inventory. Store parity requires B1 as well as trace smoke.

## Exact CI-equivalent commands per repository

## reference-workload per-PR rust job
Requires sibling control-plane, determinism-hypervisor, snapshot-store and guest-sdk checkouts and stable Rust with rustfmt/clippy. Run from its repository root on x86_64 and aarch64:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p xtask -- deny
cargo build --workspace --locked
cargo test --workspace --locked
cargo run --locked -p refwork-featuremap -- validate feature-maps/demo-game.yaml --scoring scoring/demo-game.yaml
cargo run --locked -p refwork-featuremap -- schema > /tmp/feature-map.schema.json
diff -u schema/feature-map.schema.json /tmp/feature-map.schema.json
cargo test --release --locked -p xtask --test determinism -- --include-ignored
cargo test --release --locked -p xtask --test zero_alloc
```

Exact existing hash-chain extraction step (bash):

```sh
set -euo pipefail
out=$(cargo run --locked --release -p xtask -- hash-chain --frames 10000)
echo "$out"
chain=$(echo "$out" | sed -nE 's/.*chain=([0-9a-f]{64}).*/\1/p')
test -n "$chain" || { echo "could not extract a 64-hex chain"; exit 1; }
echo "$chain" > "/tmp/hash-$(uname -m).txt"
```

The cross-arch job downloads these per-architecture artifacts to `hashes/` then runs:

```sh
set -euo pipefail
ls -l hashes
x=$(cat hashes/hash-x86_64.txt)
a=$(cat hashes/hash-aarch64.txt)
echo "x86_64:  $x"
echo "aarch64: $a"
test "$x" = "$a" || { echo "CROSS-ARCH HASH MISMATCH"; exit 1; }
echo "cross-arch chained hashes identical"
```

## exploration-orchestrator per-PR jobs
Requires sibling control-plane, stable Rust with clippy/rustfmt. Both x86_64 and aarch64 run:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test -p orch-core core_validation
cargo test --workspace --all-features
cargo test -p orch-server --test seed_gate
TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos -- --nocapture
```

The final line is the separate tier2-chaos-smoke job with a 30-minute workflow bound. It must not be omitted from a claimed CI-equivalent pass. Neither feature-specific test filters nor a single local architecture establish the full matrix result.

## Definition of done and handoff

Both PRs pass their targeted gates and the existing full CI matrix; canonical golden provenance is independent; B4 passes outside CI using actual exporter rows with both tested revisions recorded. New graph/report docs agree with goldens and CLI help. Unknown versions/malformed inputs fail without panic; duplicate keys are rejected before map insertion, and duplicate regions/original-literal overflow fail before export output creation. No source, tests or fixtures carry private game/ROM identity, operator feature offsets, private paths or raw captured memory/framebuffer. Review all changed artifacts and PR prose with clean-room sentinel searches; raw model transport transcripts are excluded from the plan as recorded in research/artifact-redaction.md. No .github change is planned. No flags, migrations, compatibility layer, service deployment or operator data ingestion are required. A revert removes only these tools; quiesced store export has no mutations to roll back.

The future implementer records checks actually run versus matrix evidence supplied by CI, fixture/vector hashes, actual dependency pins, and any unresolved gate with owner/unblock evidence. It does not call a locally tested single architecture the full matrix. Commit/push/PR actions need later implementation authorization, not this planning request.

Deferred: offline over-merge computation and real trace report outside both repos, production snapshot-store transport, selection-log production, exit-closure probes, dashboards and workload-specific fixtures. ekb2 stays blocked on its existing dependencies. Product exports sufficient data; it does not implement a pair counter. For the external report, numerator counts distinct-frame/visit pairs sharing a projected hash but disagreeing under the chosen finer representation; denominator counts all distinct pairs sharing that hash. State frame versus visit granularity and projection provenance, and report an undefined ratio for denominator zero. This is context, not an in-repo work package.
