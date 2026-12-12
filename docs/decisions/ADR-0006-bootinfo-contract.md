# ADR-0006: Certivva-Owned `BootInfo` Contract

- **Status:** Accepted
- **Date:** 2026-12-11
- **Deciders:** Certivva OS Lead Engineer (per Master Prompt v5 / V4 Spec Part 6.4)

## Problem
The kernel must not couple its memory manager, framebuffer diagnostics, or ACPI discovery directly to Limine-specific structs or lifetimes.

## Context
Limine populates `.limine_requests` response pointers in bootloader-reclaimable memory. Reclaiming that memory before copying boot metadata would cause use-after-free bugs, and direct coupling would make switching bootloaders painful.

## Alternatives
1. **Pass Limine response pointers directly through kernel subsystems:** Fast to prototype, but leaks bootloader ABI everywhere.
2. **Certivva-owned `BootInfo` struct in `certivva-boot` crate (Chosen):** A small adapter translates Limine responses into a bootloader-agnostic `BootInfo` value before any bootloader-reclaimable memory is freed.

## Decision
Define `BootInfo` in `boot/` (`certivva-boot` crate) containing:
- `build_id: &'static str`
- `hhdm_offset: VirtAddr`
- `kernel_phys_base: PhysAddr`, `kernel_virt_base: VirtAddr`
- `memory_map: &[MemoryRegion]` (typed `Usable`, `Reserved`, `AcpiReclaimable`, `AcpiNvs`, `BadMemory`, `BootloaderReclaimable`, `KernelAndModules`, `Framebuffer`)
- `framebuffer: Option<FramebufferInfo>` (phys/virt addr, width, height, pitch, bpp, RGB masks)
- `acpi_rsdp: Option<PhysAddr>`
- `firmware: FirmwareType` (`Uefi` / `Unknown`)
- `cmdline: Option<&'static str>`
- `modules: &[BootModule]`

## Reasoning
- Decouples kernel subsystems from Limine internals.
- Enforces typed addresses (`PhysAddr`, `VirtAddr`) from the first instruction of `kmain`.
- Ensures bootloader-reclaimable frames remain untouched until `BootInfo` is copied into kernel-owned structures.

## Trade-offs & Consequences
- **Performance:** One-time copy of small boot tables at startup (microseconds).
- **Reliability:** Eliminates dangling pointers into reclaimed bootloader memory.

## Testing Implications
- Memory-map classification, overlap/gap detection, and `BootInfo` validation are pure `no_std` logic and host-tested in `cargo test` (M1.9).

## Migration Path
Adding a custom UEFI stub or multiboot2 adapter later only requires implementing a new producer of `certivva_boot::BootInfo`.

## Sources Inspected
- `docs/vision/NOVA-V4-full-spec.md` (Part 6.4)
- Limine `PROTOCOL.md` (via `docs/research/survey.md`, accessed 2026-12-11)
