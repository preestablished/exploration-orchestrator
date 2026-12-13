# Verified store inspection correction

Discovered by following the actual call path after first refinement dispatch. Existing documentation overstates read-only behavior. No source files were modified. This changes the implementation of the chosen store source, not user constraints or the two-PR architecture. It requires a material focused follow-up from all three seats.

- orch-simstate/src/world.rs:478 unconditionally calls Journal::load even for readonly=true.
- journal.rs:199-207 documents torn-tail repair and opens the journal read+write.
- journal.rs:255-260 sets length and syncs when a torn tail is detected.
- journal.rs:228-250 and 264-270 panic on corruption/version errors, including a path.
- world.rs:494-499 asserts on replay digest mismatch.
- world.rs:639-644 prints a TIER2_SIM_RELOAD marker in the readonly branch.

Required correction: shared pure journal scanner; proposed Journal::load_readonly uses read-only open, no repair, structured errors for torn/corrupt/version input. Existing resume loader retains repair semantics and chaos gates. Route readonly reconstruction through the new reader, remove its stdout marker, and return a sanitized error on readonly digest mismatch. No new production transport, duplicate replayer or copy-and-repair scratch workaround. Prove source inventory unchanged even on failures, and keep resume/chaos tests. This is a scoped change to orch-simstate within PR B, not a third PR.

## crates/orch-simstate/src/journal.rs:199
```text
199:         }
200:     }
201: 
202:     /// Scans the journal, truncating a torn tail (`set_len` + sync) at the
203:     /// first short/corrupt trailing frame. A checksum failure *followed by*
204:     /// more valid frames is real corruption, not a torn tail — loud panic.
205:     /// An empty file (SIGKILL between create and the header write) loads
206:     /// empty; a nonempty journal must start with a version-1 header.
207:     pub fn load(dir: &Path) -> std::io::Result<(Vec<JournalRecord>, LoadStats)> {
208:         let path = dir.join(JOURNAL_FILE);
209:         let file = OpenOptions::new().read(true).write(true).open(&path)?;
210:         let mut bytes = Vec::new();
211:         (&file).read_to_end(&mut bytes)?;
```

## crates/orch-simstate/src/journal.rs:255
```text
255:         let mut truncated_bytes = 0u64;
256:         if let Some(torn_at) = torn_at {
257:             truncated_bytes = (bytes.len() - torn_at) as u64;
258:             file.set_len(torn_at as u64)?;
259:             file.sync_data()?;
260:         }
261: 
262:         if let Some(first) = records.first() {
263:             assert_eq!(
264:                 first,
265:                 &JournalRecord::Header {
266:                     version: JOURNAL_VERSION
267:                 },
268:                 "journal {path:?}: unsupported or missing version header"
269:             );
270:         }
271: 
272:         let stats = LoadStats {
273:             frames: records.len() as u64,
274:             truncated_bytes,
275:         };
276:         Ok((records, stats))
```

## crates/orch-simstate/src/world.rs:476
```text
476:         readonly: bool,
477:     ) -> std::io::Result<(Self, LoadStats)> {
478:         let (records, stats) = Journal::load(dir)?;
479:         let (mut hypervisor, mut scorer, mut store, mut synth) = fresh_fakes();
480: 
481:         let applied: std::collections::HashMap<u64, u64> = records
482:             .iter()
483:             .filter_map(|record| match record {
484:                 JournalRecord::Applied { op_id, digest } => Some((*op_id, *digest)),
485:                 _ => None,
486:             })
487:             .collect();
488:         let check = |op_id: u64, digest: u64| {
489:             if break_mode.is_some() {
490:                 return;
491:             }
492:             // A missing Applied frame means the crash landed between append
493:             // and apply — the re-invoked result is authoritative.
494:             if let Some(expected) = applied.get(&op_id) {
495:                 assert_eq!(
496:                     digest, *expected,
497:                     "replay digest mismatch at op {op_id}: hidden nondeterminism in the fakes"
498:                 );
499:             }
500:         };
501: 
502:         let mut max_op_id = 0u64;
503:         let mut perturbed = false;
```

## crates/orch-simstate/src/world.rs:637
```text
637:         // reopen — a fingerprint read must not mutate the state-dir (C3).
638:         // The returned world is journal-less and must not be driven further.
639:         if readonly {
640:             println!(
641:                 "TIER2_SIM_RELOAD readonly frames={} truncated_bytes={}",
642:                 stats.frames, stats.truncated_bytes
643:             );
644:             return Ok((
645:                 Self {
646:                     hypervisor: Persistent::new(hypervisor, None),
647:                     scorer: Persistent::new(scorer, None),
648:                     store: Persistent::new(store, None),
649:                     synth: Persistent::new(synth, None),
650:                 },
651:                 stats,
652:             ));
653:         }
654: 
```

## Verified caller inventory after focused review

`rg` over crates/, bins/, scripts/ for reload_readonly, reload_broken_readonly and TIER2_SIM_RELOAD finds the tier2 fingerprints at tier2_chaos.rs:349/351 (after final clean exit) and the served-resume pre-relaunch guard at :876 (immediately after SIGKILL), plus method definitions/markers. Therefore shared readonly inspection must tolerate a torn tail as an in-memory intact prefix without repairing it. Keep LoadStats.truncated_bytes as would-truncate/ignored byte count for this path; orch-graph export separately rejects nonzero count. The marker assertion at :599-607 inspects the relaunched daemon's captured stdout; ordinary world.rs:667 emits that marker and remains unchanged. No caller consumes the readonly world.rs:641 marker, so remove only that marker. This source-verified local error-policy correction preserves the chosen reader/scanner architecture and closes focused F1 without a new public boundary or another review loop. Required regression tests remain B0 and full tier2 CI.
