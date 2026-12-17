//! Domain models and error types for CodeDeck. No I/O lives here.

#![forbid(unsafe_code)]

pub mod error;
pub mod model;

pub use error::{Error, Result};
pub use model::ProgramId;
