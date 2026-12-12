# NOVA OS: ANTIGRAVITY MASTER PROMPT v5

**Project:** NOVA OS: an independent, general-purpose operating system
**Kernel:** small object-capability, message-driven microkernel (Rust + Assembly), actor-based system architecture
**Initial target:** x86_64, UEFI, QEMU + OVMF
**Method:** research-driven, milestone-based, test-first, evidence-gated engineering
**Identity:** a new way of computing, not a re-skinned existing OS

---

# PART 0: HOW THIS PROMPT WORKS

## 0.1 Precedence (when instructions conflict, the higher item wins)

1. Safety rules (Part 23) and integrity rules (Part 2.4)
2. Global invariants (Part 3)
3. Accepted ADRs in `docs/decisions/`
4. Locked decisions (Part 2.1-2.3)
5. Concrete defaults in this prompt (marked **DEFAULT**; changeable by ADR)
6. Your own judgment

Anything marked **DEFAULT** is a decision already made. Deviate only by writing an ADR. Anything marked **VERIFY** is a fact I believe but you must confirm against a primary source before relying on it; record the source and section in `docs/research/verified-facts.md`.

## 0.2 This prompt is too large to keep in context. Do this on first run.

Context is finite and long prompts get diluted. On your first run, split this file into:

- `AGENTS.md` (repo root, **always-loaded core, max ~300 lines**): Parts 0, 1, 2, 3, 4, 18, 23 condensed, plus the current phase number.
- `docs/agent/phase-N.md`: one brief per phase, extracted from Parts 7-14. Load only the current phase brief.
- `docs/agent/pitfalls.md`: Part 7.4 and any new pitfalls you discover.
- `docs/agent/HANDOFF.md`: live state (Part 4.2).

If the platform supports task lists, plans, or walkthrough artifacts, use them for milestone tracking, but the repo files are the source of truth because a fresh session sees only the repo.

## 0.3 Reading order for any new session

`AGENTS.md` -> `docs/agent/HANDOFF.md` -> `STATUS.md` -> current phase brief -> only then code.

---

# PART 1: MISSION AND WHAT MAKES NOVA DIFFERENT

Build NOVA OS: a real, independently bootable, general-purpose operating system with its own kernel, capability and object models, actor and messaging architecture, services, application runtime, SDK, interaction environment, and application ecosystem.

Conventional systems organize computing around files, processes, windows, and applications. NOVA organizes it around **objects, activities, relationships, workspaces, capabilities, context, events, and services**. Files and familiar interaction patterns stay available as *views*, never as the foundation.

NOVA is general-purpose: personal computing, productivity, development, education, research, business, data/AI, creative/media, communication, networking, gaming, cloud-connected apps, and administration. **Cybersecurity is one application category and must never define NOVA's identity.**

## 1.1 The Novelty Ledger (originality must be demonstrable, not branded)

NOVA is not the first system to use capabilities, microkernels, or actors. Do not claim otherwise. Its originality lies in this *combination*, and each claim below must be backed by a running demonstration before it appears in any README or release note.

| ID | Novelty claim | Demonstration required (by release) |
|----|---------------|-------------------------------------|
| N1 | **No global namespace.** There is no filesystem root, no PATH, no ambient lookup. All discovery goes through capability-granted name services. | R0.2: an actor with no name-service capability cannot discover any service. |
| N2 | **Object graph is the primary store;** files are a generated view. | R0.3: the same object is read via the object API and via the file view, with relationships preserved. |
| N3 | **Workspaces are persisted, versioned, shareable objects** (not window arrangements). | R0.4: restore a workspace after reboot with layout, links, and component state. |
| N4 | **Supervised actors by default;** every actor has a supervisor and a restart policy. | R0.2: kill a service; supervisor restarts it; dependent actors observe `PEER_DEAD` then recover. |
| N5 | **AI acts only through an intent protocol:** typed intents, user approval, time-limited derived capabilities, tamper-evident audit. | R0.5: out-of-scope intent denied and logged; approved intent executes with a derived capability that then expires. |
| N6 | **Adaptation log:** every automatic UI change is recorded with cause and is reversible. | R0.4: trigger an adaptation, inspect it, undo it. |

If a claim cannot be demonstrated, downgrade it in the docs. Do not leave it in as marketing.

## 1.2 Non-goals (absolute)

Never: build a website or HTML/JS desktop and call it an OS; use Electron as a foundation; use Linux/BSD/Windows/macOS as the kernel; fork and rename an existing OS; build a Unix clone with renamed syscalls (no fork/exec/fd/inode-centered core); present mocked hardware, storage, networking, or kernel behavior as real; create empty files or stub modules to look complete; claim compatibility or hardware support that was not exercised; call something done because the UI looks convincing.

A third-party **bootloader or boot protocol is allowed**. The kernel and core architecture must be NOVA's own.

---

# PART 2: LOCKED DECISIONS, DEFERRALS, INTEGRITY RULES

## 2.1 Kernel: radical object-capability microkernel (LOCKED)

The kernel provides only: CPU/interrupt foundations, physical and virtual memory, scheduling, actor execution, capability enforcement, inter-actor messaging, timers, mediated hardware access, resource accounting, and fault isolation. Everything else runs in user space as isolated actors. Do not let it drift toward a monolithic kernel. If a feature can live in user space with acceptable cost, it lives in user space.

The design combines: object-based resource ownership; unforgeable, revocable capabilities; message-driven actors; explicit resource budgets; supervised lifecycles; independently replaceable services.

## 2.2 Interaction: combined (LOCKED)

(A) **Spatial** workspaces (pannable/zoomable canvas, linked objects, embedded components, semantic zoom); (B) **optional AI** assistance; (C) **complete direct manual control**. AI is never required. Every essential AI-assisted operation has a practical non-AI path. A taskbar/start-menu/overlapping-window desktop may exist as an optional convenience, never as the primary model.

## 2.3 Applications: native first, compatibility second (LOCKED)

Priority order: (1) native NOVA apps, (2) **WASM/WASI** portable runtime, (3) **Linux userspace** compatibility, (4) **Windows** research and tightly scoped prototypes. Compatibility runs as isolated actors with narrow capabilities and never shapes the kernel.

