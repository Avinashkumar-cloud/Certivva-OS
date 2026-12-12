//! Local APIC initialization and periodic timer interrupt.

use core::arch::asm;
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{AtomicU64, Ordering};

use certivva_boot::{PhysAddr, VirtAddr};
use certivva_mem::pmm::Pmm;
use certivva_mem::vmm::{PagePerms, PageUser};

use crate::vmm;

/// Virtual address where the 4 KiB Local APIC MMIO page is mapped.
const APIC_VIRT_BASE: u64 = 0xFFFF_D000_0000_0000;
/// `IA32_APIC_BASE` MSR.
const IA32_APIC_BASE_MSR: u32 = 0x1B;
/// APIC register offsets.
const APIC_REG_EOI: usize = 0x0B0;
const APIC_REG_SVR: usize = 0x0F0;
const APIC_REG_LVT_TIMER: usize = 0x320;
const APIC_REG_TIMER_INIT: usize = 0x380;
const APIC_REG_TIMER_DIV: usize = 0x3E0;

/// Interrupt vector used for the Local APIC timer.
pub const APIC_TIMER_VECTOR: u8 = 0x20;

static APIC_TICKS: AtomicU64 = AtomicU64::new(0);

#[inline]
unsafe fn rdmsr(msr: u32) -> u64 {
    let low: u32;
    let high: u32;
    // SAFETY: Caller guarantees `msr` is a valid architectural MSR in Ring 0.
    unsafe {
        asm!(
            "rdmsr",
            in("ecx") msr,
            out("eax") low,
            out("edx") high,
            options(nomem, nostack, preserves_flags)
        );
    }
    ((high as u64) << 32) | (low as u64)
}

#[inline]
unsafe fn outb(port: u16, val: u8) {
    // SAFETY: Caller guarantees port I/O is valid in Ring 0.
    unsafe {
        asm!(
            "out dx, al",
            in("dx") port,
            in("al") val,
            options(nomem, nostack, preserves_flags)
        );
    }
}

#[inline]
unsafe fn apic_read(offset: usize) -> u32 {
    let ptr = (APIC_VIRT_BASE as usize + offset) as *const u32;
    // SAFETY: `APIC_VIRT_BASE` is mapped to the Local APIC MMIO page.
    unsafe { read_volatile(ptr) }
}

#[inline]
unsafe fn apic_write(offset: usize, val: u32) {
    let ptr = (APIC_VIRT_BASE as usize + offset) as *mut u32;
    // SAFETY: `APIC_VIRT_BASE` is mapped to the Local APIC MMIO page.
    unsafe { write_volatile(ptr, val) }
}

/// Called from the IDT vector `0x20` handler on every APIC timer tick.
pub fn on_timer_tick() {
    APIC_TICKS.fetch_add(1, Ordering::Relaxed);
    // SAFETY: Writing 0 to EOI acknowledges the current APIC interrupt.
    unsafe {
        apic_write(APIC_REG_EOI, 0);
    }
}

/// Returns the number of APIC timer ticks observed.
pub fn ticks() -> u64 {
    APIC_TICKS.load(Ordering::Relaxed)
}

/// Maps the Local APIC MMIO page, masks the legacy 8259 PIC, enables the
/// Local APIC periodic timer, and verifies that timer interrupts fire.
///
/// # Safety
/// Must be called once during single-core boot after IDT, PMM, and VMM are ready.
pub unsafe fn init_and_test(hhdm: VirtAddr, pmm: &mut Pmm) -> bool {
    // SAFETY: Reading `IA32_APIC_BASE` in Ring 0.
    let apic_base = unsafe { rdmsr(IA32_APIC_BASE_MSR) };
    let apic_phys = PhysAddr::new(apic_base & 0xFFFF_F000);

    if vmm::map_page(
        hhdm,
        pmm,
        VirtAddr::new(APIC_VIRT_BASE),
        apic_phys,
        PagePerms::ReadWrite,
        PageUser::Supervisor,
    )
    .is_err()
    {
        return false;
    }

    // Mask all legacy 8259 PIC interrupts.
    // SAFETY: Masking PIC1 and PIC2 data ports in Ring 0.
    unsafe {
        outb(0x21, 0xFF);
        outb(0xA1, 0xFF);
    }

    APIC_TICKS.store(0, Ordering::SeqCst);

    // Enable Local APIC (SVR bit 8) with spurious vector 0xFF.
    // SAFETY: `APIC_VIRT_BASE` is mapped to the Local APIC MMIO page.
    unsafe {
        let svr = apic_read(APIC_REG_SVR);
        apic_write(APIC_REG_SVR, svr | 0x100 | 0xFF);
        // Divide by 16, periodic mode (bit 17) on vector 0x20.
        apic_write(APIC_REG_TIMER_DIV, 0x3);
        apic_write(APIC_REG_LVT_TIMER, (1 << 17) | (APIC_TIMER_VECTOR as u32));
        apic_write(APIC_REG_TIMER_INIT, 100_000);
    }

    // Briefly enable interrupts and wait for at least 3 timer ticks.
    // SAFETY: IDT is loaded with vector 0x20 handler.
    unsafe {
        asm!("sti", options(nomem, nostack, preserves_flags));
    }
    let mut spins = 0u64;
    while ticks() < 3 && spins < 50_000_000 {
        core::hint::spin_loop();
        spins += 1;
    }
    // SAFETY: Disable interrupts again after self-test.
    unsafe {
        asm!("cli", options(nomem, nostack, preserves_flags));
    }

    ticks() >= 3
}
