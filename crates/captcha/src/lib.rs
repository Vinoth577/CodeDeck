//! Deterministic bitmap captcha decoding with no OCR or network access.

#![forbid(unsafe_code)]

mod bands;
mod decode;

pub use decode::{decode_expression, solve_captcha_png};

#[cfg(test)]
mod tests;
