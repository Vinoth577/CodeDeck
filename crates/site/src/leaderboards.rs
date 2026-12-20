//! Read-only leaderboard pages (code/MCQ/daily).

use std::collections::HashSet;
use std::sync::LazyLock;

use codedeck_parsers::{html_to_text, parse_html};
use regex::Regex;
use serde::Serialize;

use crate::client::SiteClient;
use crate::forms::find_form_with_field;
use crate::problems::nav::{DataGridPage, get_html, post_datagrid_page};
use crate::{ErrorCode, SiteError, SiteResult};

const FORM_MARKER: &str = "status_SUBMIT";
const STANDARD_TABLE_ID: &str = "statustbl";
const DAILY_TABLE_ID: &str = "j_id_40:statustbl";
const MAX_BOARD_PAGES: usize = 200;

/// The datatable's configured page size; any other `_rows` value makes the
/// server answer with an empty update + viewexpire redirect (live-verified).
pub const BOARD_ROWS: usize = 100;

static NOTE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(Last updated on:[^\n]+|Update Frequency:[^\n]+)")
        .expect("leaderboard note regex is valid")
});

#[derive(Clone, Debug, Serialize)]
pub struct LeaderEntry {
    pub rank: u64,
    pub name: String,
    pub branch: String,
    pub registration: String,
    pub score: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct BoardResult {
    pub board: String,
    pub note: Option<String>,
    pub entries: Vec<LeaderEntry>,
    pub pages_fetched: usize,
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

    fn path(self) -> &'static str {
        match self {
            Self::Code => "/faces/candidate/leaderboardtest.xhtml?RT=codetest",
            Self::Mcq => "/faces/candidate/leaderboardmcq.xhtml?RT=CUMULATIVESCORE",
            Self::DailyChallenge => {
                "/faces/candidate/leaderboarddailychallenge.xhtml?RT=DAILYCHALLENGE"
            }
            Self::DailyTest => "/faces/candidate/leaderboarddailychallenge.xhtml?RT=DAILYTEST",
        }
    }

    fn table_id(self) -> &'static str {
        match self {
            Self::DailyChallenge | Self::DailyTest => DAILY_TABLE_ID,
            Self::Code | Self::Mcq => STANDARD_TABLE_ID,
        }
    }

    /// Daily boards render rows as `[pic, name, count, college, branch]`.
    fn is_daily(self) -> bool {
        matches!(self, Self::DailyChallenge | Self::DailyTest)
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Mcq => "mcq",
            Self::DailyChallenge => "dailychallenge",
            Self::DailyTest => "dailytest",
        }
    }
}

/// Parses leaderboard rows from one page/fragment.
///
/// `data-ri` is the global row index (it continues across Ajax pages,
/// live-verified on the code, daily and medals datatables), so the rank is
/// `data-ri + 1` with no page offset. `daily` selects the daily board row
/// shape; the college text fills the registration slot of the shared entry.
#[must_use]
pub fn parse_rows(html: &str, daily: bool) -> Vec<LeaderEntry> {
    let document = parse_html(html);
    let mut entries = Vec::new();
    for id in document.iter_nodes(document.root()) {
        let Some(node) = document.node(id) else {
            continue;
        };
        if node.tag != "tr" {
            continue;
        }
        let Some(data_ri) = node.attrs.get("data-ri") else {
            continue;
        };
        let cells = document.cells_of(id);
        let (name, score_text, registration, branch) = if daily {
            if cells.len() < 5 {
                continue;
            }
            (
                cells[1].clone(),
                cells[2].clone(),
                cells[3].clone(),
                cells[4].clone(),
            )
        } else {
            if cells.len() < 4 {
                continue;
            }
            (
                cells[0].clone(),
                cells[3].clone(),
                cells[2].clone(),
                cells[1].clone(),
            )
        };
        let (Ok(ri), Ok(score)) = (
            data_ri.parse::<usize>(),
            score_text.replace(',', "").parse::<u64>(),
        ) else {
            continue;
        };
        entries.push(LeaderEntry {
            rank: (ri + 1) as u64,
            name,
            branch,
            registration,
            score,
        });
    }
    entries
}

