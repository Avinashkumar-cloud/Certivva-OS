#![no_std]
#![no_main]
#![forbid(unsafe_op_in_unsafe_fn)]

extern crate alloc;

mod acpi;
mod apic;
mod cpuid;
mod fb;
mod gdt;
mod heap;
mod idt;
mod input;
mod klog;
mod panic;
mod serial;
mod syscall;
mod task;
mod vmm;

use core::arch::{asm, naked_asm};
use core::panic::PanicInfo;
use core::ptr;

use klog::LogLevel;

use certivva_boot::limine::{
    LIMINE_REQUESTS_END_MARKER, LIMINE_REQUESTS_START_MARKER, LimineBaseRevision,
    LimineFramebufferRequest, LimineHhdmRequest, LimineKernelAddressRequest, LimineMemmapRequest,
    LimineRsdpRequest, MAX_MEMMAP_REGIONS, translate_limine,
};
use certivva_boot::memmap::analyze_memory_map;
use certivva_boot::{
    BootInfo, MemoryKind, MemoryRegion, PhysAddr, is_rflags_df_clear, is_stack_pointer_valid,
};
use certivva_mem::pmm::{Pmm, PmmError, Zone};

#[used]
#[unsafe(link_section = ".limine_requests_start_marker")]
static LIMINE_START_MARKER: [u64; 4] = LIMINE_REQUESTS_START_MARKER;

#[used]
#[unsafe(link_section = ".limine_requests")]
static BASE_REVISION: LimineBaseRevision = LimineBaseRevision::new(3);

#[used]
#[unsafe(link_section = ".limine_requests")]
static HHDM_REQUEST: LimineHhdmRequest = LimineHhdmRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static MEMMAP_REQUEST: LimineMemmapRequest = LimineMemmapRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static FRAMEBUFFER_REQUEST: LimineFramebufferRequest = LimineFramebufferRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static RSDP_REQUEST: LimineRsdpRequest = LimineRsdpRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static KERNEL_ADDRESS_REQUEST: LimineKernelAddressRequest = LimineKernelAddressRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests_end_marker")]
static LIMINE_END_MARKER: [u64; 2] = LIMINE_REQUESTS_END_MARKER;

const BOOT_STACK_SIZE: usize = 64 * 1024;

#[repr(C, align(16))]
struct BootStack([u8; BOOT_STACK_SIZE]);

static mut BOOT_STACK: BootStack = BootStack([0; BOOT_STACK_SIZE]);

static mut BOOT_MEMMAP_BUF: [MemoryRegion; MAX_MEMMAP_REGIONS] = [MemoryRegion {
    base: PhysAddr::new(0),
    len: 0,
    kind: MemoryKind::Reserved,
}; MAX_MEMMAP_REGIONS];

static BSS_ZERO_CHECK: [u64; 4] = [0; 4];
static mut KERNEL_PMM: Pmm = Pmm::new();

unsafe extern "C" {
    static __bss_start: u8;
    static __bss_end: u8;
}

/// Naked kernel entry point invoked by Limine in 64-bit long mode.
///
/// Clears interrupts and DF, zeroes `.bss`, switches `rsp` to the 16-byte
/// aligned kernel bootstrap stack, and calls `early_boot_main`.
///
/// # Safety
/// Must be entered only once by the bootloader in 64-bit long mode.
#[unsafe(naked)]
#[unsafe(no_mangle)]
pub unsafe extern "sysv64" fn _start() -> ! {
    naked_asm!(
        "cli",
        "cld",
        "lea rdi, [rip + {bss_start}]",
        "lea rcx, [rip + {bss_end}]",
        "sub rcx, rdi",
        "xor eax, eax",
        "rep stosb",
        "lea rsp, [rip + {stack}]",
        "add rsp, {stack_size}",
        "and rsp, -16",
        "call {entry}",
        "2:",
        "hlt",
        "jmp 2b",
        bss_start = sym __bss_start,
        bss_end = sym __bss_end,
        stack = sym BOOT_STACK,
        stack_size = const BOOT_STACK_SIZE,
        entry = sym early_boot_main,
    );
}

