//! Atomic private file writes shared by the Rust crates.

#![forbid(unsafe_code)]

pub mod atomic;

pub use atomic::{FileLock, lock_file, write_private_atomic};
