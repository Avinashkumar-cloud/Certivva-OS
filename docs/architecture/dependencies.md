# Dependencies & Tooling Provenance

Every crate, bootloader binary, and tool version must be pinned and recorded here with its license, source, and verification status.

## Host Toolchain & Build Tools
| Tool | Pinned / Observed Version | Source | Status |
|------|---------------------------|--------|--------|
| `rustup` | `1.29.1` | https://rustup.rs/ | Installed |
| `rustc` / `cargo` (nightly) | Pinned in `rust-toolchain.toml` (`nightly-2026-08-01`) | `rustup` | Pending user-local install |
| `just` | Latest stable | `cargo install just` | Pending user-local install |
| `qemu-system-x86_64` + OVMF | `QEMU 11.1.0` + `edk2-x86_64-code.fd` | WinGet (`SoftwareFreedomConservancy.QEMU`) | Installed (`C:\Program Files\qemu\`) |

## Bootloader Binary
| Artifact | Version / Branch | SHA-256 | Source URL |
|----------|------------------|---------|------------|
| `boot/limine/BOOTX64.EFI` | Limine `v8.x-binary` | `51CA2B20ED14BBC678A396CDFB0C1D941ACBC155CABEBC9BFAFABE4CDAE1BE73` | https://github.com/limine-bootloader/limine/raw/v8.x-binary/BOOTX64.EFI |

## Workspace Crates
*(To be populated as crates are added starting in M1.1; `Cargo.lock` will be committed.)*
