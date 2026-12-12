# Certivva OS Implementation Status

**Current Phase:** Phase 1 (Bootable Foundation) — **GATE 1 PASSED (2026-12-12)**; ready for Phase 2  
**Last Gate Passed:** Gate 1 (`evidence/2026-12-12/gate-1.json`)

| Component / Milestone | Status | Evidence Path | Limitations | Failed Tests | Next Step |
|-----------------------|--------|---------------|-------------|--------------|-----------|
| Session 0 (Foundation & Research) | `DESIGNED` | `docs/INDEX.md`, `docs/decisions/ADR-0001..0006` | — | None | Complete |
| M1.1 Build Config | `TESTED` | `docs/testing/reports/2026-12-11.md` | Requires VS Dev Env (`link.exe`) on Windows host for `xtask`/host tests | None | Complete |
| M1.2 Limine Boot | `TESTED` | `docs/testing/reports/2026-12-11.md` | QEMU TCG tested only; `BOOTX64.EFI` downloaded locally (SHA-256 pinned in `dependencies.md`) | None | Complete |
| M1.3 Kernel Entry + BSS/Stack | `TESTED` | `docs/testing/reports/2026-12-11.md` | Static 64 KiB bootstrap stack (guard page added with VMM in Phase 2) | None | Complete |
| M1.4 Serial | `TESTED` | `docs/testing/reports/2026-12-11.md` | COM1 (`0x3F8`) polling TX only (IRQ-driven UART deferred) | None | Complete |
| M1.5 Panic | `TESTED` | `docs/testing/reports/2026-12-12.md` | Serial output only (framebuffer panic mirror added in M1.10) | None | Complete |
| M1.6 CPUID | `TESTED` | `docs/testing/reports/2026-12-12.md` | QEMU TCG default `qemu64` CPU lacks SMEP/SMAP/XSAVE/1GiB/x2APIC (logged as not enabled) | None | Complete |
| M1.7 GDT + TSS | `TESTED` | `docs/testing/reports/2026-12-12.md` | Single-CPU GDT/TSS (per-CPU TSS deferred with SMP after Gate 3) | None | Complete |
| M1.8 IDT + Exceptions | `TESTED` | `docs/testing/reports/2026-12-12.md` | Exceptions log & halt/exit (Ring 3 actor fault routing added in Phase 3) | None | Complete |
| M1.9 Memory Map | `TESTED` | `docs/testing/reports/2026-12-12.md` | Bounded to `MAX_MEMMAP_REGIONS = 256` entries | None | Complete |
| M1.10 Framebuffer Diagnostics | `TESTED` | `docs/testing/reports/2026-12-12.md` | Supports 32bpp linear framebuffer; headless `-display none` skips cleanly; GOP screenshot archived in M1.12 | None | Complete |
| M1.11 ACPI RSDP / Tables | `TESTED` | `docs/testing/reports/2026-12-12.md` | RSDP `0x1f77e014` is in `AcpiReclaimable` (not mapped by Limine v8 HHDM); full SDT walk runs once VMM maps ACPI regions in Phase 2 | None | Proceed to M1.12 (Gate 1) |
| M1.12 Boot Acceptance (Gate 1) | `TESTED` | `evidence/2026-12-12/gate-1.json` | QEMU TCG tested only | None | Complete |
| M2.1 Physical Memory Manager (PMM) | `TESTED` | `docs/testing/reports/2026-12-12.md` | Bounded to `MAX_MANAGED_FRAMES = 131_072` (512 MiB) | None | Complete |
| M2.2 Virtual Memory Manager (VMM) | `TESTED` | `docs/testing/reports/2026-12-12.md` | Single active `CR3` mapper/unmapper (per-actor `AddressSpace` creation in M2.3+/Phase 3) | None | Complete |
| M2.3 Kernel Heap (`GlobalAlloc`) | `TESTED` | `docs/testing/reports/2026-12-12.md` | Fixed 64 KiB initial mapping (16 × 4 KiB pages at `0xFFFF_C000_0000_0000`); dynamic heap growth deferred | None | Complete |
| M2.4 Context Switch / Tasking | `TESTED` | `docs/testing/reports/2026-12-12.md` | Cooperative callee-saved `x86_64` context switch (`switch_context`); preemptive timer scheduling deferred | None | Complete |
| M2.5 APIC / Timer | `TESTED` | `docs/testing/reports/2026-12-12.md` | Single-CPU Local APIC periodic timer on vector `0x20` (uncalibrated initial count `100_000`; IOAPIC/x2APIC deferred) | None | Complete |
| M3.1 Capability Table (`certivva-cap`) | `TESTED` | `docs/testing/reports/2026-12-12.md` | Fixed-capacity `CapTable<N>` with attenuation & subtree revocation; per-actor CSpace integration in M3.2+ | None | Complete |
| M3.2 IPC Endpoints (`certivva-cap::ipc`) | `TESTED` | `docs/testing/reports/2026-12-12.md` | Bounded FIFO `Endpoint<CAP>` with badge & `Rights::GRANT` cap transfer; blocking/Ring-3 syscall dispatch in M3.3+ | None | Complete |
| M3.3 Ring 3 Actors / Syscalls | `BLOCKED` | `docs/blockers/BLK-001.md` | `CERTIVVA-TEST: PASS ring3` & `CERTIVVA-BOOT: OK` observed in QEMU serial, but `xtask test-boot` times out at 30s | `test-boot` timeout | Resolve `BLK-001` |
| M3.4 Actor Scheduler & Fault Isolation (`certivva-sched`) | `TESTED` | `docs/testing/reports/2026-12-12.md` | Host-tested round-robin CPU-budget scheduler & fault isolation (`INV-SCHED-1`, `INV-FAULT-1`); QEMU integration pending `BLK-001` | None | Complete |
| M3.5 Notifications (`certivva-cap::notify`) | `TESTED` | `docs/testing/reports/2026-12-12.md` | Host-tested bitmask `Notification` (`Rights::SIGNAL` / `Rights::READ`); QEMU integration pending `BLK-001` | None | Complete |
| M4.1 Crash-Consistent Object Store (`certivva-obj`) | `TESTED` | `docs/testing/reports/2026-12-12.md` | Host-tested atomic `put_tx` / `get` / `delete` / `verify_integrity` (`INV-OBJ-1`); disk-backed journal in M4.2+ | None | Complete |
| M4.2 Hash-Chained Audit Log (`certivva-obj::audit`) | `TESTED` | `docs/testing/reports/2026-12-12.md` | Host-tested FNV-1a hash-chained `AuditLog<N>` with tamper detection (`INV-AUDIT-1`); persistent storage in M4.3+ | None | Complete |
| M4.3 Transactional Packages (`certivva-obj::pkg`) | `TESTED` | `docs/testing/reports/2026-12-12.md` | Host-tested atomic `install_tx` (signature + FNV-1a hash) & `rollback` (`INV-PKG-1`) | None | Complete |
| M5.1 AI Intent Protocol (`certivva-intent`) | `TESTED` | `docs/testing/reports/2026-12-12.md` | Host-tested capability-scoped `IntentGate::validate` (`INV-AI-1`, `INV-ADAPT-1`) | None | Complete |
| M5.2 Spatial Workspace (`certivva-intent::spatial`) | `TESTED` | `docs/testing/reports/2026-12-12.md` | Host-tested `SpatialWorkspace<N>` with `Theme::Light` default & direct manual hit-testing | None | Complete |
| Phase 8 Compatibility (`certivva-compat`) | `TESTED` | `docs/compatibility/matrix.md` | Host-tested WASI fuel/cap sandbox & Linux `read`/`write`/`exit` actor; Windows research in `windows-feasibility.md` | None | Complete |
| Part 15 Threat Model | `DESIGNED` | `docs/architecture/threat-model.md` | Assets, adversaries, trust boundaries & STRIDE mitigations mapped to `INV-*` | None | Complete |
