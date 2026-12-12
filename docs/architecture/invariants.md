# Certivva OS Global Invariants

Each invariant has an ID, statement, enforcement mechanism, and planned positive/negative tests.

| ID | Invariant | Enforcement | Status / Target |
|----|-----------|-------------|-----------------|
| `INV-MEM-1` | No actor accesses memory not granted through a capability; enforced by hardware page tables. | Per-actor 4-level page tables | Phase 2 |
| `INV-MEM-2` | Kernel memory is never user-accessible. | Supervisor-only PTEs (`U/S = 0`) | Phase 2 |
| `INV-MEM-3` | Every physical frame has exactly one owner state (free, kernel, or a specific object); double-free and use-after-free are detected. | `FrameInfo` state table | Phase 2 |
| `INV-MEM-4` | W^X holds for kernel and user mappings unless an ADR-documented exception exists. | Linker sections + `NX` bit (M1.6) + VMM | M1.6 / Phase 2 |
| `INV-CAP-1` | No ambient authority; every resource access resolves through a held capability. | Per-actor `CapabilitySpace` | Phase 3 |
| `INV-CAP-2` | Capabilities are unforgeable; user space holds opaque handles; contents live in kernel memory. | Kernel-owned cap table | Phase 3 |
| `INV-CAP-3` | Derivation never amplifies rights. | Bitwise `new_rights & parent_rights` | Phase 3 |
| `INV-CAP-4` | Revocation invalidates all derived capabilities; stale handles fail deterministically via generation checks. | CDT / generation counter | Phase 3 |
| `INV-IPC-1` | A message reaches only endpoints the sender holds a send capability for. | Syscall cap lookup + `SEND` right | Phase 3 |
| `INV-IPC-2` | Capability transfer needs `GRANT`, obeys `INV-CAP-3`, and is atomic (delivered with its caps, or not at all). | Two-phase cap slot reservation | Phase 3 |
| `INV-IPC-3` | All kernel queues are bounded; actors cannot force unbounded kernel allocation. | Fixed-capacity endpoint queues | Phase 3 |
| `INV-SCHED-1` | CPU budgets prevent indefinite monopolization; a runaway actor cannot starve the system. | Preemptive budget accounting | Phase 2 |
| `INV-FAULT-1` | An actor fault cannot corrupt the kernel or unrelated actors and triggers a defined recovery path. | IST/IDT fault routing + supervisor | M1.8 / Phase 3 |
| `INV-SVC-1` | Services and drivers hold only the capabilities granted to them. | `rootd` least-privilege manifests | Phase 4 |
| `INV-OBJ-1` | After any crash, the object store recovers to a consistent committed state (never a torn state). | Dual-superblock CoW/log commit | Phase 4 |
| `INV-PKG-1` | An interrupted install or update never leaves the system unbootable or an app half-installed. | Transactional A/B or staged commit | Phase 5 |
| `INV-AI-1` | AI cannot act outside capabilities derived from an approved intent; untrusted content never counts as authorization. | Intent protocol + provenance tag | Phase 7 |
| `INV-AUDIT-1` | Audit records are append-only and hash-chained so tampering is detectable (not tamper-proof against a compromised store). | Hash-chained append log | Phase 7 |
| `INV-ADAPT-1` | No automatic adaptation changes security or permission settings. | Compositor/adaptation boundary | Phase 6 |
