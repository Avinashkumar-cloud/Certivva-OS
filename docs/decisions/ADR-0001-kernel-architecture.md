# ADR-0001: Radical Object-Capability Microkernel Architecture

- **Status:** Accepted
- **Date:** 2026-12-11
- **Deciders:** Certivva OS Lead Engineer (per Master Prompt v5 / V4 Spec Part 2.1)

## Problem
Certivva OS requires a kernel architecture that enforces strict isolation, unforgeable authority, fault containment, and clean upgradability without inheriting the monolithic TCB or POSIX-centric assumptions of Unix/Linux clones.

## Context
Conventional monolithic kernels place drivers, filesystems, and network stacks in Ring 0, where a single memory or logic bug compromises the entire system. Conversely, purely language-isolated single-address-space OSes (Theseus, Singularity) cannot safely host untrusted native, WASM, or compatibility workloads without hardware page-table enforcement.

## Alternatives
1. **Monolithic kernel in Rust:** Lower initial IPC overhead, but huge Ring 0 TCB and violates `INV-FAULT-1` / `INV-SVC-1`.
2. **Single-address-space (SAS) / Single-privilege-level (SPL):** Fast calls, but cannot enforce `INV-MEM-1` / `INV-MEM-2` for untrusted native binaries.
3. **Radical object-capability, message-driven microkernel (Chosen):** Kernel provides only CPU/interrupt foundations, physical/virtual memory, scheduling, actor execution, capability enforcement, inter-actor messaging, timers, mediated hardware access, resource accounting, and fault isolation. All drivers and services run in isolated Ring 3 actors.

## Decision
Certivva OS adopts a radical object-capability, message-driven microkernel architecture. Every resource is represented by a kernel object accessed exclusively through unforgeable capabilities (`ObjectRef + Rights + Badge + Generation`).

## Reasoning
- Minimizes Ring 0 Trusted Computing Base (TCB).
- Enforces `INV-CAP-1`..`INV-CAP-4` and `INV-MEM-1`..`INV-MEM-4` at hardware and capability boundaries.
- Enables supervised, independently restartable user-space drivers and services (`INV-FAULT-1`).

## Trade-offs & Consequences
- **Performance:** Cross-actor IPC incurs context-switch overhead; mitigated later via fast-path register IPC and shared-memory `MemoryObject` rings.
- **Reliability:** Driver/service crashes are isolated and recovered by supervisors.
- **Security:** Zero ambient authority; least-privilege by construction.
- **Complexity:** Requires explicit IDL (`certivva-proto`), capability tables, and `rootd` orchestration.

## Testing Implications
- Capability tables, allocators, and queues live in host-testable `no_std` crates (`cargo test`).
- Hardware enforcement (page tables, Ring 3 isolation, IST double-fault) tested in QEMU+OVMF.

## Migration Path
Locked decision (Master Prompt v5 FINAL). Changes require a new ADR with compelling engineering evidence.

## Sources Inspected
- `docs/vision/NOVA-V4-full-spec.md` (Part 2.1, Part 3, Part 9)
- `docs/research/survey.md` (seL4, Zircon, Genode, EROS/Coyotos, Theseus, Singularity, Barrelfish)
