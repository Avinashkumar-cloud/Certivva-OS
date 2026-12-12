#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_op_in_unsafe_fn)]

//! Certivva OS bootloader-independent `BootInfo` contract (ADR-0006).
//!
//! Pure types and validation live here so they are testable on the host
//! with `cargo test` as well as linked into `certivva-kernel`.

pub mod acpi;
pub mod cpuid;
pub mod fb;
pub mod gdt;
pub mod idt;
pub mod limine;
pub mod memmap;

/// Physical memory address (4 KiB or byte-aligned, never raw `u64` in APIs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct PhysAddr(u64);

impl PhysAddr {
    /// Creates a `PhysAddr` from a raw physical address.
    #[inline]
    pub const fn new(addr: u64) -> Self {
        Self(addr)
    }

    /// Returns the underlying raw physical address.
    #[inline]
    pub const fn as_u64(self) -> u64 {
        self.0
    }

    /// Returns `true` if the address is aligned to `align` (must be a power of two).
    #[inline]
    pub const fn is_aligned(self, align: u64) -> bool {
        align.is_power_of_two() && (self.0 & (align - 1)) == 0
    }
}

/// Virtual memory address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct VirtAddr(u64);

impl VirtAddr {
    /// Creates a `VirtAddr` from a raw virtual address.
    #[inline]
    pub const fn new(addr: u64) -> Self {
        Self(addr)
    }

    /// Returns the underlying raw virtual address.
    #[inline]
    pub const fn as_u64(self) -> u64 {
        self.0
    }

    /// Returns `true` if the address is canonical on 4-level `x86_64` paging.
    #[inline]
    pub const fn is_canonical_4level(self) -> bool {
        let top = self.0 >> 47;
        top == 0 || top == 0x1_FFFF
    }
}

/// Classification of a physical memory region reported at boot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryKind {
    Usable,
    Reserved,
    AcpiReclaimable,
    AcpiNvs,
    BadMemory,
    BootloaderReclaimable,
    KernelAndModules,
    Framebuffer,
}

/// A single physical memory region descriptor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryRegion {
    pub base: PhysAddr,
    pub len: u64,
    pub kind: MemoryKind,
}

/// Linear framebuffer metadata (may be absent in headless mode).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FramebufferInfo {
    pub phys_addr: PhysAddr,
    pub virt_addr: VirtAddr,
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
    pub bpp: u16,
    pub red_mask_size: u8,
    pub red_mask_shift: u8,
    pub green_mask_size: u8,
    pub green_mask_shift: u8,
    pub blue_mask_size: u8,
    pub blue_mask_shift: u8,
}

/// System firmware type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirmwareType {
    Uefi,
    Unknown,
}

/// A boot module loaded alongside the kernel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BootModule {
    pub phys_addr: PhysAddr,
    pub size: u64,
    pub path: &'static str,
}

/// Bootloader-independent handoff structure passed to `kmain` (ADR-0006).
#[derive(Debug, Clone, Copy)]
pub struct BootInfo {
    pub build_id: &'static str,
    pub hhdm_offset: VirtAddr,
    pub kernel_phys_base: PhysAddr,
    pub kernel_virt_base: VirtAddr,
    pub memory_map: &'static [MemoryRegion],
    pub framebuffer: Option<FramebufferInfo>,
    pub acpi_rsdp: Option<PhysAddr>,
    pub firmware: FirmwareType,
    pub cmdline: Option<&'static str>,
    pub modules: &'static [BootModule],
}

/// Returns `true` if `sp` lies within `(bottom..=top]` and is 8/16-byte aligned as expected.
#[inline]
pub const fn is_stack_pointer_valid(sp: u64, bottom: u64, top: u64) -> bool {
    sp > bottom && sp <= top && (sp & 0x7) == 0
}

/// Returns `true` if the x86_64 RFLAGS Direction Flag (`DF`, bit 10) is clear.
#[inline]
pub const fn is_rflags_df_clear(rflags: u64) -> bool {
    (rflags & (1 << 10)) == 0
}

