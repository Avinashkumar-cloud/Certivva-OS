//! Capability-checked asynchronous notification objects (`ObjectKind::Notification`).

use crate::{CapHandle, CapTable, ObjectKind, Rights};

/// Errors returned by notification operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifyError {
    InvalidNotification,
    PermissionDenied,
}

/// Bitmask-based asynchronous notification object.
#[derive(Debug, Clone, Copy)]
pub struct Notification {
    id: u64,
    pending: u64,
}

impl Notification {
    /// Creates a new notification object with `id` and no pending signals.
    pub const fn new(id: u64) -> Self {
        Self { id, pending: 0 }
    }

    /// Signals `bits` onto `self` using `cap` (requires `Rights::SIGNAL`).
    pub fn signal<const N: usize>(
        &mut self,
        caps: &CapTable<N>,
        cap: CapHandle,
        bits: u64,
    ) -> Result<u64, NotifyError> {
        let entry = caps.lookup(cap).ok_or(NotifyError::InvalidNotification)?;
        if entry.object.kind != ObjectKind::Notification || entry.object.id != self.id {
            return Err(NotifyError::InvalidNotification);
        }
        if !entry.rights.contains(Rights::SIGNAL) {
            return Err(NotifyError::PermissionDenied);
        }
        self.pending |= bits;
        Ok(self.pending)
    }

    /// Polls and clears all pending signal bits (requires `Rights::READ`).
    pub fn poll<const N: usize>(
        &mut self,
        caps: &CapTable<N>,
        cap: CapHandle,
    ) -> Result<u64, NotifyError> {
        let entry = caps.lookup(cap).ok_or(NotifyError::InvalidNotification)?;
        if entry.object.kind != ObjectKind::Notification || entry.object.id != self.id {
            return Err(NotifyError::InvalidNotification);
        }
        if !entry.rights.contains(Rights::READ) {
            return Err(NotifyError::PermissionDenied);
        }
        let bits = self.pending;
        self.pending = 0;
        Ok(bits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ObjectRef;

    #[test]
    fn signal_and_poll_coalesces_bits() {
        let mut caps: CapTable<4> = CapTable::new();
        let mut notif = Notification::new(7);
        let obj = ObjectRef {
            id: 7,
            kind: ObjectKind::Notification,
        };
        let sig_cap = caps.insert(obj, Rights::SIGNAL, 0).unwrap();
        let read_cap = caps.insert(obj, Rights::READ, 0).unwrap();

        assert_eq!(notif.signal(&caps, sig_cap, 0b0011).unwrap(), 0b0011);
        assert_eq!(notif.signal(&caps, sig_cap, 0b1010).unwrap(), 0b1011);
        assert_eq!(notif.poll(&caps, read_cap).unwrap(), 0b1011);
        assert_eq!(notif.poll(&caps, read_cap).unwrap(), 0);
    }

    #[test]
    fn signal_without_signal_right_denied() {
        let mut caps: CapTable<4> = CapTable::new();
        let mut notif = Notification::new(1);
        let read_cap = caps
            .insert(
                ObjectRef {
                    id: 1,
                    kind: ObjectKind::Notification,
                },
                Rights::READ,
                0,
            )
            .unwrap();
        assert_eq!(
            notif.signal(&caps, read_cap, 1).unwrap_err(),
            NotifyError::PermissionDenied
        );
    }

    #[test]
    fn poll_without_read_right_denied() {
        let mut caps: CapTable<4> = CapTable::new();
        let mut notif = Notification::new(1);
        let sig_cap = caps
            .insert(
                ObjectRef {
                    id: 1,
                    kind: ObjectKind::Notification,
                },
                Rights::SIGNAL,
                0,
            )
            .unwrap();
        assert_eq!(
            notif.poll(&caps, sig_cap).unwrap_err(),
            NotifyError::PermissionDenied
        );
    }
}
