# Open Questions & Spec Contradictions

Last checked against `docs/vision/NOVA-V4-full-spec.md` and `NOVA_OS_Antigravity_Master_Prompt_v5`: **2026-12-11**

## 1. Resolved Contradictions (Spec vs. Master Prompt v5 vs. User Directive)

### OQ-001: Project Naming (NOVA OS vs. Certivva OS)
- **Source conflict:** `docs/vision/NOVA-V4-full-spec.md` and the base text of `NOVA_OS_Antigravity_Master_Prompt_v5` use `NOVA OS` (`nova-os`, `x86_64-nova-kernel.json`, `NOVA-BOOT:`, `NOVA-TEST:`).
- **Resolution:** Per explicit user directive (2026-12-11), the operating system is **Certivva OS** (`certivva-os`, `x86_64-certivva-kernel.json`, `certivva-proto`, `certivva.app.toml`, `CERTIVVA-BOOT:`, `CERTIVVA-TEST:`). `docs/vision/NOVA-V4-full-spec.md` is preserved unmodified as the historical vision specification.

### OQ-002: Phase 1 Milestone Numbering (M1.1–M1.12)
- **Source conflict:** `NOVA-V4-full-spec.md` Part 7.1 combines entry stub + serial into M1.3 and ends with M1.11 (boot marker) and M1.12 (Gate 1 tests). `NOVA_OS_Antigravity_Master_Prompt_v5` splits entry stub + BSS/stack (M1.3) and serial (M1.4), shifting M1.4–M1.11 by one and ending with M1.12 (automated boot acceptance).
- **Resolution:** Master Prompt v5 explicitly supersedes V4 (`Supersedes: V4`). `ROADMAP.md` uses the v5 numbering:
  - M1.1 build config | M1.2 Limine boot | M1.3 kernel entry + BSS/stack | M1.4 serial | M1.5 panic | M1.6 CPUID | M1.7 GDT+TSS | M1.8 IDT + exceptions (incl. double-fault test on IST) | M1.9 memory map | M1.10 framebuffer diagnostic screen | M1.11 ACPI RSDP/tables | M1.12 automated boot acceptance.

### OQ-003: Boot Image Format (`xorriso` ISO vs. FAT32 ESP)
- **Source conflict:** Master Prompt v5 audits `xorriso` (used for hybrid ISOs), whereas `NOVA-V4-full-spec.md` Part 6.2 specifies a rootless FAT32 ESP image (`mtools` or Rust `xtask`).
- **Resolution:** On Windows, neither `xorriso` nor `mtools` is installed. A Rust `xtask` that builds a deterministic FAT32 ESP image (or stages files for QEMU+OVMF) works cross-platform without root or external POSIX tools. `xorriso` remains optional for ISO distribution in Phase 10. See ADR-0004.

### OQ-004: Build Entry Point (`just` vs. `cargo xtask`)
- **Source conflict:** Master Prompt v5 requires `just test`, while V4 Part 6.2 allows `just` or `cargo xtask`.
- **Resolution:** Provide `justfile` as the primary command surface (`just build`, `just test`, `just gate 1`, etc.) backed by a `tools/xtask` Rust crate so complex logic (FAT32 ESP creation, QEMU orchestration, `gate-N.json` generation) is portable across Windows and Linux. See ADR-0004.

---

## 2. Open Technical Questions (To Resolve During Phase 1–4)

| ID | Question | Target Milestone | Verification Plan |
|----|----------|------------------|-------------------|
| OQ-005 | **RESOLVED (2026-12-11):** `rustc 1.99.0-nightly` requires `-Z json-target-spec` and `"rustc-abi": "softfloat"` (not `"x86-softfloat"`). `llvm-objdump -d` confirmed `SSE_INSNS_COUNT: 0` in `.text`. | M1.1 | Verified in `docs/testing/reports/2026-12-11.md`. |
| OQ-006 | **RESOLVED (2026-12-11):** Limine `v8.x-binary` (`BOOTX64.EFI`) boots `certivva-kernel` cleanly with `LIMINE_BASE_REVISION(3)` and `boot/limine.conf` (`protocol: limine`, `path: boot():/boot/certivva-kernel`). | M1.2 | Verified in QEMU + OVMF (`just test-boot`). |
| OQ-007 | Exact virtual address layout (`HHDM` offset, kernel heap, guarded stacks, kernel image base `-2GiB`). | M1.2 / Phase 2 | Verify Limine HHDM guarantees and finalize virtual map ADR before Phase 2 VMM. |
| OQ-008 | Capability revocation mechanism: Capability Derivation Tree (CDT) vs. indirection/forwarder objects. | Phase 3 | Write dedicated ADR comparing memory overhead, $O(1)$ vs $O(k)$ revocation, and lock/SMP implications. |
| OQ-009 | Synchronous `call` scheduling: priority inheritance vs. scheduling-context donation (seL4-MCS style). | Phase 3 | Write dedicated ADR before implementing `call` fast-path. |
| OQ-010 | Object store layout (CoW B-tree vs. log-structured) and checksum choice (BLAKE3 vs. CRC32C+SHA-256). | Phase 4 | Write dedicated ADR and validate with deterministic crash-point simulator. |
