# Certivva OS Documentation Index

Every document is listed with its current status and the date it was last checked against the codebase.

| Document | Purpose | Status | Last Checked |
|----------|---------|--------|--------------|
| [AGENTS.md](../AGENTS.md) | Always-loaded agent core rules, invariants, operating loop | Active | 2026-12-11 |
| [ROADMAP.md](../ROADMAP.md) | Release ladder and Phase 1–10 milestones | Active | 2026-12-11 |
| [STATUS.md](../STATUS.md) | Component status, evidence paths, and next steps | Active | 2026-12-11 |
| [docs/agent/HANDOFF.md](agent/HANDOFF.md) | Live session handoff, environment audit, next actions | Active | 2026-12-11 |
| [docs/agent/phase-1.md](agent/phase-1.md) | Phase 1 brief (M1.1–M1.12) and Gate 1 criteria | Active | 2026-12-11 |
| [docs/agent/pitfalls.md](agent/pitfalls.md) | Known low-level x86_64 & Rust bare-metal pitfalls | Active | 2026-12-11 |
| [docs/vision/NOVA-V4-full-spec.md](vision/NOVA-V4-full-spec.md) | Historical V4 master specification (reference; OS renamed to Certivva OS) | Reference | 2026-12-11 |
| [docs/architecture/open-questions.md](architecture/open-questions.md) | Spec contradictions and open technical questions | Active | 2026-12-11 |
| [docs/architecture/invariants.md](architecture/invariants.md) | Global invariants with enforcement and test mapping | Active | 2026-12-11 |
| [docs/architecture/risks.md](architecture/risks.md) | Project risk register, early signals, and fallbacks | Active | 2026-12-11 |
| [docs/architecture/dependencies.md](architecture/dependencies.md) | Pinned crates, tools, licenses, and checksums | Active | 2026-12-11 |
| [docs/research/survey.md](research/survey.md) | Primary specs & OS survey (seL4, Zircon, Genode, EROS, Redox, Theseus, Singularity, Barrelfish) | Active | 2026-12-11 |
| [docs/research/verified-facts.md](research/verified-facts.md) | Hardware/protocol facts verified against primary specs | Active | 2026-12-11 |
| [docs/decisions/ADR-0001-kernel-architecture.md](decisions/ADR-0001-kernel-architecture.md) | Radical object-capability microkernel | Accepted | 2026-12-11 |
| [docs/decisions/ADR-0002-boot-method.md](decisions/ADR-0002-boot-method.md) | UEFI boot via Limine protocol | Accepted | 2026-12-11 |
| [docs/decisions/ADR-0003-language-and-toolchain.md](decisions/ADR-0003-language-and-toolchain.md) | Rust pinned nightly + custom target JSON | Accepted | 2026-12-11 |
| [docs/decisions/ADR-0004-build-and-test-system.md](decisions/ADR-0004-build-and-test-system.md) | `justfile` + `tools/xtask` build/test system | Accepted | 2026-12-11 |
| [docs/decisions/ADR-0005-licensing.md](decisions/ADR-0005-licensing.md) | Dual MIT / Apache-2.0 license | Accepted | 2026-12-11 |
| [docs/decisions/ADR-0006-bootinfo-contract.md](decisions/ADR-0006-bootinfo-contract.md) | Certivva-owned `BootInfo` contract | Accepted | 2026-12-11 |

- [Desktop View Implementation Plan](design/DESKTOP_VIEW_PLAN.md) — Native Rust framebuffer desktop view plan (D1–D4)
