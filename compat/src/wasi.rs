//! Capability-checked WASI sandbox with fuel metering.

use certivva_cap::{CapHandle, CapTable, Rights};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WasiError {
    PermissionDenied,
    FuelExhausted,
}

/// Bounded WASI execution sandbox.
pub struct WasiSandbox {
    fuel: u64,
    pub exit_code: Option<i32>,
}

impl WasiSandbox {
    pub const fn new(fuel: u64) -> Self {
        Self {
            fuel,
            exit_code: None,
        }
    }

    pub fn consume_fuel(&mut self, amount: u64) -> Result<(), WasiError> {
        if self.fuel < amount {
            self.fuel = 0;
            return Err(WasiError::FuelExhausted);
        }
        self.fuel -= amount;
        Ok(())
    }

    pub fn fd_write<const N: usize>(
        &mut self,
        caps: &CapTable<N>,
        fd_cap: CapHandle,
        bytes: usize,
    ) -> Result<usize, WasiError> {
        self.consume_fuel(1)?;
        let cap = caps.lookup(fd_cap).ok_or(WasiError::PermissionDenied)?;
        if !cap.rights.contains(Rights::WRITE) {
            return Err(WasiError::PermissionDenied);
        }
        Ok(bytes)
    }

    pub fn proc_exit(&mut self, code: i32) {
        self.exit_code = Some(code);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use certivva_cap::{ObjectKind, ObjectRef};

    #[test]
    fn wasi_fd_write_requires_write_cap() {
        let mut caps: CapTable<4> = CapTable::new();
        let ro = caps
            .insert(
                ObjectRef {
                    id: 1,
                    kind: ObjectKind::Endpoint,
                },
                Rights::READ,
                0,
            )
            .unwrap();
        let rw = caps
            .insert(
                ObjectRef {
                    id: 1,
                    kind: ObjectKind::Endpoint,
                },
                Rights::WRITE,
                0,
            )
            .unwrap();

        let mut sb = WasiSandbox::new(10);
        assert_eq!(sb.fd_write(&caps, ro, 5), Err(WasiError::PermissionDenied));
        assert_eq!(sb.fd_write(&caps, rw, 5), Ok(5));
        sb.proc_exit(0);
        assert_eq!(sb.exit_code, Some(0));
    }

    #[test]
    fn wasi_fuel_exhaustion_stops_execution() {
        let mut sb = WasiSandbox::new(2);
        assert_eq!(sb.consume_fuel(2), Ok(()));
        assert_eq!(sb.consume_fuel(1), Err(WasiError::FuelExhausted));
    }
}