/// Extracts the "Last updated on"/"Update Frequency" note.
#[must_use]
pub fn note_from_html(html: &str) -> Option<String> {
    let text = html_to_text(html);
    NOTE_RE
        .captures(&text)
        .map(|captures| captures[1].trim().to_owned())
}

async fn fetch_page(
    client: &SiteClient,
    board: BoardKind,
    first_html: &str,
    view_state: &str,
    first: usize,
    rows_per_page: usize,
) -> SiteResult<(Vec<LeaderEntry>, String)> {
    if first == 0 {
        return Ok((
            parse_rows(first_html, board.is_daily())
                .into_iter()
                .take(rows_per_page)
                .collect(),
            view_state.to_owned(),
        ));
    }
    let page = DataGridPage {
        url: board.path(),
        table_id: board.table_id(),
        view_state,
        form_marker: FORM_MARKER,
        first,
        rows: rows_per_page,
        render: None,
        events: false,
        table_value: true,
        encode_feature: true,
        extra: &[],
        code: ErrorCode::Leaderboard,
        what: "leaderboard page",
    };
    let (fragment, new_view_state) = post_datagrid_page(client, &page).await?;
    Ok((parse_rows(&fragment, board.is_daily()), new_view_state))
}

async fn fetch_all_pages(
    client: &SiteClient,
    board: BoardKind,
    first_html: &str,
    initial_view_state: &str,
    rows_per_page: usize,
) -> SiteResult<(Vec<LeaderEntry>, usize)> {
    let mut entries = Vec::new();
    let mut seen: HashSet<(String, String, String, u64)> = HashSet::new();
    let mut pages = 0usize;
    let mut first = 0usize;
    let mut view_state = initial_view_state.to_owned();
    while pages < MAX_BOARD_PAGES {
        let (page_entries, next_view) =
            fetch_page(client, board, first_html, &view_state, first, rows_per_page).await?;
        view_state = next_view;
        if page_entries.is_empty() {
            break;
        }
        let page_len = page_entries.len();
        let mut new_entries = Vec::new();
        for entry in page_entries {
            let key = (
                entry.name.clone(),
                entry.branch.clone(),
                entry.registration.clone(),
                entry.score,
            );
            if seen.insert(key) {
                new_entries.push(entry);
            }
        }
        if new_entries.is_empty() {
            break;
        }
        pages += 1;
        entries.extend(new_entries);
        first += rows_per_page;
        // A short page is the last one (exact multiples need one extra
        // request to confirm).
        if page_len < rows_per_page {
            break;
        }
    }
    Ok((entries, pages))
}

/// Fetches one board page (0-based) or every page when `page` is `None`.
pub async fn fetch_board(
    client: &SiteClient,
    board: BoardKind,
    page: Option<usize>,
    rows_per_page: usize,
) -> SiteResult<BoardResult> {
    if rows_per_page != BOARD_ROWS {
        return Err(SiteError::new(
            ErrorCode::Leaderboard,
            format!(
                "rows must be {BOARD_ROWS} for board {:?} (got {rows_per_page})",
                board.as_str()
            ),
        ));
    }
    let url = board.path();
    let first_html = get_html(client, url, &format!("leaderboard {}", board.as_str())).await?;
    let Some(form) = find_form_with_field(&first_html, codedeck_http::VIEWSTATE_FIELD) else {
        return Err(SiteError::new(
            ErrorCode::Leaderboard,
            "leaderboard form not found",
        ));
    };
    let view_state = form
        .view_state()
        .map_err(|error| SiteError::new(ErrorCode::Leaderboard, error.to_string()))?
        .to_owned();
    let mut result = BoardResult {
        board: board.as_str().to_owned(),
        note: note_from_html(&first_html),
        entries: Vec::new(),
        pages_fetched: 0,
    };
    if let Some(page) = page {
        let (entries, _) = fetch_page(
            client,
            board,
            &first_html,
            &view_state,
            page * rows_per_page,
            rows_per_page,
        )
        .await?;
        result.entries = entries;
        result.pages_fetched = 1;
        return Ok(result);
    }
    let (entries, pages) =
        fetch_all_pages(client, board, &first_html, &view_state, rows_per_page).await?;
    result.entries = entries;
    result.pages_fetched = pages;
    Ok(result)
}
