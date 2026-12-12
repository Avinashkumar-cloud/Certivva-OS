# ADR-0007: Identity Migration to CERTIVVAA OS

- **Status:** ACCEPTED
- **Date:** 2026-12-12

## Context
The project was originally prototyped under the working name NOVA OS (`docs/vision/NOVA-V4-full-spec.md`) and later spelled `Certivva OS` in early crates. Its permanent official product name is **CERTIVVAA OS** (two V's, two A's).

## Decision
1. All user-facing interfaces, boot screens, documentation, and branding assets use **CERTIVVAA OS**.
2. Historical records (e.g., `docs/vision/NOVA-V4-full-spec.md`) are preserved and marked as historical ("formerly NOVA OS").
3. Existing technical crate/symbol identifiers (`certivva-boot`, `certivva-cap`, `certivva-compat`, `certivva-intent`, `certivva-mem`, `certivva-obj`, `certivva-sched`, `certivva-kernel`, `CERTIVVA-TEST:`, `CERTIVVA-BOOT:`) are preserved to avoid breaking ABI/build scripts.
4. `tools/check_branding.ps1` enforces the exact **CERTIVVAA OS** spelling in user-facing strings and blocks unintended `NOVA OS` or `CERTIVA`/`CERTIVAA`/`CERTIVVA OS` typos.
