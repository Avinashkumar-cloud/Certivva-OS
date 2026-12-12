# Verified Facts Log

Facts marked **VERIFY** in the specification must be confirmed against primary sources before kernel code relies on them.
Date of initial entries: **2026-12-11**.

| ID | Topic | Fact / Requirement | Primary Source & Section | Status |
|----|-------|--------------------|--------------------------|--------|
| VF-001 | Limine Boot Protocol | `.limine_requests` section kept by linker (`KEEP(*(.limine_requests))`), `LIMINE_BASE_REVISION(3)` cleared to `0` by Limine v8.x-binary (`BOOTX64.EFI`), HHDM (`0xffff800000000000`) & memory map populated, and kernel `_start` entered in 64-bit long mode (`CR3=0x1dd3b000`, `RIP=0xffffffff80001153`). | Limine `PROTOCOL.md` + QEMU 11.1.0 + OVMF boot test (`just test-boot`, exit `33`) | Verified (2026-12-11) |
| VF-002 | x86_64 Kernel Code Model | Higher-half kernel at `0xFFFF_FFFF_8000_0000` fits the `-2 GiB` kernel code model (`"code-model": "kernel"`). Red zone disabled (`"disable-redzone": true`), `"rustc-abi": "softfloat"`, `-Z json-target-spec` required on `rustc 1.99.0-nightly`. | Intel SDM Vol. 3A; `llvm-objdump` on `certivva-kernel` (`_start` at `0xffffffff80000070`, `SSE_INSNS_COUNT: 0`) | Verified (2026-12-11) |
| VF-003 | COM1 16550 UART | Standard I/O base port `0x3F8` for COM1; `IER(+1)=0x00`, `LCR(+3)=0x80` DLAB, `DLL(+0)=0x01` (115200 baud), `LCR=0x03` (8N1), `FCR(+2)=0xC7`, loopback self-test (`MCR(+4)=0x1E`, write/read `0xAE`), `LSR(+5)&0x20` THRE check. | PC16550D register layout; verified in QEMU 11.1.0 (`just test-boot`, `CERTIVVA-TEST: PASS serial`) | Verified (2026-12-11) |
| VF-004 | x86_64 GDT / TSS / IST | 64-bit TSS is 104 bytes (`iomap_base = 104`) holding `RSP0..2` and `IST1..7`; 64-bit TSS descriptor is 16 bytes (`type = 0x9`, `P = 1`); IDT gate IST field (`0..2`) switches `RSP` on `#DF` (`IST1`), `NMI` (`IST2`), `#MC` (`IST3`). | Intel SDM Vol. 3A, Ch. 6 & Ch. 7 + QEMU 11.1.0 (`just test-double-fault`, `on_ist1=true`, exit `67`) | Verified (2026-12-12) |
| VF-005 | ACPI RSDP / XSDT / MADT / FADT / HPET / MCFG | RSDP signature `"RSD PTR "`, 20-byte v1 checksum and 36-byte v2 extended checksum; table header 8-bit sum == 0; Limine v8 provides physical RSDP (`0x1f77e014`) in `AcpiReclaimable` (not HHDM-mapped). | ACPI Specification (`https://uefi.org/acpi`, accessed 2026-12-11) + `certivva-boot::acpi` tests + QEMU 11.1.0 | Verified (2026-12-12) |
