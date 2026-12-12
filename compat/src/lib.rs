//! Phase 8 compatibility actors (WASM/WASI and Linux syscall translation)
//! operating strictly through capability handles with zero kernel changes.

#![no_std]
#![forbid(unsafe_op_in_unsafe_fn)]

pub mod linux;
pub mod wasi;
