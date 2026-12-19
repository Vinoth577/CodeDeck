//! Team Medals (reputation) read-only parsing and fetch.

mod parse;

use codedeck_http::{PaginatorRequest, paginator_payload};
use serde::Serialize;

use crate::client::SiteClient;
use crate::forms::find_form_with_field;
use crate::partial::{partial_updates_checked, update_value};
use crate::problems::nav::{DataGridPage, post_datagrid_page};
use crate::{ErrorCode, SiteError, SiteResult};

pub use parse::{
    find_filter_field, parse_student_rows, parse_summary, row_count_of, rows_per_page_of,
};

pub const REPUTE_PATH: &str = "/faces/ui/reputation.xhtml";
pub const FORM_MARKER: &str = "repute_SUBMIT";
pub const TABLE_ID: &str = "rptbl";

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct MedalCounts {
    pub gold: u64,
    pub silver: u64,
    pub bronze: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct BranchMedal {
    pub branch: String,
    pub counts: MedalCounts,
}

#[derive(Clone, Debug, Serialize)]
pub struct TeamMedal {
    pub team: String,
    pub staff: Vec<String>,
    pub counts: MedalCounts,
}

#[derive(Clone, Debug, Serialize)]
pub struct StudentMedal {
    pub rank: u64,
    pub name: String,
    pub branch: String,
    pub registration: String,
    pub level: String,
    pub school: u64,
    pub counts: MedalCounts,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct MedalsResult {
    pub own: MedalCounts,
    pub branches: Vec<BranchMedal>,
    pub teams: Vec<TeamMedal>,
    pub students: Vec<StudentMedal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_text: Option<String>,
}

fn page_view_state(html: &str) -> SiteResult<String> {
    let Some(form) = find_form_with_field(html, codedeck_http::VIEWSTATE_FIELD) else {
        return Err(SiteError::new(
            ErrorCode::Medals,
            "reputation page has no form with ViewState",
        ));
    };
    form.view_state()
        .map(str::to_owned)
        .map_err(|error| SiteError::new(ErrorCode::Medals, error.to_string()))
}

async fn student_page(
    client: &SiteClient,
    view_state: &str,
    filter_id: &str,
    first: usize,
    rows: usize,
) -> SiteResult<(Vec<StudentMedal>, String)> {
    let extra = vec![(filter_id.to_owned(), String::new())];
    let page = DataGridPage {
        url: REPUTE_PATH,
        table_id: TABLE_ID,
        view_state,
        form_marker: FORM_MARKER,
        first,
        rows,
        render: None,
        events: false,
        table_value: true,
        encode_feature: true,
        extra: &extra,
        code: ErrorCode::Medals,
        what: "medals student page",
    };
    let (fragment, new_view) = post_datagrid_page(client, &page).await?;
    Ok((parse_student_rows(&fragment), new_view))
}

async fn fetch_students(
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

async fn fetch_filtered(
    client: &SiteClient,
    view_state: &str,
    filter_id: &str,
    filter_text: &str,
) -> SiteResult<Vec<StudentMedal>> {
    let request = PaginatorRequest {
        table_id: TABLE_ID.to_owned(),
        view_state: view_state.to_owned(),
        form_marker: FORM_MARKER.to_owned(),
        first: None,
        rows: None,
        render: None,
        events: false,
        table_value: true,
        encode_feature: true,
        extra: vec![
            (filter_id.to_owned(), filter_text.to_owned()),
            ("rptbl_filtering".to_owned(), "true".to_owned()),
        ],
    };
    let data = paginator_payload(&request)
        .map_err(|error| SiteError::new(ErrorCode::Medals, error.to_string()))?;
    let xml = client
        .post_text(REPUTE_PATH, &data, "medals filter", ErrorCode::Medals)
        .await?;
    let updates = partial_updates_checked(&xml)?;
    let fragment = update_value(&updates, TABLE_ID);
    Ok(parse_student_rows(fragment))
}

/// Fetches Team Medals summary, optional student table, and optional filter.
pub async fn fetch_medals(
    client: &SiteClient,
    filter_text: Option<&str>,
    students: bool,
    page: Option<usize>,
    rows: usize,
) -> SiteResult<MedalsResult> {
    let html = client
        .get_text(REPUTE_PATH, "medals page", ErrorCode::Medals)
        .await?;
    let mut result = parse_summary(&html);
    let view_state = page_view_state(&html)?;
    let filter_id = find_filter_field(&html);
    if let Some(text) = filter_text {
        result.students = fetch_filtered(client, &view_state, &filter_id, text).await?;
        result.filter_text = Some(text.to_owned());
        return Ok(result);
    }
    if !students {
        return Ok(result);
    }
    let page_size = rows_per_page_of(&html);
    if rows != page_size {
        return Err(SiteError::new(
            ErrorCode::Medals,
            format!("rows must be {page_size} for the medals table (got {rows})"),
        ));
    }
    let total = row_count_of(&html);
    if let Some(page) = page {
        let first = page * page_size;
        let last = (page + 1) * page_size;
        if first >= last {
            return Ok(result);
        }
        let (entries, _) =
            student_page(client, &view_state, &filter_id, first, last - first).await?;
        result.students = entries;
        return Ok(result);
    }
    result.students = fetch_students(client, &view_state, &filter_id, 0, page_size, total).await?;
    Ok(result)
}
