# Review: PR A (exporter, canonical encoding, decoder, replay, privacy, oracle, cross-repo ownership)

## Requirement → plan mapping

| Explicit requirement | Plan location | Acceptance |
| --- | --- | --- |
| Replay a padlog from power-on exactly like double-run | 02 "Replay and lifecycle", 01 frame numbering | A1 compares `chain_hash` with `double_run(...).chain_a` across frame overrides |
| One JSONL row per frame, fixed key order, stable/volatile maps, guard-false values as null | 01 "Fixed frame-export contract" | A1 checks keys and order; A2 checks values |
| `proj_hash` is the platform canonical hash | 01 "The actual platform hash", A0 | Literal scorer vectors plus an opt-in differential run |
| `feat_digest` covers all features, with invalid values as null | 01 digest table | A2 recomputes it independently |
| `wram_digest` covers full work RAM | 01 digest table | A2 checks that out-of-map RAM changes only this digest |
| One summary line with `chain_hash` and `projection` | 01, 02 | A1 and the B4 Python script |
| Byte-identical output across runs | 02 A1, 05 B4 | `cmp` on two runs |
| No raw memory, no cartridge path, no offsets printed | 02 lifecycle and A3 | Sentinel search of stdout and stderr |
| Cartridge and map supplied at runtime, never committed; synthetic tests only | 01, 02, 05 | Synthetic generator; clean-room sentinel review |
| Two PRs, no third-repo or CI change | 00, 01 ownership, 05 | A0 kept out of normal CI |
| Explain the hash precisely, or explain why it can't be reproduced | 01 encoding table | A0 |

Coverage is complete. The findings below are about correctness and implementability inside this focus.

---

## Findings

### 1. BLOCKING: An invalid BCD value in any feature aborts the whole trace export

- **Location:** 01 "Decoder and map validity" ("Invalid BCD is an error even for a guard-false feature"). 02 A2 ("BCD decimal/invalid nibble") and A3.
- **Evidence and gap:** The scorer's `decode` (decode.rs:74–81) fails per state, and the plan copies that as a fatal per-run error. But the exporter emits a contiguous per-frame sequence from power-on. 04 import-trace rejects frame gaps, so the operator cannot skip a frame.
  - Guard-false features exist precisely because their memory holds unrelated data in other modes.
  - Boot, title and transition frames will commonly put non-BCD nibbles in a guarded BCD field.
- **Failure mode:** A real recorded trace stops at the first such frame with exit 1 and no output. The tool becomes unusable on exactly the traces it is meant for. The only workaround is truncating with `--frames`, which loses the rest of the trace.
- **Correction (smallest):** `proj_hash` hashes raw bytes and never needs decoding, so it is always defined. Change the rule as follows:
  1. **Guard-false invalid BCD:** emit `null`, as the row already would. This is not an error.
  2. **Guard-valid invalid BCD, or a guard input that is invalid BCD:** emit a documented string sentinel such as `"invalid_bcd"` and continue. Guards whose input cannot be decoded produce `null` for their dependents.
  3. **Docs:** state that such frames have no platform scorer counterpart. The scorer would return a `DecodeError` and record no `state_hash`, even though `proj_hash` is formula-defined.
  4. **A2 and import-trace:** update the expected behaviour. 04 import-trace must also permit the sentinel in its "permitted integer/null/bytes-digest values" check, which is cross-packet but the same contract.

### 2. BLOCKING: A0 and A2 integration tests cannot reach the projection code

- **Location:** 02 surface table ("keep decoder/projection helpers crate-private"). 01 A0 (`tests/canonical_projection.rs` compares "oracle hashes to both literal goldens and the new RW implementation"). 02 A2 (volatile-only changes, raw changes to an invalid stable field, out-of-map RAM changes).
- **Evidence and gap:** Files under `crates/refwork-verify/tests/` link only the crate's public API. The only public entry point proposed is `export_frames`, which needs a cartridge replay. The synthetic ROM cannot place arbitrary bytes at chosen offsets: reordered extraction, signed minima, invalid-nibble BCD, and equal-XOR bytes cases.
- **Failure mode:** One of three things happens. The A0 literal vectors can't be checked against the RW implementation. Or the implementer silently moves them into `#[cfg(test)]` unit tests, which breaks the handoff command `--test canonical_projection`. Or A2 is weakened to whatever the synthetic ROM happens to write.
- **Correction:** Add one narrow `#[doc(hidden)] pub` surface to `frame_export`, something like:
  - `CompiledProjection::from_yaml(&str) -> Result<_, ExportError>`
  - `project(&CompiledProjection, &[u8; 0x20000]) -> ProjectedRow`, returning layout hash, `proj_hash`, maps and `feat_digest`

  The encoding internals stay private. A0 and A2 build WRAM arrays directly through this surface. A1 continues to use the CLI and synthetic ROM.

### 3. BLOCKING (A0 completeness): A0 proves the hash encoding but not which memory the platform captures

- **Location:** 01 "The actual platform hash" and "Decoder and map validity" ("Accept only reads from the actual `wram` region"). A0.
- **Evidence and gap:** The verified-source list covers:
  - the scorer layout and hash functions;
  - EO's copying of `state_hash`;
  - dh-client/worker identities, which are distinct.

  It cites nothing for how the platform resolves a map region named `wram` into the bytes it captures (ExtractRange source and base). RW's own `decode.rs:44-47` only *assumes* `wram` means base 0 of `core.wram()`. The A0 oracle feeds both sides the same synthetic bytes, so it cannot detect a disagreement about which bytes are captured.
