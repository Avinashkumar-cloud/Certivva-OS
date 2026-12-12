//! 256-vector x86_64 IDT and uniform naked exception/interrupt stubs.

use core::arch::{asm, naked_asm};
use core::mem::size_of;
use core::ptr;

use certivva_boot::gdt::{DescriptorTablePointer, KERNEL_CODE_SEL};
use certivva_boot::idt::{IdtEntry, exception_has_error_code};
use certivva_boot::is_stack_pointer_valid;

use crate::gdt::{IST_DF_INDEX, IST_MC_INDEX, IST_NMI_INDEX, df_stack_bounds};
use crate::klog::LogLevel;
#[cfg(feature = "double-fault-test")]
use crate::kprintln;
use crate::{exit_or_halt, klog};

#[repr(C)]
pub struct ExceptionFrame {
    pub r15: u64,
    pub r14: u64,
    pub r13: u64,
    pub r12: u64,
    pub r11: u64,
    pub r10: u64,
    pub r9: u64,
    pub r8: u64,
    pub rbp: u64,
    pub rdi: u64,
    pub rsi: u64,
    pub rdx: u64,
    pub rcx: u64,
    pub rbx: u64,
    pub rax: u64,
    pub vector: u64,
    pub error_code: u64,
    pub rip: u64,
    pub cs: u64,
    pub rflags: u64,
    pub rsp: u64,
    pub ss: u64,
}

static mut IDT: [IdtEntry; 256] = [IdtEntry::missing(); 256];

#[unsafe(naked)]
unsafe extern "C" fn isr_common() -> ! {
    naked_asm!(
        "push rax",
        "push rbx",
        "push rcx",
        "push rdx",
        "push rsi",
        "push rdi",
        "push rbp",
        "push r8",
        "push r9",
        "push r10",
        "push r11",
        "push r12",
        "push r13",
        "push r14",
        "push r15",
        "mov rdi, rsp",
        "call {dispatch}",
        "2:",
        "hlt",
        "jmp 2b",
        dispatch = sym exception_dispatch,
    );
}

#[unsafe(naked)]
unsafe extern "C" fn isr_err<const VEC: u64>() -> ! {
    naked_asm!(
        "push {vec}",
        "jmp {common}",
        vec = const VEC,
        common = sym isr_common,
    );
}

#[unsafe(naked)]
unsafe extern "C" fn isr_noerr<const VEC: u64>() -> ! {
    naked_asm!(
        "push 0",
        "push {vec}",
        "jmp {common}",
        vec = const VEC,
        common = sym isr_common,
    );
}

macro_rules! isr_stub {
    ($vec:expr) => {{
        if exception_has_error_code($vec) {
            isr_err::<{ $vec as u64 }> as *const ()
        } else {
            isr_noerr::<{ $vec as u64 }> as *const ()
        }
    }};
}

macro_rules! isr_row_16 {
    ($base:expr) => {
        [
            isr_stub!($base + 0),
            isr_stub!($base + 1),
            isr_stub!($base + 2),
            isr_stub!($base + 3),
            isr_stub!($base + 4),
            isr_stub!($base + 5),
            isr_stub!($base + 6),
            isr_stub!($base + 7),
            isr_stub!($base + 8),
            isr_stub!($base + 9),
            isr_stub!($base + 10),
            isr_stub!($base + 11),
            isr_stub!($base + 12),
            isr_stub!($base + 13),
            isr_stub!($base + 14),
            isr_stub!($base + 15),
        ]
    };
}

macro_rules! isr_table_256 {
    () => {{
        const R0: [*const (); 16] = isr_row_16!(0);
        const R1: [*const (); 16] = isr_row_16!(16);
        const R2: [*const (); 16] = isr_row_16!(32);
        const R3: [*const (); 16] = isr_row_16!(48);
        const R4: [*const (); 16] = isr_row_16!(64);
        const R5: [*const (); 16] = isr_row_16!(80);
        const R6: [*const (); 16] = isr_row_16!(96);
        const R7: [*const (); 16] = isr_row_16!(112);
        const R8: [*const (); 16] = isr_row_16!(128);
        const R9: [*const (); 16] = isr_row_16!(144);
        const R10: [*const (); 16] = isr_row_16!(160);
        const R11: [*const (); 16] = isr_row_16!(176);
        const R12: [*const (); 16] = isr_row_16!(192);
        const R13: [*const (); 16] = isr_row_16!(208);
        const R14: [*const (); 16] = isr_row_16!(224);
        const R15: [*const (); 16] = isr_row_16!(240);
        [
            R0, R1, R2, R3, R4, R5, R6, R7, R8, R9, R10, R11, R12, R13, R14, R15,
        ]
    }};
}

