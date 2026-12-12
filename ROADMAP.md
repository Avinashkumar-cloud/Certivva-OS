# Certivva OS Roadmap

## Release Ladder (Vertical Slices)
- **R0.1 Boot** (Gate 1): Boots in QEMU + OVMF; diagnostic framebuffer screen; `CERTIVVA-BOOT: OK` marker.
- **R0.2 Actors** (Gates 2–3): `rootd` starts two services; unauthorized access denied; kill and supervised restart.
- **R0.3 Objects** (Gate 4): Create linked objects, persist, crash-inject, recover; generated file view.
- **R0.4 Workspace** (Gates 5–6): Compositor with spatial workspace, two linked components, adaptation log, restore after reboot.
- **R0.5 Assisted** (Gates 5–7): Signed native notes app edits object; AI intent denied then approved; audit log inspected.
- **R1.0 Release** (All Gates + Phase 10): Installer, recovery, transactional update with rollback, hardware matrix.

---

## Phase 1: Bootable Foundation (M1.1 – M1.12)

| ID | Milestone | Objective | Status |
|----|-----------|-----------|--------|
| **M1.1** | Build Config | Cargo workspace members (`kernel`, `boot`, `tools/xtask`), pinned nightly toolchain, `x86_64-certivva-kernel.json`, `kernel/linker.ld`, `just build` compiles kernel ELF without SSE/red-zone. | `TESTED` |
| **M1.2** | Limine Boot | Limine UEFI bootloader integration, `BootInfo` contract, deterministic FAT32 ESP image builder in `xtask`, `just run` reaches kernel entry in QEMU + OVMF. | `TESTED` |
| **M1.3** | Kernel Entry + BSS/Stack | Assembly/naked entry stub, clear DF, zero BSS, set up 16-byte aligned 64 KiB kernel stack, jump to `kmain(&BootInfo)`. | `TESTED` |
| **M1.4** | Serial | 16550 UART driver on COM1 (`0x3F8`) with loopback self-test + `klog!` macro with levels and subsystem tags. | `TESTED` |
| **M1.5** | Panic | Kernel panic handler: message, file/line, register dump, bounded frame-pointer backtrace to serial; test-mode `isa-debug-exit` non-zero exit (`63`). | `TESTED` |
| **M1.6** | CPUID | CPUID vendor, brand, family/model/stepping, feature table; enable `CR0.WP`, `EFER.NXE`, `CR4.SMEP`/`SMAP` where present and log unsupported features. | `TESTED` |
| **M1.7** | GDT + TSS | 64-bit GDT (kernel/user code+data segments) and 104-byte TSS with dedicated 16 KiB IST1–3 stacks (`#DF`, `NMI`, `#MC`). | `TESTED` |
| **M1.8** | IDT + Exceptions | 256-vector IDT with uniform naked stubs, `#DF`/`NMI`/`#MC` on `IST1..3`, and deliberate `#DF` test on `IST1` (`test-double-fault`). | `TESTED` |
| **M1.9** | Memory Map | Defensive `BootInfo` memory-map parsing: classify regions, compute totals, detect overlaps/gaps, verify against QEMU `-m 512M`. | `TESTED` |
| **M1.10** | Framebuffer Diagnostic Screen | Light-themed Certivva OS diagnostic screen drawn in code (wordmark, build ID, CPU summary, memory totals, init checklist, embedded bitmap font with documented license), bounds-checked; boots cleanly if framebuffer absent. | `NOT STARTED` |
| **M1.11** | ACPI RSDP / Tables | RSDP discovery and checksum validation, RSDT/XSDT/MADT/FADT/HPET/MCFG static parser (host-tested + HHDM-safe boot check). | `TESTED` |
| **M1.12** | Automated Boot Acceptance | `CERTIVVA-BOOT: OK phase=1 build=<id>` printed only after all init steps succeed; `just gate 1` headless tests (boot marker, panic test, double-fault IST test, memory-map test, screenshot, negative test) + `evidence/` + Gate 1 report. | `NOT STARTED` |

## Later Phases (Gated — do NOT start until Gate 1 passes)
- **Phase 2:** PMM (bitmap + buddy), VMM (4-level paging, HHDM, W^X), kernel heap, LAPIC/IOAPIC/timers, preemptive scheduler with CPU budgets, `syscall/sysret` + first Ring 3 test actor.
- **Phase 3:** Kernel objects, capabilities (`derive/copy/move/delete/revoke`), `ResourceBudget`, actors & supervision, IPC & `certivva-proto` IDL.
- **Phase 4:** `rootd`, Object & Information Service, Storage Service (`virtio-blk`, crash-tested), Device/Driver framework, Networking, Identity.
- **Phase 5:** Native App Runtime, Package Manager (Ed25519 dev key, transactional rollback), Rust SDK, embeddable components.
- **Phase 6:** Software Compositor, Input Service, Spatial Workspace, Adaptation Log, Accessibility, Light Theme tokens.
- **Phase 7:** Intelligence Service (Intent protocol, audit log, offline non-AI fallbacks).
- **Phase 8:** Compatibility (WASM/WASI first, Linux userspace ELF translation, Windows feasibility research).
- **Phases 9–10:** Application suite, installer, recovery, updates, hardware matrix, R1.0 release.
