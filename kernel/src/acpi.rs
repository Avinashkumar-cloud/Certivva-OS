//! Static ACPI table discovery (RSDP, XSDT/RSDT, MADT, FADT, HPET, MCFG; no AML).

use core::mem::size_of;
use core::ptr;
use core::slice;

use certivva_boot::acpi::{AcpiSummary, SdtHeader, acpi_checksum_valid, parse_rsdp};
use certivva_boot::{MemoryKind, MemoryRegion, PhysAddr, VirtAddr};

use crate::klog;
use crate::klog::LogLevel;

unsafe fn read_sdt_header(
    hhdm: VirtAddr,
    phys: PhysAddr,
    regions: &[MemoryRegion],
) -> Option<(SdtHeader, &'static [u8])> {
    if phys.as_u64() == 0 || !is_hhdm_mapped(regions, phys) {
        return None;
    }
    let virt = (hhdm.as_u64() + phys.as_u64()) as *const u8;
    // SAFETY: Caller guarantees `phys` points to a valid ACPI table mapped via HHDM.
    let hdr = unsafe { ptr::read_unaligned(virt as *const SdtHeader) };
    let len = hdr.length as usize;
    if len < size_of::<SdtHeader>() || len > 1024 * 1024 {
        return None;
    }
    // SAFETY: `len` is bounded and points to the ACPI table in HHDM.
    let bytes = unsafe { slice::from_raw_parts(virt, len) };
    if !acpi_checksum_valid(bytes) {
        return None;
    }
    Some((hdr, bytes))
}

fn is_hhdm_mapped(regions: &[MemoryRegion], phys: PhysAddr) -> bool {
    let addr = phys.as_u64();
    regions.iter().any(|r| {
        let end = r.base.as_u64().saturating_add(r.len);
        addr >= r.base.as_u64()
            && addr < end
            && matches!(
                r.kind,
                MemoryKind::Usable
                    | MemoryKind::BootloaderReclaimable
                    | MemoryKind::KernelAndModules
            )
    })
}

/// Discovers and validates static ACPI tables from `BootInfo::acpi_rsdp`.
pub fn discover(
    hhdm: VirtAddr,
    rsdp_phys: Option<PhysAddr>,
    regions: &[MemoryRegion],
) -> Option<AcpiSummary> {
    let rsdp_p = rsdp_phys?;
    if rsdp_p.as_u64() == 0 {
        klog!(LogLevel::Warn, "acpi", "RSDP physical address is 0");
        return None;
    }
    if !is_hhdm_mapped(regions, rsdp_p) {
        klog!(
            LogLevel::Warn,
            "acpi",
            "RSDP at {:#x} is outside Limine HHDM-mapped regions; table walk deferred to Phase 2 VMM",
            rsdp_p.as_u64()
        );
        return Some(AcpiSummary::default());
    }

    let rsdp_virt = (hhdm.as_u64() + rsdp_p.as_u64()) as *const u8;
    // SAFETY: `rsdp_phys` is provided by Limine and mapped via HHDM.
    let rsdp_bytes = unsafe { slice::from_raw_parts(rsdp_virt, 36) };
    let rsdp = match parse_rsdp(rsdp_bytes) {
        Ok(r) => r,
        Err(err) => {
            klog!(LogLevel::Error, "acpi", "RSDP validation failed: {:?}", err);
            return None;
        }
    };

    let mut summary = AcpiSummary {
        revision: rsdp.revision,
        ..Default::default()
    };

    let (root_phys, entry_size) = if let Some(xsdt) = rsdp.xsdt_addr {
        if xsdt.as_u64() != 0 {
            (xsdt, 8usize)
        } else {
            (rsdp.rsdt_addr, 4usize)
        }
    } else {
        (rsdp.rsdt_addr, 4usize)
    };
    klog!(
        LogLevel::Debug,
        "acpi",
        "RSDP rev={} rsdt={:#x} xsdt={:?} -> root={:#x}",
        rsdp.revision,
        rsdp.rsdt_addr.as_u64(),
        rsdp.xsdt_addr.map(|p| p.as_u64()),
        root_phys.as_u64()
    );

    // SAFETY: `root_phys` is validated from RSDP and HHDM-mapped.
    let Some((_root_hdr, root_bytes)) = (unsafe { read_sdt_header(hhdm, root_phys, regions) })
    else {
        klog!(
            LogLevel::Error,
            "acpi",
            "XSDT/RSDT checksum or length invalid"
        );
        return None;
    };

    let payload = &root_bytes[size_of::<SdtHeader>()..];
    let count = payload.len() / entry_size;
    summary.table_count = count;

    for i in 0..count {
        let off = i * entry_size;
        let tbl_phys = if entry_size == 8 {
            let mut b = [0u8; 8];
            b.copy_from_slice(&payload[off..off + 8]);
            PhysAddr::new(u64::from_le_bytes(b))
        } else {
            let mut b = [0u8; 4];
            b.copy_from_slice(&payload[off..off + 4]);
            PhysAddr::new(u32::from_le_bytes(b) as u64)
        };

        // SAFETY: Entry pointer comes from validated XSDT/RSDT and is HHDM-mapped.
        if let Some((hdr, _)) = unsafe { read_sdt_header(hhdm, tbl_phys, regions) } {
            match &hdr.signature {
                b"APIC" => summary.madt = Some(tbl_phys),
                b"FACP" => summary.fadt = Some(tbl_phys),
                b"HPET" => summary.hpet = Some(tbl_phys),
                b"MCFG" => summary.mcfg = Some(tbl_phys),
                _ => {}
            }
        }
    }

    klog!(
        LogLevel::Info,
        "acpi",
        "RSDP rev={} root={:#x} tables={} MADT={} FADT={} HPET={} MCFG={}",
        summary.revision,
        root_phys.as_u64(),
        summary.table_count,
        summary.madt.is_some(),
        summary.fadt.is_some(),
        summary.hpet.is_some(),
        summary.mcfg.is_some()
    );

    Some(summary)
}
