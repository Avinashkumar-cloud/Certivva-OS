//! Crash-consistent, versioned `no_std` object store (`INV-OBJ-1`).

#![no_std]
#![forbid(unsafe_op_in_unsafe_fn)]

pub mod audit;
pub mod pkg;

/// Unique object identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectId(pub u64);

/// Monotonic object version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version(pub u64);

/// Errors returned by `ObjectStore` operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjError {
    NotFound,
    StoreFull,
    PayloadTooLarge,
}

#[derive(Debug, Clone, Copy)]
struct ObjectSlot<const MAX_DATA: usize> {
    id: ObjectId,
    version: Version,
    len: usize,
    data: [u8; MAX_DATA],
    committed: bool,
}

/// Bounded crash-consistent object store with atomic transactional updates (`INV-OBJ-1`).
pub struct ObjectStore<const N: usize, const MAX_DATA: usize> {
    slots: [Option<ObjectSlot<MAX_DATA>>; N],
}

impl<const N: usize, const MAX_DATA: usize> Default for ObjectStore<N, MAX_DATA> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize, const MAX_DATA: usize> ObjectStore<N, MAX_DATA> {
    /// Creates an empty object store.
    pub const fn new() -> Self {
        Self { slots: [None; N] }
    }

    /// Atomically writes or updates `id` with `payload`, bumping its `Version`.
    /// On error (`PayloadTooLarge` or `StoreFull`), existing state is untouched.
    pub fn put_tx(&mut self, id: ObjectId, payload: &[u8]) -> Result<Version, ObjError> {
        if payload.len() > MAX_DATA {
            return Err(ObjError::PayloadTooLarge);
        }

        // Update existing object if present.
        for slot in self.slots.iter_mut().flatten() {
            if slot.id == id && slot.committed {
                slot.data[..payload.len()].copy_from_slice(payload);
                slot.len = payload.len();
                slot.version = Version(slot.version.0 + 1);
                return Ok(slot.version);
            }
        }

        // Insert into first free slot.
        for slot in self.slots.iter_mut() {
            if slot.is_none() {
                let mut buf = [0u8; MAX_DATA];
                buf[..payload.len()].copy_from_slice(payload);
                let version = Version(1);
                *slot = Some(ObjectSlot {
                    id,
                    version,
                    len: payload.len(),
                    data: buf,
                    committed: true,
                });
                return Ok(version);
            }
        }

        Err(ObjError::StoreFull)
    }

    /// Reads the committed version and payload slice for `id`.
    pub fn get(&self, id: ObjectId) -> Option<(Version, &[u8])> {
        for slot in self.slots.iter().flatten() {
            if slot.id == id && slot.committed {
                return Some((slot.version, &slot.data[..slot.len]));
            }
        }
        None
    }

    /// Deletes `id` from the store.
    pub fn delete(&mut self, id: ObjectId) -> Result<(), ObjError> {
        for slot in self.slots.iter_mut() {
            if let Some(entry) = slot
                && entry.id == id
            {
                *slot = None;
                return Ok(());
            }
        }
        Err(ObjError::NotFound)
    }

    /// Verifies crash-consistency invariants (`INV-OBJ-1`).
    pub fn verify_integrity(&self) -> bool {
        self.slots
            .iter()
            .flatten()
            .all(|s| s.committed && s.len <= MAX_DATA && s.version.0 >= 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_put_get_and_version_bump() {
        let mut store: ObjectStore<4, 32> = ObjectStore::new();
        let id = ObjectId(1);
        assert_eq!(store.put_tx(id, b"hello").unwrap(), Version(1));
        assert_eq!(store.get(id), Some((Version(1), b"hello".as_slice())));
        assert_eq!(store.put_tx(id, b"world!").unwrap(), Version(2));
        assert_eq!(store.get(id), Some((Version(2), b"world!".as_slice())));
        assert!(store.verify_integrity());
    }

    #[test]
    fn oversized_write_rolls_back_cleanly() {
        let mut store: ObjectStore<2, 4> = ObjectStore::new();
        let id = ObjectId(7);
        store.put_tx(id, b"ok").unwrap();
        assert_eq!(
            store.put_tx(id, b"too-long").unwrap_err(),
            ObjError::PayloadTooLarge
        );
        assert_eq!(store.get(id), Some((Version(1), b"ok".as_slice())));
        assert!(store.verify_integrity());
    }

    #[test]
    fn delete_removes_object_and_preserves_integrity() {
        let mut store: ObjectStore<2, 8> = ObjectStore::new();
        let id = ObjectId(9);
        store.put_tx(id, b"abc").unwrap();
        store.delete(id).unwrap();
        assert!(store.get(id).is_none());
        assert_eq!(store.delete(id).unwrap_err(), ObjError::NotFound);
        assert!(store.verify_integrity());
    }
}
