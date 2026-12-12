# Systems & Standards Research Survey

**Accessed:** 2026-12-11  
**Policy:** Only sources actually consulted in this session are cited. Every entry records purpose, key decisions, lessons for **Certivva OS**, what **not** to adopt, and why Certivva OS differs.

---

## Primary Hardware & Firmware Specifications

1. **Intel 64 and IA-32 Architectures Software Developer's Manuals (Vol. 3: System Programming Guide)**  
   - **URL:** https://www.intel.com/content/www/us/en/developer/articles/technical/intel-sdm.html (accessed 2026-12-11)  
   - **Scope:** Protected/long mode, 4-level/5-level paging, GDT/TSS/IST, IDT/exceptions, APIC/x2APIC, CPUID, MSRs, SMEP/SMAP/NX.  
   - **Use in Certivva OS:** Authoritative source for all x86_64 register layouts, bit positions, and fault semantics (logged in `verified-facts.md`).

2. **UEFI Specification (UEFI Forum)**  
   - **URL:** https://uefi.org/specifications (accessed 2026-12-11)  
   - **Scope:** Firmware boot services, runtime services, memory map types, GOP framebuffer, configuration tables.  
   - **Use in Certivva OS:** Defines the pre-boot environment that Limine abstracts into `BootInfo`.

3. **ACPI Specification (UEFI Forum)**  
   - **URL:** https://uefi.org/acpi (accessed 2026-12-11)  
   - **Scope:** RSDP, RSDT/XSDT, MADT (LAPIC/IOAPIC), FADT, HPET, MCFG (PCIe ECAM).  
   - **Use in Certivva OS:** Static table parsing in M1.11; AML interpreter is explicitly deferred.

4. **Limine Boot Protocol (`PROTOCOL.md`)**  
   - **URL:** https://github.com/limine-bootloader/limine/blob/v8.x/PROTOCOL.md (via search summary of `PROTOCOL.md`, accessed 2026-12-11)  
   - **Scope:** Magic-based `.limine_requests` section, base revision negotiation, HHDM, memory map, framebuffer, RSDP, MP, and executable file requests; System V AMD64 ABI handoff in 64-bit long mode.  
   - **Use in Certivva OS:** Primary bootloader protocol behind `certivva_boot::BootInfo` (ADR-0002).

---

## Operating System & Microkernel Survey

### 1. seL4
- **Sources:** https://sel4.systems/ (whitepapers & MCS docs, accessed 2026-12-11)
- **Purpose:** High-assurance, formally verified capability microkernel for security- and safety-critical systems.
- **Key Decisions:** Everything is a capability organized in hierarchical guarded `CSpace` (`CNode`) tables; kernel has no dynamic heap (`Untyped Memory` delegated to user space); capability derivation tree (CDT) for cascading revocation; seL4-MCS introduces `Scheduling Context` (`SC`) capabilities so CPU time is capability-governed; no concurrency inside the kernel to keep formal proofs tractable.
- **Lessons for Certivva OS:** Strict capability-only authority (`INV-CAP-1`), cascading revocation (`INV-CAP-4`), and capability-governed CPU budgets (`INV-SCHED-1`, `ResourceBudget`).
- **What NOT to adopt:** Pushing 100% of kernel memory management out via raw `Untyped Memory` retyping (high user-space complexity for general-purpose dynamic workloads) and single-threaded non-preemptible kernel assumptions that complicate general-purpose responsiveness.
- **Why Certivva OS differs:** Certivva OS targets general-purpose personal/spatial computing with a kernel-managed buddy/slab PMM/heap (`MemoryObject` capabilities) and actor supervision rather than static embedded partitions.

### 2. Fuchsia Zircon
- **Sources:** https://fuchsia.dev/fuchsia-src/concepts/kernel/concepts (accessed 2026-12-11)
- **Purpose:** Capability-based microkernel powering Google's Fuchsia OS.
- **Key Decisions:** Kernel objects (`Dispatcher` subclasses: `Process`, `Thread`, `Job`, `VMO`, `VMAR`, `Channel`, `Port`) referenced via process-local 32-bit `zx_handle_t` with per-handle rights; bidirectional datagram `Channel` IPC that transfers both bytes and handles (moving ownership); `Port` completion queues for async event waiting; no global kernel namespace.
- **Lessons for Certivva OS:** Clean separation of `MemoryObject` (like `VMO`) from `AddressSpace` mapping, atomic handle+byte IPC transfer (`INV-IPC-2`), and no global namespace (`N1`).
- **What NOT to adopt:** C++ kernel implementation; Fuchsia's heavy FIDL/Component Framework complexity in early phases; `Job` hierarchy without explicit actor supervision/restart semantics.
- **Why Certivva OS differs:** Certivva OS is written in Rust, makes Erlang/OTP-style actor supervision (`ActorFaulted` + restart policies) a first-class primitive, and centers user space on a semantic object graph rather than POSIX-like component namespaces.

### 3. Genode OS Framework
- **Sources:** https://genode.org/documentation/general-overview/index (accessed 2026-12-11)
- **Purpose:** Component-based OS architecture running over multiple microkernels (seL4, NOVA, Fiasco.OC, hw).
- **Key Decisions:** Strict hierarchical component tree rooted at `Core` -> `Init`; parent-mediated service routing and resource trading (RAM/CPU quotas); `Dataspace` and `Session` abstractions; Principle of Least Authority (PoLA).
- **Lessons for Certivva OS:** Hierarchical resource quotas (`ResourceBudget` drawn from parent), explicit service capability routing via `rootd` (no ambient discovery), and isolated driver components.
- **What NOT to adopt:** Multi-kernel HAL abstraction layer (supporting 6+ foreign kernels) and static XML-driven `init` routing as the primary user-facing model.
- **Why Certivva OS differs:** Certivva OS owns its own Rust microkernel directly and replaces static XML component trees with dynamic capability-governed services and a persistent object graph.

