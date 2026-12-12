# ADR-0004: Build, Image, and Test System (`just` + `cargo xtask`)

- **Status:** Accepted
- **Date:** 2026-12-11
- **Deciders:** Certivva OS Lead Engineer (per Master Prompt v5 / V4 Spec Part 6.2)

## Problem
Certivva OS needs a single, deterministic, cross-platform (Windows & Linux) build, ESP image creation, QEMU+OVMF execution, and automated gate-verification entry point without requiring root privileges or POSIX-only tools like `mtools`/`xorriso` for dev builds.

## Context
The host environment is Windows without `mtools`, `xorriso`, or `just` pre-installed. Master Prompt v5 specifies `just test` as the standard command interface, while V4 Part 6.2 allows `just` or `cargo xtask`.

## Alternatives
1. **Shell scripts + `mtools`/`xorriso`:** Fragile on Windows PowerShell and requires external binaries.
2. **`cargo xtask` only:** Works everywhere with Rust, but diverges from `just test` in Master Prompt v5.
3. **`justfile` delegating to `tools/xtask` (Chosen):** `just` provides the canonical top-level targets (`build`, `image`, `run`, `run-debug`, `test`, `test-host`, `test-kernel`, `test-boot`, `lint`, `fmt-check`, `doc`, `gate`, `clean`), while `tools/xtask` implements portable Rust logic (FAT32 ESP image generation, QEMU+OVMF invocation, serial log capture, `evidence/<date>/gate-N.json` generation).

## Decision
Use `justfile` as the primary developer/CI interface, backed by `tools/xtask` in Rust.

## Trade-offs & Consequences
- **Reliability:** Deterministic FAT32 ESP generation in Rust eliminates host tool discrepancies and root requirements.
- **Complexity:** Small upfront `xtask` crate to maintain, but keeps all build/test logic type-safe and testable.

## Testing Implications
- `just fmt-check`, `just lint`, `just test-host`, `just test-boot`, `just gate 1`.
- QEMU configured with `-serial stdio` (or file), `-device isa-debug-exit,iobase=0xf4,iosize=0x04`, `-display none` in CI/test mode.

## Migration Path
If `just` is unavailable on a developer's Windows machine, every `just <target>` recipe maps 1:1 to `cargo xtask <target>`.

## Sources Inspected
- `docs/vision/NOVA-V4-full-spec.md` (Part 6.2, Part 18.2)
- `NOVA_OS_Antigravity_Master_Prompt_v5` (DEFAULTS, OPERATING LOOP)
