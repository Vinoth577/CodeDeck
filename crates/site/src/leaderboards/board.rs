//! Leaderboard kinds and their page shapes.

use serde::Serialize;

use crate::ids::{paths, tables};
use crate::{ErrorCode, SiteError, SiteResult};

/// Rows rendered per board page; the server only accepts this size.
pub const BOARD_ROWS: usize = 100;

/// One leaderboard entry (shared shape across boards).
#[derive(Clone, Debug, Serialize)]
pub struct LeaderEntry {
    pub rank: u64,
    pub name: String,
    pub branch: String,
    pub registration: String,
    pub score: u64,
}

/// Everything that differs between boards.
#[derive(Debug)]
pub struct BoardSpec {
    pub key: &'static str,
    pub path: &'static str,
    pub table_id: &'static str,
    /// Daily rows are `[pic, name, count, college, branch]`.
    pub daily_rows: bool,
}

/// Board registry: adding a board means adding one row here.
pub static BOARDS: [BoardSpec; 4] = [
    BoardSpec {
        key: "code",
        path: paths::BOARD_CODE,
        table_id: tables::BOARD,
        daily_rows: false,
    },
    BoardSpec {
        key: "mcq",
        path: paths::BOARD_MCQ,
        table_id: tables::BOARD,
        daily_rows: false,
    },
    BoardSpec {
        key: "dailychallenge",
        path: paths::BOARD_DAILY_CHALLENGE,
        table_id: tables::BOARD_DAILY,
        daily_rows: true,
    },
    BoardSpec {
        key: "dailytest",
        path: paths::BOARD_DAILY_TEST,
        table_id: tables::BOARD_DAILY,
        daily_rows: true,
    },
];

/// Handle to one registered board.
#[derive(Clone, Copy, Debug)]
pub struct BoardKind(&'static BoardSpec);

impl BoardKind {
    pub fn parse(raw: &str) -> SiteResult<Self> {
        BOARDS
            .iter()
            .find(|spec| spec.key == raw)
            .map(Self)
            .ok_or_else(|| {
                let keys: Vec<&str> = BOARDS.iter().map(|spec| spec.key).collect();
                SiteError::new(
                    ErrorCode::Usage,
                    format!(
                        "option --type must be one of {} (got {raw:?})",
                        keys.join(", ")
                    ),
                )
            })
    }

    pub(super) fn spec(self) -> &'static BoardSpec {
        self.0
    }

    pub(super) fn path(self) -> &'static str {
        self.spec().path
    }

    pub(super) fn table_id(self) -> &'static str {
        self.spec().table_id
    }

    pub(super) fn is_daily(self) -> bool {
        self.spec().daily_rows
    }

    pub(super) fn as_str(self) -> &'static str {
        self.spec().key
    }
}
