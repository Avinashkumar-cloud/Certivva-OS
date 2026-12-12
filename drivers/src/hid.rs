//! USB HID boot-protocol mouse/keyboard report parsers (`I3`).

/// Parsed USB HID boot-protocol mouse report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HidMouseReport {
    pub left_button: bool,
    pub right_button: bool,
    pub dx: i8,
    pub dy: i8,
}

impl HidMouseReport {
    /// Parses a standard 3-byte (or 4-byte) USB HID boot mouse report.
    pub const fn parse(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 3 {
            return None;
        }
        Some(Self {
            left_button: (bytes[0] & 0x01) != 0,
            right_button: (bytes[0] & 0x02) != 0,
            dx: bytes[1] as i8,
            dy: bytes[2] as i8,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hid_mouse_report_extracts_delta_and_button() {
        let rep = HidMouseReport::parse(&[0x01, 0x0A, 0xF6]).unwrap();
        assert!(rep.left_button);
        assert!(!rep.right_button);
        assert_eq!(rep.dx, 10);
        assert_eq!(rep.dy, -10);
    }
}
