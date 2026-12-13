# Supplemental evidence for selected-plan refinement

No changed user constraint or criterion. A more precise reusable pattern was located after proposal dispatch: reference-workload `phase4_capture_export::decode_packed` already preserves unsigned big-endian integers and represents bytes features as `blake3:<hex>` without raw output. It still returns BCD packed integers, so it cannot directly supply scorer-compatible numeric BCD decoding. Existing command behaviors must remain outside this change unless a shared helper is intentionally corrected with regressions. The new exporter can use a small dedicated typed decoder, referencing this digest precedent.

## reference-workload/crates/refwork-verify/src/phase4_capture_export.rs:435
```text
435: pub(crate) fn decode_packed(map: &FeatureMap, bytes: &[u8]) -> Result<Vec<Value>, String> {
436:     let mut at = 0;
437:     let mut out = Vec::new();
438:     for f in &map.features {
439:         let width = f
440:             .feature_type
441:             .derived_width()
442:             .or(f.width)
443:             .ok_or("unresolved feature width")? as usize;
444:         let b = bytes
445:             .get(at..at + width)
446:             .ok_or("feature decode width mismatch")?;
447:         out.push(decode(&f.feature_type, b));
448:         at += width;
449:     }
450:     if at != bytes.len() {
451:         return Err("feature bytes contain trailing data".into());
452:     }
453:     Ok(out)
454: }
455: fn decode(t: &FeatureType, b: &[u8]) -> Value {
456:     match t {
457:         FeatureType::U8 | FeatureType::Bitflags8 | FeatureType::Bcd8 => b[0] as u64,
458:         FeatureType::I8 => return Value::from(b[0] as i8 as i64),
459:         FeatureType::U16le | FeatureType::Bitflags16le | FeatureType::Bcd16le => {
460:             u16::from_le_bytes([b[0], b[1]]) as u64
461:         }
462:         FeatureType::U16be => u16::from_be_bytes([b[0], b[1]]) as u64,
463:         FeatureType::I16le => return Value::from(i16::from_le_bytes([b[0], b[1]]) as i64),
464:         FeatureType::I16be => return Value::from(i16::from_be_bytes([b[0], b[1]]) as i64),
465:         FeatureType::U32le | FeatureType::Bitflags32le => {
466:             u32::from_le_bytes(b.try_into().unwrap()) as u64
467:         }
468:         FeatureType::U32be => u32::from_be_bytes(b.try_into().unwrap()) as u64,
469:         FeatureType::I32le => return Value::from(i32::from_le_bytes(b.try_into().unwrap()) as i64),
470:         FeatureType::I32be => return Value::from(i32::from_be_bytes(b.try_into().unwrap()) as i64),
471:         FeatureType::Bytes => return Value::String(format!("blake3:{}", blake3::hash(b).to_hex())),
472:     }
473:     .into()
474: }
475: fn validate_resume(
476:     path: &Path,
477:     opts: &CaptureExportOptions,
478:     layout: &Layout,
479: ) -> Result<usize, String> {
480:     if !path.exists() {
481:         return Ok(0);
482:     }
483:     let text = fs::read_to_string(path).map_err(|e| format!("cannot read existing index: {e}"))?;
484:     let mut ids = BTreeSet::new();
```

## Further verified boundaries
- `orch-core::types::NodeId::ROOT` is 0 (`types.rs:21`). NodeStatus variants are Frontier, Expanded, Pruned, Goal (`types.rs:283`).
- `orch-checkpoint::ExperimentState` variants include Stopped (`lib.rs:28`).
- `orch-server/src/experiment.rs:2752-2777` stores scorer `result.state_hash` directly in `SynthContextAttrs`; no recomputation in the orchestrator.
- `refwork-dh-client` wraps HypervisorWorker. `determinism-hypervisor/crates/dh-worker/src/runtime.rs:656` returns the execution hash-chain, not the scorer feature hash. Mock hashes likewise are synthetic worker identities.
- Snapshot-store snapshot/page/input-log identifiers bind storage bodies; these are distinct from feature canonical identity. No snapshot-store modification required.
- Both inspected state-scorer worktrees resolve the identical brief revision. No source changes occurred during research.
- `bn request list --json` in exploration-orchestrator returned an empty array. Existing d6ap/muj9 beans are canonical execution ownership, not new upstream requests. External request filing is deferred to future authorized execution if needed.

## Resolved canonical details (source read after proposal dispatch)
- state-scorer `scorer-features/src/lib.rs:47-105`: Bytes width is u16; exact type strings are u8, u16le, u16be, u32le, u32be, i8, i16le, i16be, i32le, i32be, bitflags8, bitflags16le, bitflags32le, bcd8, bcd16le, bytes. All identical to RW serde type strings.
- `scorer-features/src/schema.rs:33-35` region size is u64. `lib.rs:219-227` region_offset is u64. `compile.rs:577` assigns authored p.offset directly to region_offset; buffer offsets only locate captured slices and are not hashed.
- `scorer-features/src/predicate.rs:494-510` compute_validity evaluates each guard against decoded values with all fields treated as valid. Guards do not chain. RW leaf guards can use this same interpretation; compare numeric values in a widened signed domain. Invalid BCD decoding fails before validity in scorer pipeline.
- EO workspace auto-discovers `bins/*` and `crates/*`; adding orch-graph needs no explicit member list change. serde_json and blake3 already exist in EO workspace dependencies; RW verify already depends on both.
- RW `main.rs:87-123` is a hand-rolled command dispatch. `lib.rs:20-43` owns module exports. No argument framework/dependency invention is needed.
