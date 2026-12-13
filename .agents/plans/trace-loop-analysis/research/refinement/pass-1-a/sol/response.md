PR A’s architecture is sound. Keep the dedicated replay loop, checked decoder, locally reproduced canonical encoding and pinned scorer oracle. I found no blocking issue in the supplied evidence; two small acceptance improvements would make execution more reliable.

| Explicit requirement | Plan location | Observable acceptance |
| --- | --- | --- |
| Fixed `frame-export` CLI; runtime cartridge/map/padlog | 01 contract; 02 CLI/lifecycle | A1 real-binary tests; A3 argument/input failures |
| Actual platform canonical hash | 01 exact byte encoding and A0 | Pinned-scorer differential run plus literal vectors in normal CI |
| Complete stable/volatile decoded representation, invalid values null | 01 decoder/value contract; 02 | A2 scalar, bytes, validity and digest cases |
| Power-on replay and double-run chain parity | 02 replay; 05 smoke | A1 frame-override matrix and B4 summary/`chain_a` comparison |
| Deterministic rows and summary | 01 serialization; 02 emitter | A1 repeated byte comparisons and field-order assertions |
| No raw memory/framebuffer output or sensitive diagnostics | 02 error boundary | A3 sentinel checks; final clean-room review |
| Two repository packages without a third production dependency | 01 ownership; 05 sequence | Independent repository CI; opt-in oracle outside production dependencies; B4 file-boundary smoke |
| Offline over-merge remains outside product code | 00 scope; 05 deferrals | Product emits the three identities and decoded representation; no metric implementation |

The coding path is executable: parse and validate the map → compile checked reads and guards → initialize the emulator exactly as double-run → advance one frame → check fault and blit → update the existing replay chain → decode all fields before applying validity → calculate canonical and exported-vector digests → stream one row → publish the file → print the summary. The canonical encoding agrees with the supplied scorer source: authored layout order, raw stable slices, and no validity or discretization masking.

1. **Improvement — distinguish decoder proof from canonical-hash proof.**  
   **Location:** 01 A0; 02 A2.  
   **Evidence/gap:** A0 includes signed/endian/BCD cases, but its driver compares layout and canonical hashes. `scorer-novelty/src/hash.rs:22–29` hashes raw slices before decoding, so those comparisons cannot establish correct decoded numbers or guard results. A2 names the appropriate decoder cases but does not explicitly require literal expected values and validity masks.  
   **Failure mode:** An implementation could pass every canonical vector while exporting packed BCD integers, incorrectly signed values, or incorrect null masks. Repeatability and independently recomputed `feat_digest` would still pass if both consume those wrong exported values.  
   **Small correction:** Require A2 fixtures to assert literal expected decoded values and validity masks, including BCD digit-pair order, high-bit unsigned guard inputs, signed boundary comparisons and a guard whose referenced field is itself invalid. Keep these assertions separate from digest assertions. Extending the existing oracle to return decoded values is optional; no additional architecture is needed.

2. **Improvement — make input-alias protection an explicit acceptance case.**  
   **Location:** 02 lifecycle and A3.  
   **Evidence/gap:** The lifecycle promises rejection of output aliases to cartridge/map/padlog, including symlinks and hard links. A3 does not explicitly exercise that promise. Adjacent temporary publication makes this significant: without the identity check, rename can successfully replace an input pathname.  
   **Failure mode:** A successful export can destroy an operator input even though replay and row generation are correct.  
   **Small correction:** Add real-CLI A3 cases for direct-path, symlink and hard-link aliases. Assert exit 2, empty stdout, unchanged input bytes and no leftover temporary output. Cover the three input roles without requiring every combination to become a separate fixture.

These corrections preserve the selected design, fixed CLI contracts and two-PR ownership. Neither requires another repository change or a CI workflow edit.