fn exception_name(vec: u64) -> &'static str {
    match vec {
        0 => "#DE Divide Error",
        1 => "#DB Debug",
        2 => "NMI",
        3 => "#BP Breakpoint",
        4 => "#OF Overflow",
        5 => "#BR BOUND Range",
        6 => "#UD Invalid Opcode",
        7 => "#NM Device Not Available",
        8 => "#DF Double Fault",
        10 => "#TS Invalid TSS",
        11 => "#NP Segment Not Present",
        12 => "#SS Stack Fault",
        13 => "#GP General Protection",
        14 => "#PF Page Fault",
        16 => "#MF x87 FP",
        17 => "#AC Alignment Check",
        18 => "#MC Machine Check",
        19 => "#XM SIMD FP",
        20 => "#VE Virtualization",
        21 => "#CP Control Protection",
        _ => "Interrupt/Exception",
    }
}

extern "C" fn exception_dispatch(frame: &ExceptionFrame) -> ! {
    let frame_addr = frame as *const ExceptionFrame as u64;
    klog!(
        LogLevel::Error,
        "idt",
        "Fault vec={} ({}) err={:#x} RIP={:#018x} RSP={:#018x} frame_sp={:#018x}",
        frame.vector,
        exception_name(frame.vector),
        frame.error_code,
        frame.rip,
        frame.rsp,
        frame_addr
    );

    if frame.vector == 8 {
        let (df_bottom, df_top) = df_stack_bounds();
        let on_ist1 = is_stack_pointer_valid(frame_addr, df_bottom, df_top);
        klog!(
            LogLevel::Error,
            "idt",
            "#DF IST1 check: on_ist1={} ({:#x}..{:#x})",
            on_ist1,
            df_bottom,
            df_top
        );
        if on_ist1 {
            #[cfg(feature = "double-fault-test")]
            {
                kprintln!("CERTIVVA-TEST: PASS double-fault");
                exit_or_halt(0x21);
            }
        }
    }

    exit_or_halt(0x1f);
}

/// Initializes and loads all 256 IDT vectors with IST1 (`#DF`), IST2 (`NMI`), IST3 (`#MC`).
pub fn init() {
    let stubs = isr_table_256!();
    // SAFETY: Single-core early boot initialization before interrupts are enabled.
    unsafe {
        let idt = &mut *ptr::addr_of_mut!(IDT);
        for (row_idx, row) in stubs.iter().enumerate() {
            for (col_idx, &addr) in row.iter().enumerate() {
                let vec = row_idx * 16 + col_idx;
                let ist = match vec {
                    8 => IST_DF_INDEX,
                    2 => IST_NMI_INDEX,
                    18 => IST_MC_INDEX,
                    _ => 0,
                };
                idt[vec] = IdtEntry::interrupt_gate(addr as u64, KERNEL_CODE_SEL, ist, 0);
            }
        }

        idt[crate::apic::APIC_TIMER_VECTOR as usize] =
            IdtEntry::interrupt_gate(apic_timer_isr as *const () as u64, KERNEL_CODE_SEL, 0, 0);
        idt[0x80] = IdtEntry::interrupt_gate(
            crate::syscall::syscall_int80_isr as *const () as u64,
            KERNEL_CODE_SEL,
            0,
            3,
        );

        let idtr = DescriptorTablePointer {
            limit: (size_of::<[IdtEntry; 256]>() - 1) as u16,
            base: ptr::addr_of!(IDT) as u64,
        };
        asm!("lidt [{}]", in(reg) &idtr, options(readonly, nostack, preserves_flags));
    }

    klog!(
        LogLevel::Info,
        "idt",
        "IDT loaded (256 vectors, #DF->IST1, NMI->IST2, #MC->IST3)"
    );
}

#[unsafe(naked)]
unsafe extern "C" fn apic_timer_isr() {
    naked_asm!(
        "push rax",
        "push rcx",
        "push rdx",
        "push rsi",
        "push rdi",
        "push r8",
        "push r9",
        "push r10",
        "push r11",
        "call {handler}",
        "pop r11",
        "pop r10",
        "pop r9",
        "pop r8",
        "pop rdi",
        "pop rsi",
        "pop rdx",
        "pop rcx",
        "pop rax",
        "iretq",
        handler = sym crate::apic::on_timer_tick,
    );
}

/// Deliberately corrupts `RSP` to an unmapped address and pushes, triggering `#PF` -> `#DF` on IST1.
#[cfg(feature = "double-fault-test")]
pub fn trigger_double_fault() -> ! {
    klog!(
        LogLevel::Warn,
        "idt",
        "Triggering deliberate stack fault -> #DF on IST1"
    );
    // SAFETY: Test-only deliberate fault to verify IST1 double-fault isolation.
    unsafe {
        asm!("xor rsp, rsp", "push 0", options(noreturn));
    }
}
