//! Team Medals batch: summary, students page 0/next, and filter POST.

use codedeck_site::{SiteClient, fetch_medals};

use super::site_err;
use crate::live_suite_support::plan::{BatchId, Scope, TestSpec};
use crate::live_suite_support::report::TestResult;
use crate::live_suite_support::runner::{Session, record};

pub const TESTS: &[TestSpec] = &[
    spec("medals_summary", "fetch Team Medals summary"),
    spec(
        "medals_students_page0",
        "fetch the first student-medal page",
    ),
    spec(
        "medals_students_next_page",
        "fetch the next student page when page 0 is full",
    ),
    spec("medals_filter", "filter the student-medal table"),
    spec(
        "medals_out_of_range_page",
        "out-of-range page returns no student rows",
    ),
];

const fn spec(name: &'static str, summary: &'static str) -> TestSpec {
    TestSpec {
        name,
        summary,
        scope: Scope::Batch,
    }
}

async fn check_summary(client: &SiteClient) -> Result<String, String> {
    let medals = fetch_medals(client, None, false, None, 50)
        .await
        .map_err(site_err)?;
    if medals.branches.is_empty() && medals.teams.is_empty() {
        return Err("medals summary has no branch/team rows".to_owned());
    }
    Ok(format!(
        "own={}/{}/{} branches={} teams={}",
        medals.own.gold,
        medals.own.silver,
        medals.own.bronze,
        medals.branches.len(),
        medals.teams.len()
    ))
}

async fn check_page0(client: &SiteClient) -> Result<usize, String> {
    let medals = fetch_medals(client, None, true, Some(0), 50)
        .await
        .map_err(site_err)?;
    if medals.students.is_empty() {
        return Err("medals student page 0 returned no rows".to_owned());
    }
    Ok(medals.students.len())
}

async fn check_next_page(client: &SiteClient) -> Result<String, String> {
    let count = check_page0(client).await?;
    if count < 50 {
        return Ok(format!(
            "only {count} students on page 0; single-page table"
        ));
    }
    let next = fetch_medals(client, None, true, Some(1), 50)
        .await
        .map_err(site_err)?;
    if next.students.is_empty() {
        return Err("page 0 was full but page 1 returned no rows".to_owned());
    }
    Ok(format!("page 1 returned {} rows", next.students.len()))
}

async fn check_filter(client: &SiteClient) -> Result<String, String> {
    let medals = fetch_medals(client, Some("a"), false, None, 50)
        .await
        .map_err(site_err)?;
    if medals.filter_text.as_deref() != Some("a") {
        return Err("filter response did not record filter_text".to_owned());
    }
    Ok(format!(
        "filter POST returned {} rows",
        medals.students.len()
    ))
}

async fn check_out_of_range(client: &SiteClient) -> Result<String, String> {
    let medals = fetch_medals(client, None, true, Some(usize::MAX / 100), 50)
        .await
        .map_err(site_err)?;
    if !medals.students.is_empty() {
        return Err(format!(
            "out-of-range page returned {} student rows",
            medals.students.len()
        ));
    }
    Ok("out-of-range page returned 0 rows".to_owned())
}

pub async fn run(batch: BatchId, sessions: &[Session], out: &mut Vec<TestResult>) {
    let session = &sessions[0];
    let client = &session.client;
    for spec in TESTS {
        let result = match spec.name {
            "medals_summary" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_summary(client),
                )
                .await
            }
            "medals_students_page0" => {
                record(batch, spec.name, Some(&session.label), async {
                    check_page0(client)
                        .await
                        .map(|count| format!("{count} student rows"))
                })
                .await
            }
            "medals_students_next_page" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_next_page(client),
                )
                .await
            }
            "medals_filter" => {
                record(batch, spec.name, Some(&session.label), check_filter(client)).await
            }
            "medals_out_of_range_page" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_out_of_range(client),
                )
                .await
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
