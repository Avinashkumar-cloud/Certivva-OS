# Certivva OS Threat Model (Part 15)

## 1. Assets
- Kernel integrity (Ring 0 memory, page tables, IDT/GDT/TSS, capability tables).
- User data & objects in `certivva-obj` (`ObjectStore`, `AuditLog`).
- Capability handles (`CapHandle` = `ObjectRef + Rights + Badge + Generation`).
- Package integrity (`PackageRegistry`).

## 2. Adversaries
- Malicious Ring 3 app or compatibility actor (WASM/WASI, Linux ELF).
- Malicious or compromised userspace driver/service.
- Malicious package or untrusted AI input (prompt injection).
- Remote network attacker (when networking is enabled).
- *Out of initial scope:* physical attacker, side-channel attacks, DMA without IOMMU, firmware/hardware compromise.

## 3. Trust Boundaries & Mitigations (Mapped to Invariants)
| Boundary | Threat (STRIDE) | Mitigation & Invariant |
|----------|----------------|------------------------|
| Ring 3 -> Ring 0 (`int 0x80` / page tables) | Elevation of Privilege | `INV-MEM-1..4` (`W^X`, kernel memory never user-accessible, SMEP/SMAP/NX) |
| Actor -> Kernel Object | Spoofing / Tampering | `INV-CAP-1..4` (opaque handles, no ambient authority, no rights amplification, generation-checked revocation) |
| Actor -> Actor IPC | Tampering / DoS | `INV-IPC-1..3` (unforgeable badges, `Rights::GRANT` for cap transfer, bounded queues) |
| Scheduler / Faults | DoS | `INV-SCHED-1`, `INV-FAULT-1` (CPU budgets, faulted actor isolation) |
| AI Assistant -> System | Elevation of Privilege / Prompt Injection | `INV-AI-1`, `INV-ADAPT-1`, `Gate 7` (`UntrustedContent` never auto-approved, expiry, human confirmation for security changes) |
| Storage / Packages / Audit | Repudiation / Tampering | `INV-OBJ-1`, `INV-PKG-1`, `INV-AUDIT-1` (atomic transactions, signature+hash verification, hash-chained audit log) |
