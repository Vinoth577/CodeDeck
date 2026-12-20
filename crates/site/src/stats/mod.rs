//! Read-only MCQ/code reports, score snapshot, and time-analysis flows.

pub mod parse;

use crate::ids::{forms, paths, time};
use crate::platform::client::SiteClient;
use crate::platform::forms::{find_form_with_field, form_view_state};
use crate::problems::nav::get_html;
use crate::{ErrorCode, SiteError, SiteResult};

use parse::{
    McqDetail, McqReportRow, ScoreAnalysis, TimeRow, parse_mcq_detail, parse_mcq_list,
    parse_score_analysis, parse_time_rows,
};

mod code;

pub use code::{fetch_code_reports, fetch_code_summary};

fn stats_err(message: impl Into<String>) -> SiteError {
    SiteError::new(ErrorCode::Stats, message)
}

/// Lists scored MCQ exams.
pub async fn fetch_mcq_list(client: &SiteClient) -> SiteResult<Vec<McqReportRow>> {
    let html = get_html(client, paths::MCQ_REPORT, "mcq reports").await?;
    Ok(parse_mcq_list(&html))
}

/// Opens one MCQ exam detail by row index.
pub async fn fetch_mcq_detail(client: &SiteClient, row_index: usize) -> SiteResult<McqDetail> {
    let html = get_html(client, paths::MCQ_REPORT, "mcq reports").await?;
    let rows = parse_mcq_list(&html);
    if row_index >= rows.len() {
        return Err(stats_err(format!(
            "mcq report index {row_index} out of range (have {} report(s))",
            rows.len()
        )));
    }
    let Some(form) = find_form_with_field(&html, forms::MCQ) else {
        return Err(stats_err("mcq report form not found"));
    };
    let button = format!("exam:tbl:{row_index}:j_id_40");
    let view_state = form_view_state(&form, ErrorCode::Stats)?;
    let data = vec![
        (button.clone(), button),
        (forms::MCQ.to_owned(), "1".to_owned()),
        (codedeck_http::VIEWSTATE_FIELD.to_owned(), view_state),
    ];
    let detail_html = client
        .post_text(paths::MCQ_REPORT, &data, "mcq detail", ErrorCode::Stats)
        .await?;
    Ok(parse_mcq_detail(&detail_html))
}

/// Reads the last computed score-analysis snapshot (never recomputes).
pub async fn fetch_score_analysis(client: &SiteClient) -> SiteResult<ScoreAnalysis> {
    let html = get_html(client, paths::SCORE_ANALYSIS, "score analysis").await?;
    Ok(parse_score_analysis(&html))
}

/// Queries the most time-consuming MCQ questions.
pub async fn fetch_time_questions(
    client: &SiteClient,
    mins: &str,
    secs: &str,
    recent: &str,
) -> SiteResult<Vec<TimeRow>> {
    let html = get_html(client, paths::TIME_ANALYSIS, "time analysis").await?;
    let Some(form) = find_form_with_field(&html, forms::TIME_REPORT) else {
        return Err(stats_err("time analysis form not found"));
    };
    let view_state = form_view_state(&form, ErrorCode::Stats)?;
    let data = vec![
        (time::MINUTES_INPUT.to_owned(), mins.to_owned()),
        (time::SECONDS_INPUT.to_owned(), secs.to_owned()),
        (time::RECENT_INPUT.to_owned(), recent.to_owned()),
        (time::SHOW_BUTTON.to_owned(), String::new()),
        (forms::TIME_REPORT.to_owned(), "1".to_owned()),
        (codedeck_http::VIEWSTATE_FIELD.to_owned(), view_state),
    ];
    let result_html = client
        .post_text(
            paths::TIME_ANALYSIS,
            &data,
            "time analysis result",
            ErrorCode::Stats,
        )
        .await?;
    Ok(parse_time_rows(&result_html))
}
