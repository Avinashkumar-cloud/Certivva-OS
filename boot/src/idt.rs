//! Pure, host-testable 64-bit IDT gate descriptor structures (`Intel SDM Vol. 3A, Ch. 6`).

/// 64-bit Interrupt/Trap Gate Descriptor (16 bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdtEntry {
    pub offset_low: u16,
    pub selector: u16,
    pub ist: u8,
    pub type_attr: u8,
    pub offset_mid: u16,
    pub offset_high: u32,
    pub zero: u32,
}

impl IdtEntry {
    pub const fn missing() -> Self {
        Self {
            offset_low: 0,
            selector: 0,
            ist: 0,
            type_attr: 0,
            offset_mid: 0,
            offset_high: 0,
            zero: 0,
        }
    }

    /// Encodes a 64-bit Interrupt Gate (`type = 0xE`, `P = 1`).
    pub const fn interrupt_gate(handler_addr: u64, selector: u16, ist: u8, dpl: u8) -> Self {
        let type_attr = 0x80 | ((dpl & 0x3) << 5) | 0x0E;
        Self {
            offset_low: (handler_addr & 0xFFFF) as u16,
            selector,
            ist: ist & 0x7,
            type_attr,
            offset_mid: ((handler_addr >> 16) & 0xFFFF) as u16,
            offset_high: ((handler_addr >> 32) & 0xFFFF_FFFF) as u32,
            zero: 0,
        }
    }

    /// Reconstructs the 64-bit handler address from the descriptor fields.
    pub const fn handler_addr(&self) -> u64 {
        (self.offset_low as u64)
            | ((self.offset_mid as u64) << 16)
            | ((self.offset_high as u64) << 32)
    }
}

/// Returns `true` if x86_64 hardware pushes an error code for exception `vector`.
pub const fn exception_has_error_code(vector: u8) -> bool {
    matches!(vector, 8 | 10 | 11 | 12 | 13 | 14 | 17 | 21 | 29 | 30)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idt_entry_size_and_roundtrip() {
        assert_eq!(core::mem::size_of::<IdtEntry>(), 16);
        let addr = 0xFFFF_FFFF_8001_ABCDu64;
        let entry = IdtEntry::interrupt_gate(addr, 0x08, 1, 0);
        assert_eq!(entry.handler_addr(), addr);
        assert_eq!(entry.selector, 0x08);
        assert_eq!(entry.ist, 1);
        assert_eq!(entry.type_attr, 0x8E);
    }

    #[test]
    fn exception_error_code_classification() {
        assert!(exception_has_error_code(8)); // #DF
        assert!(exception_has_error_code(13)); // #GP
        assert!(exception_has_error_code(14)); // #PF
        assert!(!exception_has_error_code(0)); // #DE
        assert!(!exception_has_error_code(3)); // #BP
        assert!(!exception_has_error_code(255));
    }
}
