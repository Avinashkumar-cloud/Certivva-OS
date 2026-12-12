# Phase 1 Brief: Bootable Foundation (M1.1 – M1.12)

## Milestones (One per Session, in Order)
1. **M1.1 Build Config:** Cargo workspace (`kernel`, `boot`, `tools/xtask`), pinned nightly in `rust-toolchain.toml`, `targets/x86_64-certivva-kernel.json`, `kernel/linker.ld`, `just build` compiles cleanly with zero SSE/XMM instructions.
2. **M1.2 Limine Boot:** Limine UEFI integration, `BootInfo` contract (`ADR-0006`), deterministic FAT32 ESP builder in `tools/xtask`, `just run` reaches kernel entry in QEMU+OVMF.
3. **M1.3 Kernel Entry + BSS/Stack:** Entry stub (clear DF, zero BSS if needed, 16-byte aligned kernel stack) -> `kmain(&BootInfo)`.
4. **M1.4 Serial:** 16550 UART on COM1 (`0x3F8`) + `klog!` with levels and subsystem tags.
5. **M1.5 Panic:** Panic handler: message, location, registers, frame-pointer backtrace to serial + framebuffer; test-mode `isa-debug-exit` non-zero exit.
6. **M1.6 CPUID:** Vendor, brand, family/model/stepping, feature table (SSE2, XSAVE, NX, PAT, 1 GiB pages, RDRAND/RDSEED, invariant TSC, x2APIC, SMEP, SMAP, UMIP, FSGSBASE); enable NX, CR0.WP, SMEP/SMAP where present; log what was not enabled.
7. **M1.7 GDT + TSS:** 64-bit GDT + TSS with IST stacks for `#DF`, `NMI`, `#MC`.
8. **M1.8 IDT + Exceptions:** IDT for all 256 vectors; exception handlers log and route to fault path; deliberate stack-overflow double-fault test on IST (must not triple-fault).
9. **M1.9 Memory Map:** Parse `BootInfo` memory map; classify, total, detect overlaps and gaps defensively (host-tested + boot-tested).
10. **M1.10 Framebuffer Diagnostics:** Light-themed Certivva OS screen drawn in code (wordmark, build ID, CPU, memory totals, step checklist, embedded bitmap font with documented license), bounds-checked; boots cleanly if framebuffer absent.
11. **M1.11 ACPI RSDP / Tables:** RSDP discovery, checksum validation, RSDT/XSDT, MADT, FADT, HPET, MCFG (static parse only, no AML).
12. **M1.12 Automated Boot Acceptance (Gate 1):** `CERTIVVA-BOOT: OK phase=1 build=<id>` printed only after all prior steps succeed; `just gate 1` runs all Gate 1 checks and archives `evidence/<YYYY-MM-DD>/gate-1.json` + dated report.

## Gate 1 Acceptance Criteria
- `just test-boot`: headless boot, `CERTIVVA-BOOT: OK phase=1 build=<id>` seen within timeout, exit 0.
- Panic test: deliberate test-only panic produces readable report and non-zero exit.
- Double-fault test: deliberate stack overflow caught on IST stack and reported (not a triple fault).
- Memory-map test: usable memory matches QEMU `-m` setting within documented firmware overhead.
- Screenshot: QEMU `screendump` of diagnostic screen archived.
- Negative test: boot marker must **not** appear when an initialization step is forced to fail.
