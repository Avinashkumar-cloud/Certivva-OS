# ADR-0003: Language, Pinned Nightly Toolchain, and Kernel Target

- **Status:** Accepted
- **Date:** 2026-12-11
- **Deciders:** Certivva OS Lead Engineer (per Master Prompt v5 / V4 Spec Part 6.1)

## Problem
Certivva OS requires a memory-safe systems language, deterministic compiler behavior, and a freestanding `x86_64` kernel target that prevents SSE/FPU register corruption and red-zone stack corruption in interrupt contexts.

## Context
Stable Rust cannot yet build `core`/`alloc` from source (`-Z build-std=core,alloc`) for custom bare-metal targets or use certain low-level features (`naked_functions` / `abi_x86_interrupt` if needed).

## Alternatives
1. **C / C++:** Mature bare-metal support, but lacks compile-time memory/aliasing safety.
2. **Stable Rust + `x86_64-unknown-none`:** Avoids nightly, but lacks `build-std` customization for `kernel` code model (`0xFFFFFFFF80000000`) and custom target JSON flags.
3. **Rust with pinned nightly + custom target JSON (Chosen):** Pin a specific nightly date in `rust-toolchain.toml` with `rust-src` and `llvm-tools`, commit `Cargo.lock`, and define `targets/x86_64-certivva-kernel.json`.

## Decision
- Language: Rust (`#![no_std]`, `#![no_main]`), with assembly restricted to entry stub, context switch, syscall entry, and interrupt stubs.
- Toolchain: Pinned nightly in `rust-toolchain.toml` (initially `nightly-2025-02-01` or verified available nightly; exact date verified in M1.1 when toolchain is installed) with `rust-src` and `llvm-tools`.
- Target: `targets/x86_64-certivva-kernel.json` with `code-model: "kernel"`, `disable-redzone: true`, `panic-strategy: "abort"`, and soft-float / SIMD disabled (`-mmx,-sse,-sse2,+soft-float`, verified in M1.1).
- Lints: `#![forbid(unsafe_op_in_unsafe_fn)]`, `cargo clippy -- -D warnings`, `// SAFETY:` on every `unsafe` block.

## Trade-offs & Consequences
- **Performance:** Soft-float in kernel avoids saving/restoring XMM/AVX state on every syscall/interrupt.
- **Reliability:** Pinned nightly + committed `Cargo.lock` prevents upstream compiler churn from breaking builds.
- **Complexity:** Requires maintaining custom target JSON across Rust upgrades.

## Testing Implications
- Pure logic crates compile and test on host (`cargo test`).
- Kernel crate builds with `-Z build-std=core,alloc` and is verified via `llvm-objdump` to emit no SSE/XMM instructions (M1.1).

## Migration Path
When `build-std` and required bare-metal features stabilize, `rust-toolchain.toml` can move to pinned stable.

## Sources Inspected
- `docs/vision/NOVA-V4-full-spec.md` (Part 6.1, Part 7.4)
- `docs/research/survey.md` (Redox OS, Theseus OS)
