//! Tamper-evident, hash-chained `no_std` audit log (`INV-AUDIT-1`).

/// Kind of security-relevant event recorded in the audit log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AuditEventKind {
    CapGrant = 1,
    CapRevoke = 2,
    ActorFault = 3,
    ObjWrite = 4,
    PolicyCheck = 5,
}

/// Single hash-chained audit record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuditEntry {
    pub seq: u64,
    pub kind: AuditEventKind,
    pub actor_id: u64,
    pub detail: u64,
    pub prev_hash: u64,
    pub hash: u64,
}

const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01b3;

fn fnv1a_step(mut hash: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

fn compute_entry_hash(
    prev_hash: u64,
    seq: u64,
    kind: AuditEventKind,
    actor_id: u64,
    detail: u64,
) -> u64 {
    let mut h = FNV_OFFSET_BASIS;
    h = fnv1a_step(h, &prev_hash.to_le_bytes());
    h = fnv1a_step(h, &seq.to_le_bytes());
    h = fnv1a_step(h, &[kind as u8]);
    h = fnv1a_step(h, &actor_id.to_le_bytes());
    h = fnv1a_step(h, &detail.to_le_bytes());
    h
}

/// Bounded hash-chained audit log (`INV-AUDIT-1`).
pub struct AuditLog<const N: usize> {
    entries: [Option<AuditEntry>; N],
    len: usize,
    head_hash: u64,
}

impl<const N: usize> Default for AuditLog<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> AuditLog<N> {
    /// Creates an empty audit log.
    pub const fn new() -> Self {
        Self {
            entries: [None; N],
            len: 0,
            head_hash: FNV_OFFSET_BASIS,
        }
    }

    /// Appends a new event to the hash-chained log.
    pub fn append(
        &mut self,
        kind: AuditEventKind,
        actor_id: u64,
        detail: u64,
    ) -> Option<&AuditEntry> {
        if self.len >= N {
            return None;
        }
        let seq = (self.len as u64) + 1;
        let prev_hash = self.head_hash;
        let hash = compute_entry_hash(prev_hash, seq, kind, actor_id, detail);
        let idx = self.len;
        self.entries[idx] = Some(AuditEntry {
            seq,
            kind,
            actor_id,
            detail,
            prev_hash,
            hash,
        });
        self.head_hash = hash;
        self.len += 1;
        self.entries[idx].as_ref()
    }

    /// Verifies the entire hash chain from genesis (`INV-AUDIT-1`).
    pub fn verify_chain(&self) -> bool {
        let mut expected_prev = FNV_OFFSET_BASIS;
        for (i, slot) in self.entries[..self.len].iter().enumerate() {
            let Some(entry) = slot else {
                return false;
            };
            if entry.seq != (i as u64) + 1 || entry.prev_hash != expected_prev {
                return false;
            }
            let recomputed = compute_entry_hash(
                entry.prev_hash,
                entry.seq,
                entry.kind,
                entry.actor_id,
                entry.detail,
            );
            if entry.hash != recomputed {
                return false;
            }
            expected_prev = entry.hash;
        }
        expected_prev == self.head_hash
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_and_verify_chain_succeeds() {
        let mut log: AuditLog<8> = AuditLog::new();
        log.append(AuditEventKind::CapGrant, 1, 0x10).unwrap();
        log.append(AuditEventKind::ObjWrite, 1, 0x20).unwrap();
        log.append(AuditEventKind::ActorFault, 2, 14).unwrap();
        assert!(log.verify_chain());
    }

    #[test]
    fn tampered_entry_fails_chain_verification() {
        let mut log: AuditLog<4> = AuditLog::new();
        log.append(AuditEventKind::CapGrant, 1, 0x10).unwrap();
        log.append(AuditEventKind::CapRevoke, 1, 0x10).unwrap();
        assert!(log.verify_chain());

        // Tamper with the first entry's detail field.
        if let Some(entry) = log.entries[0].as_mut() {
            entry.detail = 0x99;
        }
        assert!(!log.verify_chain());
    }
}
