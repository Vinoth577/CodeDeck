//! Live SkillRack HTTP/JSF backend and non-interactive JSON CLI.

#![forbid(unsafe_code)]

mod daily;
pub(crate) mod ids;
mod leaderboards;
mod medals;
mod platform;
mod problems;
mod profile;
mod solver;
mod stats;

pub use daily::{DAILY_PATH, DailyKind, DailyProgram, get_daily, open_daily, parse_daily};
pub use leaderboards::{
    BoardKind, BoardResult, LeaderEntry, fetch_board, note_from_html, parse_rows,
};
pub use platform::client::{SiteClient, clear_cookies, has_saved_cookies, saved_base_url};
pub use platform::config::{config_dir, cookies_path};
pub use platform::credentials::{
    backend_name, forget_password, forget_username, get_password, remember_username,
    saved_username, store_password,
};

pub use medals::{
    BranchMedal, MedalCounts, MedalsResult, StudentMedal, TeamMedal, fetch_medals,
    find_filter_field, parse_student_rows, parse_summary, row_count_of, rows_per_page_of,
};
pub use platform::session::{
    Account, authenticate, connect, ensure_session, identify, is_authenticated, login,
    storage_snapshot,
};
pub use problems::cache::{load_catalogue, save_catalogue};
#[cfg(any(test, feature = "testing"))]
pub use problems::parse::{
    parse_categories, parse_levels, parse_problem_detail, parse_problems, parse_sets, parse_tracks,
};
#[cfg(any(test, feature = "testing"))]
pub use problems::solved::parse_solved;
pub use problems::{
    ProblemDetail, SolvedKind, crawl_catalogue, fetch_solved, get_problem_detail,
    harvest_completed, list_categories, list_levels, list_problem_page, list_problems, list_sets,
    list_tracks,
};
pub use profile::{
    Certificate, ProfileInfo, ResumeInfo, fetch_resume, load_profile, parse_profile, parse_resume,
    unlock_profile,
};
#[cfg(any(test, feature = "testing"))]
pub use solver::editor::{find_code_field, find_txtcode, parse_editor, snapshot_config};
pub use solver::entry::save_captcha_choice;
pub use solver::{
    CaptchaOptions, Editor, EditorTarget, RunSpec, open_editor, resolve_language, run_solution,
    save_solution, solutions_for,
};
#[cfg(any(test, feature = "testing"))]
pub use stats::parse::{
    parse_code_rows, parse_code_summary, parse_mcq_detail, parse_mcq_list, parse_score_analysis,
    parse_time_rows,
};
pub use stats::{
    fetch_code_reports, fetch_code_summary, fetch_mcq_detail, fetch_mcq_list, fetch_score_analysis,
    fetch_time_questions,
};

use serde_json::Value;

/// Non-secret failure categories returned by the live backend and CLI.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorCode {
    Auth,
    RejectedLogin,
    Network,
    Problems,
    Solver,
    CaptchaRequired,
    Partial,
    Stats,
    Leaderboard,
    Medals,
    Daily,
    Profile,
    Io,
    Config,
    Usage,
}

impl ErrorCode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auth => "auth",
            Self::RejectedLogin => "rejected_login",
            Self::Network => "network",
            Self::Problems => "problems",
            Self::Solver => "solver",
            Self::CaptchaRequired => "captcha_required",
            Self::Partial => "partial",
            Self::Stats => "stats",
            Self::Leaderboard => "leaderboard",
            Self::Medals => "medals",
            Self::Daily => "daily",
            Self::Profile => "profile",
            Self::Io => "io",
            Self::Config => "config",
            Self::Usage => "usage",
        }
    }
}

/// Typed backend failure. Messages never contain secrets or account identifiers.
#[derive(Clone, Debug, thiserror::Error)]
#[error("{message}")]
pub struct SiteError {
    pub code: ErrorCode,
    pub message: String,
    pub details: Option<Value>,
}

impl SiteError {
    #[must_use]
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            details: None,
        }
    }

    #[must_use]
    pub fn auth(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Auth, message)
    }

    #[must_use]
    pub fn network(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Network, message)
    }

    #[must_use]
    pub fn problems(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Problems, message)
    }

    #[must_use]
    pub fn solver(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Solver, message)
    }

    #[must_use]
    pub fn io(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Io, message)
    }

    #[must_use]
    pub fn with_details(mut self, details: Value) -> Self {
        self.details = Some(details);
        self
    }
}

pub type SiteResult<T> = Result<T, SiteError>;

pub(crate) fn map_http_error(error: impl std::fmt::Display, what: &str) -> SiteError {
    SiteError::network(format!("{what}: {error}"))
}
