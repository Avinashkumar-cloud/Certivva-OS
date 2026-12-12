//! Pure, host-testable 64-bit GDT and TSS descriptor structures (`Intel SDM Vol. 3A, Ch. 3 & 7`).

pub const KERNEL_CODE_SEL: u16 = 0x08;
pub const KERNEL_DATA_SEL: u16 = 0x10;
pub const USER_DATA_SEL: u16 = 0x18 | 3;
pub const USER_CODE_SEL: u16 = 0x20 | 3;
pub const TSS_SEL: u16 = 0x28;

/// 64-bit Task State Segment (`Intel SDM Vol. 3A, Figure 7-11`, 104 bytes).
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct TaskStateSegment {
    pub reserved1: u32,
    pub rsp: [u64; 3],
    pub reserved2: u64,
    pub ist: [u64; 7],
    pub reserved3: u64,
    pub reserved4: u16,
    pub iomap_base: u16,
}

impl TaskStateSegment {
    pub const fn new() -> Self {
        Self {
            reserved1: 0,
            rsp: [0; 3],
            reserved2: 0,
            ist: [0; 7],
            reserved3: 0,
            reserved4: 0,
            iomap_base: core::mem::size_of::<Self>() as u16,
        }
    }
}

impl Default for TaskStateSegment {
    fn default() -> Self {
        Self::new()
    }
}

/// 64-bit Kernel Code Segment descriptor (`L=1, D=0, DPL=0, P=1, C/R=1`).
pub const GDT_KERNEL_CODE: u64 = 0x00AF_9A00_0000_FFFF;
/// 64-bit Kernel Data Segment descriptor (`DPL=0, P=1, W=1`).
pub const GDT_KERNEL_DATA: u64 = 0x00CF_9200_0000_FFFF;
/// 64-bit User Data Segment descriptor (`DPL=3, P=1, W=1`).
pub const GDT_USER_DATA: u64 = 0x00CF_F200_0000_FFFF;
/// 64-bit User Code Segment descriptor (`L=1, D=0, DPL=3, P=1, C/R=1`).
pub const GDT_USER_CODE: u64 = 0x00AF_FA00_0000_FFFF;

/// Encodes a 16-byte 64-bit Available TSS descriptor (`type = 0x9`, `P = 1`).
pub const fn encode_tss_descriptor(base: u64, limit: u32) -> (u64, u64) {
    let lim = (limit & 0xF_FFFF) as u64;
    let low = (lim & 0xFFFF)
        | ((base & 0x00FF_FFFF) << 16)
        | (0x89u64 << 40) // Present=1, DPL=0, Type=0x9 (64-bit Available TSS)
        | (((lim >> 16) & 0xF) << 48)
        | (((base >> 24) & 0xFF) << 56);
    let high = base >> 32;
    (low, high)
}

#[repr(C, packed)]
pub struct DescriptorTablePointer {
    pub limit: u16,
    pub base: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tss_size_and_descriptor_encoding() {
        assert_eq!(core::mem::size_of::<TaskStateSegment>(), 104);
        let tss = TaskStateSegment::new();
        assert_eq!(tss.iomap_base, 104);

        let base = 0xFFFF_FFFF_8002_1234u64;
        let limit = 103u32;
        let (low, high) = encode_tss_descriptor(base, limit);

        assert_eq!(high, 0xFFFF_FFFF);
        assert_eq!(low & 0xFFFF, 103);
        assert_eq!((low >> 40) & 0xFF, 0x89);
        let decoded_base_low = ((low >> 16) & 0x00FF_FFFF) | (((low >> 56) & 0xFF) << 24);
        assert_eq!(decoded_base_low, base & 0xFFFF_FFFF);
    }

    #[test]
    fn segment_selectors_match_sysret_layout() {
        assert_eq!(KERNEL_CODE_SEL & 3, 0);
        assert_eq!(KERNEL_DATA_SEL & 3, 0);
        assert_eq!(USER_DATA_SEL & 3, 3);
        assert_eq!(USER_CODE_SEL & 3, 3);
        // SYSRET expects 64-bit user code at +8 bytes after user data.
        assert_eq!((USER_CODE_SEL & !3) - (USER_DATA_SEL & !3), 8);
    }
}
