//! Leaderboards batch: every board page 0 plus one paginated page.

use codedeck_site::{BoardKind, SiteClient, fetch_board};

use super::site_err;
use crate::live_suite_support::plan::{BatchId, Scope, TestSpec};
use crate::live_suite_support::report::TestResult;
use crate::live_suite_support::runner::{Session, record};

pub const TESTS: &[TestSpec] = &[
    spec("board_code_page0", "fetch the code leaderboard page 0"),
    spec("board_mcq_page0", "fetch the MCQ leaderboard page 0"),
    spec(
        "board_daily_challenge_page0",
        "fetch the daily challenge board page 0",
    ),
    spec(
        "board_daily_test_page0",
        "fetch the daily test board page 0",
    ),
    spec(
        "board_code_page1",
        "fetch code leaderboard page 1 and check global rank",
    ),
];

const fn spec(name: &'static str, summary: &'static str) -> TestSpec {
    TestSpec {
        name,
        summary,
        scope: Scope::Batch,
    }
}

async fn check_board(
    client: &SiteClient,
    key: &str,
    page: Option<usize>,
) -> Result<String, String> {
    let board = BoardKind::parse(key).map_err(site_err)?;
    let result = fetch_board(client, board, page, 100)
        .await
        .map_err(site_err)?;
    if result.board != key {
        return Err(format!("board returned {:?}, expected {key}", result.board));
    }
    if result.entries.is_empty() {
        return Err(format!("board {key} page {:?} returned no entries", page));
    }
    if let Some(page) = page
        && page > 0
        && result.entries.iter().any(|entry| entry.rank <= 100)
    {
        return Err("paginated board row ranks must stay global (>100)".to_owned());
    }
    if result.entries.iter().any(|entry| entry.rank == 0) {
        return Err("board row with rank 0".to_owned());
    }
    Ok(format!(
        "{} entries, pages={}, note={}",
        result.entries.len(),
        result.pages_fetched,
        result.note.is_some()
    ))
}

pub async fn run(batch: BatchId, sessions: &[Session], out: &mut Vec<TestResult>) {
    let session = &sessions[0];
    let client = &session.client;
    for spec in TESTS {
        let result = match spec.name {
            "board_code_page0" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_board(client, "code", Some(0)),
                )
                .await
            }
            "board_mcq_page0" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_board(client, "mcq", Some(0)),
                )
                .await
            }
            "board_daily_challenge_page0" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_board(client, "dailychallenge", Some(0)),
                )
                .await
            }
            "board_daily_test_page0" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_board(client, "dailytest", Some(0)),
                )
                .await
            }
            "board_code_page1" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_board(client, "code", Some(1)),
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
