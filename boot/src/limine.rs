//! Limine Boot Protocol (`PROTOCOL.md` base revision 3) request/response ABI
//! and translation into Certivva-owned `BootInfo` (`ADR-0006`).
//!
//! References:
//! - Limine PROTOCOL.md: `LIMINE_COMMON_MAGIC = [0xc7b1dd30df4c8b88, 0x0a82e883a194f07b]`

use core::ptr;

use crate::{
    BootInfo, BootModule, FirmwareType, FramebufferInfo, MemoryKind, MemoryRegion, PhysAddr,
    VirtAddr,
};

pub const LIMINE_COMMON_MAGIC_0: u64 = 0xc7b1_dd30_df4c_8b88;
pub const LIMINE_COMMON_MAGIC_1: u64 = 0x0a82_e883_a194_f07b;

pub const LIMINE_BASE_REVISION_MAGIC_0: u64 = 0xf956_2b2d_5c95_a6c8;
pub const LIMINE_BASE_REVISION_MAGIC_1: u64 = 0x6a7b_3849_4453_6bdc;

pub const LIMINE_REQUESTS_START_MARKER: [u64; 4] = [
    0xf6b8_f4b3_9de7_d1ae,
    0xfab9_1a69_40fc_b9cf,
    0x785c_6ed0_15d3_e316,
    0x181e_920a_7852_b9d9,
];

pub const LIMINE_REQUESTS_END_MARKER: [u64; 2] = [0xadc0_e053_1bb1_0d03, 0x9572_709f_3176_4c62];

/// Limine Base Revision tag (`[magic0, magic1, revision]`).
#[repr(C)]
pub struct LimineBaseRevision(pub [u64; 3]);

impl LimineBaseRevision {
    pub const fn new(revision: u64) -> Self {
        Self([
            LIMINE_BASE_REVISION_MAGIC_0,
            LIMINE_BASE_REVISION_MAGIC_1,
            revision,
        ])
    }

    /// Limine zeroes the third qword if the requested base revision is supported.
    pub fn is_supported(&self) -> bool {
        // SAFETY: Reading volatile field populated by Limine before kernel entry.
        unsafe { ptr::read_volatile(&self.0[2]) == 0 }
    }
}

#[repr(C)]
pub struct LimineHhdmRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *const LimineHhdmResponse,
}

// SAFETY: Static request mutated only by bootloader prior to kernel entry.
unsafe impl Sync for LimineHhdmRequest {}

impl LimineHhdmRequest {
    pub const fn new() -> Self {
        Self {
            id: [
                LIMINE_COMMON_MAGIC_0,
                LIMINE_COMMON_MAGIC_1,
                0x48dc_f1cb_8ad2_b852,
                0x6398_4e95_9a98_244b,
            ],
            revision: 0,
            response: ptr::null(),
        }
    }
}

impl Default for LimineHhdmRequest {
    fn default() -> Self {
        Self::new()
    }
}

#[repr(C)]
pub struct LimineHhdmResponse {
    pub revision: u64,
    pub offset: u64,
}

#[repr(C)]
pub struct LimineMemmapRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *const LimineMemmapResponse,
}

// SAFETY: Static request mutated only by bootloader prior to kernel entry.
unsafe impl Sync for LimineMemmapRequest {}

impl LimineMemmapRequest {
    pub const fn new() -> Self {
        Self {
            id: [
                LIMINE_COMMON_MAGIC_0,
                LIMINE_COMMON_MAGIC_1,
                0x67cf_3d9d_378a_806f,
                0xe304_acdf_c50c_3c62,
            ],
            revision: 0,
            response: ptr::null(),
        }
    }
}

impl Default for LimineMemmapRequest {
    fn default() -> Self {
        Self::new()
    }
}

#[repr(C)]
pub struct LimineMemmapEntry {
    pub base: u64,
    pub length: u64,
    pub kind: u64,
}

#[repr(C)]
pub struct LimineMemmapResponse {
    pub revision: u64,
    pub entry_count: u64,
    pub entries: *const *const LimineMemmapEntry,
}

#[repr(C)]
pub struct LimineFramebufferRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *const LimineFramebufferResponse,
}

// SAFETY: Static request mutated only by bootloader prior to kernel entry.
unsafe impl Sync for LimineFramebufferRequest {}

impl LimineFramebufferRequest {
    pub const fn new() -> Self {
        Self {
            id: [
                LIMINE_COMMON_MAGIC_0,
                LIMINE_COMMON_MAGIC_1,
                0x9d58_27dc_881d_dae7,
                0x94b6_5773_ed17_2623,
            ],
            revision: 0,
            response: ptr::null(),
        }
    }
}

impl Default for LimineFramebufferRequest {
    fn default() -> Self {
        Self::new()
    }
}

