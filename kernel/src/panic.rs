//! Kernel panic handler with register capture and bounded frame-pointer backtrace.

use core::arch::asm;
use core::panic::PanicInfo;
use core::sync::atomic::{AtomicBool, Ordering};

use certivva_boot::walk_frame_chain;

use crate::{boot_stack_bounds, exit_or_halt, kprintln};

static PANICKING: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct RegSnapshot {
    rax: u64,
    rbx: u64,
    rcx: u64,
    rdx: u64,
    rsi: u64,
    rdi: u64,
    rbp: u64,
    rsp: u64,
    r8: u64,
    r9: u64,
    r10: u64,
    r11: u64,
    r12: u64,
    r13: u64,
    r14: u64,
    r15: u64,
    rip: u64,
    rflags: u64,
    cr0: u64,
    cr2: u64,
    cr3: u64,
    cr4: u64,
}

#[inline(never)]
fn capture_regs() -> RegSnapshot {
    let mut r = RegSnapshot::default();
    // SAFETY: Reading GPRs, RIP, RFLAGS, and CR0/CR2/CR3/CR4 in Ring 0 has no side effects.
    unsafe {
        asm!(
            "mov {rax}, rax",
            "mov {rbx}, rbx",
            "mov {rcx}, rcx",
            "mov {rdx}, rdx",
            "mov {rsi}, rsi",
            "mov {rdi}, rdi",
            "mov {rbp}, rbp",
            "mov {rsp}, rsp",
            rax = out(reg) r.rax,
            rbx = out(reg) r.rbx,
            rcx = out(reg) r.rcx,
            rdx = out(reg) r.rdx,
            rsi = out(reg) r.rsi,
            rdi = out(reg) r.rdi,
            rbp = out(reg) r.rbp,
            rsp = out(reg) r.rsp,
            options(nomem, nostack, preserves_flags)
        );
        asm!(
            "mov {r8}, r8",
            "mov {r9}, r9",
            "mov {r10}, r10",
            "mov {r11}, r11",
            "mov {r12}, r12",
            "mov {r13}, r13",
            "mov {r14}, r14",
            "mov {r15}, r15",
            r8 = out(reg) r.r8,
            r9 = out(reg) r.r9,
            r10 = out(reg) r.r10,
            r11 = out(reg) r.r11,
            r12 = out(reg) r.r12,
            r13 = out(reg) r.r13,
            r14 = out(reg) r.r14,
            r15 = out(reg) r.r15,
            options(nomem, nostack, preserves_flags)
        );
        asm!(
            "lea {rip}, [rip]",
            "pushfq",
            "pop {rflags}",
            "mov {cr0}, cr0",
            "mov {cr2}, cr2",
            "mov {cr3}, cr3",
            "mov {cr4}, cr4",
            rip = out(reg) r.rip,
            rflags = out(reg) r.rflags,
            cr0 = out(reg) r.cr0,
            cr2 = out(reg) r.cr2,
            cr3 = out(reg) r.cr3,
            cr4 = out(reg) r.cr4,
            options(nomem, preserves_flags)
        );
    }
    r
}

pub fn handle_panic(info: &PanicInfo<'_>) -> ! {
    // SAFETY: Disable interrupts immediately during panic handling.
    unsafe {
        asm!("cli", options(nomem, nostack, preserves_flags));
    }

    if PANICKING.swap(true, Ordering::SeqCst) {
        kprintln!("=== RECURSIVE KERNEL PANIC ===");
        exit_or_halt(0x1f);
    }

    let regs = capture_regs();

    kprintln!("=== KERNEL PANIC ===");
    kprintln!("Message: {}", info.message());
    if let Some(loc) = info.location() {
        kprintln!("Location: {}:{}:{}", loc.file(), loc.line(), loc.column());
    } else {
        kprintln!("Location: <unknown>");
    }

    kprintln!(
        "RIP={:#018x} RSP={:#018x} RBP={:#018x} RFLAGS={:#018x}",
        regs.rip,
        regs.rsp,
        regs.rbp,
        regs.rflags
    );
    kprintln!(
        "RAX={:#018x} RBX={:#018x} RCX={:#018x} RDX={:#018x}",
        regs.rax,
        regs.rbx,
        regs.rcx,
        regs.rdx
    );
    kprintln!(
        "RSI={:#018x} RDI={:#018x} R8 ={:#018x} R9 ={:#018x}",
        regs.rsi,
        regs.rdi,
        regs.r8,
        regs.r9
    );
    kprintln!(
        "R10={:#018x} R11={:#018x} R12={:#018x} R13={:#018x}",
        regs.r10,
        regs.r11,
        regs.r12,
        regs.r13
    );
    kprintln!("R14={:#018x} R15={:#018x}", regs.r14, regs.r15);
    kprintln!(
        "CR0={:#018x} CR2={:#018x} CR3={:#018x} CR4={:#018x}",
        regs.cr0,
        regs.cr2,
        regs.cr3,
        regs.cr4
    );

    kprintln!("Backtrace:");
    let (stack_bottom, stack_top) = boot_stack_bounds();
    walk_frame_chain(
        regs.rbp,
        stack_bottom,
        stack_top,
        16,
        |addr| {
            // SAFETY: `walk_frame_chain` verified `addr` is 8-byte aligned inside `[stack_bottom .. stack_top)`.
            Some(unsafe { core::ptr::read_unaligned(addr as *const u64) })
        },
        |depth, rip| {
            kprintln!("  #{:<2} {:#018x}", depth, rip);
        },
    );

    exit_or_halt(0x1f);
}
