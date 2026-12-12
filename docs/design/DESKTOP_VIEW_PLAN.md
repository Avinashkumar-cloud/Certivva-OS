# CERTIVVAA OS — Native Desktop View Implementation Plan

**Reference:** `certivva-os-desktop-frontend.zip` (visual layout & interaction reference only; **implemented natively in Rust** on the 32bpp linear framebuffer, never HTML/Electron).

## 1. Visual & Spatial Architecture
- **Light-First Canvas (`#F5F8FC`):** Full-screen 32bpp framebuffer canvas with top Pulse/Status bar, Constellation/Desktop surface area, and optional Handoff Dock.
- **Window / Surface Chrome (`certivva-intent::spatial` + `kernel/src/fb.rs`):**
  - Rounded/bordered white surfaces (`#FFFFFF`, border `#E2E8F0`), focused (`#2563EB`) vs unfocused (`#E2E8F0`) titlebars, close/minimize/focus controls, and drag-to-move hit-testing.
- **Beam Command Bar (`certivva-intent::experience::BeamIndex`):**
  - Centered overlay triggered by hotkey, fuzzy-searching objects, apps, and system actions.
- **Permission Lens (`certivva-intent::experience::PermissionLens`):**
  - Per-surface capability inspector showing `READ` / `WRITE` / `GRANT` in plain language with one-click revoke.

## 2. Milestones (Integrated into Main Plan)
1. **D1 — Framebuffer Compositor & Chrome:** Render multi-surface light-theme desktop with titlebars, borders, and top Pulse strip in `kernel/src/fb.rs`.
2. **D2 — Input & Direct Manipulation:** Wire PS/2 or VirtIO keyboard/mouse events to `SpatialWorkspace::focus_at` and `move_surface`.
3. **D3 — Beam & Permission Lens Overlay:** Render centered Beam search bar and Permission Lens drawer over the active workspace.
4. **D4 — Native Tier-1 Apps:** Connect File/Object Explorer (`certivva-obj`), System Monitor (`certivva-sched` + `certivva-mem`), and Terminal (`serial`/console) as capability-scoped Ring 3 surfaces.
