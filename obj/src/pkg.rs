//! Transactional package registry (`INV-PKG-1`).

/// Errors returned by `PackageRegistry` operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PkgError {
    InvalidSignature,
    HashMismatch,
    RegistryFull,
    NotFound,
}

/// Package manifest metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackageManifest {
    pub id: u64,
    pub version: u64,
    pub payload_hash: u64,
    pub signature_ok: bool,
}

const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01b3;

/// Computes the FNV-1a 64-bit hash of a package payload.
pub fn hash_payload(bytes: &[u8]) -> u64 {
    let mut h = FNV_OFFSET_BASIS;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

/// Bounded transactional package registry (`INV-PKG-1`).
pub struct PackageRegistry<const N: usize> {
    slots: [Option<PackageManifest>; N],
}

impl<const N: usize> Default for PackageRegistry<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> PackageRegistry<N> {
    /// Creates an empty package registry.
    pub const fn new() -> Self {
        Self { slots: [None; N] }
    }

    /// Atomically installs or upgrades a package after verifying signature and payload hash.
    pub fn install_tx(
        &mut self,
        manifest: PackageManifest,
        payload: &[u8],
    ) -> Result<(), PkgError> {
        if !manifest.signature_ok {
            return Err(PkgError::InvalidSignature);
        }
        if hash_payload(payload) != manifest.payload_hash {
            return Err(PkgError::HashMismatch);
        }

        for slot in self.slots.iter_mut().flatten() {
            if slot.id == manifest.id {
                *slot = manifest;
                return Ok(());
            }
        }

        for slot in self.slots.iter_mut() {
            if slot.is_none() {
                *slot = Some(manifest);
                return Ok(());
            }
        }

        Err(PkgError::RegistryFull)
    }

    /// Removes an installed package by `id`.
    pub fn rollback(&mut self, id: u64) -> Result<(), PkgError> {
        for slot in self.slots.iter_mut() {
            if let Some(m) = slot
                && m.id == id
            {
                *slot = None;
                return Ok(());
            }
        }
        Err(PkgError::NotFound)
    }

    /// Returns the installed version of `id`, if present.
    pub fn installed_version(&self, id: u64) -> Option<u64> {
        self.slots
            .iter()
            .flatten()
            .find(|m| m.id == id)
            .map(|m| m.version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_tx_and_rollback_succeeds() {
        let mut reg: PackageRegistry<4> = PackageRegistry::new();
        let payload = b"certivva-pkg-v1";
        let manifest = PackageManifest {
            id: 1,
            version: 1,
            payload_hash: hash_payload(payload),
            signature_ok: true,
        };
        reg.install_tx(manifest, payload).unwrap();
        assert_eq!(reg.installed_version(1), Some(1));

        reg.rollback(1).unwrap();
        assert_eq!(reg.installed_version(1), None);
    }

    #[test]
    fn bad_hash_or_signature_rolls_back_cleanly() {
        let mut reg: PackageRegistry<4> = PackageRegistry::new();
        let payload = b"valid";
        let bad_sig = PackageManifest {
            id: 2,
            version: 1,
            payload_hash: hash_payload(payload),
            signature_ok: false,
        };
        assert_eq!(
            reg.install_tx(bad_sig, payload).unwrap_err(),
            PkgError::InvalidSignature
        );
        assert_eq!(reg.installed_version(2), None);

        let bad_hash = PackageManifest {
            id: 2,
            version: 1,
            payload_hash: 0xDEAD_BEEF,
            signature_ok: true,
        };
        assert_eq!(
            reg.install_tx(bad_hash, payload).unwrap_err(),
            PkgError::HashMismatch
        );
        assert_eq!(reg.installed_version(2), None);
    }
}