#[inline(always)]
fn read_rsp() -> u64 {
    let rsp: u64;
    // SAFETY: Reading current stack pointer register has no side effects.
    unsafe {
        asm!("mov {}, rsp", out(reg) rsp, options(nomem, nostack, preserves_flags));
    }
    rsp
}

#[inline(always)]
fn read_rflags() -> u64 {
    let rflags: u64;
    // SAFETY: Reading RFLAGS onto the stack and popping into a GPR is safe on our valid stack.
    unsafe {
        asm!("pushfq; pop {}", out(reg) rflags, options(nomem, preserves_flags));
    }
    rflags
}

pub(crate) fn boot_stack_bounds() -> (u64, u64) {
    let bottom = ptr::addr_of!(BOOT_STACK) as u64;
    (bottom, bottom + BOOT_STACK_SIZE as u64)
}

extern "sysv64" fn early_boot_main() -> ! {
    if !is_rflags_df_clear(read_rflags()) {
        exit_or_halt(0x13);
    }

    let (stack_bottom, stack_top) = boot_stack_bounds();
    if !is_stack_pointer_valid(read_rsp(), stack_bottom, stack_top) {
        exit_or_halt(0x14);
    }

    // SAFETY: Reading immutable zero-initialized BSS canary.
    if unsafe { ptr::read_volatile(&BSS_ZERO_CHECK[0]) } != 0 {
        exit_or_halt(0x15);
    }

    if !BASE_REVISION.is_supported() {
        exit_or_halt(0x11);
    }

    // SAFETY: Single-threaded early boot before bootloader-reclaimable memory is freed.
    let boot_info: BootInfo = unsafe {
        let hhdm_resp = ptr::read_volatile(&HHDM_REQUEST.response);
        let memmap_resp = ptr::read_volatile(&MEMMAP_REQUEST.response);
        let fb_resp = ptr::read_volatile(&FRAMEBUFFER_REQUEST.response);
        let rsdp_resp = ptr::read_volatile(&RSDP_REQUEST.response);
        let kaddr_resp = ptr::read_volatile(&KERNEL_ADDRESS_REQUEST.response);
        let buf_ptr = ptr::addr_of_mut!(BOOT_MEMMAP_BUF);
        translate_limine(
            env!("CERTIVVA_BUILD_ID"),
            hhdm_resp,
            memmap_resp,
            fb_resp,
            rsdp_resp,
            kaddr_resp,
            &mut *buf_ptr,
        )
    };

    kmain(&boot_info)
}

