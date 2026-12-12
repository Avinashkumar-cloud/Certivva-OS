# ADR-0005: Project Licensing (Dual MIT / Apache-2.0)

- **Status:** Accepted (confirmed by human 2026-12-11)
- **Date:** 2026-12-11
- **Deciders:** Certivva OS Lead Engineer & Project Owner

## Problem
Certivva OS needs a clear open-source license policy from Session 0 so all crates, docs, and third-party dependencies (`dependencies.md`) have compatible licensing.

## Context
Part 4.6 notes that choosing the license is a decision where the human should be consulted if uncertain, while Part 5.5 lists `license` as a required Session 0 ADR. The Rust ecosystem overwhelmingly uses dual `MIT OR Apache-2.0`.

## Alternatives
1. **Dual `MIT OR Apache-2.0` (Proposed Default):** Standard across the Rust `no_std` ecosystem; compatible with virtually all permissive crates (`spin`, `bitflags`, `x86_64`, `limine`).
2. **GPLv3 / AGPLv3:** Strong copyleft, but creates friction for SDK/userspace ecosystem adoption and permissive crate integration.
3. **MIT only / Apache-2.0 only:** Simpler single text, but lacks Apache-2.0 patent grant (MIT-only) or universal permissive compatibility (Apache-only).

## Decision
Propose dual **MIT OR Apache-2.0** for Certivva OS workspace crates, matching standard Rust ecosystem conventions, pending human confirmation.

## Trade-offs & Consequences
- **Legal/Supply-Chain:** Clean compatibility with Rust `no_std` crates; every dependency's license is tracked in `docs/architecture/dependencies.md`.

## Testing Implications
- `cargo deny check licenses` (when `cargo-deny` is available) can enforce allowlisted licenses automatically.

## Migration Path
Before any public release or external contributions, the human owner can confirm `MIT OR Apache-2.0` or replace `LICENSE` via a superseding ADR.

## Sources Inspected
- `docs/vision/NOVA-V4-full-spec.md` (Part 4.6, Part 4.8, Part 5.5)
