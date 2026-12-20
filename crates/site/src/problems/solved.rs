use std::sync::LazyLock;

use codedeck_parsers::parse_html;
use regex::Regex;
use serde::Serialize;

use crate::platform::client::SiteClient;
use crate::platform::forms::{find_form_with_field, form_view_state, set_field};
use crate::problems::nav::get_html;
use crate::{ErrorCode, SiteError, SiteResult};

const VIEW_SOLVED_PATH: &str = "/faces/candidate/viewsolved.xhtml";
const SELECTOR_FIELD: &str = "solcnt:j_id_3k_input";
const SHOW_BUTTON: &str = "solcnt:j_id_3o";

static TOTAL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+)\s+Programs Solved").expect("solved total regex is valid"));

#[derive(Clone, Debug, Serialize)]
pub struct SolvedRow {
    pub title: String,
    pub count: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct SolvedList {
    pub kind: String,
    pub total: Option<u64>,
    pub rows: Vec<SolvedRow>,
}

/// Parses total and per-row solved counts from the view-solved page.
#[must_use]
pub fn parse_solved(html: &str) -> (Option<u64>, Vec<SolvedRow>) {
    let document = parse_html(html);
    let text = document.text_of(document.root(), false);
    let total = TOTAL_RE
        .captures(&text)
        .and_then(|captures| captures[1].parse().ok());
    let Some(tbody) = document.first_where(document.root(), |node| {
        node.attrs
            .get("id")
            .is_some_and(|id| id == "solcnt:tbl_data")
    }) else {
        return (total, Vec::new());
    };
    let mut rows = Vec::new();
    for id in document.iter_nodes(tbody) {
        let Some(node) = document.node(id) else {
            continue;
        };
        if node.tag != "tr" {
            continue;
        }
        let cells = document.cells_of(id);
        if cells.len() < 2 || cells[0].is_empty() {
            continue;
        }
        let Ok(count) = cells[1].replace(',', "").parse::<u64>() else {
            continue;
        };
        rows.push(SolvedRow {
            title: cells[0].clone(),
            count,
        });
    }
    (total, rows)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SolvedKind {
    Tracks,
    Tutorials,
    Tests,
}

impl SolvedKind {
    pub fn parse(raw: &str) -> SiteResult<Self> {
        match raw {
            "tracks" => Ok(Self::Tracks),
            "tutorials" => Ok(Self::Tutorials),
            "tests" => Ok(Self::Tests),
            _ => Err(SiteError::new(
                ErrorCode::Usage,
                format!("unknown solved type {raw:?} (expected tracks, tutorials or tests)"),
            )),
        }
    }

    fn code(self) -> &'static str {
        match self {
            Self::Tracks => "tr",
            Self::Tutorials => "co",
            Self::Tests => "te",
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Tracks => "tracks",
            Self::Tutorials => "tutorials",
            Self::Tests => "tests",
        }
    }
}

/// Fetches solved counts for tracks, tutorials, or tests (read-only Show post).
pub async fn fetch_solved(client: &SiteClient, kind: SolvedKind) -> SiteResult<SolvedList> {
    let code = kind.code();
    let page = get_html(client, VIEW_SOLVED_PATH, "view-solved page").await?;
    let Some(form) = find_form_with_field(&page, SELECTOR_FIELD) else {
        return Err(SiteError::problems("view-solved selector form not found"));
    };
    let view_state = form_view_state(&form, ErrorCode::Problems)?;
    let mut data = vec![
        (SELECTOR_FIELD.to_owned(), code.to_owned()),
        (SHOW_BUTTON.to_owned(), String::new()),
        codedeck_http::submit_field("solcnt_SUBMIT"),
    ];
    set_field(&mut data, codedeck_http::VIEWSTATE_FIELD, &view_state);
    let html = client
        .post_text(
            VIEW_SOLVED_PATH,
            &data,
            &format!("view-solved {}", kind.as_str()),
            ErrorCode::Problems,
        )
        .await?;
    let (total, rows) = parse_solved(&html);
    Ok(SolvedList {
        kind: kind.as_str().to_owned(),
        total,
        rows,
    })
}
