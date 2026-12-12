//! Bounded capability-checked IPC endpoints (`INV-IPC-1..3`).

use crate::{CapHandle, CapTable, ObjectKind, Rights};

/// Errors returned by IPC endpoint operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpcError {
    PermissionDenied,
    GrantRequired,
    QueueFull,
    QueueEmpty,
    InvalidEndpoint,
    InvalidCap,
}

/// Fixed-size IPC message with an unforgeable sender badge and optional capability transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Message {
    pub badge: u64,
    pub words: [u64; 4],
    pub cap: Option<CapHandle>,
}

impl Message {
    /// Creates a new message with `words` and an optional capability handle.
    pub const fn new(words: [u64; 4], cap: Option<CapHandle>) -> Self {
        Self {
            badge: 0,
            words,
            cap,
        }
    }
}

/// Bounded FIFO IPC endpoint (`INV-IPC-3`).
pub struct Endpoint<const CAP: usize> {
    id: u64,
    queue: [Option<Message>; CAP],
    head: usize,
    tail: usize,
    len: usize,
}

impl<const CAP: usize> Endpoint<CAP> {
    /// Creates an empty bounded endpoint for `id`.
    pub const fn new(id: u64) -> Self {
        Self {
            id,
            queue: [None; CAP],
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    /// Returns the number of queued messages.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the endpoint queue is empty.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Sends `msg` to `self` using `ep_cap` from `sender_caps`, atomically
    /// transferring any attached capability (requiring `Rights::GRANT`) into `receiver_caps`.
    pub fn send<const SN: usize, const RN: usize>(
        &mut self,
        sender_caps: &CapTable<SN>,
        ep_cap: CapHandle,
        mut msg: Message,
        receiver_caps: &mut CapTable<RN>,
    ) -> Result<(), IpcError> {
        let cap = sender_caps
            .lookup(ep_cap)
            .ok_or(IpcError::InvalidEndpoint)?;
        if cap.object.kind != ObjectKind::Endpoint || cap.object.id != self.id {
            return Err(IpcError::InvalidEndpoint);
        }
        if !cap.rights.contains(Rights::WRITE) {
            return Err(IpcError::PermissionDenied);
        }
        if self.len >= CAP {
            return Err(IpcError::QueueFull);
        }

        if let Some(xfer_handle) = msg.cap {
            let xfer_cap = sender_caps
                .lookup(xfer_handle)
                .ok_or(IpcError::InvalidCap)?;
            if !xfer_cap.rights.contains(Rights::GRANT) {
                return Err(IpcError::GrantRequired);
            }
            let new_handle = receiver_caps
                .insert(xfer_cap.object, xfer_cap.rights, xfer_cap.badge)
                .ok_or(IpcError::QueueFull)?;
            msg.cap = Some(new_handle);
        }

        msg.badge = cap.badge;
        self.queue[self.tail] = Some(msg);
        self.tail = (self.tail + 1) % CAP;
        self.len += 1;
        Ok(())
    }

    /// Receives the next message from `self` using `ep_cap` from `receiver_caps`.
    pub fn recv<const RN: usize>(
        &mut self,
        receiver_caps: &CapTable<RN>,
        ep_cap: CapHandle,
    ) -> Result<Message, IpcError> {
        let cap = receiver_caps
            .lookup(ep_cap)
            .ok_or(IpcError::InvalidEndpoint)?;
        if cap.object.kind != ObjectKind::Endpoint || cap.object.id != self.id {
            return Err(IpcError::InvalidEndpoint);
        }
        if !cap.rights.contains(Rights::READ) {
            return Err(IpcError::PermissionDenied);
        }
        if self.len == 0 {
            return Err(IpcError::QueueEmpty);
        }

        let msg = self.queue[self.head].take().ok_or(IpcError::QueueEmpty)?;
        self.head = (self.head + 1) % CAP;
        self.len -= 1;
        Ok(msg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ObjectRef;

    #[test]
    fn send_and_recv_with_badge_and_cap_transfer() {
        let mut sender_caps: CapTable<8> = CapTable::new();
        let mut receiver_caps: CapTable<8> = CapTable::new();
        let mut ep: Endpoint<4> = Endpoint::new(10);

        let ep_obj = ObjectRef {
            id: 10,
            kind: ObjectKind::Endpoint,
        };
        let send_cap = sender_caps
            .insert(ep_obj, Rights::WRITE, 0xBEEF)
            .expect("insert send_cap");
        let recv_cap = receiver_caps
            .insert(ep_obj, Rights::READ, 0)
            .expect("insert recv_cap");

        let mem_obj = ObjectRef {
            id: 77,
            kind: ObjectKind::Memory,
        };
        let xfer = sender_caps
            .insert(
                mem_obj,
                Rights::from_bits(Rights::READ.bits() | Rights::GRANT.bits()),
                9,
            )
            .expect("insert xfer");

        ep.send(
            &sender_caps,
            send_cap,
            Message::new([1, 2, 3, 4], Some(xfer)),
            &mut receiver_caps,
        )
        .expect("send");

        let msg = ep.recv(&receiver_caps, recv_cap).expect("recv");
        assert_eq!(msg.badge, 0xBEEF);
        assert_eq!(msg.words, [1, 2, 3, 4]);
        let transferred = receiver_caps
            .lookup(msg.cap.expect("transferred cap"))
            .expect("lookup transferred");
        assert_eq!(transferred.object, mem_obj);
    }

    #[test]
    fn send_without_write_right_denied() {
        let mut sender_caps: CapTable<4> = CapTable::new();
        let mut receiver_caps: CapTable<4> = CapTable::new();
        let mut ep: Endpoint<2> = Endpoint::new(1);
        let ro_cap = sender_caps
            .insert(
                ObjectRef {
                    id: 1,
                    kind: ObjectKind::Endpoint,
                },
                Rights::READ,
                0,
            )
            .unwrap();
        let err = ep
            .send(
                &sender_caps,
                ro_cap,
                Message::new([0; 4], None),
                &mut receiver_caps,
            )
            .unwrap_err();
        assert_eq!(err, IpcError::PermissionDenied);
    }

    #[test]
    fn cap_transfer_without_grant_right_denied() {
        let mut sender_caps: CapTable<4> = CapTable::new();
        let mut receiver_caps: CapTable<4> = CapTable::new();
        let mut ep: Endpoint<2> = Endpoint::new(1);
        let send_cap = sender_caps
            .insert(
                ObjectRef {
                    id: 1,
                    kind: ObjectKind::Endpoint,
                },
                Rights::WRITE,
                0,
            )
            .unwrap();
        let no_grant = sender_caps
            .insert(
                ObjectRef {
                    id: 2,
                    kind: ObjectKind::Memory,
                },
                Rights::READ,
                0,
            )
            .unwrap();
        let err = ep
            .send(
                &sender_caps,
                send_cap,
                Message::new([0; 4], Some(no_grant)),
                &mut receiver_caps,
            )
            .unwrap_err();
        assert_eq!(err, IpcError::GrantRequired);
    }

    #[test]
    fn bounded_queue_returns_queue_full() {
        let mut sender_caps: CapTable<4> = CapTable::new();
        let mut receiver_caps: CapTable<4> = CapTable::new();
        let mut ep: Endpoint<1> = Endpoint::new(1);
        let send_cap = sender_caps
            .insert(
                ObjectRef {
                    id: 1,
                    kind: ObjectKind::Endpoint,
                },
                Rights::WRITE,
                0,
            )
            .unwrap();
        ep.send(
            &sender_caps,
            send_cap,
            Message::new([1; 4], None),
            &mut receiver_caps,
        )
        .unwrap();
        let err = ep
            .send(
                &sender_caps,
                send_cap,
                Message::new([2; 4], None),
                &mut receiver_caps,
            )
            .unwrap_err();
        assert_eq!(err, IpcError::QueueFull);
    }
}
