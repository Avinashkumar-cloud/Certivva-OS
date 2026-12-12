//! Kernel 64-bit GDT and TSS initialization with dedicated IST stacks.

use core::arch::asm;
use core::mem::size_of;
use core::ptr;

use certivva_boot::gdt::{
    DescriptorTablePointer, GDT_KERNEL_CODE, GDT_KERNEL_DATA, GDT_USER_CODE, GDT_USER_DATA,
    KERNEL_CODE_SEL, KERNEL_DATA_SEL, TSS_SEL, TaskStateSegment, encode_tss_descriptor,
};

use crate::klog::LogLevel;
use crate::{boot_stack_bounds, klog};

pub const IST_DF_INDEX: u8 = 1;
pub const IST_NMI_INDEX: u8 = 2;
pub const IST_MC_INDEX: u8 = 3;

const IST_STACK_SIZE: usize = 16 * 1024;

#[repr(C, align(16))]
struct IstStack([u8; IST_STACK_SIZE]);

static mut IST_DF_STACK: IstStack = IstStack([0; IST_STACK_SIZE]);
static mut IST_NMI_STACK: IstStack = IstStack([0; IST_STACK_SIZE]);
static mut IST_MC_STACK: IstStack = IstStack([0; IST_STACK_SIZE]);

static mut TSS: TaskStateSegment = TaskStateSegment::new();
static mut GDT: [u64; 7] = [0; 7];

/// Returns the `(bottom, top)` bounds of the `#DF` IST1 stack for diagnostics.
pub fn df_stack_bounds() -> (u64, u64) {
    let bottom = ptr::addr_of!(IST_DF_STACK) as u64;
    (bottom, bottom + IST_STACK_SIZE as u64)
}

/// Initializes and loads the 64-bit GDT and TSS with IST1 (`#DF`), IST2 (`NMI`), and IST3 (`#MC`).
pub fn init() -> bool {
    let (_, kernel_stack_top) = boot_stack_bounds();
    let df_top = (ptr::addr_of!(IST_DF_STACK) as u64) + IST_STACK_SIZE as u64;
    let nmi_top = (ptr::addr_of!(IST_NMI_STACK) as u64) + IST_STACK_SIZE as u64;
    let mc_top = (ptr::addr_of!(IST_MC_STACK) as u64) + IST_STACK_SIZE as u64;

    // SAFETY: Single-core early boot initialization before interrupts are enabled.
    unsafe {
        let tss = &mut *ptr::addr_of_mut!(TSS);
        tss.rsp[0] = kernel_stack_top;
        tss.ist[(IST_DF_INDEX - 1) as usize] = df_top;
        tss.ist[(IST_NMI_INDEX - 1) as usize] = nmi_top;
        tss.ist[(IST_MC_INDEX - 1) as usize] = mc_top;

        let tss_base = ptr::addr_of!(TSS) as u64;
        let tss_limit = (size_of::<TaskStateSegment>() - 1) as u32;
        let (tss_low, tss_high) = encode_tss_descriptor(tss_base, tss_limit);

        let gdt = &mut *ptr::addr_of_mut!(GDT);
        gdt[0] = 0;
        gdt[1] = GDT_KERNEL_CODE;
        gdt[2] = GDT_KERNEL_DATA;
        gdt[3] = GDT_USER_DATA;
        gdt[4] = GDT_USER_CODE;
        gdt[5] = tss_low;
        gdt[6] = tss_high;

        let gdtr = DescriptorTablePointer {
            limit: (size_of::<[u64; 7]>() - 1) as u16,
            base: ptr::addr_of!(GDT) as u64,
        };

        load_gdt_and_tss(&gdtr, KERNEL_CODE_SEL, KERNEL_DATA_SEL, TSS_SEL);
    }

    let (cs, ss, tr) = read_selectors();
    let (df_bottom, df_top_chk) = df_stack_bounds();
    klog!(
        LogLevel::Info,
        "gdt",
        "GDT+TSS loaded (CS={:#04x} SS={:#04x} TR={:#04x} IST1(DF)={:#x}..{:#x} IST2(NMI)={:#x} IST3(MC)={:#x})",
        cs,
        ss,
        tr,
        df_bottom,
        df_top_chk,
        nmi_top,
        mc_top
    );

    cs == KERNEL_CODE_SEL && ss == KERNEL_DATA_SEL && tr == TSS_SEL
}

unsafe fn load_gdt_and_tss(
    gdtr: &DescriptorTablePointer,
    code_sel: u16,
    data_sel: u16,
    tss_sel: u16,
) {
    // SAFETY: `gdtr` points to a valid static 7-entry 64-bit GDT with Ring 0 code/data
    // descriptors and an available 64-bit TSS descriptor at `tss_sel`.
    unsafe {
        asm!(
            "lgdt [{gdtr}]",
            "mov ds, {data:x}",
            "mov es, {data:x}",
            "mov ss, {data:x}",
            "xor eax, eax",
            "mov fs, ax",
            "mov gs, ax",
            "push {code}",
            "lea rax, [rip + 2f]",
            "push rax",
            "retfq",
            "2:",
            "ltr {tss:x}",
            gdtr = in(reg) gdtr,
            data = in(reg) data_sel as u64,
            code = in(reg) code_sel as u64,
            tss = in(reg) tss_sel,
            out("rax") _,
            options(preserves_flags)
        );
    }
}

fn read_selectors() -> (u16, u16, u16) {
    let cs: u16;
    let ss: u16;
    let tr: u16;
    // SAFETY: Reading segment selectors CS, SS, and TR in Ring 0 has no side effects.
    unsafe {
        asm!("mov {:x}, cs", out(reg) cs, options(nomem, nostack, preserves_flags));
        asm!("mov {:x}, ss", out(reg) ss, options(nomem, nostack, preserves_flags));
        asm!("str {:x}", out(reg) tr, options(nomem, nostack, preserves_flags));
    }
    (cs, ss, tr)
}