### 4. EROS / Coyotos
- **Sources:** https://en.wikipedia.org/wiki/EROS_(microkernel) & https://www.gnu.org/software/hurd/microkernel/mach/l4/coyotos.html (accessed 2026-12-11)
- **Purpose:** Pure capability microkernels exploring orthogonal persistence (EROS) and formal verifiability (Coyotos).
- **Key Decisions:** Pure capabilities with zero ACLs/UIDs; EROS implemented transparent single-level store checkpointing; Coyotos **abandoned** transparent orthogonal persistence in favor of explicit user-space storage servers and continuation-based IPC due to global GC complexity and verification intractability.
- **Lessons for Certivva OS:** Pure capability security without UID 0; **critical lesson from Coyotos**: do NOT put transparent single-level-store persistence inside the kernel. Keep persistence explicit in user-space storage/object services with crash-consistent commit protocols (`INV-OBJ-1`).
- **What NOT to adopt:** Kernel-level orthogonal persistence / single-level store checkpointing.
- **Why Certivva OS differs:** Certivva OS separates volatile kernel execution from an explicit, crash-tested user-space Object & Storage Service.

### 5. Redox OS
- **Sources:** https://www.redox-os.org/ / FOSDEM & NLnet Redox capability reports (accessed 2026-12-11)
- **Purpose:** Unix-like microkernel OS written in Rust.
- **Key Decisions:** Small Rust microkernel; Plan 9-inspired `scheme:path` URI resource routing; capability descriptors and per-process namespaces; shared-memory ring buffers (`redox-rings`) for high-throughput async I/O.
- **Lessons for Certivva OS:** Rust microkernel ergonomics, `no_std` crate workspace organization, and shared-memory ring buffers as an optimization path for high-throughput IPC/compositor surfaces.
- **What NOT to adopt:** Unix-like `fork`/`exec`/POSIX file-descriptor foundation and global `scheme:path` string-based lookup as the core kernel model.
- **Why Certivva OS differs:** Certivva OS explicitly rejects a Unix-clone core (`Part 1.2`): objects, relationships, and capabilities are primary, and files are a generated view (`N2`).

### 6. Theseus OS
- **Sources:** https://www.theseus-os.com/ & USENIX OSDI papers (accessed 2026-12-11)
- **Purpose:** Experimental Rust OS exploring intralingual design and live evolution.
- **Key Decisions:** Single Address Space (SAS) and Single Privilege Level (SPL, all in Ring 0); isolation enforced by Rust's compiler/type system rather than hardware MMU page tables; modular `Cell` crates dynamically linked and hot-swappable at runtime; spill-free `Drop`-based resource cleanup.
- **Lessons for Certivva OS:** Rust ownership/RAII patterns for leak-free kernel resource management and clean crate-per-subsystem modularity.
- **What NOT to adopt:** Single Address Space / Single Privilege Level (Ring 0 for everything). Certivva OS must support untrusted native, WASM, and Linux compatibility workloads where hardware MMU + Ring 3 isolation is mandatory (`INV-MEM-1`, `INV-MEM-2`).
- **Why Certivva OS differs:** Certivva OS enforces hardware-backed address-space isolation per actor alongside Rust memory safety inside the kernel.

### 7. Microsoft Singularity
- **Sources:** https://www.microsoft.com/en-us/research/project/singularity/ (accessed 2026-12-11)
- **Purpose:** Research OS demonstrating language-verified Software-Isolated Processes (SIPs) and contract-checked channels.
- **Key Decisions:** Closed-object/closed-code SIPs in a single address space verified at install time (Sing#/CIL); first-class `Channels` with static state-machine contracts and linear-type ownership transfer (zero-copy without shared mutable state); manifest-driven verification.
- **Lessons for Certivva OS:** Typed channel contracts (IDL with mandatory protocol versions), capability manifests with explicit justifications, and linear/exclusive ownership transfer for zero-copy `MemoryObject` IPC.
- **What NOT to adopt:** Requiring a managed garbage-collected runtime (Sing#/CIL) and disabling hardware MMU isolation.
- **Why Certivva OS differs:** Certivva OS uses native machine code + hardware page tables for isolation, with Rust's ownership model in kernel/SDK and optional WASM sandboxing.

### 8. Barrelfish
- **Sources:** https://www.barrelfish.org/ (accessed 2026-12-11)
- **Purpose:** Multikernel OS designed for many-core and heterogeneous hardware.
- **Key Decisions:** No shared memory between cores; each core runs an independent kernel instance communicating via explicit messages (LMP intra-core, UMP inter-core rings); global OS state replicated and synchronized via distributed commit protocols (e.g., 2PC for capability retyping); `Flounder` IDL.
- **Lessons for Certivva OS:** Explicit message-passing discipline, typed IDL (`certivva-proto`), and designing per-CPU run-queues/structures early so future SMP does not require rewriting core APIs.
- **What NOT to adopt:** Full distributed state replication and 2PC overhead for single-CPU or small-SMP desktop systems in early phases (SMP itself is deferred until Gate 3).
- **Why Certivva OS differs:** Certivva OS starts single-CPU with clean HAL/scheduler boundaries and adds SMP incrementally after Gate 3.
