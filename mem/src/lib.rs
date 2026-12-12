#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_op_in_unsafe_fn)]

//! Certivva OS memory management primitives (PMM, VMM, and kernel heap).

pub mod heap;
pub mod pmm;
pub mod vmm;
