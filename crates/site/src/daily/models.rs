//! Daily Challenge/Test kinds, routes and result models.

use serde::Serialize;
use serde_json::json;

use crate::problems::models::ProblemDetail;
use crate::{ErrorCode, SiteError, SiteResult};

pub const DAILY_PATH: &str = crate::ids::paths::DAILY;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DailyKind {
    Challenge,
    Test,
}

impl DailyKind {
    pub fn parse(raw: &str) -> SiteResult<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "DC" => Ok(Self::Challenge),
            "DT" => Ok(Self::Test),
            _ => Err(SiteError::new(
                ErrorCode::Usage,
                format!("option --kind must be DC or DT (got {raw:?})"),
            )),
        }
    }

    pub fn path(self) -> String {
        format!("{DAILY_PATH}?k={}", self.as_str())
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Challenge => "Daily Challenge",
            Self::Test => "Daily Test",
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Challenge => "DC",
            Self::Test => "DT",
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct DailyProgram {
    pub kind: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<ProblemDetail>,
    pub completed: bool,
}

impl DailyProgram {
    pub fn new(kind: DailyKind, detail: Option<ProblemDetail>, completed: bool) -> Self {
        Self {
            kind: kind.as_str().to_owned(),
            label: kind.label().to_owned(),
            detail,
            completed,
        }
    }
}

/// Account is below the site's solved-programs threshold.
pub fn not_eligible(required: u64, solved: u64) -> SiteError {
    SiteError::new(
        ErrorCode::Daily,
        format!(
            "not eligible for the daily challenge/test: solved {solved}/{required} programs required"
        ),
    )
    .with_details(json!({"required": required, "solved": solved}))
}

/// Daily challenge/test user agreement is pending acceptance on this account.
pub fn agreement_pending(kind: DailyKind) -> SiteError {
    SiteError::new(
        ErrorCode::Daily,
        format!(
            "daily challenge/test user agreement is pending for {}",
            kind.as_str()
        ),
    )
    .with_details(json!({"agreement": true, "kind": kind.as_str()}))
}

/// Today's daily challenge/test was already completed on this account.
pub fn completed(kind: DailyKind) -> SiteError {
    SiteError::new(
        ErrorCode::Daily,
        format!(
            "already completed today's daily challenge/test ({})",
            kind.as_str()
        ),
    )
    .with_details(json!({"kind": kind.as_str()}))
}
