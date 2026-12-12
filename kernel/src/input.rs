//! Early-boot PS/2 keyboard polling and pointer-to-workspace manipulation (`D2`).

use core::arch::asm;

use certivva_intent::spatial::SpatialWorkspace;

const PS2_DATA_PORT: u16 = 0x60;
const PS2_STATUS_PORT: u16 = 0x64;

#[inline]
unsafe fn inb(port: u16) -> u8 {
    let val: u8;
    // SAFETY: Caller guarantees port I/O is valid in Ring 0.
    unsafe {
        asm!(
            "in al, dx",
            out("al") val,
            in("dx") port,
            options(nomem, nostack, preserves_flags)
        );
    }
    val
}

/// Polls the PS/2 data port non-blockingly, returning `Some(scancode)` if available.
pub fn poll_scancode() -> Option<u8> {
    // SAFETY: Reading PS/2 status/data ports in Ring 0.
    unsafe {
        let status = inb(PS2_STATUS_PORT);
        if (status & 1) != 0 {
            Some(inb(PS2_DATA_PORT))
        } else {
            None
        }
    }
}

/// Pointer delta and button state for direct manual workspace manipulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointerEvent {
    pub dx: i32,
    pub dy: i32,
    pub left_down: bool,
}

/// Applies a pointer event at `(px, py)` to `workspace` (focus on click, move on drag).
pub fn apply_pointer_event<const N: usize>(
    workspace: &mut SpatialWorkspace<N>,
    px: i32,
    py: i32,
    ev: PointerEvent,
) -> Option<u64> {
    if !ev.left_down {
        return None;
    }
    let id = workspace.focus_at(px, py)?;
    if ev.dx != 0 || ev.dy != 0 {
        let _ = workspace.move_surface(id, ev.dx, ev.dy);
    }
    Some(id)
}
