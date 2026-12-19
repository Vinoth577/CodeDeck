//! Atomic private file writes shared by the Rust crates.

#![forbid(unsafe_code)]

pub mod atomic;

pub use atomic::write_private_atomic;
