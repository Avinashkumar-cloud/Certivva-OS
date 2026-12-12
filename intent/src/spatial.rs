//! Spatial workspace surface manager with light-theme default and direct manual control.

use certivva_cap::CapHandle;

/// Workspace color theme (default: `Light`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

/// 2D rectangle in workspace coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    /// Returns `true` if `(px, py)` lies within `self`.
    pub const fn contains(self, px: i32, py: i32) -> bool {
        px >= self.x
            && py >= self.y
            && px < self.x.saturating_add(self.w as i32)
            && py < self.y.saturating_add(self.h as i32)
    }
}

/// Capability-bound spatial surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Surface {
    pub id: u64,
    pub bounds: Rect,
    pub z_order: u32,
    pub focused: bool,
    pub cap: CapHandle,
}

/// Bounded spatial workspace supporting direct manual focus and movement.
pub struct SpatialWorkspace<const N: usize> {
    theme: Theme,
    surfaces: [Option<Surface>; N],
    next_z: u32,
}

impl<const N: usize> Default for SpatialWorkspace<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> SpatialWorkspace<N> {
    /// Creates a new spatial workspace with the default `Theme::Light`.
    pub const fn new() -> Self {
        Self {
            theme: Theme::Light,
            surfaces: [None; N],
            next_z: 1,
        }
    }

    /// Returns the active workspace theme.
    pub const fn theme(&self) -> Theme {
        self.theme
    }

    /// Returns the array of surface slots for compositor rendering.
    pub const fn surfaces(&self) -> &[Option<Surface>; N] {
        &self.surfaces
    }

    /// Opens a new surface bound to `cap`.
    pub fn open_surface(&mut self, id: u64, bounds: Rect, cap: CapHandle) -> Option<usize> {
        for (idx, slot) in self.surfaces.iter_mut().enumerate() {
            if slot.is_none() {
                let z = self.next_z;
                self.next_z += 1;
                *slot = Some(Surface {
                    id,
                    bounds,
                    z_order: z,
                    focused: false,
                    cap,
                });
                return Some(idx);
            }
        }
        None
    }

    /// Direct manual pointer hit-test: focuses the topmost surface at `(px, py)`.
    pub fn focus_at(&mut self, px: i32, py: i32) -> Option<u64> {
        let mut best_idx: Option<usize> = None;
        let mut best_z = 0u32;
        for (idx, slot) in self.surfaces.iter().enumerate() {
            if let Some(s) = slot
                && s.bounds.contains(px, py)
                && s.z_order >= best_z
            {
                best_z = s.z_order;
                best_idx = Some(idx);
            }
        }
        let target = best_idx?;
        let new_z = self.next_z;
        self.next_z += 1;
        for (idx, slot) in self.surfaces.iter_mut().enumerate() {
            if let Some(s) = slot {
                s.focused = idx == target;
                if idx == target {
                    s.z_order = new_z;
                }
            }
        }
        self.surfaces[target].map(|s| s.id)
    }

    /// Moves surface `id` by `(dx, dy)`.
    pub fn move_surface(&mut self, id: u64, dx: i32, dy: i32) -> bool {
        for slot in self.surfaces.iter_mut().flatten() {
            if slot.id == id {
                slot.bounds.x = slot.bounds.x.saturating_add(dx);
                slot.bounds.y = slot.bounds.y.saturating_add(dy);
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use certivva_cap::{CapTable, ObjectKind, ObjectRef, Rights};

    #[test]
    fn default_theme_is_light() {
        let ws: SpatialWorkspace<4> = SpatialWorkspace::new();
        assert_eq!(ws.theme(), Theme::Light);
    }

    #[test]
    fn hit_test_selects_topmost_surface_and_moves() {
        let mut caps: CapTable<4> = CapTable::new();
        let cap = caps
            .insert(
                ObjectRef {
                    id: 1,
                    kind: ObjectKind::Endpoint,
                },
                Rights::WRITE,
                0,
            )
            .unwrap();
        let mut ws: SpatialWorkspace<4> = SpatialWorkspace::new();
        ws.open_surface(
            1,
            Rect {
                x: 0,
                y: 0,
                w: 100,
                h: 100,
            },
            cap,
        )
        .unwrap();
        ws.open_surface(
            2,
            Rect {
                x: 20,
                y: 20,
                w: 100,
                h: 100,
            },
            cap,
        )
        .unwrap();

        assert_eq!(ws.focus_at(50, 50), Some(2));
        assert!(ws.move_surface(2, 10, -5));
        assert_eq!(ws.focus_at(125, 25), Some(2));
    }
}
