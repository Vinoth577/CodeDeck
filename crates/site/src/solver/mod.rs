//! Solver entry, captcha gate, editor parsing, and Save/Run flows.

pub mod editor;
mod editor_text;
pub mod entry;
mod lang;
pub mod models;
pub mod payload;
mod poll;
pub mod run;

pub use entry::{CaptchaOptions, EditorTarget, open_editor};
pub use lang::{resolve_language, solutions_for};
pub use models::Editor;
pub use run::{RunSpec, run_solution, save_solution};
