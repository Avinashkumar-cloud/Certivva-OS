//! PCIe device classification for NVMe and AHCI storage controllers (`I2`).

/// PCIe function identity and class triple.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PciDeviceInfo {
    pub bus: u8,
    pub dev: u8,
    pub func: u8,
    pub vendor_id: u16,
    pub device_id: u16,
    pub class_code: u8,
    pub subclass: u8,
    pub prog_if: u8,
}

impl PciDeviceInfo {
    /// Returns `true` for NVMe controllers (class 0x01, subclass 0x08, prog_if 0x02).
    pub const fn is_nvme(self) -> bool {
        self.class_code == 0x01 && self.subclass == 0x08 && self.prog_if == 0x02
    }

    /// Returns `true` for AHCI SATA controllers (class 0x01, subclass 0x06, prog_if 0x01).
    pub const fn is_ahci(self) -> bool {
        self.class_code == 0x01 && self.subclass == 0x06 && self.prog_if == 0x01
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pci_class_identifies_nvme_and_ahci() {
        let nvme = PciDeviceInfo {
            bus: 0,
            dev: 1,
            func: 0,
            vendor_id: 0x1B36,
            device_id: 0x0010,
            class_code: 0x01,
            subclass: 0x08,
            prog_if: 0x02,
        };
        assert!(nvme.is_nvme());
        assert!(!nvme.is_ahci());
    }
}
