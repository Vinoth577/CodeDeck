use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;

use crate::{SiteError, SiteResult};

pub const TRACKS_HOME_PATH: &str = "/faces/candidate/trackshome.xhtml";
pub const GROUP_PATH: &str = "/faces/candidate/codeprogramgroup.xhtml";
pub const CODE_PROGRAM_PATH: &str = "/faces/candidate/codeprogram.xhtml";

/// JSF field rendered by every captcha gate (detail, lesson, daily pages).
pub const CAPTCHA_FIELD: &str = "capval";

/// Whether a page is a captcha gate (it renders the `capval` field).
#[must_use]
pub fn is_captcha_gate(html: &str) -> bool {
    html.contains(CAPTCHA_FIELD)
}

/// Requires exactly one of an in-set problem index or a ProgramID.
pub fn exactly_one_selector(index: Option<usize>, program_id: Option<u64>) -> SiteResult<()> {
    if index.is_some() == program_id.is_some() {
        return Err(SiteError::problems(
            "give exactly one of problem_index / program_id",
        ));
    }
    Ok(())
}

pub const VALID_LEVELS: [i32; 6] = [1, 2, 3, 4, 5, 6];

/// Validates a level number against `VALID_LEVELS`.
pub fn validate_level(level: i32) -> SiteResult<()> {
    if VALID_LEVELS.contains(&level) {
        Ok(())
    } else {
        Err(SiteError::problems(format!(
            "invalid level {level} (expected one of {VALID_LEVELS:?})"
        )))
    }
}

pub static CATEGORY_BUTTON_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^pkglistform:cttbl:(\d+):j_id_41$").expect("category button regex")
});
pub static TRACK_BUTTON_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^pkglistform:j_id_49:(\d+):j_id_4h$").expect("track button regex")
});
pub static SET_BUTTON_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^cttbl:(\d+):j_id_4u$").expect("set button regex"));
pub static PROBLEM_BUTTON_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^pctbl:(\d+):j_id_5w$").expect("problem button regex"));
pub static PROGRAM_ID_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"ProgramID-\s*(\d+)").expect("program id regex"));
pub static TIME_LIMIT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Max Execution Time Limit:\s*(\d+)").expect("time limit regex"));
pub static PROBLEM_TITLE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(.*?)\s*\(Id-(\d+)\)\s*$").expect("problem title regex"));
pub static SOLVED_BY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Solved By\s*([\d,]+)\s*Users").expect("solved by regex"));
pub static LANGUAGE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Language:\s*([A-Za-z0-9+#]+)").expect("language regex"));
pub static COUNT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Challenges Count:\s*(\d+)").expect("challenge count regex"));

#[derive(Clone, Debug, Serialize)]
pub struct Level {
    pub label: String,
    pub lev: Option<i32>,
    pub href: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Category {
    pub index: usize,
    pub title: String,
    pub description: String,
    pub label: Option<String>,
    pub button_id: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Track {
    pub index: usize,
    pub title: String,
    pub description: String,
    pub button_id: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ProgramSet {
    pub index: usize,
    pub title: String,
    pub language: Option<String>,
    pub challenges_count: Option<usize>,
    pub button_id: String,
    pub status: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Problem {
    pub index: usize,
    pub title: String,
    pub program_id: Option<u64>,
    pub solved_by: Option<u64>,
    pub button_id: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Chapter {
    pub index: usize,
    pub title: String,
    pub language: Option<String>,
    pub units: Option<usize>,
    pub status: String,
    pub button_id: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ProblemDetail {
    pub program_id: Option<u64>,
    pub title: String,
    pub set_title: Option<String>,
    pub time_limit_ms: Option<u64>,
    pub statement: String,
    pub captcha_present: bool,
    #[serde(skip)]
    pub captcha_png: Option<Vec<u8>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_level_accepts_known_levels() {
        for level in VALID_LEVELS {
            assert!(validate_level(level).is_ok());
        }
    }

    #[test]
    fn validate_level_rejects_unknown_levels() {
        assert!(validate_level(0).is_err());
        assert!(validate_level(7).is_err());
    }
}
