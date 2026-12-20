//! Read-only leaderboard pages (code/MCQ/daily).

mod board;
mod parse;

use std::collections::HashSet;

use crate::ids::forms;
use crate::platform::client::SiteClient;
use crate::platform::forms::find_form_with_field;
use crate::problems::nav::{DataGridPage, get_html, post_datagrid_page};
use crate::{ErrorCode, SiteError, SiteResult};

pub use board::{BOARD_ROWS, BoardKind, LeaderEntry};
pub use parse::{note_from_html, parse_rows};

use serde::Serialize;

const MAX_BOARD_PAGES: usize = 200;

#[derive(Clone, Debug, Serialize)]
pub struct BoardResult {
    pub board: String,
    pub note: Option<String>,
    pub entries: Vec<LeaderEntry>,
    pub pages_fetched: usize,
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
        form_marker: forms::BOARD,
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
