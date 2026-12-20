//! Student medal table paging (rptbl read-only Ajax posts).

use std::sync::LazyLock;

use regex::Regex;

use crate::SiteResult;
use crate::ids::{forms, paths, tables};
use crate::medals::StudentMedal;
use crate::medals::parse::parse_student_rows;
use crate::platform::client::SiteClient;
use crate::problems::nav::{DataGridPage, post_datagrid_page};

static ROWCOUNT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"rowCount:(\d+)").expect("rowcount regex is valid"));
static ROWS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"rows:(\d+)").expect("rows regex is valid"));
static RPTBL_CONFIG_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)id="rptbl_s"[^>]*>(.*?)</script>"#).expect("rptbl config regex is valid")
});

/// The rptbl DataTable widget config (whole page if the script is absent).
///
/// The reputation page renders several datatables; each carries its own
/// `rows`/`rowCount` in its widget script, so the medals table values must be
/// read from its own config, not the first match on the page.
fn rptbl_config(html: &str) -> &str {
    RPTBL_CONFIG_RE
        .captures(html)
        .and_then(|captures| captures.get(1))
        .map_or(html, |matched| matched.as_str())
}

/// Total row count from the rptbl paginator config, else zero.
#[must_use]
pub fn row_count_of(html: &str) -> usize {
    ROWCOUNT_RE
        .captures(rptbl_config(html))
        .and_then(|captures| captures[1].parse().ok())
        .unwrap_or(0)
}

/// Rows per page from the rptbl paginator config, else 50.
#[must_use]
pub fn rows_per_page_of(html: &str) -> usize {
    ROWS_RE
        .captures(rptbl_config(html))
        .and_then(|captures| captures[1].parse().ok())
        .unwrap_or(50)
}

/// One read-only page request; returns (parsed rows, latest ViewState).
pub async fn student_page(
    client: &SiteClient,
    view_state: &str,
    filter_id: &str,
    first: usize,
    rows: usize,
) -> SiteResult<(Vec<StudentMedal>, String)> {
    let extra = vec![(filter_id.to_owned(), String::new())];
    let page = DataGridPage {
        url: paths::REPUTATION,
        table_id: tables::MEDALS,
        view_state,
        form_marker: forms::MEDALS,
        first,
        rows,
        render: None,
        events: false,
        table_value: true,
        encode_feature: true,
        extra: &extra,
        code: crate::ErrorCode::Medals,
        what: "medals student page",
    };
    let (fragment, new_view) = post_datagrid_page(client, &page).await?;
    Ok((parse_student_rows(&fragment), new_view))
}

/// Every student row from `first` until the table runs out.
pub async fn fetch_students(
    client: &SiteClient,
    view_state: &str,
    filter_id: &str,
    first: usize,
    rows: usize,
    total: usize,
) -> SiteResult<Vec<StudentMedal>> {
    let mut entries = Vec::new();
    let mut offset = first;
    let mut current_view = view_state.to_owned();
    while offset < total {
        let (page_rows, next_view) =
            student_page(client, &current_view, filter_id, offset, rows).await?;
        current_view = next_view;
        let page_len = page_rows.len();
        entries.extend(page_rows);
        if page_len == 0 || page_len < rows {
            break;
        }
        offset += page_len;
    }
    Ok(entries)
}
