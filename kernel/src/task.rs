//! Cooperative kernel tasking and callee-saved `x86_64` context switching.

use alloc::boxed::Box;
use core::arch::naked_asm;
use core::sync::atomic::{AtomicUsize, Ordering};

/// Callee-saved CPU context for cooperative `x86_64` context switches.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct CpuContext {
    pub rsp: u64,
    pub rbx: u64,
    pub rbp: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
    pub rip: u64,
}

/// Switches execution from `old` to `new`.
///
/// # Safety
/// `old` must point to a valid writable `CpuContext`, and `new` must point to
/// a valid initialized `CpuContext` with a 16-byte-aligned stack.
#[unsafe(naked)]
pub unsafe extern "C" fn switch_context(_old: *mut CpuContext, _new: *const CpuContext) {
    // rdi = old, rsi = new
    naked_asm!(
        // Save callee-saved registers into *old
        "mov [rdi + 0x08], rbx",
        "mov [rdi + 0x10], rbp",
        "mov [rdi + 0x18], r12",
        "mov [rdi + 0x20], r13",
        "mov [rdi + 0x28], r14",
        "mov [rdi + 0x30], r15",
        // Save return address (top of stack) into old.rip, and caller RSP into old.rsp
        "mov rax, [rsp]",
        "mov [rdi + 0x38], rax",
        "lea rax, [rsp + 8]",
        "mov [rdi + 0x00], rax",
        // Restore callee-saved registers from *new
        "mov rbx, [rsi + 0x08]",
        "mov rbp, [rsi + 0x10]",
        "mov r12, [rsi + 0x18]",
        "mov r13, [rsi + 0x20]",
        "mov r14, [rsi + 0x28]",
        "mov r15, [rsi + 0x30]",
        // Switch stack and jump to new.rip
        "mov rsp, [rsi + 0x00]",
        "mov rax, [rsi + 0x38]",
        "jmp rax",
    );
}

static mut MAIN_CTX: CpuContext = CpuContext {
    rsp: 0,
    rbx: 0,
    rbp: 0,
    r12: 0,
    r13: 0,
    r14: 0,
    r15: 0,
    rip: 0,
};
static mut TASK_A_CTX: CpuContext = CpuContext {
    rsp: 0,
    rbx: 0,
    rbp: 0,
    r12: 0,
    r13: 0,
    r14: 0,
    r15: 0,
    rip: 0,
};
static mut TASK_B_CTX: CpuContext = CpuContext {
    rsp: 0,
    rbx: 0,
    rbp: 0,
    r12: 0,
    r13: 0,
    r14: 0,
    r15: 0,
    rip: 0,
};

static TASK_STEPS: AtomicUsize = AtomicUsize::new(0);

extern "C" fn task_a_entry() -> ! {
    TASK_STEPS.fetch_add(1, Ordering::SeqCst);
    // SAFETY: Single-core cooperative switch from Task A to Task B.
    unsafe {
        switch_context(
            core::ptr::addr_of_mut!(TASK_A_CTX),
            core::ptr::addr_of!(TASK_B_CTX),
        );
    }
    TASK_STEPS.fetch_add(1, Ordering::SeqCst);
    // SAFETY: Single-core cooperative switch from Task A back to main.
    unsafe {
        switch_context(
            core::ptr::addr_of_mut!(TASK_A_CTX),
            core::ptr::addr_of!(MAIN_CTX),
        );
    }
    unreachable!("task_a_entry resumed after completion");
}

extern "C" fn task_b_entry() -> ! {
    TASK_STEPS.fetch_add(1, Ordering::SeqCst);
    // SAFETY: Single-core cooperative switch from Task B back to Task A.
    unsafe {
        switch_context(
            core::ptr::addr_of_mut!(TASK_B_CTX),
            core::ptr::addr_of!(TASK_A_CTX),
        );
    }
    unreachable!("task_b_entry resumed after completion");
}

/// Runs a cooperative 2-task context-switch self-test using heap-allocated stacks.
pub fn self_test() -> bool {
    const STACK_SIZE: usize = 16 * 1024;
    let stack_a = Box::new([0u8; STACK_SIZE]);
    let stack_b = Box::new([0u8; STACK_SIZE]);

    let top_a = (stack_a.as_ptr() as u64 + STACK_SIZE as u64) & !0xFu64;
    let top_b = (stack_b.as_ptr() as u64 + STACK_SIZE as u64) & !0xFu64;

    TASK_STEPS.store(0, Ordering::SeqCst);

    // SAFETY: Single-core initialization of task contexts before switching.
    unsafe {
        TASK_A_CTX = CpuContext {
            rsp: top_a - 8,
            rip: task_a_entry as *const () as u64,
            ..CpuContext::default()
        };
        TASK_B_CTX = CpuContext {
            rsp: top_b - 8,
            rip: task_b_entry as *const () as u64,
            ..CpuContext::default()
        };
        switch_context(
            core::ptr::addr_of_mut!(MAIN_CTX),
            core::ptr::addr_of!(TASK_A_CTX),
        );
    }

    TASK_STEPS.load(Ordering::SeqCst) == 3
}
