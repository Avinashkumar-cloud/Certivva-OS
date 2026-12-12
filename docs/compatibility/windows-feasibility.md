# Windows Compatibility Feasibility (Phase 8 Research)

- **Scope:** Research-only assessment of running Windows PE/COFF binaries on Certivva OS via an isolated compatibility actor (zero kernel changes).
- **PE/COFF & Relocation:** Standard x86_64 PE32+ headers, section mapping, and base relocations are straightforward in a userspace loader actor.
- **NT Native vs Win32 API Surface:** Win32 (`kernel32.dll`, `user32.dll`, `gdi32.dll`) is vast; only a minimal NT/console subset is tractable without Wine-scale effort.
- **Process / Thread / SEH / TLS:** Windows x64 Structured Exception Handling (`.pdata`/unwind tables) and `GS`-relative TEB/PEB + TLS slots require dedicated actor runtime support.
- **Near-Term Conclusion:** Infeasible for general Win32 GUI/CRT/.NET apps in Phase 8; prioritize WASM/WASI first, then static Linux ELF syscall translation.
