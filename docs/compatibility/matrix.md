# Certivva OS Compatibility Matrix (Phase 8)

| Environment / Workload | Status | Evidence | Known Gaps |
|------------------------|--------|----------|------------|
| Native Certivva Actors (`no_std` + `certivva-cap`) | `PARTIAL` | `cargo test --workspace` (51 tests) | Ring 3 ELF loader & `BLK-001` `test-boot` exit |
| WASM / WASI (`certivva-compat::wasi`) | `PARTIAL` | `cargo test --workspace` (fuel + `fd_write` cap checks) | Full `wasmi` bytecode execution actor deferred |
| Linux Userspace (`certivva-compat::linux`) | `PARTIAL` | `cargo test --workspace` (`read`/`write`/`exit` + `ENOSYS`) | Static ELF loader, `fork`/`clone`, signals, `/proc`, `futex`, `epoll` unsupported |
| Windows PE/COFF (research only) | `UNSUPPORTED` | `docs/compatibility/windows-feasibility.md` | Feasibility research only; out of scope for near-term runtime |