#[repr(C)]
pub struct LimineFramebuffer {
    pub address: *mut u8,
    pub width: u64,
    pub height: u64,
    pub pitch: u64,
    pub bpp: u16,
    pub memory_model: u8,
    pub red_mask_size: u8,
    pub red_mask_shift: u8,
    pub green_mask_size: u8,
    pub green_mask_shift: u8,
    pub blue_mask_size: u8,
    pub blue_mask_shift: u8,
    pub unused: [u8; 7],
    pub edid_size: u64,
    pub edid: *const u8,
}

#[repr(C)]
pub struct LimineFramebufferResponse {
    pub revision: u64,
    pub framebuffer_count: u64,
    pub framebuffers: *const *const LimineFramebuffer,
}

#[repr(C)]
pub struct LimineRsdpRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *const LimineRsdpResponse,
}

// SAFETY: Static request mutated only by bootloader prior to kernel entry.
unsafe impl Sync for LimineRsdpRequest {}

impl LimineRsdpRequest {
    pub const fn new() -> Self {
        Self {
            id: [
                LIMINE_COMMON_MAGIC_0,
                LIMINE_COMMON_MAGIC_1,
                0xc5e7_7b6b_397e_7b43,
                0x2763_7845_accd_cf3c,
            ],
            revision: 0,
            response: ptr::null(),
        }
    }
}

impl Default for LimineRsdpRequest {
    fn default() -> Self {
        Self::new()
    }
}

#[repr(C)]
pub struct LimineRsdpResponse {
    pub revision: u64,
    pub address: u64,
}

#[repr(C)]
pub struct LimineKernelAddressRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *const LimineKernelAddressResponse,
}

// SAFETY: Static request mutated only by bootloader prior to kernel entry.
unsafe impl Sync for LimineKernelAddressRequest {}

impl LimineKernelAddressRequest {
    pub const fn new() -> Self {
        Self {
            id: [
                LIMINE_COMMON_MAGIC_0,
                LIMINE_COMMON_MAGIC_1,
                0x71ba_7686_3cc5_5f63,
                0xb264_4a48_c516_a487,
            ],
            revision: 0,
            response: ptr::null(),
        }
    }
}

impl Default for LimineKernelAddressRequest {
    fn default() -> Self {
        Self::new()
    }
}

#[repr(C)]
pub struct LimineKernelAddressResponse {
    pub revision: u64,
    pub physical_base: u64,
    pub virtual_base: u64,
}

/// Converts a raw Limine memory map type integer into `MemoryKind`.
pub const fn map_memmap_kind(raw: u64) -> MemoryKind {
    match raw {
        0 => MemoryKind::Usable,
        1 => MemoryKind::Reserved,
        2 => MemoryKind::AcpiReclaimable,
        3 => MemoryKind::AcpiNvs,
        4 => MemoryKind::BadMemory,
        5 => MemoryKind::BootloaderReclaimable,
        6 => MemoryKind::KernelAndModules,
        7 => MemoryKind::Framebuffer,
        _ => MemoryKind::Reserved,
    }
}

/// Maximum memory map entries copied into static kernel-owned storage during early boot.
pub const MAX_MEMMAP_REGIONS: usize = 256;

