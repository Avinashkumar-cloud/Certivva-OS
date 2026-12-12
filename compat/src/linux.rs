//! Linux x86_64 syscall-translation actor (`read`, `write`, `exit`).

use certivva_cap::{CapHandle, CapTable, Rights};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxErrno {
    Eperm = 1,
    Enosys = 38,
}

/// Subset of Linux x86_64 syscalls handled by the compatibility actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxSyscall {
    Read,
    Write,
    Exit,
    Unknown(u64),
}

impl LinuxSyscall {
    pub const fn from_num(n: u64) -> Self {
        match n {
            0 => Self::Read,
            1 => Self::Write,
            60 => Self::Exit,
            other => Self::Unknown(other),
        }
    }
}

/// Isolated Linux syscall-translation actor.
pub struct LinuxActor {
    pub exited: Option<i32>,
}

impl Default for LinuxActor {
    fn default() -> Self {
        Self::new()
    }
}

impl LinuxActor {
    pub const fn new() -> Self {
        Self { exited: None }
    }

    pub fn dispatch<const N: usize>(
        &mut self,
        caps: &CapTable<N>,
        sysno: u64,
        fd_cap: Option<CapHandle>,
        arg: usize,
    ) -> Result<usize, LinuxErrno> {
        match LinuxSyscall::from_num(sysno) {
            LinuxSyscall::Read => {
                let h = fd_cap.ok_or(LinuxErrno::Eperm)?;
                let cap = caps.lookup(h).ok_or(LinuxErrno::Eperm)?;
                if !cap.rights.contains(Rights::READ) {
                    return Err(LinuxErrno::Eperm);
                }
                Ok(arg)
            }
            LinuxSyscall::Write => {
                let h = fd_cap.ok_or(LinuxErrno::Eperm)?;
                let cap = caps.lookup(h).ok_or(LinuxErrno::Eperm)?;
                if !cap.rights.contains(Rights::WRITE) {
                    return Err(LinuxErrno::Eperm);
                }
                Ok(arg)
            }
            LinuxSyscall::Exit => {
                self.exited = Some(arg as i32);
                Ok(0)
            }
            LinuxSyscall::Unknown(_) => Err(LinuxErrno::Enosys),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use certivva_cap::{ObjectKind, ObjectRef};

    #[test]
    fn linux_write_requires_cap() {
        let mut caps: CapTable<4> = CapTable::new();
        let wr = caps
            .insert(
                ObjectRef {
                    id: 1,
                    kind: ObjectKind::Endpoint,
                },
                Rights::WRITE,
                0,
            )
            .unwrap();
        let mut actor = LinuxActor::new();
        assert_eq!(actor.dispatch(&caps, 1, None, 12), Err(LinuxErrno::Eperm));
        assert_eq!(actor.dispatch(&caps, 1, Some(wr), 12), Ok(12));
        assert_eq!(actor.dispatch(&caps, 60, None, 0), Ok(0));
        assert_eq!(actor.exited, Some(0));
    }

    #[test]
    fn linux_unknown_syscall_returns_enosys() {
        let caps: CapTable<4> = CapTable::new();
        let mut actor = LinuxActor::new();
        assert_eq!(actor.dispatch(&caps, 999, None, 0), Err(LinuxErrno::Enosys));
    }
}
