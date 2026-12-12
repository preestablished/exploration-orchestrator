# Focused follow-up: trace-loop-analysis revised plan

## Requirement → plan/gate map

| Requirement | Where closed | Verdict |
| --- | --- | --- |
| Read-only store inspection (pure scanner, structured errors, resume repair preserved) | 03 B0; 04 export source and inventory tests | **Open**, see F1 |
| Actual scorer canonical hash (layout, domain, raw stable bytes, u64/u16 widths, authored order, guards/bins excluded) | 01 hash table; evidence at `hash.rs:22`, `compile.rs:619-646`, `lib.rs:47-105` | Closed |
| Capture binding from WRAM to scorer slices | 01 binding chain (`regions.rs:147/354`, `agent.rs:112-119`, `service.rs:3405-3439`, `manifest.rs:109-165`) | Closed |
| Standalone oracle using only scorer-owned APIs, pinned revision, separate workspace/target, no skip | 01 A0; 05 first command; probe 2 | Closed. Feasibility is probe-verified; parity is correctly left to A0 |
| Public projector seam shared by exporter and vectors | 02 `FrameProjector::compile` / `project_wram` → `FrameProjection` | Closed |
| Safe output destination | 02 A3 (path/symlink/hard-link aliases, exclusive temp file, rename); 04 source-descendant, symlinked-parent and identity rejection | Closed |
| Maximal-run and range validation | 04: adjacent-differ rule under collapse, one frame per visit otherwise, contiguous partition, count/final_node checks, tamper tests | Closed. Wording nit in I3 |
| Complete GraphInput parity, then LoopReport parity | 03 B1 | Closed in intent. Mechanics in I1 |
| Store CLI report JSON vs `analyze(load_graph)` DTO, including duplicate witnesses and diagnostics | 04 final paragraph | Closed |
| Masked malformed BCD | 01 decoder; 02 A2 | Closed, see assessment below |
| Two PRs, per-repo CI-equivalent handoff, private-runner CLIs unchanged | 05 | Closed |

**Masked malformed BCD.** The plan satisfies the stated focus:
- Guard inputs are decoded raw, and leaf guards are evaluated with every guard input treated as valid. This matches `predicate.rs:494-507`.
- A guard-false output becomes `null` without decoding its payload.
- A guard-valid malformed BCD fails the export, and so does a malformed guard input.
- No sentinel value is added.
- `proj_hash` still hashes the raw stable bytes through the unchanged formula.
- The plan discloses that the scorer service may reject that state.

This keeps the user's null/output contract and the exact `canonical_hash` algorithm. A2 pins both branches.

## Findings

### F1 — Blocking: B0 changes the readonly reload contract without checking its existing tier2 consumer

**Location:** 03 "Read-only journal prerequisite", second and third paragraphs. Also 05 order step 4.

**Evidence:**
- `world.rs:637-643` describes the readonly path as "a fingerprint read must not mutate the state-dir (C3)".
- That path prints `TIER2_SIM_RELOAD readonly frames=… truncated_bytes=…`.
- A marker that reports *truncated bytes* on a readonly path implies a tier2 harness reads it after kill-induced torn tails.
- B0 changes two things at once for every `reload_readonly` caller:
  - a torn tail becomes `InvalidData`;
  - the marker is deleted.
- 03 then claims "tier2 chaos remain green", but there is no caller inventory behind that claim. 05 lists `TIER2_ENABLE=1 cargo test -p orchestratord --test tier2_chaos` as a required CI job.

**Failure:**
- A tier2 fingerprint read after SIGKILL could hit a torn tail and now fail instead of reading the committed prefix.
- A harness that greps the marker loses it.
- Either way the mandatory tier2-chaos-smoke job could break. An executor following the plan literally would either break CI or improvise a contract change mid-PR.

**Smallest correction:**
1. Have the shared pure scanner return `(records, torn_at)`.
2. `Journal::load` keeps applying `set_len` + sync and its panics.
3. `Journal::load_readonly` opens read-only and treats a torn tail as an in-memory prefix with no write. It reports the would-truncate byte count in `LoadStats`. It returns `InvalidData` only for mid-file corruption and bad or unsupported headers.
4. The readonly digest mismatch still becomes a path-free `Err`.
5. Move the `println!` marker out of `world.rs` into the tier2 caller(s) of `reload_readonly`, found by inventorying callers of the marker and of `reload_readonly`. The marker then still reports `truncated_bytes` from the stats.
6. `orch-graph export` rejects `stats.truncated_bytes > 0` as a non-quiesced store input. That enforces the operator precondition at the CLI rather than in the shared loader.
7. Gate B0 adds:
   - readonly reload on a torn tail leaves bytes and file list unchanged and reports the count;
   - export CLI fails on that same store with inventory unchanged;
   - the tier2 marker is still emitted by its caller.

If the inventory proves no caller depends on torn-tail tolerance or the marker, record that evidence in `store-inspection-correction.md` and keep the current design. The plan must contain one or the other.

### I1 — Improvement: make GraphInput equality mechanically possible and order-stable

**Location:** 03 B1, "also assert equality of the complete GraphInput".

**Evidence:** The brief says GraphInput has no serialization. Nothing states it derives `PartialEq`/`Debug`. `load_graph`'s internal collection order (batch fold order, any maps) is not tied to `to_graph_input`'s canonical edge order.

**Failure:** The executor either cannot write the assertion or gets order-only mismatches and weakens it to report-only equality, which is exactly what this gate exists to prevent.

**Correction:**
- Add `#[derive(Debug, PartialEq, Eq)]` to GraphInput and its parts where absent. This is not a wire change.
- Specify that `to_graph_input` emits nodes by ID and observations in `(batch_seq, job_idx)` order. Either `load_graph` already yields that order, or the test compares both sides after one documented normalization.

### I2 — Improvement: fix the shape of `interpretation` for store reports

**Location:** 04 "Report JSON", `interpretation`.

**Evidence:**
- `termination_reason` is specified only "for trace reports".
- `trace_boundary` is nullable.
- Store presence/absence of `termination_reason` is unspecified, while the top-level order is fixed and the store CLI report test compares JSON.

**Failure:** The field is omitted in one implementation and `null` in another, so the committed goldens and docs diverge.

**Correction:** Always emit `termination_reason`: `"end_of_trace"` for traces, `null` for store. Pin this in the schema doc and in the store CLI report test.

### I3 — Improvement: two wording tightenings so tests and text cannot diverge

- **01 decoder:** "need not decode its masked BCD payload" → "must not decode or fail on its masked payload". A2 already pins the `null` result; the text should not permit a failing implementation.
- **04 trace validation:** "frames_read == visit_count only when collapse_runs=false" reads as forbidding equality under collapse, which happens legitimately when there are no runs.
  - Replace with: "when collapse_runs=false require frames_read == visit_count; in all cases require Σ frame_count == frames_read".

No other material findings. The capture binding, oracle harness, projector seam, destination safety, run/range validation, store report parity and masked-BCD handling are executable as written once F1 is resolved.
