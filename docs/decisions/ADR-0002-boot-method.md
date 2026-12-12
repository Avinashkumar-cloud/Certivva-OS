# ADR-0002: UEFI Boot Method via Limine Boot Protocol

- **Status:** Accepted
- **Date:** 2026-12-11
- **Deciders:** Certivva OS Lead Engineer (per Master Prompt v5 / V4 Spec Part 6.4)

## Problem
Certivva OS needs a reliable, reproducible way to boot on `x86_64` UEFI firmware (initially QEMU + OVMF) into 64-bit long mode with a higher-half kernel, HHDM, memory map, framebuffer, and ACPI RSDP.

## Context
Writing a custom UEFI bootloader stub early in Phase 1 adds significant firmware-quirk risk (GOP modesetting, exit-boot-services races, ELF loading, higher-half page table setup) before the kernel itself can even log to serial.

## Alternatives
1. **Custom UEFI stub (`uefi` crate):** Full control from PEI/DXE handoff, but duplicates ELF loading, HHDM setup, and SMP trampoline work before M1.3.
2. **Limine Boot Protocol over UEFI (Chosen):** Use the Limine UEFI bootloader (`BOOTX64.EFI`) to load the `certivva-kernel` ELF into the higher half (`0xFFFFFFFF80000000`), establish HHDM, and populate `.limine_requests` responses.

## Decision
Use Limine (UEFI) as the Phase 1 bootloader, isolated strictly behind a Certivva-owned `BootInfo` contract (ADR-0006).

## Reasoning
- Eliminates early-boot page-table/UEFI-stub boilerplate while keeping 100% of the kernel Certivva's own.
- Provides clean System V AMD64 ABI handoff in 64-bit long mode with HHDM, memory map, framebuffer, RSDP, and boot modules.

## Trade-offs & Consequences
- **Performance:** Negligible; bootloader is reclaimed after `BootInfo` is copied.
- **Reliability:** Proven UEFI/QEMU+OVMF compatibility.
- **Security:** Bootloader is part of the pre-boot TCB; Secure Boot integration is deferred to after Gate 5.
- **Complexity:** Requires `.limine_requests` linker section and pinning the Limine protocol revision/binary checksum.

## Testing Implications
- Headless boot tested in QEMU + OVMF via `just test-boot` (M1.2, M1.12).

## Migration Path
Because all kernel subsystems consume `certivva_boot::BootInfo` rather than Limine structs directly, swapping Limine for a custom UEFI stub later only requires replacing the `boot/` adapter crate.

## Sources Inspected
- `docs/vision/NOVA-V4-full-spec.md` (Part 1.2, Part 6.4)
- Limine `PROTOCOL.md` (via `docs/research/survey.md`, accessed 2026-12-11)
