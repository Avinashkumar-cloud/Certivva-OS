# Certivva OS Risk Register

| Risk | Early Signal | Mitigation / Fallback |
|------|--------------|-----------------------|
| Capability revocation too complex or slow | Revocation tests fail or $O(n^2)$ behavior | Switch to indirection/forwarder objects (ADR) |
| IPC too slow for services | Round-trip regressions, UI stutter | Shared-memory `MemoryObject` rings + notifications; batch messages |
| Object store crash bugs | Crash simulator finds torn states | Simplify to append-only log + checkpoints before adding features |
| Driver scope explosion | `virtio` work stalls other phases | Restrict to `virtio` + PS/2 + GOP until Gate 6 |
| Compositor performance in software | Frame time spikes | Damage-rect tightening, dirty tiles; GPU stays research |
| Local AI inference infeasible | Memory or CPU exceeds test profile | Remote-optional + non-AI fallbacks (required by design) |
| Scope creep into compat layers | Work starts before Gate 6 | Enforce deferral register (`NOVA-V4-full-spec.md` Part 2.5) |
| Context loss across sessions | Repeated rediscovery of decisions | `HANDOFF.md`, ADRs, `pitfalls.md` discipline |
