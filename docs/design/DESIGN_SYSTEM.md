# CERTIVVAA OS Design System (*Clarity with Presence*)

## 1. Tokens
- **Colors (Light-First):** `brand.primary` (`#2563EB`), `brand.deep` (`#173B73`), `brand.cyan` (`#06B6D4`), `surface.base` (`#FFFFFF`), `surface.canvas` (`#F5F8FC`), `text.primary` (`#172033`), `text.secondary` (`#64748B`), `border.default` (`#E2E8F0`).
- **Spacing Grid:** 4pt / 8pt base (`4, 8, 12, 16, 24, 32, 48`).
- **Corner Radii:** `4px` (controls), `8px` (cards/surfaces), `12px` (dialogs/Beam).
- **Motion:** `120ms` (micro), `200ms` (standard), `320ms` (large transitions); respects `Reduce motion`.

## 2. Signature Surfaces
- **Constellation Workspace:** Spatial canvas of object nodes and relationship edges (`certivva-intent::spatial`).
- **Beam:** Keyboard-first command & object search (`certivva-intent::experience::BeamIndex`).
- **Pulse:** Live, honest system health strip (no simulated metrics).
- **Permission Lens:** Plain-language capability inspection & one-click revoke (`certivva-intent::experience::PermissionLens`).
