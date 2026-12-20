//! Read-only MCQ/code reports, score snapshot, and time-analysis flows.

pub mod parse;

use std::collections::HashSet;

use crate::client::SiteClient;
use crate::forms::{find_form_with_field, form_view_state, set_field};
use crate::problems::nav::{DataGridPage, get_html, post_datagrid_page};
use crate::{ErrorCode, SiteError, SiteResult};

use parse::{
    CodeReportRow, CodeSummary, McqDetail, McqReportRow, ScoreAnalysis, TimeRow, parse_code_rows,
    parse_code_summary, parse_mcq_detail, parse_mcq_list, parse_score_analysis, parse_time_rows,
};

const MCQ_PATH: &str = "/faces/candidate/reportcenter.xhtml";
const EXAM_FORM_MARKER: &str = "exam_SUBMIT";
const CODE_PATH: &str = "/faces/candidate/codereportcenter.xhtml";
const CODE_FORM_MARKER: &str = "j_id_3i_SUBMIT";
const CODE_TABLE: &str = "tbl";
const CODE_PAGE_SIZE: usize = 1;
const MAX_CODE_REPORT_PAGES: usize = 500;
const SCORE_PATH: &str = "/faces/candidate/scoreanalysis.xhtml";
const TIME_PATH: &str = "/faces/candidate/timeanalysis.xhtml";
const TIME_FORM_MARKER: &str = "report_SUBMIT";
const TIME_MINUTES_INPUT: &str = "report:j_id_3p_input";
const TIME_SECONDS_INPUT: &str = "report:j_id_3w_input";
const TIME_RECENT_INPUT: &str = "report:j_id_4a_input";
const TIME_SHOW_BUTTON: &str = "report:j_id_4l";

fn stats_err(message: impl Into<String>) -> SiteError {
    SiteError::new(ErrorCode::Stats, message)
}

/// Lists scored MCQ exams.
pub async fn fetch_mcq_list(client: &SiteClient) -> SiteResult<Vec<McqReportRow>> {
    let html = get_html(client, MCQ_PATH, "mcq reports").await?;
    Ok(parse_mcq_list(&html))
}

/// Opens one MCQ exam detail by row index.
pub async fn fetch_mcq_detail(client: &SiteClient, row_index: usize) -> SiteResult<McqDetail> {
    let html = get_html(client, MCQ_PATH, "mcq reports").await?;
    let rows = parse_mcq_list(&html);
    if row_index >= rows.len() {
        return Err(stats_err(format!(
            "mcq report index {row_index} out of range (have {} report(s))",
            rows.len()
        )));
    }
    let Some(form) = find_form_with_field(&html, EXAM_FORM_MARKER) else {
        return Err(stats_err("mcq report form not found"));
    };
    let button = format!("exam:tbl:{row_index}:j_id_40");
    let view_state = form_view_state(&form, ErrorCode::Stats)?;
    let data = vec![
        (button.clone(), button),
        (EXAM_FORM_MARKER.to_owned(), "1".to_owned()),
        (codedeck_http::VIEWSTATE_FIELD.to_owned(), view_state),
    ];
    let detail_html = client
        .post_text(MCQ_PATH, &data, "mcq detail", ErrorCode::Stats)
        .await?;
    Ok(parse_mcq_detail(&detail_html))
}

async fn code_page_form(client: &SiteClient) -> SiteResult<String> {
    get_html(client, CODE_PATH, "code reports").await
}

async fn fetch_code_page(
    client: &SiteClient,
    view_state: &str,
    first: usize,
) -> SiteResult<(String, String)> {
    let page = DataGridPage {
        url: CODE_PATH,
        table_id: CODE_TABLE,
        view_state,
        form_marker: CODE_FORM_MARKER,
        first,
        rows: CODE_PAGE_SIZE,
        render: Some("reportpanel tbl"),
        events: true,
        table_value: false,
        encode_feature: true,
        extra: &[],
        code: ErrorCode::Stats,
        what: "code reports page",
    };
    post_datagrid_page(client, &page).await
}

/// The View button id for a row when it is rendered on the page.
///
/// The row suffix is the datatable's global row index (page N of the
/// one-row-per-page list renders `tbl:N:j_id_3y`), not the page slot.
fn find_view_button(html: &str, row_index: usize) -> Option<String> {
    let button = format!("tbl:{row_index}:j_id_3y");
    html.contains(&format!("id=\"{button}\"")).then_some(button)
}

/// Presses View for the rendered row; returns (summary, fresh ViewState).
async fn view_summary(
    client: &SiteClient,
    html: &str,
    view_state: &str,
    row_index: usize,
) -> SiteResult<(CodeSummary, String)> {
    let Some(button) = find_view_button(html, row_index) else {
        return Err(stats_err(format!(
            "code report View button missing for row {row_index}"
        )));
    };
    let mut data = vec![(button.clone(), button)];
    set_field(&mut data, CODE_FORM_MARKER, "1");
    set_field(&mut data, codedeck_http::VIEWSTATE_FIELD, view_state);
    let text = client
        .post_text(CODE_PATH, &data, "code report summary", ErrorCode::Stats)
        .await?;
    let summary = parse_code_summary(&text)
        .ok_or_else(|| stats_err("code report summary not found in response"))?;
    let Some(form) = find_form_with_field(&text, CODE_FORM_MARKER) else {
        return Err(stats_err("code report form not found"));
    };
    let fresh = form_view_state(&form, ErrorCode::Stats)?;
    Ok((summary, fresh))
}

