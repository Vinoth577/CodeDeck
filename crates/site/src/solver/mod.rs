//! Solver entry, captcha gate, editor parsing, and Save/Run flows.

pub mod editor;
pub mod entry;
pub mod models;
pub mod payload;
pub mod run;

pub use editor::{find_txtcode, parse_editor, snapshot_config};
pub use entry::{CaptchaOptions, EditorTarget, open_editor};
pub use models::Editor;
pub use run::{RunSpec, resolve_language, run_solution, save_solution, solutions_for};