/// Walks a frame-pointer (`RBP`) chain within `[stack_bottom .. stack_top)` safely,
/// invoking `on_frame(depth, return_rip)` for each valid frame up to `max_frames`.
///
/// Stops on misaligned, out-of-bounds, non-increasing, or null pointers.
pub fn walk_frame_chain<F, E>(
    initial_rbp: u64,
    stack_bottom: u64,
    stack_top: u64,
    max_frames: usize,
    mut read_u64: F,
    mut on_frame: E,
) where
    F: FnMut(u64) -> Option<u64>,
    E: FnMut(usize, u64),
{
    let mut rbp = initial_rbp;
    for depth in 0..max_frames {
        if (rbp & 0x7) != 0 || rbp < stack_bottom || rbp.saturating_add(16) > stack_top {
            break;
        }
        let Some(next_rbp) = read_u64(rbp) else {
            break;
        };
        let Some(ret_rip) = read_u64(rbp + 8) else {
            break;
        };
        if ret_rip == 0 {
            break;
        }
        on_frame(depth, ret_rip);
        // Prevent cycles / corrupted backward frames.
        if next_rbp <= rbp {
            break;
        }
        rbp = next_rbp;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phys_addr_alignment_checks() {
        assert!(PhysAddr::new(0x1000).is_aligned(4096));
        assert!(!PhysAddr::new(0x1004).is_aligned(4096));
        assert!(!PhysAddr::new(0x1000).is_aligned(3));
    }

    #[test]
    fn virt_addr_canonical_4level_checks() {
        assert!(VirtAddr::new(0x0000_7FFF_FFFF_F000).is_canonical_4level());
        assert!(VirtAddr::new(0xFFFF_8000_0000_0000).is_canonical_4level());
        assert!(VirtAddr::new(0xFFFF_FFFF_8000_0000).is_canonical_4level());
        assert!(!VirtAddr::new(0x0001_0000_0000_0000).is_canonical_4level());
    }

    #[test]
    fn stack_pointer_and_rflags_checks() {
        assert!(is_stack_pointer_valid(0x2000, 0x1000, 0x3000));
        assert!(!is_stack_pointer_valid(0x1000, 0x1000, 0x3000)); // at bottom (overflowed)
        assert!(!is_stack_pointer_valid(0x3008, 0x1000, 0x3000)); // above top
        assert!(!is_stack_pointer_valid(0x2003, 0x1000, 0x3000)); // misaligned
        assert!(is_rflags_df_clear(0x0202));
        assert!(!is_rflags_df_clear(0x0602)); // bit 10 set
    }

    #[test]
    fn frame_pointer_walker_valid_and_corrupted_chains() {
        // Synthetic stack [0x1000 .. 0x1100), 32 u64 words.
        let mut stack = [0u64; 32];
        let base = 0x1000u64;
        // Frame 0 at idx 2 (0x1010) -> next_rbp = 0x1030 (idx 6), ret = 0xFFFF_8000_0001
        stack[2] = base + 6 * 8;
        stack[3] = 0xFFFF_8000_0001;
        // Frame 1 at idx 6 (0x1030) -> next_rbp = 0 (end), ret = 0xFFFF_8000_0002
        stack[6] = 0;
        stack[7] = 0xFFFF_8000_0002;

        let mut rips = [0u64; 4];
        let mut count = 0usize;
        walk_frame_chain(
            base + 2 * 8,
            base,
            base + 32 * 8,
            8,
            |addr| {
                let idx = ((addr - base) / 8) as usize;
                stack.get(idx).copied()
            },
            |depth, rip| {
                rips[depth] = rip;
                count += 1;
            },
        );
        assert_eq!(count, 2);
        assert_eq!(rips[0], 0xFFFF_8000_0001);
        assert_eq!(rips[1], 0xFFFF_8000_0002);

        // Negative: cycle (next_rbp == rbp) must terminate after 1 frame, not loop forever.
        stack[2] = base + 2 * 8;
        let mut cycle_count = 0usize;
        walk_frame_chain(
            base + 2 * 8,
            base,
            base + 32 * 8,
            8,
            |addr| stack.get(((addr - base) / 8) as usize).copied(),
            |_, _| cycle_count += 1,
        );
        assert_eq!(cycle_count, 1);

        // Negative: misaligned rbp yields 0 frames.
        let mut bad_count = 0usize;
        walk_frame_chain(
            base + 3,
            base,
            base + 32 * 8,
            8,
            |_| Some(0),
            |_, _| bad_count += 1,
        );
        assert_eq!(bad_count, 0);
    }
}
