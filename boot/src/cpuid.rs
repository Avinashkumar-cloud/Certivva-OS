//! Pure, host-testable x86_64 CPUID leaf decoder (`Intel SDM Vol. 2A, CPUID`).

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CpuidLeaf {
    pub eax: u32,
    pub ebx: u32,
    pub ecx: u32,
    pub edx: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CpuFeatures {
    pub sse2: bool,
    pub xsave: bool,
    pub nx: bool,
    pub pat: bool,
    pub gib_pages: bool,
    pub rdrand: bool,
    pub rdseed: bool,
    pub invariant_tsc: bool,
    pub x2apic: bool,
    pub smep: bool,
    pub smap: bool,
    pub umip: bool,
    pub fsgsbase: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuInfo {
    pub max_basic: u32,
    pub max_ext: u32,
    pub vendor: [u8; 12],
    pub brand: [u8; 48],
    pub brand_len: usize,
    pub family: u16,
    pub model: u8,
    pub stepping: u8,
    pub features: CpuFeatures,
}

impl CpuInfo {
    pub fn vendor_str(&self) -> &str {
        core::str::from_utf8(&self.vendor).unwrap_or("Unknown")
    }

    pub fn brand_str(&self) -> &str {
        core::str::from_utf8(&self.brand[..self.brand_len]).unwrap_or("Unknown")
    }
}

/// Decodes vendor string from CPUID leaf `0x0000_0000` (`EBX`, `EDX`, `ECX`).
pub fn decode_vendor(leaf0: CpuidLeaf) -> [u8; 12] {
    let mut v = [0u8; 12];
    v[0..4].copy_from_slice(&leaf0.ebx.to_le_bytes());
    v[4..8].copy_from_slice(&leaf0.edx.to_le_bytes());
    v[8..12].copy_from_slice(&leaf0.ecx.to_le_bytes());
    v
}

/// Decodes `(family, model, stepping)` from CPUID leaf `0x0000_0001` `EAX`
/// per Intel SDM Vol. 2A `CPUID` specification.
pub const fn decode_family_model_stepping(eax: u32) -> (u16, u8, u8) {
    let stepping = (eax & 0xF) as u8;
    let base_model = ((eax >> 4) & 0xF) as u8;
    let base_family = ((eax >> 8) & 0xF) as u16;
    let ext_model = ((eax >> 16) & 0xF) as u8;
    let ext_family = ((eax >> 20) & 0xFF) as u16;

    let family = if base_family == 0xF {
        base_family + ext_family
    } else {
        base_family
    };

    let model = if base_family == 0x6 || base_family == 0xF {
        (ext_model << 4) | base_model
    } else {
        base_model
    };

    (family, model, stepping)
}

/// Decodes brand string from CPUID leaves `0x8000_0002..=0x8000_0004`, trimmed of NULs/spaces.
pub fn decode_brand(leaves: [CpuidLeaf; 3]) -> ([u8; 48], usize) {
    let mut raw = [0u8; 48];
    for (i, leaf) in leaves.iter().enumerate() {
        let base = i * 16;
        raw[base..base + 4].copy_from_slice(&leaf.eax.to_le_bytes());
        raw[base + 4..base + 8].copy_from_slice(&leaf.ebx.to_le_bytes());
        raw[base + 8..base + 12].copy_from_slice(&leaf.ecx.to_le_bytes());
        raw[base + 12..base + 16].copy_from_slice(&leaf.edx.to_le_bytes());
    }
    let mut end = raw.iter().position(|&b| b == 0).unwrap_or(48);
    while end > 0 && raw[end - 1] == b' ' {
        end -= 1;
    }
    let start = raw[..end].iter().position(|&b| b != b' ').unwrap_or(end);
    let len = end - start;
    let mut trimmed = [0u8; 48];
    trimmed[..len].copy_from_slice(&raw[start..end]);
    (trimmed, len)
}

/// Decodes all `CpuInfo` fields from pre-queried CPUID leaves.
pub fn decode_cpu_info(
    leaf0: CpuidLeaf,
    leaf1: Option<CpuidLeaf>,
    leaf7: Option<CpuidLeaf>,
    ext0: CpuidLeaf,
    ext1: Option<CpuidLeaf>,
    brand_leaves: Option<[CpuidLeaf; 3]>,
    ext7: Option<CpuidLeaf>,
) -> CpuInfo {
    let max_basic = leaf0.eax;
    let max_ext = ext0.eax;
    let vendor = decode_vendor(leaf0);

    let (family, model, stepping) = leaf1
        .map(|l| decode_family_model_stepping(l.eax))
        .unwrap_or((0, 0, 0));

    let (brand, brand_len) = brand_leaves.map(decode_brand).unwrap_or(([0u8; 48], 0));

    let l1 = leaf1.unwrap_or_default();
    let l7 = leaf7.unwrap_or_default();
    let e1 = ext1.unwrap_or_default();
    let e7 = ext7.unwrap_or_default();

    let features = CpuFeatures {
        sse2: (l1.edx & (1 << 26)) != 0,
        xsave: (l1.ecx & (1 << 26)) != 0,
        nx: (e1.edx & (1 << 20)) != 0,
        pat: (l1.edx & (1 << 16)) != 0,
        gib_pages: (e1.edx & (1 << 26)) != 0,
        rdrand: (l1.ecx & (1 << 30)) != 0,
        rdseed: (l7.ebx & (1 << 18)) != 0,
        invariant_tsc: (e7.edx & (1 << 8)) != 0,
        x2apic: (l1.ecx & (1 << 21)) != 0,
        smep: (l7.ebx & (1 << 7)) != 0,
        smap: (l7.ebx & (1 << 20)) != 0,
        umip: (l7.ecx & (1 << 2)) != 0,
        fsgsbase: (l7.ebx & (1 << 0)) != 0,
    };

    CpuInfo {
        max_basic,
        max_ext,
        vendor,
        brand,
        brand_len,
        family,
        model,
        stepping,
        features,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendor_and_family_model_decoding() {
        // "GenuineIntel" -> EBX='Genu', EDX='ineI', ECX='ntel'
        let leaf0 = CpuidLeaf {
            eax: 0x16,
            ebx: u32::from_le_bytes(*b"Genu"),
            edx: u32::from_le_bytes(*b"ineI"),
            ecx: u32::from_le_bytes(*b"ntel"),
        };
        assert_eq!(&decode_vendor(leaf0), b"GenuineIntel");

        // Family 6, Model 0x8E (ext=8, base=E), Stepping 9
        let eax = 9 | (0xE << 4) | (6 << 8) | (0x8 << 16);
        assert_eq!(decode_family_model_stepping(eax), (6, 0x8E, 9));
    }

    #[test]
    fn features_and_missing_leaves() {
        let leaf0 = CpuidLeaf {
            eax: 7,
            ebx: u32::from_le_bytes(*b"Auth"),
            edx: u32::from_le_bytes(*b"enti"),
            ecx: u32::from_le_bytes(*b"cAMD"),
        };
        let leaf1 = CpuidLeaf {
            eax: 0x00A2_0F10,
            ebx: 0,
            ecx: (1 << 21) | (1 << 26) | (1 << 30), // x2APIC, XSAVE, RDRAND
            edx: (1 << 16) | (1 << 26),             // PAT, SSE2
        };
        let leaf7 = CpuidLeaf {
            eax: 0,
            ebx: (1 << 0) | (1 << 7) | (1 << 18) | (1 << 20), // FSGSBASE, SMEP, RDSEED, SMAP
            ecx: 1 << 2,                                      // UMIP
            edx: 0,
        };
        let ext1 = CpuidLeaf {
            eax: 0,
            ebx: 0,
            ecx: 0,
            edx: (1 << 20) | (1 << 26), // NX, 1GiB pages
        };
        let ext7 = CpuidLeaf {
            eax: 0,
            ebx: 0,
            ecx: 0,
            edx: 1 << 8, // invariant TSC
        };

        let info = decode_cpu_info(
            leaf0,
            Some(leaf1),
            Some(leaf7),
            CpuidLeaf {
                eax: 0x8000_0008,
                ..Default::default()
            },
            Some(ext1),
            None,
            Some(ext7),
        );
        assert_eq!(info.vendor_str(), "AuthenticAMD");
        assert!(info.features.sse2);
        assert!(info.features.nx);
        assert!(info.features.smep);
        assert!(info.features.smap);
        assert!(info.features.umip);
        assert!(info.features.invariant_tsc);
        assert_eq!(info.brand_len, 0);

        // Negative: all optional leaves absent -> all feature flags false, no panic.
        let bare = decode_cpu_info(
            CpuidLeaf::default(),
            None,
            None,
            CpuidLeaf::default(),
            None,
            None,
            None,
        );
        assert!(!bare.features.nx);
        assert!(!bare.features.smep);
        assert!(!bare.features.smap);
    }
}
