//! Read-only leaderboard pages (code/MCQ).

use std::collections::HashSet;
use std::sync::LazyLock;

use codedeck_parsers::{html_to_text, parse_html};
use regex::Regex;
use serde::Serialize;

use crate::client::SiteClient;
use crate::forms::find_form_with_field;
use crate::problems::nav::{DataGridPage, get_html, post_datagrid_page};
use crate::{ErrorCode, SiteError, SiteResult};

const TABLE_ID: &str = "statustbl";
const FORM_MARKER: &str = "status_SUBMIT";
const MAX_BOARD_PAGES: usize = 200;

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
}

impl BoardKind {
    pub fn parse(raw: &str) -> SiteResult<Self> {
        match raw {
            "code" => Ok(Self::Code),
            "mcq" => Ok(Self::Mcq),
            _ => Err(SiteError::new(
                ErrorCode::Usage,
                format!("option --type must be code or mcq (got {raw:?})"),
            )),
        }
    }

    fn path(self) -> &'static str {
        match self {
            Self::Code => "/faces/candidate/leaderboardtest.xhtml?RT=codetest",
            Self::Mcq => "/faces/candidate/leaderboardmcq.xhtml?RT=CUMULATIVESCORE",
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Mcq => "mcq",
        }
    }
}

fn board_url(board: BoardKind) -> &'static str {
    board.path()
}

/// Parses leaderboard rows from one page/fragment.
#[must_use]
pub fn parse_rows(html: &str, first: usize) -> Vec<LeaderEntry> {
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
        if cells.len() < 4 {
            continue;
        }
        let (Ok(ri), Ok(score)) = (
            data_ri.parse::<usize>(),
            cells[3].replace(',', "").parse::<u64>(),
        ) else {
            continue;
        };
        entries.push(LeaderEntry {
            rank: (first + ri + 1) as u64,
            name: cells[0].clone(),
            branch: cells[1].clone(),
            registration: cells[2].clone(),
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
    url: &str,
    first_html: &str,
    view_state: &str,
    first: usize,
    rows_per_page: usize,
) -> SiteResult<(Vec<LeaderEntry>, String)> {
    if first == 0 {
        return Ok((
            parse_rows(first_html, 0)
                .into_iter()
                .take(rows_per_page)
                .collect(),
            view_state.to_owned(),
        ));
    }
    let page = DataGridPage {
        url,
        table_id: TABLE_ID,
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
    Ok((parse_rows(&fragment, first), new_view_state))
}

async fn fetch_all_pages(
    client: &SiteClient,
    url: &str,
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
            fetch_page(client, url, first_html, &view_state, first, rows_per_page).await?;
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
    let url = board_url(board);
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
            url,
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
        fetch_all_pages(client, url, &first_html, &view_state, rows_per_page).await?;
    result.entries = entries;
    result.pages_fetched = pages;
    Ok(result)
}
