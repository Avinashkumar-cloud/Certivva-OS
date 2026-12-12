//! Kernel heap (`#[global_allocator]`) backed by `certivva_mem::heap::HeapAllocator`.
//!
//! Uses an interrupt-safe spinlock (disables `IF` while held, restores prior
//! `IF` on drop) so allocations cannot deadlock with interrupt handlers.

use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};

use certivva_boot::VirtAddr;
use certivva_mem::heap::{HeapAllocator, HeapStats};
use certivva_mem::pmm::{Pmm, Zone};
use certivva_mem::vmm::{PagePerms, PageUser};

use crate::vmm;

/// Virtual base address of the kernel heap.
pub const HEAP_VIRT_START: usize = 0xFFFF_C000_0000_0000;
/// Number of 4 KiB pages initially mapped for the kernel heap (64 KiB).
pub const HEAP_PAGES: usize = 16;
/// Initial kernel heap size in bytes.
pub const HEAP_SIZE: usize = HEAP_PAGES * 4096;

/// Interrupt-safe spinlock guard for `HeapAllocator`.
pub struct LockedHeap {
    locked: AtomicBool,
    inner: UnsafeCell<HeapAllocator>,
}

// SAFETY: `LockedHeap` serializes all access to `inner` via `locked` with
// interrupts disabled while the lock is held.
unsafe impl Sync for LockedHeap {}

impl LockedHeap {
    /// Creates an empty, uninitialized `LockedHeap`.
    pub const fn empty() -> Self {
        Self {
            locked: AtomicBool::new(false),
            inner: UnsafeCell::new(HeapAllocator::empty()),
        }
    }

    /// Acquires the heap lock with interrupts disabled, returning a guard
    /// that restores `IF` on drop.
    fn lock(&self) -> HeapGuard<'_> {
        let rflags: u64;
        // SAFETY: Reading RFLAGS and clearing IF is valid in Ring 0.
        unsafe {
            core::arch::asm!(
                "pushfq",
                "pop {0}",
                "cli",
                out(reg) rflags,
                options(nomem, preserves_flags)
            );
        }
        let irq_was_enabled = (rflags & (1 << 9)) != 0;
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            core::hint::spin_loop();
        }
        HeapGuard {
            heap: self,
            irq_was_enabled,
        }
    }
}

struct HeapGuard<'a> {
    heap: &'a LockedHeap,
    irq_was_enabled: bool,
}

impl Drop for HeapGuard<'_> {
    fn drop(&mut self) {
        self.heap.locked.store(false, Ordering::Release);
        if self.irq_was_enabled {
            // SAFETY: Restoring IF to its prior enabled state in Ring 0.
            unsafe {
                core::arch::asm!("sti", options(nomem, nostack, preserves_flags));
            }
        }
    }
}

// SAFETY: `LockedHeap::lock` provides exclusive access with interrupts disabled.
unsafe impl GlobalAlloc for LockedHeap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let guard = self.lock();
        // SAFETY: Lock is held exclusively.
        let inner = unsafe { &mut *guard.heap.inner.get() };
        inner.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let guard = self.lock();
        // SAFETY: Lock is held exclusively; caller upholds `GlobalAlloc::dealloc` contract.
        let inner = unsafe { &mut *guard.heap.inner.get() };
        unsafe { inner.dealloc(ptr, layout) };
    }
}

#[global_allocator]
static GLOBAL_HEAP: LockedHeap = LockedHeap::empty();

/// Maps `HEAP_PAGES` pages at `HEAP_VIRT_START` and initializes `GLOBAL_HEAP`.
///
/// # Safety
/// Must be called once during single-core boot after `vmm` and `pmm` are ready.
pub unsafe fn init(hhdm_offset: VirtAddr, pmm: &mut Pmm) -> bool {
    for i in 0..HEAP_PAGES {
        let virt = VirtAddr::new((HEAP_VIRT_START + i * 4096) as u64);
        let Ok(phys) = pmm.alloc_frames(0, Zone::Normal) else {
            return false;
        };
        if vmm::map_page(
            hhdm_offset,
            pmm,
            virt,
            phys,
            PagePerms::ReadWrite,
            PageUser::Supervisor,
        )
        .is_err()
        {
            return false;
        }
    }
    let guard = GLOBAL_HEAP.lock();
    // SAFETY: Lock is held exclusively and `[HEAP_VIRT_START, HEAP_VIRT_START + HEAP_SIZE)`
    // was just mapped RW supervisor memory.
    unsafe {
        (*guard.heap.inner.get()).init(HEAP_VIRT_START, HEAP_SIZE);
    }
    true
}

/// Returns current kernel heap statistics.
pub fn stats() -> HeapStats {
    let guard = GLOBAL_HEAP.lock();
    // SAFETY: Lock is held exclusively.
    let inner = unsafe { &*guard.heap.inner.get() };
    inner.stats()
}
