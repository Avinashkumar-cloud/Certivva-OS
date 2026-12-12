//! Physical Memory Manager (PMM) with per-frame `FrameInfo` ownership tracking (`INV-MEM-3`).

use certivva_boot::{MemoryKind, MemoryRegion, PhysAddr};

pub const PAGE_SIZE: usize = 4096;
pub const MAX_ORDER: u8 = 10; // up to 4 MiB (1024 frames)
pub const MAX_MANAGED_FRAMES: usize = 131_072; // 512 MiB of 4 KiB frames

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Dma32,
    Normal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameState {
    Reserved,
    Free,
    Kernel,
    Object(u64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameInfo {
    pub state: FrameState,
    pub refcount: u32,
    pub order: u8,
}

impl FrameInfo {
    pub const fn reserved() -> Self {
        Self {
            state: FrameState::Reserved,
            refcount: 0,
            order: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PmmError {
    InvalidOrder,
    InvalidFrame,
    DoubleFree,
    OutOfMemory,
    IntegrityViolation,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PmmStats {
    pub total_frames: usize,
    pub free_frames: usize,
    pub allocated_frames: usize,
}

pub struct Pmm {
    frames: [FrameInfo; MAX_MANAGED_FRAMES],
    total_frames: usize,
    free_frames: usize,
}

impl Pmm {
    pub const fn new() -> Self {
        Self {
            frames: [FrameInfo::reserved(); MAX_MANAGED_FRAMES],
            total_frames: 0,
            free_frames: 0,
        }
    }

    /// Initializes the PMM from `BootInfo::memory_map` `Usable` regions.
    pub fn init_from_memmap(&mut self, regions: &[MemoryRegion]) {
        self.total_frames = 0;
        self.free_frames = 0;

        for r in regions {
            if r.kind != MemoryKind::Usable || r.len == 0 {
                continue;
            }
            let start_frame = r.base.as_u64().div_ceil(PAGE_SIZE as u64) as usize;
            let end_frame = (r.base.as_u64().saturating_add(r.len) / PAGE_SIZE as u64) as usize;
            let clamped_end = end_frame.min(MAX_MANAGED_FRAMES);
            for idx in start_frame..clamped_end {
                // Keep frame 0 (null physical page) reserved.
                if idx == 0 {
                    continue;
                }
                if self.frames[idx].state == FrameState::Reserved {
                    self.frames[idx] = FrameInfo {
                        state: FrameState::Free,
                        refcount: 0,
                        order: 0,
                    };
                    self.total_frames += 1;
                    self.free_frames += 1;
                }
            }
        }
    }

    /// Allocates `2^order` contiguous 4 KiB frames in `zone`.
    pub fn alloc_frames(&mut self, order: u8, zone: Zone) -> Result<PhysAddr, PmmError> {
        if order > MAX_ORDER {
            return Err(PmmError::InvalidOrder);
        }
        let count = 1usize << order;
        let max_frame = match zone {
            Zone::Dma32 => {
                MAX_MANAGED_FRAMES.min((4u64 * 1024 * 1024 * 1024 / PAGE_SIZE as u64) as usize)
            }
            Zone::Normal => MAX_MANAGED_FRAMES,
        };

        let mut idx = count; // aligned to `count`
        while idx + count <= max_frame {
            if self.frames[idx..idx + count]
                .iter()
                .all(|f| f.state == FrameState::Free)
            {
                for f in &mut self.frames[idx..idx + count] {
                    f.state = FrameState::Kernel;
                    f.refcount = 1;
                    f.order = order;
                }
                self.free_frames -= count;
                return Ok(PhysAddr::new((idx * PAGE_SIZE) as u64));
            }
            idx += count;
        }

        Err(PmmError::OutOfMemory)
    }

    /// Frees `2^order` contiguous frames starting at `base`, detecting double-free (`INV-MEM-3`).
    pub fn free_frames(&mut self, base: PhysAddr, order: u8) -> Result<(), PmmError> {
        if order > MAX_ORDER {
            return Err(PmmError::InvalidOrder);
        }
        let count = 1usize << order;
        if !base.is_aligned((count * PAGE_SIZE) as u64) {
            return Err(PmmError::InvalidFrame);
        }
        let idx = (base.as_u64() / PAGE_SIZE as u64) as usize;
        if idx == 0 || idx + count > MAX_MANAGED_FRAMES {
            return Err(PmmError::InvalidFrame);
        }

        for f in &self.frames[idx..idx + count] {
            match f.state {
                FrameState::Free => return Err(PmmError::DoubleFree),
                FrameState::Reserved => return Err(PmmError::InvalidFrame),
                FrameState::Kernel | FrameState::Object(_) => {
                    if f.refcount == 0 {
                        return Err(PmmError::IntegrityViolation);
                    }
                }
            }
        }

        for f in &mut self.frames[idx..idx + count] {
            f.state = FrameState::Free;
            f.refcount = 0;
            f.order = 0;
        }
        self.free_frames += count;
        Ok(())
    }

    pub fn stats(&self) -> PmmStats {
        PmmStats {
            total_frames: self.total_frames,
            free_frames: self.free_frames,
            allocated_frames: self.total_frames.saturating_sub(self.free_frames),
        }
    }

    /// Verifies `INV-MEM-3` frame ownership and accounting invariants.
    pub fn verify_integrity(&self) -> Result<(), PmmError> {
        let mut free = 0usize;
        let mut used = 0usize;
        for f in &self.frames {
            match f.state {
                FrameState::Reserved => {
                    if f.refcount != 0 {
                        return Err(PmmError::IntegrityViolation);
                    }
                }
                FrameState::Free => {
                    if f.refcount != 0 {
                        return Err(PmmError::IntegrityViolation);
                    }
                    free += 1;
                }
                FrameState::Kernel | FrameState::Object(_) => {
                    if f.refcount == 0 {
                        return Err(PmmError::IntegrityViolation);
                    }
                    used += 1;
                }
            }
        }
        if free != self.free_frames || free + used != self.total_frames {
            return Err(PmmError::IntegrityViolation);
        }
        Ok(())
    }
}

impl Default for Pmm {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alloc_free_and_double_free_detection() {
        static mut TEST_PMM_1: Pmm = Pmm::new();
        // SAFETY: Dedicated test-only static in `.bss` to avoid 2 MiB stack frame in debug mode.
        let pmm = unsafe { &mut *core::ptr::addr_of_mut!(TEST_PMM_1) };
        let regions = [MemoryRegion {
            base: PhysAddr::new(0x10_0000),
            len: 64 * PAGE_SIZE as u64,
            kind: MemoryKind::Usable,
        }];
        pmm.init_from_memmap(&regions);
        assert_eq!(pmm.stats().total_frames, 64);
        assert!(pmm.verify_integrity().is_ok());

        let f0 = pmm.alloc_frames(0, Zone::Dma32).expect("alloc 1 frame");
        let f2 = pmm.alloc_frames(2, Zone::Normal).expect("alloc 4 frames");
        assert_eq!(pmm.stats().allocated_frames, 5);
        assert!(pmm.verify_integrity().is_ok());

        pmm.free_frames(f0, 0).expect("free f0");
        // Negative: double-free must fail deterministically.
        assert_eq!(pmm.free_frames(f0, 0), Err(PmmError::DoubleFree));
        pmm.free_frames(f2, 2).expect("free f2");
        assert_eq!(pmm.stats().free_frames, 64);
        assert!(pmm.verify_integrity().is_ok());
    }

    #[test]
    fn invalid_args_and_exhaustion() {
        static mut TEST_PMM_2: Pmm = Pmm::new();
        // SAFETY: Dedicated test-only static in `.bss` to avoid 2 MiB stack frame in debug mode.
        let pmm = unsafe { &mut *core::ptr::addr_of_mut!(TEST_PMM_2) };
        assert_eq!(
            pmm.alloc_frames(0, Zone::Normal),
            Err(PmmError::OutOfMemory)
        );
        assert_eq!(
            pmm.alloc_frames(MAX_ORDER + 1, Zone::Normal),
            Err(PmmError::InvalidOrder)
        );
        assert_eq!(
            pmm.free_frames(PhysAddr::new(0x1001), 0),
            Err(PmmError::InvalidFrame)
        );
    }
}
