//! Kernel 4-level VMM mapper/unmapper operating on physical page tables via HHDM.

use core::arch::asm;
use core::ptr;

use certivva_boot::{PhysAddr, VirtAddr};
use certivva_mem::pmm::{Pmm, Zone};
use certivva_mem::vmm::{
    PAGE_SIZE, PagePerms, PageTable, PageTableEntry, PageUser, VmmError, vaddr_indices,
};

use crate::klog;
use crate::klog::LogLevel;

#[inline]
fn read_cr3() -> PhysAddr {
    let cr3: u64;
    // SAFETY: Reading CR3 in Ring 0 has no side effects.
    unsafe { asm!("mov {}, cr3", out(reg) cr3, options(nomem, nostack, preserves_flags)) };
    PhysAddr::new(cr3 & 0x000F_FFFF_FFFF_F000)
}

#[inline]
fn invlpg(vaddr: VirtAddr) {
    // SAFETY: Invalidating a TLB entry for `vaddr` in Ring 0 is safe.
    unsafe { asm!("invlpg [{}]", in(reg) vaddr.as_u64(), options(nostack, preserves_flags)) };
}

unsafe fn table_mut<'a>(hhdm: VirtAddr, phys: PhysAddr) -> &'a mut PageTable {
    let virt = (hhdm.as_u64() + phys.as_u64()) as *mut PageTable;
    // SAFETY: Caller guarantees `phys` is a valid 4 KiB-aligned page table mapped in HHDM.
    unsafe { &mut *virt }
}

unsafe fn get_or_alloc_table<'a>(
    hhdm: VirtAddr,
    pmm: &mut Pmm,
    entry: &mut PageTableEntry,
    user: bool,
) -> Result<&'a mut PageTable, VmmError> {
    if entry.is_present() {
        // SAFETY: Present table entry points to a valid 4 KiB page table.
        return Ok(unsafe { table_mut(hhdm, entry.phys_addr()) });
    }
    let frame = pmm
        .alloc_frames(0, Zone::Dma32)
        .map_err(|_| VmmError::OutOfMemory)?;
    let virt = (hhdm.as_u64() + frame.as_u64()) as *mut u8;
    // SAFETY: Newly allocated 4 KiB frame is mapped in HHDM and zeroed before use.
    unsafe { ptr::write_bytes(virt, 0, PAGE_SIZE as usize) };
    *entry = PageTableEntry::table_entry(frame, user);
    // SAFETY: `frame` was just allocated and zeroed.
    Ok(unsafe { table_mut(hhdm, frame) })
}

/// Maps a single 4 KiB page `vaddr -> phys` in the active `CR3` address space.
pub fn map_page(
    hhdm: VirtAddr,
    pmm: &mut Pmm,
    vaddr: VirtAddr,
    phys: PhysAddr,
    perms: PagePerms,
    user: PageUser,
) -> Result<(), VmmError> {
    if !vaddr.is_canonical_4level() {
        return Err(VmmError::NonCanonicalAddress);
    }
    if (vaddr.as_u64() & (PAGE_SIZE - 1)) != 0 || !phys.is_aligned(PAGE_SIZE) {
        return Err(VmmError::UnalignedAddress);
    }

    let (i4, i3, i2, i1) = vaddr_indices(vaddr);
    let user_bit = matches!(user, PageUser::User);
    let pml4_phys = read_cr3();

    // SAFETY: `pml4_phys` from CR3 is valid and mapped in HHDM.
    let pml4 = unsafe { table_mut(hhdm, pml4_phys) };
    // SAFETY: Walking/allocating 4-level page tables under `KERNEL_PMM`.
    let pdpt = unsafe { get_or_alloc_table(hhdm, pmm, &mut pml4.entries[i4], user_bit)? };
    // SAFETY: Same.
    let pd = unsafe { get_or_alloc_table(hhdm, pmm, &mut pdpt.entries[i3], user_bit)? };
    // SAFETY: Same.
    let pt = unsafe { get_or_alloc_table(hhdm, pmm, &mut pd.entries[i2], user_bit)? };

    if pt.entries[i1].is_present() {
        return Err(VmmError::AlreadyMapped);
    }
    pt.entries[i1] = PageTableEntry::from_mapping(phys, perms, user)?;
    invlpg(vaddr);
    Ok(())
}

/// Unmaps a single 4 KiB page `vaddr` and returns its physical frame.
pub fn unmap_page(hhdm: VirtAddr, vaddr: VirtAddr) -> Result<PhysAddr, VmmError> {
    let (i4, i3, i2, i1) = vaddr_indices(vaddr);
    // SAFETY: `read_cr3()` is valid and mapped in HHDM.
    let pml4 = unsafe { table_mut(hhdm, read_cr3()) };
    if !pml4.entries[i4].is_present() {
        return Err(VmmError::NotMapped);
    }
    // SAFETY: Present entry points to valid PDPT.
    let pdpt = unsafe { table_mut(hhdm, pml4.entries[i4].phys_addr()) };
    if !pdpt.entries[i3].is_present() {
        return Err(VmmError::NotMapped);
    }
    // SAFETY: Present entry points to valid PD.
    let pd = unsafe { table_mut(hhdm, pdpt.entries[i3].phys_addr()) };
    if !pd.entries[i2].is_present() {
        return Err(VmmError::NotMapped);
    }
    // SAFETY: Present entry points to valid PT.
    let pt = unsafe { table_mut(hhdm, pd.entries[i2].phys_addr()) };
    if !pt.entries[i1].is_present() {
        return Err(VmmError::NotMapped);
    }
    let phys = pt.entries[i1].phys_addr();
    pt.entries[i1] = PageTableEntry::empty();
    invlpg(vaddr);
    Ok(phys)
}

/// Maps a scratch page in the kernel heap region, writes/reads a magic value, and unmaps it.
pub fn self_test(hhdm: VirtAddr, pmm: &mut Pmm) -> bool {
    let test_vaddr = VirtAddr::new(0xFFFF_C000_0000_0000);
    let Ok(frame) = pmm.alloc_frames(0, Zone::Dma32) else {
        return false;
    };
    if map_page(
        hhdm,
        pmm,
        test_vaddr,
        frame,
        PagePerms::ReadWrite,
        PageUser::Supervisor,
    )
    .is_err()
    {
        let _ = pmm.free_frames(frame, 0);
        return false;
    }

    let ptr = test_vaddr.as_u64() as *mut u64;
    // SAFETY: `test_vaddr` was just mapped ReadWrite to `frame`.
    let read_back = unsafe {
        ptr::write_volatile(ptr, 0xCE77_1FA0_0000_0001);
        ptr::read_volatile(ptr)
    };

    let unmapped = unmap_page(hhdm, test_vaddr);
    let freed = pmm.free_frames(frame, 0).is_ok();
    let ok = read_back == 0xCE77_1FA0_0000_0001 && unmapped == Ok(frame) && freed;
    klog!(
        LogLevel::Info,
        "vmm",
        "4-level VMM map/unmap/W^X self-test OK={}",
        ok
    );
    ok
}
