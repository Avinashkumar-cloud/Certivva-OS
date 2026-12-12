//! x86_64 CPUID detection and security feature enablement (NX, CR0.WP, SMEP, SMAP).

use core::arch::asm;

use certivva_boot::cpuid::{CpuInfo, CpuidLeaf, decode_cpu_info};

use crate::klog;
use crate::klog::LogLevel;

const MSR_IA32_EFER: u32 = 0xC000_0080;
const EFER_NXE: u64 = 1 << 11;
const CR0_WP: u64 = 1 << 16;
const CR4_SMEP: u64 = 1 << 20;
const CR4_SMAP: u64 = 1 << 21;

#[derive(Debug, Clone, Copy)]
pub struct CpuSecurityState {
    pub nx_enabled: bool,
    pub wp_enabled: bool,
    pub smep_enabled: bool,
    pub smap_enabled: bool,
}

#[inline]
fn cpuid(leaf: u32, subleaf: u32) -> CpuidLeaf {
    let eax: u32;
    let ebx: u32;
    let ecx: u32;
    let edx: u32;
    // SAFETY: `cpuid` is always supported on x86_64; `rbx` is preserved via `rsi`.
    unsafe {
        asm!(
            "xchg rsi, rbx",
            "cpuid",
            "xchg rsi, rbx",
            inout("eax") leaf => eax,
            out("esi") ebx,
            inout("ecx") subleaf => ecx,
            out("edx") edx,
            options(nomem, nostack, preserves_flags)
        );
    }
    CpuidLeaf { eax, ebx, ecx, edx }
}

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
unsafe fn wrmsr(msr: u32, val: u64) {
    let low = val as u32;
    let high = (val >> 32) as u32;
    // SAFETY: Caller guarantees `msr` and `val` are valid for Ring 0.
    unsafe {
        asm!(
            "wrmsr",
            in("ecx") msr,
            in("eax") low,
            in("edx") high,
            options(nomem, nostack, preserves_flags)
        );
    }
}

#[inline]
fn read_cr0() -> u64 {
    let val: u64;
    // SAFETY: Reading CR0 in Ring 0 has no side effects.
    unsafe { asm!("mov {}, cr0", out(reg) val, options(nomem, nostack, preserves_flags)) };
    val
}

#[inline]
unsafe fn write_cr0(val: u64) {
    // SAFETY: Caller guarantees valid Ring 0 CR0 flags.
    unsafe { asm!("mov cr0, {}", in(reg) val, options(nomem, nostack, preserves_flags)) };
}

#[inline]
fn read_cr4() -> u64 {
    let val: u64;
    // SAFETY: Reading CR4 in Ring 0 has no side effects.
    unsafe { asm!("mov {}, cr4", out(reg) val, options(nomem, nostack, preserves_flags)) };
    val
}

#[inline]
unsafe fn write_cr4(val: u64) {
    // SAFETY: Caller guarantees valid Ring 0 CR4 flags.
    unsafe { asm!("mov cr4, {}", in(reg) val, options(nomem, nostack, preserves_flags)) };
}

/// Queries CPUID, logs CPU identity and feature table, and enables NX/WP/SMEP/SMAP.
pub fn init_and_report() -> (CpuInfo, CpuSecurityState) {
    let leaf0 = cpuid(0, 0);
    let leaf1 = (leaf0.eax >= 1).then(|| cpuid(1, 0));
    let leaf7 = (leaf0.eax >= 7).then(|| cpuid(7, 0));

    let ext0 = cpuid(0x8000_0000, 0);
    let ext1 = (ext0.eax >= 0x8000_0001).then(|| cpuid(0x8000_0001, 0));
    let brand_leaves = (ext0.eax >= 0x8000_0004).then(|| {
        [
            cpuid(0x8000_0002, 0),
            cpuid(0x8000_0003, 0),
            cpuid(0x8000_0004, 0),
        ]
    });
    let ext7 = (ext0.eax >= 0x8000_0007).then(|| cpuid(0x8000_0007, 0));

    let info = decode_cpu_info(leaf0, leaf1, leaf7, ext0, ext1, brand_leaves, ext7);
    let f = info.features;

    klog!(
        LogLevel::Info,
        "cpu",
        "Vendor={} Family={:#x} Model={:#x} Stepping={} Brand=\"{}\"",
        info.vendor_str(),
        info.family,
        info.model,
        info.stepping,
        if info.brand_len > 0 {
            info.brand_str()
        } else {
            "<none>"
        }
    );
    klog!(
        LogLevel::Info,
        "cpu",
        "Features: SSE2={} XSAVE={} NX={} PAT={} 1GiB={} RDRAND={} RDSEED={} InvTSC={} x2APIC={} SMEP={} SMAP={} UMIP={} FSGSBASE={}",
        f.sse2,
        f.xsave,
        f.nx,
        f.pat,
        f.gib_pages,
        f.rdrand,
        f.rdseed,
        f.invariant_tsc,
        f.x2apic,
        f.smep,
        f.smap,
        f.umip,
        f.fsgsbase
    );

    // Enable CR0.WP (always present on x86_64)
    // SAFETY: Setting CR0.WP in Ring 0 enforces read-only page protection for kernel writes.
    unsafe { write_cr0(read_cr0() | CR0_WP) };
    let wp_enabled = (read_cr0() & CR0_WP) != 0;

    // Enable IA32_EFER.NXE if NX is supported
    let nx_enabled = if f.nx {
        // SAFETY: CPUID verified NX support before setting IA32_EFER.NXE.
        unsafe {
            let efer = rdmsr(MSR_IA32_EFER);
            wrmsr(MSR_IA32_EFER, efer | EFER_NXE);
            (rdmsr(MSR_IA32_EFER) & EFER_NXE) != 0
        }
    } else {
        klog!(
            LogLevel::Warn,
            "cpu",
            "NX not supported by CPU; W^X execute disable inactive"
        );
        false
    };

    // Enable CR4.SMEP / CR4.SMAP where supported
    let mut cr4 = read_cr4();
    if f.smep {
        cr4 |= CR4_SMEP;
    } else {
        klog!(
            LogLevel::Warn,
            "cpu",
            "SMEP not supported by CPU; not enabled"
        );
    }
    if f.smap {
        cr4 |= CR4_SMAP;
    } else {
        klog!(
            LogLevel::Warn,
            "cpu",
            "SMAP not supported by CPU; not enabled"
        );
    }
    if f.smep || f.smap {
        // SAFETY: CPUID verified SMEP/SMAP support for each bit set in `cr4`.
        unsafe { write_cr4(cr4) };
    }
    let cr4_after = read_cr4();
    let smep_enabled = f.smep && (cr4_after & CR4_SMEP) != 0;
    let smap_enabled = f.smap && (cr4_after & CR4_SMAP) != 0;

    klog!(
        LogLevel::Info,
        "cpu",
        "Protections: CR0.WP={} EFER.NXE={} CR4.SMEP={} CR4.SMAP={}",
        wp_enabled,
        nx_enabled,
        smep_enabled,
        smap_enabled
    );

    let state = CpuSecurityState {
        nx_enabled,
        wp_enabled,
        smep_enabled,
        smap_enabled,
    };

    (info, state)
}
