# Capture binding source evidence

Read-only source inspection, no VM or emulator experiment executed. The numbered plan records the conclusion and oracle gate.

## reference-workload/crates/refwork-harness/src/regions.rs:147
```text
147:     unsafe fn static_array<const N: usize>(&mut self) -> Result<&'static mut [u8; N], RegionError> {
148:         self.ensure_unpublished()?;
149:         if self.len != N {
150:             return Err(RegionError::WrongSize {
151:                 name: self.name,
152:                 expected: N,
153:                 actual: self.len,
154:             });
155:         }
156:         self.mark_published();
157:         // Safety: upheld by the caller of `HarnessRegions::activate_for_emu`.
158:         Ok(unsafe { &mut *(self.ptr.as_ptr() as *mut [u8; N]) })
159:     }
```

## reference-workload/crates/refwork-harness/src/regions.rs:347
```text
347:     /// must not manufacture additional mutable aliases to the same mappings.
348:     pub unsafe fn activate_for_emu(mut self) -> Result<ActiveEmuRegions, RegionError> {
349:         self.validate_emu_sizes()?;
350: 
351:         let buffers = RegionBuffers {
352:             // Safety: this method consumes the owner and stores it inside
353:             // `ActiveEmuRegions`, preventing safe post-publication access.
354:             wram: unsafe { self.wram.static_array::<WRAM_SIZE>()? },
355:             vram: match &mut self.vram {
```

## reference-workload/crates/refwork-harness/src/agent.rs:108
```text
108: pub(crate) fn publish_regions_with<R: RegionRegistrar>(
109:     registrar: &R,
110:     regions: &HarnessRegions,
111: ) -> Result<AgentPublication, AgentPublishError> {
112:     let entries: [(&'static str, u64, usize, RegionFlags); 3] = [
113:         (
114:             "wram",
115:             regions.wram().gva(),
116:             regions.wram().len(),
117:             RegionFlags::empty(),
118:         ),
119:         (
120:             "framebuffer",
```

## determinism-hypervisor/crates/dh-worker/src/service.rs:3405
```text
3405:     for (index, range) in capture.ranges.iter().enumerate() {
3406:         if range.region.is_empty() {
3407:             return Err(Status::invalid_argument(format!(
3408:                 "capture.ranges[{index}].region must not be empty"
3409:             )));
3410:         }
3411:         let region = manifest.resolve(&range.region).ok_or_else(|| {
3412:             Status::failed_precondition(format!(
3413:                 "capture.ranges[{index}].region {:?} is not published",
3414:                 range.region
3415:             ))
3416:         })?;
3417:         if region.layout_version != range.layout_version {
3418:             return Err(Status::failed_precondition(format!(
3419:                 "capture.ranges[{index}] layout_version {} != manifest {} for region {:?}",
3420:                 range.layout_version, region.layout_version, range.region
3421:             )));
3422:         }
3423:         let end = range
3424:             .offset
3425:             .checked_add(u64::from(range.len))
3426:             .ok_or_else(|| {
3427:                 Status::invalid_argument(format!("capture.ranges[{index}] overflows"))
3428:             })?;
3429:         if end > region.len {
3430:             return Err(Status::invalid_argument(format!(
3431:                 "capture.ranges[{index}] exceeds region {:?} length {}",
3432:                 range.region, region.len
3433:             )));
3434:         }
3435:         let start = out.feature_bytes.len();
3436:         out.feature_bytes.resize(start + range.len as usize, 0);
3437:         channel
3438:             .read_region(&range.region, range.offset, &mut out.feature_bytes[start..])
3439:             .map_err(|e| capture_region_error(&range.region, e))?;
```

## guest-sdk/crates/detguest-host/src/manifest.rs:109
```text
109:     /// Resolve + read a published region (API.md §2 `read_region`): walks the
110:     /// extent list, concatenating logically, reading each overlapping piece
111:     /// via `GuestMem::read`. This is the primitive the hypervisor's
112:     /// `ReadGuestMemory(region=..)` delegates to.
113:     pub fn read_region(
114:         &self,
115:         name: &str,
116:         offset: u64,
117:         buf: &mut [u8],
118:     ) -> Result<(), RegionReadError> {
119:         let manifest = self.read_manifest()?;
120:         let region = manifest
121:             .resolve(name)
122:             .ok_or(RegionReadError::NameNotFound)?;
123:         let want = buf.len() as u64;
124:         let end = offset
125:             .checked_add(want)
126:             .ok_or(RegionReadError::OutOfBounds)?;
127:         if end > region.len {
128:             return Err(RegionReadError::OutOfBounds);
129:         }
130:         // The extents must cover at least the region length (extents summing
131:         // past it are tolerated — the walk stops at the requested range).
132:         // Checked fold: extent lens are guest-written; a wrapping sum could
133:         // forge coverage.
134:         let covered = region
135:             .extents
136:             .iter()
137:             .try_fold(0u64, |a, x| a.checked_add(x.len))
138:             .ok_or(RegionReadError::OutOfBounds)?;
139:         if covered < region.len {
140:             return Err(RegionReadError::OutOfBounds);
141:         }
142:         let mut remaining = buf;
143:         let mut to_skip = offset;
144:         for x in &region.extents {
145:             if remaining.is_empty() {
146:                 break;
147:             }
148:             if to_skip >= x.len {
149:                 to_skip -= x.len;
150:                 continue;
151:             }
152:             let take = u64::min(x.len - to_skip, remaining.len() as u64) as usize;
153:             let (chunk, rest) = remaining.split_at_mut(take);
154:             let gpa = x
155:                 .gpa
156:                 .checked_add(to_skip)
157:                 .ok_or(RegionReadError::OutOfBounds)?;
158:             self.gm.read(gpa, chunk)?;
159:             remaining = rest;
160:             to_skip = 0;
161:         }
162:         debug_assert!(remaining.is_empty(), "coverage checked above");
163:         Ok(())
164:     }
165: }
```

## exploration-orchestrator/crates/orch-server/src/experiment.rs:2465
```text
2465:             return Err(loop_data_loss("scorable jobs and preview inputs differ"));
2466:         }
2467:         let preview =
2468:             preview_batch(&self.commit_state, parent, children, rules).map_err(commit_error)?;
2469:         let mut slots = vec![None; expected];
2470:         for ((job, child), commit) in jobs.iter().zip(children).zip(preview) {
2471:             slots[job.job_idx as usize] = Some(SlotDecision {
2472:                 commit,
2473:                 burst: job.burst.burst.burst_id,
2474:                 hash: child.payload.state_hash,
2475:                 cell: child.payload.cell,
2476:                 score_bits: child.payload.score.get().to_bits(),
2477:                 novelty_bits: child.payload.novelty_at_commit.get().to_bits(),
2478:                 goal: child.goal,
2479:             });
2480:         }
2481:         transition
2482:             .stage(
```

## exploration-orchestrator/crates/orch-simstate/src/world.rs:97
```text
97:     pub fn new(inner: T, journal: Option<SharedJournal>) -> Self {
98:         Self { inner, journal }
99:     }
100: 
101:     /// The wrapped fake, for comparators and test inspection.
102:     #[must_use]
103:     pub fn inner(&self) -> &T {
104:         &self.inner
105:     }
106: }
```
