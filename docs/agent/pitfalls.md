# Known Pitfalls (`docs/agent/pitfalls.md`)

Check this list before debugging low-level failures:

1. **Red zone:** Must be disabled (`"disable-redzone": true`) wherever interrupts can occur on the kernel stack.
2. **SSE / AVX in kernel:** No SSE/AVX in kernel code unless state is saved; `rustc` may emit SSE for `memcpy`-like operations if target features are misconfigured. Always verify with `llvm-objdump`.
3. **Stack alignment:** Keep 16-byte stack alignment at call sites, including in interrupt and syscall stubs.
4. **`swapgs` pairing:** Pair `swapgs` on entry/exit from user mode; syscall must switch to a kernel stack before touching kernel state.
5. **Interrupt-safe locking:** Disable interrupts while holding any lock that an interrupt handler also acquires; never allocate in an interrupt handler unless proven safe.
6. **Physical vs. HHDM access:** Page tables live in physical frames; access them through the HHDM offset, never by identity assumption.
7. **TLB invalidation:** Issue `invlpg` (or full CR3 reload) after mapping changes; SMP will require shootdowns after Gate 3.
8. **Limine requests:** Must be real `static` items in `.limine_requests` (`KEEP(*(.limine_requests))`) that the compiler/linker cannot optimize away.
9. **QEMU TCG vs. KVM:** Timing and some CPUID bits differ between TCG and KVM; always label which accelerator was used.
10. **QEMU `-no-shutdown` + `isa-debug-exit`:** On QEMU 11.1.0, passing `-no-shutdown` prevents `isa-debug-exit` (`0xf4`) from terminating the QEMU process (it pauses instead). Only pass `-no-shutdown` in interactive debug runs, never in automated `test-boot`.
11. **FAT32 minimum cluster count for OVMF:** UEFI `FatDxe` rejects FAT32 partitions with fewer than `65,525` clusters; `tools/xtask/src/esp.rs` uses a 64 MiB ESP (`~126,944` 512-byte clusters).