fn code_view_state(html: &str) -> SiteResult<String> {
    let Some(form) = find_form_with_field(html, CODE_FORM_MARKER) else {
        return Err(stats_err("code report form not found"));
    };
    form_view_state(&form, ErrorCode::Stats)
}

/// Fetches every code-test report (the list paginates one row per page).
///
/// `with_summaries` also presses each row's View button, filling
/// `row.summary` (the only place points/solved counts are shown).
pub async fn fetch_code_reports(
    client: &SiteClient,
    with_summaries: bool,
) -> SiteResult<Vec<CodeReportRow>> {
    let html = code_page_form(client).await?;
    let mut view_state = code_view_state(&html)?;
    let mut rows = parse_code_rows(&html, 0);
    if with_summaries && !rows.is_empty() {
        let (summary, fresh) = view_summary(client, &html, &view_state, 0).await?;
        rows[0].summary = Some(summary);
        view_state = fresh;
    }
    let mut seen: HashSet<(String, String, String, String)> = rows
        .iter()
        .map(|row| {
            (
                row.name.clone(),
                row.schedule_id.clone(),
                row.test_id.clone(),
                row.window.clone(),
            )
        })
        .collect();
    let mut index = rows.len();
    let mut page_count = 0usize;
    while page_count < MAX_CODE_REPORT_PAGES {
        if rows.is_empty() {
            break;
        }
        let (fragment, next_view) = fetch_code_page(client, &view_state, index).await?;
        view_state = next_view;
        page_count += 1;
        let page_rows = parse_code_rows(&fragment, index);
        if page_rows.is_empty() {
            break;
        }
        let mut new_rows = Vec::new();
        for row in &page_rows {
            let key = (
                row.name.clone(),
                row.schedule_id.clone(),
                row.test_id.clone(),
                row.window.clone(),
            );
            if seen.insert(key) {
                new_rows.push(row.clone());
            }
        }
        if new_rows.is_empty() {
            break;
        }
        if with_summaries {
            for row in &mut new_rows {
                let (summary, fresh) =
                    view_summary(client, &fragment, &view_state, row.index).await?;
                row.summary = Some(summary);
                view_state = fresh;
            }
        }
        let advance = page_rows.len();
        rows.extend(new_rows);
        index += advance;
    }
    Ok(rows)
}

/// Fetches a structured summary for one code test.
pub async fn fetch_code_summary(client: &SiteClient, row_index: usize) -> SiteResult<CodeSummary> {
    let mut html = code_page_form(client).await?;
    let mut view_state = code_view_state(&html)?;
    if row_index > 0 {
        let (fragment, next_view) = fetch_code_page(client, &view_state, row_index).await?;
        html = fragment;
        view_state = next_view;
    }
    if parse_code_rows(&html, row_index).is_empty() {
        return Err(stats_err(format!(
            "code report row {row_index} out of range"
        )));
    }
    let (summary, _view_state) = view_summary(client, &html, &view_state, row_index).await?;
    Ok(summary)
}

/// Reads the last computed score-analysis snapshot (never recomputes).
pub async fn fetch_score_analysis(client: &SiteClient) -> SiteResult<ScoreAnalysis> {
    let html = get_html(client, SCORE_PATH, "score analysis").await?;
    Ok(parse_score_analysis(&html))
}

/// Queries the most time-consuming MCQ questions.
pub async fn fetch_time_questions(
    client: &SiteClient,
    mins: &str,
    secs: &str,
    recent: &str,
) -> SiteResult<Vec<TimeRow>> {
    let html = get_html(client, TIME_PATH, "time analysis").await?;
    let Some(form) = find_form_with_field(&html, TIME_FORM_MARKER) else {
        return Err(stats_err("time analysis form not found"));
    };
    let view_state = form_view_state(&form, ErrorCode::Stats)?;
    let data = vec![
        (TIME_MINUTES_INPUT.to_owned(), mins.to_owned()),
        (TIME_SECONDS_INPUT.to_owned(), secs.to_owned()),
        (TIME_RECENT_INPUT.to_owned(), recent.to_owned()),
        (TIME_SHOW_BUTTON.to_owned(), String::new()),
        (TIME_FORM_MARKER.to_owned(), "1".to_owned()),
        (codedeck_http::VIEWSTATE_FIELD.to_owned(), view_state),
    ];
    let result_html = client
        .post_text(TIME_PATH, &data, "time analysis result", ErrorCode::Stats)
        .await?;
    Ok(parse_time_rows(&result_html))
}
