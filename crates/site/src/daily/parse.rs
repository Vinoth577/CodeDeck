//! Daily page-state parsing (eligibility gate / completed card / challenge).

use std::sync::LazyLock;

use codedeck_parsers::html_to_text;
use regex::Regex;

use super::models::{DailyKind, DailyProgram, agreement_pending, not_eligible};
use crate::problems::parse::parse_problem_detail;
use crate::{ErrorCode, SiteError, SiteResult};

const COMPLETED_TEXT: &str = "You have already completed the daily challenge/test.";
const AGREEMENT_TEXT: &str = "Daily Challenge User Agreement";

static GATE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?s)You must have solved at least\s+(\d+)\s+programs.*?You have solved only\s+(\d+)",
    )
    .expect("daily gate regex is valid")
});

/// Parses a daily page (gate / completed card / challenge + captcha).
///
/// The gate and the completed card are the page's own states; a challenge
/// page must carry a ProgramID and captcha to be usable.
pub fn parse_daily(html: &str, kind: DailyKind) -> SiteResult<DailyProgram> {
    let text = html_to_text(html);
    if let Some(captures) = GATE_RE.captures(&text) {
        let required = captures[1].parse::<u64>().unwrap_or_default();
        let solved = captures[2].parse::<u64>().unwrap_or_default();
        return Err(not_eligible(required, solved));
    }
    if text.contains(COMPLETED_TEXT) {
        return Ok(DailyProgram::new(kind, None, true));
    }
    if text.contains(AGREEMENT_TEXT) {
        return Err(agreement_pending(kind));
    }
    let detail = parse_problem_detail(html);
    if detail.program_id.is_none() || !detail.captcha_present {
        return Err(SiteError::new(
            ErrorCode::Daily,
            "daily page has no challenge (missing ProgramID/captcha)",
        ));
    }
    Ok(DailyProgram::new(kind, Some(detail), false))
}
