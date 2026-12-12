//! ACPI MADT (`APIC`) and MCFG (`MCFG`) table parsers (`I1`).

/// Parsed Local APIC and IOAPIC addresses from ACPI MADT.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MadtInfo {
    pub local_apic_addr: u32,
    pub ioapic_addr: Option<u32>,
}

/// Parses a minimal ACPI MADT byte slice (starting at the 36-byte SDT header).
pub fn parse_madt(bytes: &[u8]) -> Option<MadtInfo> {
    if bytes.len() < 44 || &bytes[0..4] != b"APIC" {
        return None;
    }
    let local_apic_addr = u32::from_le_bytes(bytes[36..40].try_into().ok()?);
    let mut ioapic_addr = None;
    let mut off = 44usize;
    while off + 2 <= bytes.len() {
        let entry_type = bytes[off];
        let entry_len = bytes[off + 1] as usize;
        if entry_len < 2 || off + entry_len > bytes.len() {
            break;
        }
        if entry_type == 1 && entry_len >= 12 {
            // IOAPIC entry: offset 4..8 is IOAPIC MMIO address
            ioapic_addr = Some(u32::from_le_bytes(bytes[off + 4..off + 8].try_into().ok()?));
        }
        off += entry_len;
    }
    Some(MadtInfo {
        local_apic_addr,
        ioapic_addr,
    })
}

/// Parses the first PCIe ECAM base address from an ACPI MCFG table.
pub fn parse_mcfg_ecam_base(bytes: &[u8]) -> Option<u64> {
    if bytes.len() < 60 || &bytes[0..4] != b"MCFG" {
        return None;
    }
    Some(u64::from_le_bytes(bytes[44..52].try_into().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn madt_and_mcfg_parse_valid_tables() {
        let mut madt = [0u8; 56];
        madt[0..4].copy_from_slice(b"APIC");
        madt[36..40].copy_from_slice(&0xFEE0_0000u32.to_le_bytes());
        madt[44] = 1; // IOAPIC
        madt[45] = 12;
        madt[48..52].copy_from_slice(&0xFEC0_0000u32.to_le_bytes());

        let info = parse_madt(&madt).unwrap();
        assert_eq!(info.local_apic_addr, 0xFEE0_0000);
        assert_eq!(info.ioapic_addr, Some(0xFEC0_0000));

        let mut mcfg = [0u8; 60];
        mcfg[0..4].copy_from_slice(b"MCFG");
        mcfg[44..52].copy_from_slice(&0xE000_0000u64.to_le_bytes());
        assert_eq!(parse_mcfg_ecam_base(&mcfg), Some(0xE000_0000));
    }
}