fn kmain(boot_info: &BootInfo) -> ! {
    if serial::init().is_err() {
        exit_or_halt(0x16);
    }

    klog!(
        LogLevel::Info,
        "serial",
        "COM1 16550 UART initialized (115200 8N1)"
    );
    klog!(
        LogLevel::Info,
        "boot",
        "CERTIVVAA OS v{} entry OK (hhdm={:#x}, memmap_regions={})",
        boot_info.build_id,
        boot_info.hhdm_offset.as_u64(),
        boot_info.memory_map.len()
    );

    klog!(
        LogLevel::Debug,
        "boot",
        "kernel_phys={:#x}, kernel_virt={:#x}",
        boot_info.kernel_phys_base.as_u64(),
        boot_info.kernel_virt_base.as_u64()
    );
    klog!(
        LogLevel::Trace,
        "boot",
        "acpi_rsdp={:?}, fb_present={}",
        boot_info.acpi_rsdp.map(|p| p.as_u64()),
        boot_info.framebuffer.is_some()
    );
    if boot_info.framebuffer.is_none() {
        klog!(LogLevel::Warn, "boot", "No linear framebuffer provided");
    }

    if boot_info.memory_map.is_empty() || boot_info.hhdm_offset.as_u64() == 0 {
        klog!(LogLevel::Error, "boot", "Invalid BootInfo state");
        exit_or_halt(0x12);
    }

    let (cpu_info, cpu_sec) = cpuid::init_and_report();
    if !cpu_sec.wp_enabled
        || (cpu_info.features.nx && !cpu_sec.nx_enabled)
        || (cpu_info.features.smep && !cpu_sec.smep_enabled)
        || (cpu_info.features.smap && !cpu_sec.smap_enabled)
    {
        klog!(LogLevel::Error, "cpu", "CPU protection bit failed to latch");
        exit_or_halt(0x17);
    }

    if !gdt::init() {
        klog!(
            LogLevel::Error,
            "gdt",
            "GDT+TSS selector verification failed"
        );
        exit_or_halt(0x18);
    }

    idt::init();

    let mem_summary = match analyze_memory_map(boot_info.memory_map) {
        Ok(s) => s,
        Err(err) => {
            klog!(LogLevel::Error, "memmap", "Memory map invalid: {:?}", err);
            exit_or_halt(0x19);
        }
    };
    klog!(
        LogLevel::Info,
        "memmap",
        "Regions={} Usable={} MiB Reclaimable={} KiB Reserved={} KiB Overlaps={} Gaps={}",
        mem_summary.region_count,
        mem_summary.usable_bytes / (1024 * 1024),
        (mem_summary.bootloader_reclaimable_bytes + mem_summary.acpi_reclaimable_bytes) / 1024,
        mem_summary.reserved_bytes / 1024,
        mem_summary.overlap_count,
        mem_summary.gap_count
    );
    if mem_summary.overlap_count != 0
        || mem_summary.usable_plus_reclaimable_bytes() < 450 * 1024 * 1024
    {
        klog!(
            LogLevel::Error,
            "memmap",
            "Memory map sanity failed (usable+reclaimable={} bytes, overlaps={})",
            mem_summary.usable_plus_reclaimable_bytes(),
            mem_summary.overlap_count
        );
        exit_or_halt(0x19);
    }

    fb::render_diagnostic_screen(
        boot_info.framebuffer,
        boot_info.build_id,
        &cpu_info,
        &cpu_sec,
        &mem_summary,
    );

    if let Some(fb_info) = boot_info.framebuffer {
        use certivva_cap::{CapTable, ObjectKind, ObjectRef, Rights};
        use certivva_intent::spatial::{Rect, SpatialWorkspace};
        let mut caps: CapTable<4> = CapTable::new();
        if let Some(cap) = caps.insert(
            ObjectRef {
                id: 1,
                kind: ObjectKind::Endpoint,
            },
            Rights::READ,
            0,
        ) {
            let mut ws: SpatialWorkspace<4> = SpatialWorkspace::new();
            let _ = ws.open_surface(
                1,
                Rect {
                    x: 48,
                    y: 48,
                    w: 360,
                    h: 240,
                },
                cap,
            );
            let _ = ws.focus_at(60, 60);
            fb::render_spatial_workspace(fb_info, &ws);
        }
    }

    if acpi::discover(
        boot_info.hhdm_offset,
        boot_info.acpi_rsdp,
        boot_info.memory_map,
    )
    .is_none()
    {
        klog!(LogLevel::Error, "acpi", "ACPI discovery failed");
        exit_or_halt(0x1a);
    }

    // SAFETY: Single-core early boot initialization of static PMM.
    let pmm_ok = unsafe {
        let pmm = &mut *ptr::addr_of_mut!(KERNEL_PMM);
        pmm.init_from_memmap(boot_info.memory_map);
        let stats = pmm.stats();
        let test_frame = pmm.alloc_frames(0, Zone::Dma32);
        let mut ok = pmm.verify_integrity().is_ok();
        if let Ok(addr) = test_frame {
            let _ = pmm.free_frames(addr, 0);
            if pmm.free_frames(addr, 0) != Err(PmmError::DoubleFree) {
                ok = false;
            }
        } else {
            ok = false;
        }
        klog!(
            LogLevel::Info,
            "pmm",
            "PMM initialized (total_frames={}, free_frames={}, integrity={})",
            stats.total_frames,
            pmm.stats().free_frames,
            ok
        );
        ok && pmm.verify_integrity().is_ok()
    };
    if !pmm_ok {
        klog!(LogLevel::Error, "pmm", "PMM integrity check failed");
        exit_or_halt(0x20);
    }

    // SAFETY: Single-core early boot VMM self-test using `KERNEL_PMM`.
    let vmm_ok =
        unsafe { vmm::self_test(boot_info.hhdm_offset, &mut *ptr::addr_of_mut!(KERNEL_PMM)) };
    if !vmm_ok {
        klog!(LogLevel::Error, "vmm", "VMM self-test failed");
        exit_or_halt(0x22);
    }

    // SAFETY: Single-core early boot heap initialization using `KERNEL_PMM`.
    let heap_ok = unsafe { heap::init(boot_info.hhdm_offset, &mut *ptr::addr_of_mut!(KERNEL_PMM)) };
    if !heap_ok {
        klog!(LogLevel::Error, "heap", "Kernel heap init failed");
        exit_or_halt(0x23);
    }
    {
        let mut v = alloc::vec::Vec::new();
        for i in 0u64..32 {
            v.push(i * 3);
        }
        let b = alloc::boxed::Box::new(0xCAFE_BABEu64);
        if v.len() != 32 || *b != 0xCAFE_BABE {
            klog!(
                LogLevel::Error,
                "heap",
                "Kernel heap allocation check failed"
            );
            exit_or_halt(0x24);
        }
    }
    if heap::stats().used_bytes != 0 {
        klog!(
            LogLevel::Error,
            "heap",
            "Kernel heap leak detected after drop"
        );
        exit_or_halt(0x25);
    }

    if !task::self_test() {
        klog!(
            LogLevel::Error,
            "task",
            "Cooperative task switch self-test failed"
        );
        exit_or_halt(0x26);
    }
    if heap::stats().used_bytes != 0 {
        klog!(
            LogLevel::Error,
            "task",
            "Task stack leak detected after self-test"
        );
        exit_or_halt(0x27);
    }

    // SAFETY: Single-core early boot APIC timer initialization using `KERNEL_PMM`.
    let apic_ok =
        unsafe { apic::init_and_test(boot_info.hhdm_offset, &mut *ptr::addr_of_mut!(KERNEL_PMM)) };
    if !apic_ok {
        klog!(LogLevel::Error, "apic", "Local APIC timer self-test failed");
        exit_or_halt(0x28);
    }
    klog!(
        LogLevel::Info,
        "apic",
        "Local APIC timer ticks={}",
        apic::ticks()
    );

    {
        use certivva_cap::{CapTable, ObjectKind, ObjectRef, Rights};
        let mut caps: CapTable<8> = CapTable::new();
        let obj = ObjectRef {
            id: 1,
            kind: ObjectKind::Endpoint,
        };
        let Some(root) = caps.insert(obj, Rights::READ, 0) else {
            klog!(LogLevel::Error, "cap", "CapTable insert failed");
            exit_or_halt(0x29);
        };
        let Some(child) = caps.derive(
            root,
            Rights::from_bits(Rights::READ.bits() | Rights::WRITE.bits()),
            42,
        ) else {
            klog!(LogLevel::Error, "cap", "CapTable derive failed");
            exit_or_halt(0x2a);
        };
        let Some(child_cap) = caps.lookup(child) else {
            klog!(LogLevel::Error, "cap", "CapTable lookup failed");
            exit_or_halt(0x2b);
        };
        if child_cap.rights != Rights::READ || child_cap.badge != 42 {
            klog!(LogLevel::Error, "cap", "CapTable attenuation check failed");
            exit_or_halt(0x2c);
        }
        if !caps.revoke(root) || caps.lookup(child).is_some() {
            klog!(LogLevel::Error, "cap", "CapTable revocation check failed");
            exit_or_halt(0x2d);
        }
    }

    {
        use certivva_cap::ipc::{Endpoint, Message};
        use certivva_cap::{CapTable, ObjectKind, ObjectRef, Rights};
        let mut sender_caps: CapTable<4> = CapTable::new();
        let mut receiver_caps: CapTable<4> = CapTable::new();
        let mut ep: Endpoint<2> = Endpoint::new(5);
        let ep_obj = ObjectRef {
            id: 5,
            kind: ObjectKind::Endpoint,
        };
        let send_cap = sender_caps.insert(ep_obj, Rights::WRITE, 0x77).unwrap();
        let recv_cap = receiver_caps.insert(ep_obj, Rights::READ, 0).unwrap();
        if ep
            .send(
                &sender_caps,
                send_cap,
                Message::new([10, 20, 30, 40], None),
                &mut receiver_caps,
            )
            .is_err()
        {
            klog!(LogLevel::Error, "ipc", "IPC send failed");
            exit_or_halt(0x2e);
        }
        match ep.recv(&receiver_caps, recv_cap) {
            Ok(msg) if msg.badge == 0x77 && msg.words == [10, 20, 30, 40] => {}
            _ => {
                klog!(LogLevel::Error, "ipc", "IPC recv check failed");
                exit_or_halt(0x2f);
            }
        }
    }

    // SAFETY: Single-core early boot Ring 3 actor + int 0x80 syscall self-test.
    let ring3_ok =
        unsafe { syscall::self_test(boot_info.hhdm_offset, &mut *ptr::addr_of_mut!(KERNEL_PMM)) };
    if !ring3_ok {
        klog!(LogLevel::Error, "ring3", "Ring 3 syscall self-test failed");
        exit_or_halt(0x30);
    }
    klog!(
        LogLevel::Info,
        "ring3",
        "Ring 3 actor + int 0x80 syscall OK"
    );

    #[cfg(feature = "double-fault-test")]
    idt::trigger_double_fault();

    #[cfg(feature = "panic-test")]
    panic!("deliberate M1.5 panic test");

    #[cfg(not(any(feature = "panic-test", feature = "double-fault-test")))]
    {
        #[cfg(feature = "boot-exit-test")]
        {
            kprintln!("CERTIVVA-TEST: PASS serial");
            kprintln!("CERTIVVA-TEST: PASS cpuid");
            kprintln!("CERTIVVA-TEST: PASS gdt");
            kprintln!("CERTIVVA-TEST: PASS idt");
            kprintln!("CERTIVVA-TEST: PASS memmap");
            kprintln!("CERTIVVA-TEST: PASS fb");
            kprintln!("CERTIVVA-TEST: PASS acpi");
            kprintln!("CERTIVVA-TEST: PASS pmm");
            kprintln!("CERTIVVA-TEST: PASS vmm");
            kprintln!("CERTIVVA-TEST: PASS heap");
            kprintln!("CERTIVVA-TEST: PASS task");
            kprintln!("CERTIVVA-TEST: PASS apic");
            kprintln!("CERTIVVA-TEST: PASS cap");
            kprintln!("CERTIVVA-TEST: PASS ipc");
            kprintln!("CERTIVVA-TEST: PASS ring3");
        }
        kprintln!("CERTIVVA-BOOT: OK phase=1 build={}", boot_info.build_id);

        exit_or_halt(0x10);
    }
}

#[inline(never)]
pub(crate) fn exit_or_halt(code: u32) -> ! {
    #[cfg(feature = "boot-exit-test")]
    {
        // SAFETY: Writing to QEMU `isa-debug-exit` I/O port `0xf4` in test mode.
        unsafe {
            asm!(
                "out dx, al",
                in("dx") 0xf4u16,
                in("al") code as u8,
                options(nomem, nostack, preserves_flags)
            );
        }
    }
    let _ = code;
    halt_forever();
}

#[inline(never)]
fn halt_forever() -> ! {
    loop {
        // SAFETY: Executing `hlt` in Ring 0 halts the CPU until the next interrupt.
        unsafe {
            asm!("hlt", options(nomem, nostack, preserves_flags));
        }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    panic::handle_panic(info);
}
