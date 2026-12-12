//! Pure, host-testable static ACPI table parser (`ACPI Spec 6.x`).

use crate::PhysAddr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcpiError {
    BadSignature,
    BadChecksum,
    Truncated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RsdpInfo {
    pub revision: u8,
    pub rsdt_addr: PhysAddr,
    pub xsdt_addr: Option<PhysAddr>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AcpiSummary {
    pub revision: u8,
    pub table_count: usize,
    pub madt: Option<PhysAddr>,
    pub fadt: Option<PhysAddr>,
    pub hpet: Option<PhysAddr>,
    pub mcfg: Option<PhysAddr>,
}

/// Returns `true` if the 8-bit wrapping sum of `bytes` is `0`.
pub fn acpi_checksum_valid(bytes: &[u8]) -> bool {
    bytes.iter().fold(0u8, |acc, &b| acc.wrapping_add(b)) == 0
}

/// Validates and parses an ACPI RSDP structure (v1 = 20 bytes, v2+ = 36 bytes).
pub fn parse_rsdp(bytes: &[u8]) -> Result<RsdpInfo, AcpiError> {
    if bytes.len() < 20 {
        return Err(AcpiError::Truncated);
    }
    if &bytes[0..8] != b"RSD PTR " {
        return Err(AcpiError::BadSignature);
    }
    if !acpi_checksum_valid(&bytes[0..20]) {
        return Err(AcpiError::BadChecksum);
    }
    let revision = bytes[15];
    let rsdt_addr =
        PhysAddr::new(u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]) as u64);

    let xsdt_addr = if revision >= 2 {
        if bytes.len() < 36 {
            return Err(AcpiError::Truncated);
        }
        if !acpi_checksum_valid(&bytes[0..36]) {
            return Err(AcpiError::BadChecksum);
        }
        let xsdt = u64::from_le_bytes([
            bytes[24], bytes[25], bytes[26], bytes[27], bytes[28], bytes[29], bytes[30], bytes[31],
        ]);
        Some(PhysAddr::new(xsdt))
    } else {
        None
    };

    Ok(RsdpInfo {
        revision,
        rsdt_addr,
        xsdt_addr,
    })
}

/// Standard ACPI System Description Table Header (36 bytes).
#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct SdtHeader {
    pub signature: [u8; 4],
    pub length: u32,
    pub revision: u8,
    pub checksum: u8,
    pub oem_id: [u8; 6],
    pub oem_table_id: [u8; 8],
    pub oem_revision: u32,
    pub creator_id: u32,
    pub creator_revision: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fix_checksum(buf: &mut [u8], cksum_idx: usize) {
        buf[cksum_idx] = 0;
        let sum = buf.iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
        buf[cksum_idx] = 0u8.wrapping_sub(sum);
    }

    #[test]
    fn valid_v2_rsdp_parses_xsdt() {
        let mut rsdp = [0u8; 36];
        rsdp[0..8].copy_from_slice(b"RSD PTR ");
        rsdp[15] = 2; // ACPI 2.0+
        rsdp[16..20].copy_from_slice(&0x1234_5000u32.to_le_bytes());
        rsdp[20..24].copy_from_slice(&36u32.to_le_bytes());
        rsdp[24..32].copy_from_slice(&0x0000_0000_DEAD_BEEFu64.to_le_bytes());
        fix_checksum(&mut rsdp[0..20], 8);
        fix_checksum(&mut rsdp[0..36], 32);

        let info = parse_rsdp(&rsdp).expect("valid v2 RSDP");
        assert_eq!(info.revision, 2);
        assert_eq!(info.rsdt_addr, PhysAddr::new(0x1234_5000));
        assert_eq!(info.xsdt_addr, Some(PhysAddr::new(0xDEAD_BEEF)));
    }

    #[test]
    fn invalid_rsdp_fails_deterministically() {
        assert_eq!(parse_rsdp(&[0u8; 10]), Err(AcpiError::Truncated));

        let mut bad_sig = [0u8; 20];
        bad_sig[0..8].copy_from_slice(b"BAD PTR ");
        assert_eq!(parse_rsdp(&bad_sig), Err(AcpiError::BadSignature));

        let mut bad_cksum = [0u8; 20];
        bad_cksum[0..8].copy_from_slice(b"RSD PTR ");
        bad_cksum[8] = 1; // corrupt checksum
        assert_eq!(parse_rsdp(&bad_cksum), Err(AcpiError::BadChecksum));
    }
}
