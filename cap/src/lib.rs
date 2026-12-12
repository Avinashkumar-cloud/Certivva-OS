//! Object-capability model (`Capability = ObjectRef + Rights + Badge + Generation`)
//! and bounded `no_std` capability table with attenuation and subtree revocation.

#![no_std]
#![forbid(unsafe_op_in_unsafe_fn)]

pub mod ipc;
pub mod notify;

/// Capability rights bitmask (`INV-CAP-3`: derivation never amplifies rights).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rights(u32);

impl Rights {
    pub const NONE: Self = Self(0);
    pub const READ: Self = Self(1 << 0);
    pub const WRITE: Self = Self(1 << 1);
    pub const GRANT: Self = Self(1 << 2);
    pub const REVOKE: Self = Self(1 << 3);
    pub const SIGNAL: Self = Self(1 << 4);
    pub const MAP: Self = Self(1 << 5);
    pub const ALL: Self = Self(0b11_1111);

    /// Creates a `Rights` value from raw bits.
    pub const fn from_bits(bits: u32) -> Self {
        Self(bits & Self::ALL.0)
    }

    /// Returns the raw bits.
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Returns `true` if `self` contains all bits in `other`.
    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    /// Attenuates `self` by `mask` (`self & mask`), never amplifying rights.
    pub const fn attenuate(self, mask: Self) -> Self {
        Self(self.0 & mask.0)
    }
}

/// Kernel object kind referenced by a capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectKind {
    Endpoint,
    Memory,
    Notification,
    Task,
}

/// Reference to a kernel object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectRef {
    pub id: u64,
    pub kind: ObjectKind,
}

/// Unforgeable capability descriptor: `ObjectRef + Rights + Badge + Generation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capability {
    pub object: ObjectRef,
    pub rights: Rights,
    pub badge: u64,
    pub generation: u32,
}

/// Opaque capability handle (`index` + `generation` to detect stale handles).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapHandle {
    pub index: usize,
    pub generation: u32,
}

#[derive(Debug, Clone, Copy)]
struct CapSlot {
    cap: Option<Capability>,
    parent: Option<usize>,
    generation: u32,
}

impl CapSlot {
    const fn empty() -> Self {
        Self {
            cap: None,
            parent: None,
            generation: 1,
        }
    }
}

/// Bounded `no_std` capability table supporting insertion, attenuation, and subtree revocation.
pub struct CapTable<const N: usize> {
    slots: [CapSlot; N],
}

impl<const N: usize> Default for CapTable<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> CapTable<N> {
    /// Creates an empty capability table.
    pub const fn new() -> Self {
        Self {
            slots: [CapSlot::empty(); N],
        }
    }

    /// Inserts a root capability and returns its opaque handle.
    pub fn insert(&mut self, object: ObjectRef, rights: Rights, badge: u64) -> Option<CapHandle> {
        for (idx, slot) in self.slots.iter_mut().enumerate() {
            if slot.cap.is_none() {
                let generation = slot.generation;
                slot.cap = Some(Capability {
                    object,
                    rights,
                    badge,
                    generation,
                });
                slot.parent = None;
                return Some(CapHandle {
                    index: idx,
                    generation,
                });
            }
        }
        None
    }

    /// Looks up a capability by handle, returning `None` if revoked or out of bounds.
    pub fn lookup(&self, handle: CapHandle) -> Option<&Capability> {
        let slot = self.slots.get(handle.index)?;
        if slot.generation != handle.generation {
            return None;
        }
        slot.cap.as_ref()
    }

    /// Derives a child capability from `parent`, attenuating rights with `mask`.
    /// Never amplifies rights (`INV-CAP-3`).
    pub fn derive(&mut self, parent: CapHandle, mask: Rights, badge: u64) -> Option<CapHandle> {
        let parent_cap = *self.lookup(parent)?;
        let new_rights = parent_cap.rights.attenuate(mask);
        for (idx, slot) in self.slots.iter_mut().enumerate() {
            if slot.cap.is_none() {
                let generation = slot.generation;
                slot.cap = Some(Capability {
                    object: parent_cap.object,
                    rights: new_rights,
                    badge,
                    generation,
                });
                slot.parent = Some(parent.index);
                return Some(CapHandle {
                    index: idx,
                    generation,
                });
            }
        }
        None
    }

    /// Revokes `handle` and all capabilities derived from it (`INV-CAP-4`).
    pub fn revoke(&mut self, handle: CapHandle) -> bool {
        if self.lookup(handle).is_none() {
            return false;
        }
        self.revoke_index(handle.index);
        true
    }

    fn revoke_index(&mut self, target_idx: usize) {
        // First invalidate any children whose parent is `target_idx`.
        for idx in 0..N {
            if self.slots[idx].cap.is_some() && self.slots[idx].parent == Some(target_idx) {
                self.revoke_index(idx);
            }
        }
        self.slots[target_idx].cap = None;
        self.slots[target_idx].parent = None;
        self.slots[target_idx].generation = self.slots[target_idx].generation.wrapping_add(1);
        if self.slots[target_idx].generation == 0 {
            self.slots[target_idx].generation = 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_attenuates_rights_never_amplifies() {
        let mut table: CapTable<8> = CapTable::new();
        let obj = ObjectRef {
            id: 42,
            kind: ObjectKind::Endpoint,
        };
        let root = table.insert(obj, Rights::READ, 0).expect("insert root");
        let child = table
            .derive(
                root,
                Rights::from_bits(Rights::READ.bits() | Rights::WRITE.bits()),
                7,
            )
            .expect("derive child");

        let child_cap = table.lookup(child).expect("lookup child");
        assert_eq!(child_cap.rights, Rights::READ);
        assert!(!child_cap.rights.contains(Rights::WRITE));
        assert_eq!(child_cap.badge, 7);
    }

    #[test]
    fn revoke_invalidates_subtree_and_bumps_generation() {
        let mut table: CapTable<8> = CapTable::new();
        let obj = ObjectRef {
            id: 99,
            kind: ObjectKind::Memory,
        };
        let root = table.insert(obj, Rights::ALL, 0).expect("insert root");
        let child = table.derive(root, Rights::READ, 1).expect("derive child");
        let grandchild = table
            .derive(child, Rights::READ, 2)
            .expect("derive grandchild");

        assert!(table.revoke(root));
        assert!(table.lookup(root).is_none());
        assert!(table.lookup(child).is_none());
        assert!(table.lookup(grandchild).is_none());
        assert!(!table.revoke(root));
    }
}
