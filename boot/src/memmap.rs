//! Defensive `no_std` memory-map parser, classifier, and overlap/gap detector.

use crate::limine::MAX_MEMMAP_REGIONS;
use crate::{MemoryKind, MemoryRegion, PhysAddr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryMapError {
    Empty,
    TooManyRegions,
    AddressOverflow,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MemoryMapSummary {
    pub region_count: usize,
    pub usable_bytes: u64,
    pub reserved_bytes: u64,
    pub acpi_reclaimable_bytes: u64,
    pub acpi_nvs_bytes: u64,
    pub bootloader_reclaimable_bytes: u64,
    pub kernel_and_modules_bytes: u64,
    pub framebuffer_bytes: u64,
    pub bad_memory_bytes: u64,
    pub overlap_count: usize,
    pub gap_count: usize,
    pub zero_len_count: usize,
}

impl MemoryMapSummary {
    pub const fn usable_plus_reclaimable_bytes(&self) -> u64 {
        self.usable_bytes
            .saturating_add(self.bootloader_reclaimable_bytes)
            .saturating_add(self.acpi_reclaimable_bytes)
    }

    pub const fn total_bytes(&self) -> u64 {
        self.usable_bytes
            .saturating_add(self.reserved_bytes)
            .saturating_add(self.acpi_reclaimable_bytes)
            .saturating_add(self.acpi_nvs_bytes)
            .saturating_add(self.bootloader_reclaimable_bytes)
            .saturating_add(self.kernel_and_modules_bytes)
            .saturating_add(self.framebuffer_bytes)
            .saturating_add(self.bad_memory_bytes)
    }
}

/// Validates, sorts, classifies, and summarizes a `BootInfo` memory map without heap allocation.
pub fn analyze_memory_map(regions: &[MemoryRegion]) -> Result<MemoryMapSummary, MemoryMapError> {
    if regions.is_empty() {
        return Err(MemoryMapError::Empty);
    }
    if regions.len() > MAX_MEMMAP_REGIONS {
        return Err(MemoryMapError::TooManyRegions);
    }

    let mut sorted = [MemoryRegion {
        base: PhysAddr::new(0),
        len: 0,
        kind: MemoryKind::Reserved,
    }; MAX_MEMMAP_REGIONS];
    let n = regions.len();
    sorted[..n].copy_from_slice(regions);

    // Insertion sort by (base, len) — `n <= 256`, zero heap allocation.
    for i in 1..n {
        let key = sorted[i];
        let mut j = i;
        while j > 0
            && (sorted[j - 1].base.as_u64() > key.base.as_u64()
                || (sorted[j - 1].base.as_u64() == key.base.as_u64()
                    && sorted[j - 1].len > key.len))
        {
            sorted[j] = sorted[j - 1];
            j -= 1;
        }
        sorted[j] = key;
    }

    let mut summary = MemoryMapSummary {
        region_count: n,
        ..Default::default()
    };

    let mut prev_end: Option<u64> = None;

    for r in &sorted[..n] {
        let start = r.base.as_u64();
        let end = start
            .checked_add(r.len)
            .ok_or(MemoryMapError::AddressOverflow)?;

        if r.len == 0 {
            summary.zero_len_count += 1;
            continue;
        }

        match r.kind {
            MemoryKind::Usable => summary.usable_bytes += r.len,
            MemoryKind::Reserved => summary.reserved_bytes += r.len,
            MemoryKind::AcpiReclaimable => summary.acpi_reclaimable_bytes += r.len,
            MemoryKind::AcpiNvs => summary.acpi_nvs_bytes += r.len,
            MemoryKind::BadMemory => summary.bad_memory_bytes += r.len,
            MemoryKind::BootloaderReclaimable => summary.bootloader_reclaimable_bytes += r.len,
            MemoryKind::KernelAndModules => summary.kernel_and_modules_bytes += r.len,
            MemoryKind::Framebuffer => summary.framebuffer_bytes += r.len,
        }

        if let Some(pe) = prev_end {
            if start < pe {
                summary.overlap_count += 1;
            } else if start > pe {
                summary.gap_count += 1;
            }
            if end > pe {
                prev_end = Some(end);
            }
        } else {
            prev_end = Some(end);
        }
    }

    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reg(base: u64, len: u64, kind: MemoryKind) -> MemoryRegion {
        MemoryRegion {
            base: PhysAddr::new(base),
            len,
            kind,
        }
    }

    #[test]
    fn contiguous_unsorted_map_sums_cleanly() {
        let regions = [
            reg(0x10_0000, 0x20_0000, MemoryKind::Usable),
            reg(0x00_0000, 0x10_0000, MemoryKind::Reserved),
            reg(0x30_0000, 0x01_0000, MemoryKind::BootloaderReclaimable),
        ];
        let s = analyze_memory_map(&regions).expect("valid map");
        assert_eq!(s.region_count, 3);
        assert_eq!(s.usable_bytes, 0x20_0000);
        assert_eq!(s.reserved_bytes, 0x10_0000);
        assert_eq!(s.bootloader_reclaimable_bytes, 0x01_0000);
        assert_eq!(s.overlap_count, 0);
        assert_eq!(s.gap_count, 0);
        assert_eq!(s.total_bytes(), 0x31_0000);
    }

    #[test]
    fn detects_overlaps_gaps_zero_len_and_overflow() {
        assert_eq!(analyze_memory_map(&[]), Err(MemoryMapError::Empty));

        let bad_overflow = [reg(u64::MAX - 10, 20, MemoryKind::Reserved)];
        assert_eq!(
            analyze_memory_map(&bad_overflow),
            Err(MemoryMapError::AddressOverflow)
        );

        let tricky = [
            reg(0x0000, 0x2000, MemoryKind::Usable),
            reg(0x1000, 0x2000, MemoryKind::Reserved), // overlaps 0x1000..0x2000
            reg(0x5000, 0x1000, MemoryKind::Usable),   // gap 0x3000..0x5000
            reg(0x6000, 0, MemoryKind::Reserved),      // zero-length
        ];
        let s = analyze_memory_map(&tricky).expect("analyzes defensively");
        assert_eq!(s.overlap_count, 1);
        assert_eq!(s.gap_count, 1);
        assert_eq!(s.zero_len_count, 1);
    }
}