- **Failure mode:** Suppose the platform's capture uses a different base, mirror or region binding (for example, a bus-address base or a guest-SDK region table). Then every exported `proj_hash` differs from the platform's hash for the same emulator state, and A0 still passes. That is the exact "similar hash, not the platform hash" outcome the request warns about, and it would invalidate the over-merge measurement.
- **Correction:**
  1. Add an A0 sub-item: cite the file and line where the platform builds `ExtractRange` / region buffers for the reference workload. That is in the guest-sdk / refwork guest / dh-worker path, all already checked out as RW CI siblings.
  2. Record that `wram` region-relative offset 0 equals `core.wram()[0]`, with the same size, and that no other region can be stable in a supported map.
  3. If the binding differs, apply the same "stop PR A, no substitute hash" rule.
  4. If a deterministic fixture exists, add one vector built from the binding (state bytes → captured slice). Otherwise, record the citation in the fixture README.

### 4. IMPROVEMENT: Map rejection rules are stricter than the scorer and may reject real operator maps

- **Location:** 01 "Decoder and map validity" ("Reject unknown, volatile or bytes-valued guard references"; "reject … nonempty returned validation errors").
- **Evidence and gap:** The scorer's `decode` produces values for *all* fields, including volatile ones (decode.rs:45–86). Its `compute_validity` evaluates guards against those decoded values. Nothing cited shows the scorer or RW's validator forbidding a guard on a volatile scalar. The plan also doesn't say what happens with a `width` present on a scalar type, which RW's `Feature.width` allows syntactically.
- **Failure mode:** Some operator maps are valid on the platform, since the scorer compiles them, yet frame-export refuses them. The run fails before the first frame, and the only fix is editing the operator's map, which changes the stable layout and therefore the projection.
- **Correction:** Define the rejection set as *the union of RW `parse_feature_map` errors and what scorer `compile` rejects*, cited from compile.rs, plus the exporter-specific constraint "stable/guard reads only from the `wram` binding" from finding 3. Allow volatile non-bytes guard inputs if the scorer does. In A0, add one case where both implementations accept a volatile-guarded map, and one case where both reject a map, to prove the sets agree.

### 5. IMPROVEMENT: The oracle scratch project will likely fail to build as described

- **Location:** 01 A0 ("disposable standalone oracle Cargo project in test scratch … separate target directory"). 05 opt-in command.
- **Evidence and gap:**
  - If "test scratch" is anywhere under the RW checkout (for example `target/tmp`), Cargo walks upward, finds RW's `[workspace]`, and errors because the package isn't a member.
  - Path dependencies into the scorer workspace pull that workspace's dependency set. A fresh scratch project has no lockfile, so it resolves from the network on first run, and `--locked` can't apply to it.
- **Failure mode:** The A0 differential run, which is the only real proof of canonical identity, fails for environmental reasons. Someone then marks it "unavailable", and PR A merges on literal vectors alone, with no evidence of where those vectors came from.
- **Correction:** In 01/05, specify:
  1. The generated `Cargo.toml` includes an empty `[workspace]` table and lives under `std::env::temp_dir()`, outside both repos.
  2. Seed it with a copy of the scorer's `Cargo.lock` and build with `--offline` when `CARGO_NET_OFFLINE` is set.
  3. Print the resolved scorer revision and oracle outputs, so the implementer can paste the evidence into PR A's text.

  Also state that A0 evidence is the captured output in the PR description, because normal CI never runs it.

### 6. IMPROVEMENT: Padlog loading is not pinned to double-run's loader

- **Location:** 02 "Replay and lifecycle" (the loop follows `double_run.rs:64-114`). 02 surface table (`main.rs:87` parser).
- **Evidence and gap:** The plan pins the frame loop to double-run but not the loader that turns the `--script` file into a `PadLog` in the CLI path. The summary's `chain_hash` must equal double-run's `chain_a` for the *same file*. A1 compares through the library `double_run(...)` call with an already-parsed `PadLog`, so a divergent file loader would go undetected there. Only B4 compares CLI with CLI.
- **Failure mode:** frame-export accepts or decodes a padlog differently from double-run (format detection, trailing data, endianness). The summary chain then differs from the double-run CLI's, and that is caught only in the manual cross-repo smoke.
- **Correction:** Require frame-export to call the exact same padlog-loading function the double-run CLI uses. Add one A1 test that runs both real binaries on the same padlog file and compares `chain_hash` with `chain_a`. This moves the B4 parity check into PR A's own CI.

---

## Areas checked with no material findings

- **Encoding and replay:** stable-layout and canonical byte sequences, including u64 sizes/offsets, the u16 bytes width, the type-name strings, and authored order versus buffer order. Also frame 0 timing, `--frames` and hold-last-pad semantics, and the zero-frame chain.
- **Output contract:** `feat_digest` and `wram_digest` definitions, atomic publication and stdout discipline, sanitizing of the privacy-sensitive diagnostics, and the projection ID.
- **Ownership:** muj9 owns PR A, there is no Cargo coupling, and state-scorer is read-only with no third PR.

Findings 1–3 should be folded into 01/02 before the plan is marked Ready. Findings 4–6 are small text and test additions.