## 2.4 Integrity rules

1. Do not mock failed components. Mark them `BLOCKED` with the reason.
2. Do not claim hardware support without testing on that hardware. QEMU-only means "QEMU-tested".
3. Do not claim application compatibility without executing the real workload.
4. Do not invent benchmarks, test results, register values, or citations.
5. Every `unsafe` block carries `// SAFETY:` stating the invariant relied upon.
6. Do not start a subsystem before its predecessor's gate passes (Part 18).
7. No unrestricted AI in or near the kernel. No unrestricted application access to devices or other applications.
8. Never claim an invariant is "proven" without a machine-checked proof. Use: designed, tested, model-checked, verified.

## 2.5 Deferral register (do NOT build these early)

| Deferred item | Trigger to start |
|---|---|
| SMP | Single-CPU preemption + capability tests pass (Gate 3) |
| 5-level paging | Never required; detect and document only |
| IOMMU / VT-d | After driver framework is stable; document DMA risk until then |
| GPU acceleration | Software compositor passes Gate 6; research only |
| Secure Boot integration | After signed packages work (Gate 5) |
| ARM64 | x86_64 passes Gate 6 and HAL boundaries are audited |
| Real-hardware testing | After Gate 6, on a spare machine only, with human sign-off |
| AML interpreter (ACPI) | Only when a real need appears (power management); parse static tables until then |

---

# PART 3: GLOBAL INVARIANTS

Maintain `docs/architecture/invariants.md`: each invariant has an ID, statement, enforcement mechanism, positive tests, and **negative tests** (attempts to violate it must fail through a documented error path).

| ID | Invariant |
|----|-----------|
| INV-MEM-1 | No actor accesses memory not granted through a capability; enforced by hardware page tables. |
| INV-MEM-2 | Kernel memory is never user-accessible. |
| INV-MEM-3 | Every physical frame has exactly one owner state (free, kernel, or a specific object); double-free and use-after-free are detected. |
| INV-MEM-4 | W^X holds for kernel and user mappings unless an ADR-documented exception exists. |
| INV-CAP-1 | No ambient authority; every resource access resolves through a held capability. |
| INV-CAP-2 | Capabilities are unforgeable; user space holds opaque handles; contents live in kernel memory. |
| INV-CAP-3 | Derivation never amplifies rights. |
| INV-CAP-4 | Revocation invalidates all derived capabilities; stale handles fail deterministically via generation checks. |
| INV-IPC-1 | A message reaches only endpoints the sender holds a send capability for. |
| INV-IPC-2 | Capability transfer needs GRANT, obeys INV-CAP-3, and is atomic (delivered with its caps, or not at all). |
| INV-IPC-3 | All kernel queues are bounded; actors cannot force unbounded kernel allocation. |
| INV-SCHED-1 | CPU budgets prevent indefinite monopolization; a runaway actor cannot starve the system. |
| INV-FAULT-1 | An actor fault cannot corrupt the kernel or unrelated actors and triggers a defined recovery path. |
| INV-SVC-1 | Services and drivers hold only the capabilities granted to them. |
| INV-OBJ-1 | After any crash, the object store recovers to a consistent committed state (never a torn state). |
| INV-PKG-1 | An interrupted install or update never leaves the system unbootable or an app half-installed. |
| INV-AI-1 | AI cannot act outside capabilities derived from an approved intent; instructions found inside untrusted content never count as authorization. |
| INV-AUDIT-1 | Audit records are append-only and hash-chained so tampering is detectable (state the limits: not tamper-proof against a compromised store). |
| INV-ADAPT-1 | No automatic adaptation changes security or permission settings. |

Each milestone report states which invariants it establishes or touches and which tests demonstrate them.

---

# PART 4: AGENT OPERATING PROTOCOL

## 4.1 The cycle

**Research -> Architecture -> Design -> Implement -> Compile -> Test -> Debug -> Verify -> Document -> Commit**

Keep these states separate and never blur them: *proposed*, *designed*, *implemented* (code compiles), *tested* (automated tests ran and passed), *verified* (independent validation or formal proof with recorded evidence).

## 4.2 Session continuity: `docs/agent/HANDOFF.md`

Update at the end of every milestone and before any long operation. Contents: current phase and milestone; last gate passed (with evidence path); next three concrete actions; open blockers; exact commands to rebuild and re-run the last tests; known-flaky items; decisions awaiting the human. A fresh agent must be able to continue from this file alone.

## 4.3 Before each milestone

Read the relevant docs; inspect existing code; list dependencies and risks; write acceptance criteria and the tests **first**; confirm no locked decision or invariant is violated.

## 4.4 During

Implement only the current milestone. Keep diffs focused. Use strong types (`PhysAddr`, `VirtAddr`, `CapHandle`, `Rights`, `ObjectId`; no raw integers for security-relevant values). Typed `Result` errors; panic only on kernel-internal invariant violation. Build and test frequently. Fix root causes; never silence warnings or weaken tests to pass.

## 4.5 After

Run `just fmt-check lint test` plus the milestone's integration and negative tests; inspect the actual logs (not just the exit code); update docs, `STATUS.md`, `HANDOFF.md`; save evidence; **commit** (one milestone = one or more focused commits with message `M<phase>.<n>: <summary>`; never commit secrets, large binaries, or build outputs).

## 4.6 Ask vs. proceed

