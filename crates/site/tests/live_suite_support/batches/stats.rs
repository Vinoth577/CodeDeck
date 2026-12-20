//! Stats batch: MCQ reports/detail, code reports/summary, score and time.

use super::site_err;
use crate::live_suite_support::plan::{BatchId, Scope, TestSpec};
use crate::live_suite_support::report::TestResult;
use crate::live_suite_support::runner::{Session, record};
use codedeck_site::{
    ErrorCode, SiteClient, fetch_code_reports, fetch_code_summary, fetch_mcq_detail,
    fetch_mcq_list, fetch_score_analysis, fetch_time_questions,
};

pub const TESTS: &[TestSpec] = &[
    spec("mcq_report_list", "list scored MCQ reports"),
    spec(
        "mcq_report_detail",
        "open the first MCQ report, or verify the empty guard",
    ),
    spec("code_report_list", "list code-test reports across pages"),
    spec(
        "code_report_summary",
        "open the first code-test summary, or verify the empty guard",
    ),
    spec("score_analysis", "read the last score-analysis snapshot"),
    spec(
        "time_analysis",
        "query the most time-consuming MCQ questions",
    ),
];

const fn spec(name: &'static str, summary: &'static str) -> TestSpec {
    TestSpec {
        name,
        summary,
        scope: Scope::Batch,
    }
}

fn is_out_of_range(error: &codedeck_site::SiteError) -> bool {
    error.code == ErrorCode::Stats && error.message.contains("out of range")
}

async fn check_mcq_list(client: &SiteClient) -> Result<String, String> {
    let rows = fetch_mcq_list(client).await.map_err(site_err)?;
    if let Some(row) = rows.iter().find(|row| row.name.is_empty()) {
        return Err(format!("MCQ row {} has an empty name", row.index));
    }
    Ok(format!("{} MCQ report rows", rows.len()))
}

async fn check_mcq_detail(client: &SiteClient) -> Result<String, String> {
    match fetch_mcq_detail(client, 0).await {
        Ok(detail) => Ok(format!(
            "detail name={} summary_lines={} questions={}",
            !detail.name.is_empty(),
            detail.summary_lines.len(),
            detail.questions.len()
        )),
        Err(error) if is_out_of_range(&error) => {
            Ok("no MCQ reports; out-of-range guard verified".to_owned())
        }
        Err(error) => Err(site_err(error)),
    }
}

async fn check_code_list(client: &SiteClient) -> Result<String, String> {
    let rows = fetch_code_reports(client, false).await.map_err(site_err)?;
    let mut seen = std::collections::HashSet::new();
    for row in &rows {
        if !seen.insert((&row.name, &row.schedule_id, &row.test_id, &row.window)) {
            return Err(format!("duplicate code report row at index {}", row.index));
        }
    }
    Ok(format!("{} unique code report rows", rows.len()))
}

async fn check_code_summary(client: &SiteClient) -> Result<String, String> {
    match fetch_code_summary(client, 0).await {
        Ok(summary) => {
            if summary.solved > summary.total {
                return Err(format!(
                    "summary solved {} exceeds total {}",
                    summary.solved, summary.total
                ));
            }
            Ok(format!(
                "summary total={} solved={} points={}",
                summary.total, summary.solved, summary.points
            ))
        }
        Err(error) if is_out_of_range(&error) => {
            Ok("no code reports; out-of-range guard verified".to_owned())
        }
        Err(error) => Err(site_err(error)),
    }
}

async fn check_score(client: &SiteClient) -> Result<String, String> {
    let analysis = fetch_score_analysis(client).await.map_err(site_err)?;
    Ok(format!(
        "previous_at={} topics={} subtopics={}",
        analysis.previous_at.is_some(),
        analysis.topics.len(),
        analysis.subtopics.len()
    ))
}

async fn check_time(client: &SiteClient) -> Result<String, String> {
    let rows = fetch_time_questions(client, "1", "30", "25")
        .await
        .map_err(site_err)?;
    if let Some(row) = rows.iter().find(|row| row.question.is_empty()) {
        return Err(format!("time row has an empty question: {:?}", row.topic));
    }
    Ok(format!("{} time-analysis rows", rows.len()))
}

pub async fn run(batch: BatchId, sessions: &[Session], out: &mut Vec<TestResult>) {
    let session = &sessions[0];
    let client = &session.client;
    for spec in TESTS {
        let result = match spec.name {
            "mcq_report_list" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_mcq_list(client),
                )
                .await
            }
            "mcq_report_detail" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_mcq_detail(client),
                )
                .await
            }
            "code_report_list" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_code_list(client),
                )
                .await
            }
            "code_report_summary" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_code_summary(client),
                )
                .await
            }
            "score_analysis" => {
                record(batch, spec.name, Some(&session.label), check_score(client)).await
            }
            "time_analysis" => {
                record(batch, spec.name, Some(&session.label), check_time(client)).await
            }
            other => {
                record(batch, other, Some(&session.label), async {
                    Err(format!("unimplemented test {other}"))
                })
                .await
            }
        };
        out.push(result);
    }
}
