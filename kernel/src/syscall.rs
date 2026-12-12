//! Ring 3 actor entry (`iretq`) and `int 0x80` syscall gate.

use core::arch::naked_asm;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use certivva_boot::VirtAddr;
use certivva_boot::gdt::{USER_CODE_SEL, USER_DATA_SEL};
use certivva_mem::pmm::{Pmm, Zone};
use certivva_mem::vmm::{PagePerms, PageUser};

use crate::vmm;

const USER_CODE_VIRT: u64 = 0x0000_4000_0000_0000;
const USER_STACK_VIRT: u64 = 0x0000_4000_0000_2000;

static SYSCALL_HIT: AtomicBool = AtomicBool::new(false);
static SYSCALL_NUM: AtomicU64 = AtomicU64::new(0);
static SYSCALL_ARG0: AtomicU64 = AtomicU64::new(0);

static mut RETURN_RSP: u64 = 0;
static mut RETURN_RIP: u64 = 0;

/// Called from `int 0x80` handler when a Ring 3 actor invokes a syscall.
/// Returns the kernel continuation RIP, or `0` if not in `self_test`.
#[unsafe(no_mangle)]
pub extern "C" fn syscall_dispatch(sysno: u64, arg0: u64) -> u64 {
    SYSCALL_NUM.store(sysno, Ordering::SeqCst);
    SYSCALL_ARG0.store(arg0, Ordering::SeqCst);
    SYSCALL_HIT.store(true, Ordering::SeqCst);
    // SAFETY: Single-core early boot `self_test` continuation.
    unsafe { RETURN_RIP }
}

/// Returns the saved kernel RSP for `self_test` resumption.
#[unsafe(no_mangle)]
pub extern "C" fn syscall_return_rsp() -> u64 {
    // SAFETY: Single-core early boot `self_test` continuation.
    unsafe { RETURN_RSP }
}

/// `int 0x80` software interrupt syscall gate (DPL=3).
#[unsafe(naked)]
pub unsafe extern "C" fn syscall_int80_isr() {
    naked_asm!(
        // rdi = rax (sysno), rsi = rdi (arg0)
        "mov rsi, rdi",
        "mov rdi, rax",
        "call {dispatch}",
        "test rax, rax",
        "jz 1f",
        "mov rcx, rax",
        "call {ret_rsp}",
        "mov rsp, rax",
        "jmp rcx",
        "1:",
        "iretq",
        dispatch = sym syscall_dispatch,
        ret_rsp = sym syscall_return_rsp,
    );
}

#[unsafe(naked)]
unsafe extern "C" fn enter_ring3_and_wait(_user_rip: u64, _user_rsp: u64) {
    // rdi = user_rip, rsi = user_rsp
    naked_asm!(
        "lea rax, [rip + 2f]",
        "mov [rip + {ret_rip}], rax",
        "mov [rip + {ret_rsp}], rsp",
        "push {user_ds}",
        "push rsi",
        "push 0x002",
        "push {user_cs}",
        "push rdi",
        "iretq",
        "2:",
        "ret",
        ret_rip = sym RETURN_RIP,
        ret_rsp = sym RETURN_RSP,
        user_ds = const (USER_DATA_SEL | 3) as u64,
        user_cs = const (USER_CODE_SEL | 3) as u64,
    );
}

/// Maps a Ring 3 code + stack page, enters Ring 3 via `iretq`, executes
/// `int 0x80` (`sysno=1, arg0=0x55`), and verifies the syscall was received.
///
/// # Safety
/// Must be called once during single-core boot after GDT, IDT, PMM, and VMM are ready.
pub unsafe fn self_test(hhdm: VirtAddr, pmm: &mut Pmm) -> bool {
    let Ok(code_phys) = pmm.alloc_frames(0, Zone::Normal) else {
        return false;
    };
    let Ok(stack_phys) = pmm.alloc_frames(0, Zone::Normal) else {
        return false;
    };

    // Write Ring 3 machine code into `code_phys` via HHDM:
    //   mov eax, 1        (b8 01 00 00 00)
    //   mov edi, 0x55     (bf 55 00 00 00)
    //   int 0x80          (cd 80)
    //   jmp $             (eb fe)
    let code_hhdm = (hhdm.as_u64() + code_phys.as_u64()) as *mut u8;
    let stub: [u8; 14] = [
        0xB8, 0x01, 0x00, 0x00, 0x00, // mov eax, 1
        0xBF, 0x55, 0x00, 0x00, 0x00, // mov edi, 0x55
        0xCD, 0x80, // int 0x80
        0xEB, 0xFE, // jmp $
    ];
    // SAFETY: `code_hhdm` points to a freshly allocated 4 KiB frame.
    unsafe {
        core::ptr::copy_nonoverlapping(stub.as_ptr(), code_hhdm, stub.len());
    }

    if vmm::map_page(
        hhdm,
        pmm,
        VirtAddr::new(USER_CODE_VIRT),
        code_phys,
        PagePerms::ReadExecute,
        PageUser::User,
    )
    .is_err()
    {
        return false;
    }
    if vmm::map_page(
        hhdm,
        pmm,
        VirtAddr::new(USER_STACK_VIRT),
        stack_phys,
        PagePerms::ReadWrite,
        PageUser::User,
    )
    .is_err()
    {
        return false;
    }

    SYSCALL_HIT.store(false, Ordering::SeqCst);
    SYSCALL_NUM.store(0, Ordering::SeqCst);
    SYSCALL_ARG0.store(0, Ordering::SeqCst);

    // SAFETY: User code/stack pages are mapped with `PageUser::User` and `int 0x80` is DPL=3.
    unsafe {
        enter_ring3_and_wait(USER_CODE_VIRT, USER_STACK_VIRT + 4096);
    }

    SYSCALL_HIT.load(Ordering::SeqCst)
        && SYSCALL_NUM.load(Ordering::SeqCst) == 1
        && SYSCALL_ARG0.load(Ordering::SeqCst) == 0x55
}
