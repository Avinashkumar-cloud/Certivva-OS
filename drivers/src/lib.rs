//! Hardware driver foundations (`I1–I3`): ACPI MADT/MCFG, PCIe/NVMe/AHCI, and USB HID.

#![no_std]
#![forbid(unsafe_op_in_unsafe_fn)]

pub mod acpi_tables;
pub mod hid;
pub mod storage;
