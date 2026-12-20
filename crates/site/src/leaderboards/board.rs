//! Leaderboard kinds and their page shapes.

use serde::Serialize;

use crate::{ErrorCode, SiteError, SiteResult};

const STANDARD_TABLE_ID: &str = "statustbl";
const DAILY_TABLE_ID: &str = "j_id_40:statustbl";

/// The datatable's configured page size; any other `_rows` value makes the
/// server answer with an empty update + viewexpire redirect (live-verified).
pub const BOARD_ROWS: usize = 100;

#[derive(Clone, Debug, Serialize)]
pub struct LeaderEntry {
    pub rank: u64,
    pub name: String,
    pub branch: String,
    pub registration: String,
    pub score: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BoardKind {
    Code,
    Mcq,
    DailyChallenge,
    DailyTest,
}

impl BoardKind {
    pub fn parse(raw: &str) -> SiteResult<Self> {
        match raw {
            "code" => Ok(Self::Code),
            "mcq" => Ok(Self::Mcq),
            "dailychallenge" => Ok(Self::DailyChallenge),
            "dailytest" => Ok(Self::DailyTest),
            _ => Err(SiteError::new(
                ErrorCode::Usage,
                format!(
                    "option --type must be code, mcq, dailychallenge or dailytest (got {raw:?})"
                ),
            )),
        }
    }

    pub(super) fn path(self) -> &'static str {
        match self {
            Self::Code => "/faces/candidate/leaderboardtest.xhtml?RT=codetest",
            Self::Mcq => "/faces/candidate/leaderboardmcq.xhtml?RT=CUMULATIVESCORE",
            Self::DailyChallenge => {
                "/faces/candidate/leaderboarddailychallenge.xhtml?RT=DAILYCHALLENGE"
            }
            Self::DailyTest => "/faces/candidate/leaderboarddailychallenge.xhtml?RT=DAILYTEST",
        }
    }

    pub(super) fn table_id(self) -> &'static str {
        match self {
            Self::DailyChallenge | Self::DailyTest => DAILY_TABLE_ID,
            Self::Code | Self::Mcq => STANDARD_TABLE_ID,
        }
    }

    /// Daily boards render rows as `[pic, name, count, college, branch]`.
    pub(super) fn is_daily(self) -> bool {
        matches!(self, Self::DailyChallenge | Self::DailyTest)
    }

    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Mcq => "mcq",
            Self::DailyChallenge => "dailychallenge",
            Self::DailyTest => "dailytest",
        }
    }
}
