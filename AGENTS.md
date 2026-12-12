# AGENTS.md — Certivva OS Engineering Core

**Current Phase:** Phase 1 (Bootable Foundation) — **Next Milestone:** M1.1  
**Reading Order (every session):** `AGENTS.md` -> `docs/agent/HANDOFF.md` -> `STATUS.md` -> `docs/agent/phase-1.md` -> `ROADMAP.md` -> code.

## 1. Identity & Locked Decisions (FINAL — change only via ADR)
- **Project:** **Certivva OS** (`certivva-os`), an independent, general-purpose, object-capability, message-driven microkernel OS in Rust + `x86_64` assembly, booting via UEFI (Limine) in QEMU + OVMF.
- **Vision Reference:** `docs/vision/NOVA-V4-full-spec.md` (historical V4 spec; project name is **Certivva OS**).
- **Kernel (ADR-0001):** Radical object-capability microkernel. Only CPU/interrupts, PMM/VMM, scheduling, actor execution, capability enforcement, IPC, timers, mediated hardware access, resource accounting, and fault isolation live in Ring 0. All drivers and services are isolated Ring 3 actors.
- **Capabilities:** `Capability = ObjectRef + Rights + Badge + Generation`. No ambient authority; no global filesystem root or `PATH`.
- **Interaction:** Spatial workspace + optional AI (intent protocol only) + complete direct manual control. Default theme: **light**.
- **Compatibility:** Native Certivva apps first -> WASM/WASI -> Linux userspace -> Windows research.
- **Non-Goals:** No HTML/Electron desktop, no Linux/BSD/Windows/macOS kernel, no Unix-clone `fork`/`exec`/inode core, no empty placeholders or mocked hardware.

## 2. Defaults (deviate only via ADR)
- **Toolchain (ADR-0003):** Rust `#![no_std]`, `#![no_main]`, pinned nightly in `rust-toolchain.toml`, committed `Cargo.lock`, custom target `targets/x86_64-certivva-kernel.json` (`kernel` code model, no red zone, soft-float, `panic=abort`).
- **Bootloader (ADR-0002, ADR-0006):** Limine (UEFI) translated into `certivva_boot::BootInfo` before reclaiming bootloader memory.
- **Build & Test (ADR-0004):** `just` (`justfile`) backed by `tools/xtask`. Tests run in QEMU with `isa-debug-exit` (`0xf4`) and serial markers (`CERTIVVA-TEST: PASS <name>`).
- **Safety:** `#![forbid(unsafe_op_in_unsafe_fn)]`; every `unsafe` block has a `// SAFETY:` comment explaining the relied-upon invariant.

## 3. Global Invariants (Summary — see `docs/architecture/invariants.md`)
- `INV-MEM-1..4`: Page-table capability enforcement; kernel memory never user-accessible; single owner state per physical frame; W^X.
- `INV-CAP-1..4`: No ambient authority; unforgeable opaque handles; derivation never amplifies rights; revocation invalidates subtree via generation checks.
- `INV-IPC-1..3`: Endpoint send capability required; atomic cap transfer needing `GRANT`; bounded kernel queues.
- `INV-SCHED-1`, `INV-FAULT-1`, `INV-SVC-1`: CPU budgets prevent starvation; actor faults isolated and routed to supervisor; drivers/services hold only granted caps.
- `INV-OBJ-1`, `INV-PKG-1`, `INV-AI-1`, `INV-AUDIT-1`, `INV-ADAPT-1`: Crash-consistent object store; transactional packages; AI intent-scoped caps; hash-chained audit; no automatic security changes.

## 4. Operating Loop (every session)
1. Read `AGENTS.md`, `docs/agent/HANDOFF.md`, `STATUS.md`, `docs/agent/phase-1.md`, and latest `docs/testing/reports/` entry.
2. Pick the **first unfinished milestone** in `ROADMAP.md`. Do ONLY that one.
3. Write acceptance criteria + tests **first**. Then implement.
4. Run: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `just test`.
5. Fix root causes. Never suppress warnings, stub, or fake results.
6. Update `STATUS.md`, `docs/agent/HANDOFF.md`, touched docs, and a dated test report (`docs/testing/reports/YYYY-MM-DD.md`) with real log excerpts and build hash.
7. Commit with message `M<id>: <summary>`.
8. Output the Milestone Report and STOP.

## 5. Evidence States & Integrity
- `NOT STARTED` < `DESIGNED` < `IMPLEMENTED` (compiles) < `TESTED` (automated tests ran and passed) < `VERIFIED` (independent/formal proof, recorded). `BLOCKED` = known blocker (`docs/blockers/BLK-NNN.md`).
- Print `CERTIVVA-BOOT: OK phase=1 build=<id>` **only** after every named init step actually succeeded.
- **Stuck Protocol:** After 3 distinct failed approaches to the same error, stop, write `docs/blockers/BLK-NNN.md`, mark `BLOCKED`, and report options.
- **Development Machine Safety:** Never touch host physical disks. Use disposable QEMU images/snapshots only. No system-wide installs.