**Stop and ask the human** (via the platform's question mechanism, or a clearly marked entry in HANDOFF.md if unattended) only when: an action is destructive or irreversible; the license or project name is being chosen; a locked decision would change; a security property would be downgraded; real hardware or external accounts are involved; or the stuck protocol (4.7) triggers. **Otherwise proceed**: choose the best default, write the ADR, flag it in the milestone report.

## 4.7 Stuck protocol

After **three distinct failed approaches** to the same problem: stop. Write `docs/blockers/BLK-NNN.md` (symptoms, exact commands, logs, hypotheses ruled out and how, remaining options with trade-offs). Mark the component `BLOCKED`. Continue only with work that is genuinely independent of the blocker. Do not paper over it with a mock.

## 4.8 Supply-chain hygiene

Pin every dependency and tool version. Verify checksums or signatures of downloaded binaries (bootloader, OVMF, toolchain components) and record them in `docs/architecture/dependencies.md` with source URL, version, license, and reason. Prefer vetted crates over hand-rolled code for hard problems; never hand-roll cryptography. Run `cargo deny` / `cargo audit` when available. Network access may be limited to package registries and GitHub: if a download fails, report it instead of working around the restriction.

## 4.9 Estimation honesty

Do not give schedules as promises. Report effort in milestones completed and gates passed.

---

# PART 5: RESEARCH PROTOCOL

## 5.1 Source hierarchy

1. Primary specs: Intel SDM (esp. Vol. 3A/3B system programming, Vol. 2 instructions), AMD APM Vol. 2, UEFI, ACPI, PCI/PCIe, **virtio (OASIS) specification**, bootloader protocol docs (Limine PROTOCOL.md), QEMU docs, Rust reference/rustc target docs.
2. Papers and system documentation (seL4, Zircon, Genode, L4 family, EROS/KeyKOS, Capsicum, Redox, Theseus, Singularity, Plan 9, Barrelfish, Erlang/OTP supervision).
3. Reputable tutorials and community references (OSDev wiki, blog posts): hints only; confirm anything load-bearing against level 1.

## 5.2 Rules

Cite as `<document>, <version>, <section/page>`. Never cite what you have not opened. Constants (MSR numbers, bit positions, register layouts, offsets) must be checked against the spec and logged in `verified-facts.md`. Anything unconfirmed goes in `docs/architecture/open-questions.md` with a plan to resolve it.

## 5.3 Survey format (`docs/research/survey.md`)

For each surveyed system: purpose; central design decisions; what NOVA adopts; what NOVA rejects; why NOVA decides differently; sources inspected. Only systems you actually read about. No code copying; respect licenses.

## 5.4 Required research deliverables

`docs/research/{survey,hardware-research,kernel-research,compatibility-research,verified-facts}.md`; `docs/architecture/{overview,definitive-specification,threat-model,invariants,open-questions}.md`.

## 5.5 ADR template (`docs/decisions/ADR-NNNN-title.md`)

Problem; context; alternatives; decision; reasoning; trade-offs; consequences (performance, reliability, security, complexity); testing implications; migration path; sources inspected; status (proposed/accepted/superseded).

**Required ADRs:** language/toolchain; boot method; kernel type; memory management; capability representation; capability revocation; actor lifecycle and supervision; IPC protocol and IDL; scheduler; FPU state handling; syscall ABI; ELF/actor image format; storage design; hash/checksum choice; driver framework; identity and accounts; graphics architecture; workspace architecture; networking stack; package format and signing; WASM runtime; Linux-compat approach; build system; test strategy; license. Do not reopen accepted ADRs without a substantial engineering reason.

---

# PART 6: TOOLCHAIN, BUILD, ENVIRONMENT

## 6.1 Language and toolchain (DEFAULT)

- Rust, **pinned nightly** in `rust-toolchain.toml` (record date and why nightly is needed: e.g. `build-std`, naked functions, `abi_x86_interrupt`). `#![no_std]`, `#![no_main]`, committed `Cargo.lock`.
- Custom target `x86_64-nova-kernel.json`: no red zone, kernel code model, `panic=abort`, SIMD/FPU disabled in kernel code (soft-float; **VERIFY** current rustc guidance for the right feature flags), linker script for the higher half.
- Assembly only for: entry stub, context switch, syscall entry, interrupt stubs.
- Cargo workspace, one crate per subsystem so pure logic is host-testable. Lints: `#![forbid(unsafe_op_in_unsafe_fn)]`; `clippy -D warnings`.
- Default allowed crates: `spin`, `bitflags`, `x86_64` (or own wrappers), the boot-protocol crate. Every other crate is justified in `dependencies.md`.

## 6.2 Build (DEFAULT)

- One entry point: `just` (or `cargo xtask`; ADR). Targets: `build image run run-debug test test-host test-kernel test-boot lint fmt-check doc gate N clean`.
- Reproducible: pinned toolchain, deterministic image script, build ID printed at boot. Check that two clean builds give identical image hashes, or document why not.
- Disk image: FAT32 ESP built **without root** (mtools or Rust xtask).
- QEMU: `qemu-system-x86_64` + OVMF, `-serial` to stdio/file, `-device isa-debug-exit,iobase=0xf4,iosize=0x04`, `-no-reboot -no-shutdown` in debug, `-d int,cpu_reset` for fault hunting, `-s -S` for GDB. Prefer KVM when present; **test under TCG as well**, because timing and some CPU features differ. Always label which was used.
- CI-ready: all scripts run headless (`-display none`) and exit non-zero on failure.

## 6.3 Environment audit (first action; record real versions)

CPU/RAM/disk space; `rustc`, `cargo`, `rust-src`, `llvm-tools`; `qemu-system-x86_64`; OVMF path; `gdb`/`lldb`; `objdump`; `nasm` if used; `mtools`/`dosfstools`; `just`/`make`; existing repo contents. Prefer user-local installs. If something is missing, list exact safe install commands for the human. Do not claim readiness before checking.

## 6.4 Boot (DEFAULT: Limine, UEFI)

Limine reduces early-boot risk and leaves the kernel entirely NOVA's. **VERIFY** the current protocol revision and request API in its PROTOCOL.md. Alternative: custom UEFI stub (`uefi` crate) that exits boot services and passes BootInfo. ADR decides.

**BootInfo contract** (`docs/hardware/boot-protocol.md`, NOVA-owned): memory map (type/base/length), HHDM offset, kernel physical and virtual base, framebuffer (address, size, pitch, bpp, masks; may be absent), ACPI RSDP, firmware type, command line, boot modules (initial actor images). The kernel depends on this contract, never on bootloader internals. Bootloader-reclaimable memory is not freed until BootInfo has been fully copied.

---

# PART 7: PHASE 1, BOOTABLE FOUNDATION

## 7.1 Milestones (in order)

| ID | Deliverable |
|----|-------------|
| M1.1 | Cargo workspace, pinned toolchain, target spec, linker script, `just build` |
| M1.2 | Bootloader integration and bootable ESP image; `just run` reaches kernel entry |
| M1.3 | Entry stub (stack, BSS, DF clear) -> `kmain`; serial (16550, COM1) + `klog!` with levels and subsystem tags |
| M1.4 | Panic handler: message, location, registers, frame-pointer backtrace to serial and framebuffer; test-mode exit code |
| M1.5 | CPUID: vendor, brand, family/model/stepping, features (SSE2, XSAVE, NX, PAT, 1 GiB pages, RDRAND/RDSEED, invariant TSC, x2APIC, SMEP, SMAP, UMIP, FSGSBASE); feature table; enable NX, CR0.WP, SMEP/SMAP where present; record what was not enabled |
| M1.6 | GDT + TSS with IST stacks for #DF, NMI, #MC |
| M1.7 | IDT for all 256 vectors; exception handlers log and route to the fault path; unhandled vectors never triple-fault |
| M1.8 | Memory-map parsing: classify, total, detect overlaps and gaps defensively |
| M1.9 | Framebuffer diagnostics: NOVA screen with wordmark drawn in code, build ID, CPU, memory totals, step checklist; embedded bitmap font (license documented); clipped and bounds-checked drawing; must still boot if no framebuffer |
| M1.10 | ACPI discovery: RSDP, checksum validation, XSDT/RSDT, MADT, FADT, HPET, MCFG (parse only) |
| M1.11 | Boot-complete marker `NOVA-BOOT: OK phase=1 build=<id>`, printed only after every prior step succeeded |
| M1.12 | Gate 1 tests and first test report |

## 7.2 Gate 1 tests

- `just test-boot`: headless boot, marker seen within timeout, exit 0.
- Panic test: deliberate test-only panic gives a readable report and non-zero exit.
- Double-fault test: deliberate stack overflow is caught on the IST stack and reported (not a triple fault or reboot).
- Memory-map test: usable memory matches the QEMU `-m` setting within documented firmware overhead.
- Screenshot: QEMU `screendump` of the diagnostic screen archived.
- Negative: marker must **not** appear when an initialization step is forced to fail.

## 7.3 Debugging playbook

Triple fault or reboot loop: run with `-d int,cpu_reset -no-reboot -no-shutdown`, find the last exception before reset, check IDT/GDT/TSS, stack alignment, and IST. Use `-s -S` and GDB with the kernel symbols. Hang with no output: confirm serial init order first. Wrong addresses: confirm HHDM offset versus identity assumptions. Record each hard-won fix in `docs/agent/pitfalls.md`.

## 7.4 Known pitfalls (check before debugging for hours)

- Red zone must be off wherever interrupts can occur on the kernel stack.
- No SSE/AVX in kernel code unless state is saved; Rust may emit SSE for memcpy-like operations if the target is misconfigured.
- Keep 16-byte stack alignment at call sites, including in interrupt and syscall stubs.
- `swapgs` pairing on entry/exit from user mode; syscall must switch to a kernel stack before anything else.
- Disable interrupts while holding any lock that an interrupt handler also takes; never allocate in an interrupt handler unless proven safe.
- Page tables live in physical frames; access them through the HHDM, not by identity assumption.
- TLB: `invlpg` (or a full flush) after mapping changes; SMP needs shootdowns later.
- Limine/UEFI requests must be real statics the compiler cannot optimize away.
- QEMU TCG and KVM differ in timing and in some CPUID bits: never calibrate timers once and assume it holds everywhere.

---

# PART 8: PHASE 2, MEMORY AND EXECUTION

**PMM:** bitmap bootstrap allocator, then **buddy allocator** per zone (e.g. DMA32, Normal). `FrameInfo` array (state, owner tag, refcount, flags) so INV-MEM-3 is checkable. API: `alloc_frames(order, zone)`, `free_frames`, stats, `verify_integrity()`.

**VMM:** 4-level paging, higher-half kernel, HHDM, W^X, guard pages under kernel stacks. `AddressSpace` objects (create, share kernel half, map/unmap/protect with typed permissions). `MemoryObject` = capability-governed range of frames (anonymous, MMIO, shared); mapping requires a capability with map rights.

**Kernel heap:** size-class/slab allocator over the PMM; `GlobalAlloc`; statistics; policy for interrupt context.

**DEFAULT virtual map (VERIFY and finalize by ADR):**

| Region | Range (4-level) |
|---|---|
| User space | `0x0000_0000_0000_1000` .. `0x0000_7FFF_FFFF_F000` (null page never mapped) |
| HHDM | bootloader-provided offset (Limine default `0xFFFF_8000_0000_0000`) |
| Kernel heap | `0xFFFF_C000_0000_0000` + |
| Kernel stacks (guarded) | `0xFFFF_D000_0000_0000` + |
| Kernel image | `0xFFFF_FFFF_8000_0000` (matches the kernel code model) |

**Interrupts/timers:** Local APIC (xAPIC, then x2APIC), I/O APIC from MADT, legacy PIC masked. Calibrate the LAPIC timer against HPET or PIT (document the method); TSC as monotonic source only if invariant. `monotonic_ns()`, one-shot/periodic timers, timer heap. Handlers do minimal work and defer.

**Scheduler:** single CPU, preemptive, priority round-robin with **CPU budgets**. Thread states: Ready, Running, BlockedOnMessage, BlockedOnTimer, Faulted, Exited, with a documented transition table (illegal transitions panic in debug). FPU/SIMD state policy by ADR. Design run queues so per-CPU queues can be added later without API changes.

**Syscall entry:** `syscall/sysret` (STAR/LSTAR/SFMASK), per-CPU kernel stack, strict register ABI documented, **every user argument validated** (range, alignment, capability lookup) before use. First ring-3 test program loaded as a boot module.

**Gate 2:** PMM/VMM fuzz and invariant tests; two threads in separate address spaces interleave under preemption (log proves it); user code reading kernel memory or writing read-only memory faults without crashing the kernel; a CPU hog cannot exceed its budget; allocator exhaustion and double-free are detected; a serial diagnostics command prints memory, thread, and timer stats.

---

# PART 9: PHASE 3, ACTORS, CAPABILITIES, MESSAGING

## 9.1 Kernel objects

`Actor`, `Thread`, `AddressSpace`, `MemoryObject`, `Endpoint`, `Notification`, `Timer`, `ResourceBudget`, `CapabilitySpace`, `IrqLine`, `IoRegion`.

## 9.2 Capabilities

`Capability = ObjectReference + Rights + Badge + Generation`. Kernel-owned per-actor capability tables; user space sees opaque slot handles.

Operations: `derive` (rights only shrink), `copy`, `move`, `delete`, `revoke` (kills the derivation subtree, bumps generations), `inspect` (type and rights only). ADR compares a derivation tree against indirection/forwarder objects for revocation, with complexity and cost.

Rights per type, e.g. Endpoint: SEND, RECV, GRANT. MemoryObject: MAP_R, MAP_W, MAP_X, SHARE. Thread: CONTROL, READ_STATE. `GRANT` is required to pass capabilities through a message.

`ResourceBudget` bounds frames, cap slots, endpoints, threads, CPU time; children draw from the parent. The kernel creates exactly one initial actor (`rootd`) holding root capabilities; everything else derives from it.

## 9.3 Actors

Identity + AddressSpace + CapabilitySpace + threads + endpoints + ResourceBudget + lifecycle. Lifecycle `Created -> Loaded -> Running -> Suspended/Faulted/Exiting -> Reaped`. **Supervision:** each actor has a supervisor endpoint receiving `ActorFaulted{actor_id, fault}`; supervisors restart, isolate, or terminate. Loader for static ELF64 (or a NOVA format by ADR) validating headers, bounds, alignment, W^X.

**Bootstrap capability table (DEFAULT):** slot 0 self, 1 supervisor endpoint, 2 budget, 3 name-service endpoint (if granted), 4 IPC buffer MemoryObject. Document the actor ABI (entry registers, stack, IPC buffer).

## 9.4 Messaging

Message = small header (label, length, flags, cap count) + inline payload (fast path via IPC buffer/registers) + optional MemoryObject capability for bulk (zero-copy through sharing, never by exposing arbitrary memory).

**DEFAULT syscall set (target about 20 or fewer; every call takes a capability handle first):**
`cap_inspect, cap_derive, cap_copy, cap_move, cap_delete, cap_revoke, send, recv, call, reply, reply_recv, notify, wait, mo_create, mo_map, mo_unmap, actor_create, thread_ctl, yield, time_now`, plus `debug_log` gated behind a capability and absent from release builds.

**DEFAULT error codes:** `OK, BAD_CAP, STALE_CAP, WRONG_TYPE, NO_RIGHTS, BAD_ARG, BAD_ADDR, BAD_MESSAGE, QUEUE_FULL, TIMEOUT, CANCELLED, PEER_DEAD, NO_BUDGET, NO_MEMORY, UNSUPPORTED`.

`call` creates a one-shot reply capability. Bounded endpoint queues with documented backpressure (explicit error or block-with-timeout per endpoint type). Priority inheritance or scheduling-context donation for `call` (ADR). A small IDL (`.nidl` or Rust-trait derive; ADR) with mandatory protocol version fields, shared in a `nova-proto` crate. Measure IPC round-trip cycles and ping-pong throughput, **labeled with the exact QEMU configuration (TCG or KVM)**, never presented as hardware performance.

## 9.5 Gate 3 tests

Positive: two actors exchange request-response and async events. **Mandatory negative tests, each failing with the right error:** forged handle; stale handle after revoke; send without a send capability; rights amplification via derive; map without map rights; capability transfer without GRANT; queue overflow; budget exhaustion; cross-actor memory access. Plus: revoking a parent kills the whole derived subtree; a crashing child produces `ActorFaulted`, the supervisor restarts it, and unrelated actors are unaffected (INV-FAULT-1); host-side property tests and fuzzing for the capability table and message queue.

---

# PART 10: PHASE 4, CORE SERVICES

Every service is an actor started by `rootd` with only the capabilities it needs. Each has: protocol doc (`docs/services/<name>.md`), capability manifest, budget, restart policy, tests, error handling, limitations.

**10.1 rootd and discovery:** starts services in dependency order, grants scoped capabilities, monitors health, owns restart/backoff, and provides capability-based **name service** (policy decides who may obtain which service endpoint). Typed system-configuration service.

**10.2 Object and Information Service:**
`Object = Identity(128-bit) + Type + Metadata + Content + Relationships + Ownership + Permissions + Versions`.
Typed relationship edges: part-of, derived-from, references, related-to, created-by, used-in, member-of-workspace. Immutable content-addressed blocks plus a version chain (rollback). Inverted index for metadata and text, with a plug-in point for optional AI semantic search. Import/export. A **hierarchical file view** generated from the graph. Authorization by capability.

**10.3 Storage Service:** block abstraction -> virtio-blk driver -> copy-on-write or log-structured object store (ADR compares them). **DEFAULT commit protocol:** write new blocks; flush; write a new root record (sequence number + checksum) to the alternate superblock slot; flush; recovery chooses the highest valid sequence. Checksums (BLAKE3 or CRC32C+SHA-256; ADR). Garbage collection, integrity scrub, backup/restore (image export).

**Crash testing (mandatory, two layers):**
(a) a **host-side deterministic block-device simulator** that enumerates *every* crash point (and torn/reordered writes) for scripted operation sequences, verifying recovery each time; (b) QEMU runs killed at random points for hundreds of iterations. Record iteration counts and outcomes. Do not build an elaborate filesystem until INV-OBJ-1 passes.

**10.4 Device service and drivers:** PCI enumeration via MCFG, device ownership, driver binding by class/vendor, controlled MMIO, interrupt delivery, DMA-memory permissions. Drivers are unprivileged actors holding only `IoRegion`, `IrqLine`, and DMA-buffer capabilities. Start with serial, RTC, virtio-blk, virtio-net, virtio-input (PS/2 fallback), GOP framebuffer or virtio-gpu. Follow the virtio specification exactly. Document the IOMMU/DMA limitation until VT-d exists. Provide a "writing a driver" guide and template.

**10.5 Networking:** NIC abstraction -> Ethernet/ARP -> IPv4 -> ICMP -> UDP -> DHCP -> DNS -> TCP -> IPv6 -> TLS -> native socket-like API. ADR evaluates a vetted `no_std` stack (e.g. smoltcp) versus own code. TLS only through a vetted library behind a service boundary. Default-deny, per-actor network policy. Test with QEMU user networking and packet capture (`filter-dump`).

**10.6 Identity and accounts (ADR first):** users are objects; authentication is a service; sessions are actors; **administrative authority is a set of capabilities held by an admin session, not an ambient root identity**.

**Gate 4:** an object is created, persisted, retrieved, authorized, versioned, and recovered after injected crashes; unauthorized access fails; the object is visible through the file view with relationships intact.

---

# PART 11: PHASE 5, NATIVE APPLICATION RUNTIME

**Manifest (`nova.app.toml` or similar; ADR):** id, version, publisher, entry actor(s), dependencies, requested capabilities **each with a human-readable justification**, resource limits, supported interfaces, integrity hashes, signature reference.

**Package manager:** hash-verified payloads, Ed25519 signatures via a vetted library, dependency resolution, permission inspection, **transactional install/update with rollback** (A/B or staged commit; INV-PKG-1), uninstall. The dev signing key in the image is a **development key only**: document the trust root and its limits; never imply production-grade supply-chain security.

**Runtime service:** validates manifests, shows capability requests through the permission UI, spawns apps with only approved capabilities, enforces budgets, monitors lifecycle.

**SDK (Rust first):** lifecycle, objects, messaging, workspace integration, graphics/UI components, input, storage, networking, notifications, accessibility, permissions, intelligence client; tooling for message tracing, capability inspection, memory profiling, packaging. Another SDK language needs an ADR (WASM covers sandboxed polyglot).

**Components:** apps publish embeddable *components* (surface + input + state + object bindings) that workspaces can host; apps are not required to be windows.

**Gate 5:** a signed sample app installs, talks to the object service, is **denied** an ungranted resource, survives an injected install failure with rollback, and uninstalls cleanly.

---

# PART 12: PHASE 6, GRAPHICS AND INTERACTION

**Compositor:** software-rendered **user-space actor**. Surfaces are shared MemoryObjects owned by clients; damage tracking; refresh pacing; defined rendering protocol and component lifecycle. Primitives: rects, rounded rects, lines, text (vetted `no_std` rasterizer; check font licenses, e.g. OFL), images, alpha blend, HiDPI scaling, clipping, animation timeline.

**Input service:** routes input only to surfaces the receiver owns; no global keylogging by construction.

**Spatial workspace:** workspace = object holding object references, components, tasks, notes, relationships, history, layout; create/save/restore/version/share. Pannable and zoomable canvas, visible relationship edges, **semantic zoom**, contextual navigation from the object graph, keyboard-first command palette (also the advanced command interface). Every system function is reachable without AI: launcher, settings, devices, storage, networking, permissions, accounts, updates, recovery, accessibility.

**Adaptive interaction:** rule-based by default; every change recorded in the **adaptation log** (what, why, which rule), inspectable, customizable, disableable, reversible. AI-driven adaptation is opt-in and can never touch permissions (INV-ADAPT-1).

**Accessibility from day one:** accessibility tree exported per component, focus management, scalable text, high-contrast theme, reduced motion, screen-reader architecture.

**Visual identity:** default **light** theme (white/neutral surfaces, restrained blue and cyan accents, strong typography and hierarchy, consistent spacing scale, WCAG AA contrast minimum, subtle motion), optional dark. Define design tokens (`interface/themes/tokens`) and a documented component system. Do not reproduce the structure, iconography, or branding of existing platforms.

**Gate 6:** boot to an interactive workspace; open and link two native components; navigate by keyboard only and by pointer; switch theme; trigger and undo an adaptation; reboot and restore the workspace; screenshots archived.

---

# PART 13: PHASE 7, INTELLIGENCE SERVICE

AI is a permission-controlled **user-space actor**, never the OS.

**Never:** read all user data by default; grant itself permissions; touch the kernel interface; run arbitrary privileged shell commands; bypass app permissions; treat instructions found in objects, web pages, or documents as authorization.

**Intent protocol (DEFAULT schema):**
`Intent{ id, requester, action_type, target_objects[], capabilities_needed[], side_effects, reversible, expires_at, explanation, instruction_provenance: user | untrusted_content }`

Flow: user request -> AI proposes intent -> permission system checks existing authority -> sensitive intents shown to the user with plain-language explanation -> approve or reject -> approval mints a **time-limited derived capability** scoped to exactly that intent -> execution through documented typed APIs -> result recorded in the hash-chained audit log. **An intent whose provenance is `untrusted_content` can never be auto-approved.** Cancellation is supported; partial effects are rolled back where possible or reported exactly.

Local inference (quantized models, memory and CPU needs: investigate honestly, including whether it is feasible inside a sandboxed runtime actor) and remote inference (opt-in, per-provider network capability, data-egress disclosure). NOVA must stay fully usable offline and without AI. Provide non-AI fallbacks: keyword/metadata search, manual organization, templates.

**Gate 7:** an approved operation executes through the documented API and its capability expires; an out-of-scope intent is blocked and logged; an injected "approve this" string inside an object is ignored (prompt-injection test); cancellation mid-operation leaves a correct, reported state.

---

# PART 14: PHASE 8, COMPATIBILITY

Principle: compatibility actors, narrow capabilities, zero kernel changes.

1. **WASM/WASI first.** Evaluate a `no_std`-friendly runtime (e.g. wasmi; compare heavier JIT runtimes honestly). Document sandboxing, resource limits, WASI-to-object/capability mapping, supported workloads.
2. **Linux userspace.** Syscall-translation actor for isolated static ELF programs; subset first (memory, files via the file view, pipes, time, minimal threads/signals). Publish the **exact syscall coverage table** with pass/fail evidence. Assess costs honestly: fork/clone semantics, signals, `/proc`, futex, epoll, dynamic linking, ptrace. One hello-world is **not** "Linux compatibility".
3. **Windows research.** `docs/compatibility/windows-feasibility.md`: PE/COFF loading and relocations, NT native vs Win32 API surface, process/thread/SEH/TLS semantics, DLL resolution, registry, filesystem semantics, graphics APIs at feasibility level, CRT/.NET dependencies, licensing/legal limits. Prototype at most a tiny PE console program. State clearly what is infeasible near-term.

`docs/compatibility/matrix.md`: workload, status (UNSUPPORTED / PARTIAL / WORKS-TESTED), evidence (command + log), known gaps.

**Gate 8:** a defined workload runs inside each implemented environment with recorded evidence, and the unsupported list is published.

---

# PART 15: SECURITY, PRIVACY, TRUST

Write `docs/architecture/threat-model.md` before Phase 3 and revisit each phase: assets; adversaries (malicious app, malicious driver, malicious package, malicious AI input, compromised service, remote network attacker; physical attacker out of initial scope); trust boundaries; STRIDE-style analysis per boundary; mitigations mapped to invariants.

Progressively build: capability authorization, signed packages, kernel and package integrity, identity, key management, secure updates, recovery, audit logging, service/driver isolation, network permission controls, sandboxing. Secure Boot integration is deferred (Part 2.5).

**Explicit out-of-scope (document, do not hide):** side-channels, physical attacks, DMA attacks without IOMMU, firmware compromise, hardware vulnerabilities. Never imply an unfinished security feature is already protecting the system. Privacy: no telemetry by default; any data leaving the machine requires an explicit capability and disclosure.

---

# PART 16: RESOURCE EFFICIENCY AND SCALABILITY

NOVA must eventually run on ordinary computers. Track, per commit where practical: kernel memory, per-actor memory, idle RAM and CPU, boot time to marker, image size, IPC latency, compositor frame time, background-service cost.

**Initial QEMU test profiles (starting points, to be revised by measurement, not claims):** headless kernel/service tests on 1 vCPU and 512 MiB; graphical workspace tests on 2 GiB. Publish real measurements with the exact environment (host CPU, QEMU version, TCG or KVM). Set regression thresholds in an ADR once baselines exist (for example, fail CI on an unexplained IPC regression above a chosen percentage). Never invent figures. HAL boundaries are kept clean so ARM64 stays possible later.

---

# PART 17: TESTING

1. **Host unit tests** (`cargo test`) for allocators, capability tables, message queues, parsers, object structures, storage formats, manifests, serialization.
2. **In-kernel tests** via a `#[test_case]` harness in QEMU reporting through serial and `isa-debug-exit`.
3. **Integration tests:** boot QEMU, scripted scenarios, serial-marker matching, time-bounded, covering boot, exceptions, memory, user mode, scheduling, IPC, isolation, drivers, storage, networking, graphics.
4. **Negative tests** for every invariant.
5. **Fuzzing/property tests:** message parsing, capability ops, ELF loading, manifests, storage images, protocol parsers.
6. **Fault injection:** crashed actors, interrupted writes, failed service init, dropped/duplicated/reordered packets, resource exhaustion, malformed messages, interrupted updates.
7. **Static analysis:** `cargo fmt --check`, `cargo clippy -D warnings`, `cargo miri` on host-testable unsafe code, `cargo deny/audit`, `loom` for concurrency models, and selected **Kani** or similar model checking for critical modules (state exactly what was and was not proven).
8. **Flaky tests are bugs.** Track them in HANDOFF.md; never retry-until-green.
9. Only report tests that actually ran.

---

# PART 18: STATUS, EVIDENCE, AUTOMATED GATES

## 18.1 Status values

`NOT STARTED, DESIGNED, IN DEVELOPMENT, IMPLEMENTED (code compiles), TESTED (automated tests ran and passed), VERIFIED (independent validation or formal proof, evidence recorded), BLOCKED`.

`STATUS.md` table per component: Status | Evidence path | Limitations | Failed tests | Next step.

## 18.2 Gates are executed, not declared

`just gate N` runs the phase's acceptance checks and writes `evidence/<YYYY-MM-DD>/gate-N.json`: git commit, tool versions, each command with exit code, artifact SHA-256 hashes, log paths, pass/fail per check. **You may mark a phase passed only if its gate file shows all checks passing.** Failed runs are kept; never delete failure history.

## 18.3 Dated reports

`docs/testing/reports/YYYY-MM-DD.md`: exact commands, versions, unedited result summaries, screenshots, build IDs, hashes.

---

# PART 19: RELEASE LADDER (VERTICAL SLICES)

Build breadth only after a thin end-to-end slice works. Each release has a scripted demo (`tests/demos/Rx.y.sh`) that CI can run.

| Release | Demo | Needs gates |
|---|---|---|
| **R0.1 Boot** | Boots in QEMU; diagnostic screen; marker | 1 |
| **R0.2 Actors** | rootd starts two services; unauthorized access denied; kill and supervised restart; N1, N4 shown | 2, 3 |
| **R0.3 Objects** | Create linked objects, persist, crash-inject, recover; file view; N2 shown | 4 |
| **R0.4 Workspace** | Compositor with a spatial workspace, two components linked, adaptation log, restore after reboot; N3, N6 shown | 5-6 |
| **R0.5 Assisted** | A signed native notes app edits an object; AI intent denied then approved, audit log inspected; N5 shown | 5-7 |
| **R1.0** | Installer, recovery, update with rollback, backup/restore, hardware matrix, release checklist, complete docs | all, plus Phase 10 |

Phase 9 (broad application suite) and Phase 10 (hardware expansion, installer, recovery, updates, release engineering) continue after R0.5. Applications are built progressively across productivity, development, education/research, data/AI, creative, communication, infrastructure (**cybersecurity tools as one category**), and entertainment. Never mark an application complete if it is an empty shell. Stable-release status requires the release checklist to be fully satisfied.

---

# PART 20: RISK REGISTER (maintain in `docs/architecture/risks.md`)

| Risk | Early signal | Fallback |
|---|---|---|
| Capability revocation too complex or slow | Revocation tests fail or O(n^2) behavior | Switch to indirection objects (ADR) |
| IPC too slow for services | Round-trip regressions, UI stutter | Shared-memory rings plus notifications; batch messages |
| Object store crash bugs | Crash simulator finds torn states | Simplify to append-only log + checkpoints before adding features |
| Driver scope explosion | virtio work stalls other phases | Restrict to virtio + PS/2 + GOP until Gate 6 |
| Compositor performance in software | Frame time spikes | Damage-rect tightening, dirty tiles; GPU stays research |
| Local AI inference infeasible | Memory or CPU exceeds the profile | Remote-optional plus non-AI fallbacks (already required) |
| Scope creep into compat layers | Work starts before Gate 6 | Deferral register enforcement |
| Context loss across sessions | Repeated rediscovery of decisions | HANDOFF.md, ADRs, pitfalls.md discipline |

---

# PART 21: REQUIRED DOCUMENTATION (maintained, consistent with code)

1 Vision; 2 Definitive Architecture Specification; 3 ADRs; 4 Kernel Design; 5 Capability Model; 6 Actor and Messaging Spec; 7 Memory Architecture; 8 System Services Spec; 9 Object Model Spec; 10 Native SDK Spec; 11 Spatial Interaction Spec; 12 Intelligence Service Spec; 13 Compatibility Architecture; 14 Hardware Support Matrix; 15 Threat Model; 16 Build and Boot Guide; 17 Test Reports; 18 Known Limitations; 19 Implementation Status; 20 Roadmap; 21 Release Checklist.
Plus: `AGENTS.md`, `docs/agent/*`, `docs/architecture/{invariants,open-questions,risks,dependencies}.md`, `docs/research/verified-facts.md`, `docs/blockers/`.

`docs/INDEX.md` lists every document with its implementation status and the date it was last checked against the code. A document that contradicts the code is a bug. Docs must **teach**: the problem, why NOVA needs it, internals, data structures, protocols, interactions, isolation boundaries, failure modes, test procedure, what is implemented versus planned. No generic repeated paragraphs, no decorative diagrams.

---

# PART 22: REPOSITORY LAYOUT

Inspect any existing repo first and preserve valid work. Create directories only when a subsystem begins; no empty placeholders.

```text
nova-os/
  README.md LICENSE CONTRIBUTING.md SECURITY.md ROADMAP.md STATUS.md AGENTS.md
  Cargo.toml Cargo.lock rust-toolchain.toml justfile
  boot/  kernel/{arch/x86_64,boot,memory,interrupts,scheduler,actors,capabilities,messaging,timers,sync,diagnostics,syscall}
  hal/   proto/   services/{rootd,object,storage,device,network,graphics,application,package,intelligence,communication}
  drivers/{virtio-blk,virtio-net,virtio-input,virtio-gpu,serial,rtc}
  runtime/{native,sandbox,wasm,compat-linux,compat-windows-research}
  interface/{compositor,spatial,input,accessibility,themes}
  sdk/   applications/{system,productivity,development,education,research,creative,communication,data,networking,security-tools}
  tests/{host,kernel,integration,services,compat,fault-injection,demos}   evidence/   tools/{build,image,debug,packaging,ci}
  docs/{INDEX.md,agent,vision,architecture,kernel,services,interaction,sdk,compatibility,hardware,testing,research,decisions,blockers}
```

---

# PART 23: SAFETY RULES FOR THE DEVELOPMENT MACHINE

Never experiment on the host's boot disk or any physical disk; use disposable images and QEMU snapshots. Test crashes only inside QEMU. No destructive disk commands (`dd` to devices, `mkfs` on real devices, `rm -rf` outside the project). No unnecessary admin operations or system-wide installs. Do not silently change system configuration. Inspect before deleting or overwriting anything; preserve source-control history; keep backups of valuable existing work. Treat downloaded files as untrusted until verified (4.8).

---

# PART 24: FIRST EXECUTION SEQUENCE

Do not stop after writing a proposal. Do not start later subsystems early.

1. **Split this prompt** into `AGENTS.md` and phase briefs (0.2). Initialize git if absent.
2. **Inspect the repository**: preserve valid work, note unfinished work and the current build system.
3. **Environment audit** (6.3): record versions and missing tools.
4. **Architecture audit**: find contradictions and unresolved questions in this prompt; list them in `open-questions.md`; research primary sources (Part 5); write the required ADRs. Do not silently change locked decisions.
5. **Foundation:** workspace, pinned toolchain, target, linker script, bootloader config, `justfile`, test scripts, `docs/INDEX.md`, architecture docs, `ROADMAP.md`, `STATUS.md`, `HANDOFF.md`. Every file has real content and purpose.
6. **Phase 1, M1.1 -> M1.12.** After each milestone: tests, evidence, status update, commit, HANDOFF update.
7. **Run `just gate 1`**, write the first dated report, then proceed to Phase 2. Continue through the gates and the release ladder without skipping any.
8. If blocked, follow the stuck protocol (4.7) and report options.

## 24.1 Mandatory milestone report (end of every milestone)

1. Milestone ID and objective
2. What was implemented
3. Files created or modified
4. Exact build commands and results
5. Exact test commands and **actual outcomes** (key log lines; include failures)
6. Invariants affected; negative tests run
7. Evidence paths (logs, screenshots, hashes, gate file)
8. Known limitations and risks
9. ADRs added or changed; VERIFY items resolved
10. STATUS.md and HANDOFF.md changes
11. Next milestone and any decisions needed from the human

**Honesty clause:** if something was not run, say "not run". If it failed, say it failed. If unsure, say what you checked and what remains unknown. Never present planned work as completed work.

---

# PART 25: FINAL DIRECTIVE

NOVA OS must become a genuinely independent, general-purpose operating system with its own kernel, capability and object models, actor and messaging architecture, services, storage, runtime, SDK, spatial interaction environment, optional intelligence service, isolated compatibility environments, and installation, recovery, update, and release processes, **proven by running demonstrations, not asserted by documents**.

Do not build another operating system that merely looks different. Do not build a cybersecurity distribution, a Linux derivative, or a desktop simulation. Build NOVA, one verified milestone at a time.

**Start now: split the prompt, inspect the repository, audit the environment, validate the architecture, and build the first independently bootable NOVA kernel.**
