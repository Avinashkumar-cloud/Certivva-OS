# Real-Hardware, Bootable ISO & Direct SSD Boot Plan

## 1. Windows, macOS & Linux vs. CERTIVVAA OS: What Real Hardware Requires

| Layer | Windows / macOS / Linux | CERTIVVAA OS Current State | Gap to Fulfill for Real SSD Boot |
|---|---|---|---|
| **Firmware & Boot** | UEFI + GPT + signed/hybrid ISO (El Torito) | Limine `BOOTX64.EFI` on FAT32 ESP (`build/certivva-esp.img`) | Hybrid UEFI ISO (`xorriso` + `BOOTX64.EFI`) + GPT installer/image |
| **Interrupts & Timers** | ACPI MADT, IOAPIC, MSI/MSI-X, calibrated HPET/TSC | Local APIC periodic timer (uncalibrated), legacy PIC masked | Parse ACPI MADT/MCFG, enable IOAPIC + MSI, calibrate APIC timer |
| **Storage (SSD)** | NVMe (PCIe) + AHCI (SATA) drivers + GPT/FS | In-memory `ObjectStore` (`certivva-obj`) | PCIe enumeration + NVMe/AHCI Ring 3 driver actor + persistent `ObjectStore` |
| **Input** | USB xHCI + HID (keyboard/mouse/touchpad) + PS/2 | PS/2 polling (`kernel/src/input.rs`) | xHCI USB controller + HID boot-protocol driver actor |
| **Display** | UEFI GOP + GPU modesetting (Intel/AMD/NVIDIA) | UEFI GOP 32bpp linear framebuffer (`kernel/src/fb.rs`) | GOP resolution selection + double-buffered compositor |
| **SMP & Power** | Multi-core `INIT-SIPI-SIPI`, ACPI S3/S5 shutdown | Single-core BSP | AP startup + ACPI poweroff/reboot |

## 2. Implementation Plan (`I1–I5`)

1. **I1 — ACPI MADT/MCFG & Calibrated Timer:** Map ACPI `AcpiReclaimable` regions in VMM, parse MADT (LAPIC/IOAPIC) and MCFG (PCIe ECAM), and calibrate the APIC timer.
2. **I2 — PCIe Enumeration & NVMe/AHCI Driver:** Enumerate PCIe bus, bind NVMe/AHCI controller via mediated capability, and back `certivva-obj::ObjectStore` on a GPT partition.
3. **I3 — USB xHCI + HID Input:** Implement xHCI Ring 3 driver actor for real USB keyboards/mice/touchpads, feeding `kernel/src/input.rs` / `SpatialWorkspace`.
4. **I4 — Bootable UEFI ISO (`just iso`):** Add `xtask iso` using `xorriso` to package `BOOTX64.EFI`, `limine.conf`, and `certivva-kernel` into `build/certivva-os.iso` with SHA-256 checksums, verified in QEMU `-cdrom`.
5. **I5 — Direct SSD Boot Checklist (User-Executed):** Flash `build/certivva-os.iso` to a dedicated USB/SSD using Rufus/balenaEtcher (never automated by agent), disable Secure Boot (until signed), and boot via UEFI.