/// Translates Limine responses into a static, bootloader-independent `BootInfo`.
///
/// # Safety
/// Must be called once during early boot before bootloader-reclaimable memory is freed,
/// with valid response pointers populated by Limine (or null).
pub unsafe fn translate_limine(
    build_id: &'static str,
    hhdm_resp: *const LimineHhdmResponse,
    memmap_resp: *const LimineMemmapResponse,
    fb_resp: *const LimineFramebufferResponse,
    rsdp_resp: *const LimineRsdpResponse,
    kaddr_resp: *const LimineKernelAddressResponse,
    region_buf: &'static mut [MemoryRegion; MAX_MEMMAP_REGIONS],
) -> BootInfo {
    let hhdm_offset = if hhdm_resp.is_null() {
        VirtAddr::new(0)
    } else {
        // SAFETY: Caller guarantees `hhdm_resp` is valid when non-null.
        VirtAddr::new(unsafe { (*hhdm_resp).offset })
    };

    let (kernel_phys_base, kernel_virt_base) = if kaddr_resp.is_null() {
        (PhysAddr::new(0), VirtAddr::new(0xFFFF_FFFF_8000_0000))
    } else {
        // SAFETY: Caller guarantees `kaddr_resp` is valid when non-null.
        let r = unsafe { &*kaddr_resp };
        (
            PhysAddr::new(r.physical_base),
            VirtAddr::new(r.virtual_base),
        )
    };

    let mut count = 0usize;
    if !memmap_resp.is_null() {
        // SAFETY: Caller guarantees `memmap_resp` and its `entries` array are valid.
        let resp = unsafe { &*memmap_resp };
        let n = (resp.entry_count as usize).min(MAX_MEMMAP_REGIONS);
        for i in 0..n {
            // SAFETY: `i < resp.entry_count` and `entries` points to `entry_count` pointers.
            let entry_ptr = unsafe { *resp.entries.add(i) };
            if !entry_ptr.is_null() {
                // SAFETY: `entry_ptr` points to a valid `LimineMemmapEntry`.
                let entry = unsafe { &*entry_ptr };
                region_buf[count] = MemoryRegion {
                    base: PhysAddr::new(entry.base),
                    len: entry.length,
                    kind: map_memmap_kind(entry.kind),
                };
                count += 1;
            }
        }
    }

    let framebuffer = if fb_resp.is_null() {
        None
    } else {
        // SAFETY: Caller guarantees `fb_resp` is valid when non-null.
        let resp = unsafe { &*fb_resp };
        if resp.framebuffer_count == 0 || resp.framebuffers.is_null() {
            None
        } else {
            // SAFETY: `framebuffer_count > 0` and `framebuffers[0]` is valid.
            let fb_ptr = unsafe { *resp.framebuffers };
            if fb_ptr.is_null() {
                None
            } else {
                // SAFETY: `fb_ptr` is non-null and valid.
                let fb = unsafe { &*fb_ptr };
                let virt = fb.address as u64;
                let phys = virt.saturating_sub(hhdm_offset.as_u64());
                Some(FramebufferInfo {
                    phys_addr: PhysAddr::new(phys),
                    virt_addr: VirtAddr::new(virt),
                    width: fb.width as u32,
                    height: fb.height as u32,
                    pitch: fb.pitch as u32,
                    bpp: fb.bpp,
                    red_mask_size: fb.red_mask_size,
                    red_mask_shift: fb.red_mask_shift,
                    green_mask_size: fb.green_mask_size,
                    green_mask_shift: fb.green_mask_shift,
                    blue_mask_size: fb.blue_mask_size,
                    blue_mask_shift: fb.blue_mask_shift,
                })
            }
        }
    };

    let acpi_rsdp = if rsdp_resp.is_null() {
        None
    } else {
        // SAFETY: Caller guarantees `rsdp_resp` is valid when non-null.
        let addr = unsafe { (*rsdp_resp).address };
        if addr == 0 {
            None
        } else {
            let phys = if addr >= hhdm_offset.as_u64() {
                addr - hhdm_offset.as_u64()
            } else {
                addr
            };
            Some(PhysAddr::new(phys))
        }
    };

    static EMPTY_MODULES: [BootModule; 0] = [];

    BootInfo {
        build_id,
        hhdm_offset,
        kernel_phys_base,
        kernel_virt_base,
        memory_map: &region_buf[..count],
        framebuffer,
        acpi_rsdp,
        firmware: FirmwareType::Uefi,
        cmdline: None,
        modules: &EMPTY_MODULES,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memmap_kind_mapping() {
        assert_eq!(map_memmap_kind(0), MemoryKind::Usable);
        assert_eq!(map_memmap_kind(5), MemoryKind::BootloaderReclaimable);
        assert_eq!(map_memmap_kind(6), MemoryKind::KernelAndModules);
        assert_eq!(map_memmap_kind(7), MemoryKind::Framebuffer);
        assert_eq!(map_memmap_kind(999), MemoryKind::Reserved);
    }

    #[test]
    fn translate_limine_handles_null_optional_responses() {
        static mut BUF: [MemoryRegion; MAX_MEMMAP_REGIONS] = [MemoryRegion {
            base: PhysAddr::new(0),
            len: 0,
            kind: MemoryKind::Reserved,
        }; MAX_MEMMAP_REGIONS];

        let hhdm = LimineHhdmResponse {
            revision: 0,
            offset: 0xFFFF_8000_0000_0000,
        };
        let entry = LimineMemmapEntry {
            base: 0x10_0000,
            length: 0x20_0000,
            kind: 0,
        };
        let entries = [&entry as *const LimineMemmapEntry];
        let memmap = LimineMemmapResponse {
            revision: 0,
            entry_count: 1,
            entries: entries.as_ptr(),
        };

        // SAFETY: Test-only static buffer and local stack responses.
        let info = unsafe {
            let buf_ptr = core::ptr::addr_of_mut!(BUF);
            translate_limine(
                "test-build",
                &hhdm,
                &memmap,
                ptr::null(),
                ptr::null(),
                ptr::null(),
                &mut *buf_ptr,
            )
        };

        assert_eq!(info.hhdm_offset, VirtAddr::new(0xFFFF_8000_0000_0000));
        assert_eq!(info.memory_map.len(), 1);
        assert_eq!(info.memory_map[0].base, PhysAddr::new(0x10_0000));
        assert_eq!(info.memory_map[0].kind, MemoryKind::Usable);
        assert!(info.framebuffer.is_none());
        assert!(info.acpi_rsdp.is_none());
    }
}
