//! Programming browse batch: Levels -> categories -> tracks -> sets -> list/detail.

use super::ProblemPath;
use crate::live_suite_support::plan::{BatchId, Scope, TestSpec};
use crate::live_suite_support::report::TestResult;
use crate::live_suite_support::runner::{Session, record};

mod checks;

pub const TESTS: &[TestSpec] = &[
    spec(
        "levels_list",
        "list programming levels and require Level 1-6",
    ),
    spec("categories_level_2", "list Level-2 categories"),
    spec("categories_level_3", "list Level-3 categories"),
    spec("categories_level_4", "list Level-4 categories"),
    spec("categories_level_5", "list Level-5 categories"),
    spec("categories_level_6", "list Level-6 categories"),
    spec(
        "tracks_and_sets_discovered",
        "list tracks and sets for the first accessible catalogue track",
    ),
    spec("problem_list_page", "fetch the first problem-list page"),
    spec(
        "problem_list_all_pages",
        "walk all problem-list pages and dedupe ProgramIDs",
    ),
    spec("problem_detail", "fetch problem detail statement/captcha"),
    spec("crawl_capped", "run a capped Level-2 catalogue crawl"),
];

const fn spec(name: &'static str, summary: &'static str) -> TestSpec {
    TestSpec {
        name,
        summary,
        scope: Scope::Batch,
    }
}

pub async fn run(batch: BatchId, sessions: &[Session], out: &mut Vec<TestResult>) {
    let session = &sessions[0];
    let client = &session.client;
    let mut cache: Option<ProblemPath> = None;
    macro_rules! run {
        ($name:expr, $future:expr) => {
            record(batch, $name, Some(&session.label), $future).await
        };
    }
    for spec in TESTS {
        let result = match spec.name {
            "levels_list" => run!(spec.name, checks::check_levels(client)),
            "categories_level_2" => run!(spec.name, checks::check_categories(client, 2)),
            "categories_level_3" => run!(spec.name, checks::check_categories(client, 3)),
            "categories_level_4" => run!(spec.name, checks::check_categories(client, 4)),
            "categories_level_5" => run!(spec.name, checks::check_categories(client, 5)),
            "categories_level_6" => run!(spec.name, checks::check_categories(client, 6)),
            "tracks_and_sets_discovered" => {
                run!(spec.name, checks::check_tracks_sets(client, &mut cache))
            }
            "problem_list_page" => run!(spec.name, checks::check_list_page(client, &mut cache)),
            "problem_list_all_pages" => {
                run!(spec.name, checks::check_all_pages(client, &mut cache))
            }
            "problem_detail" => run!(spec.name, checks::check_detail(client, &mut cache)),
            "crawl_capped" => run!(spec.name, checks::check_crawl(client, &mut cache)),
            other => {
                run!(spec.name, async {
                    Err(format!("unimplemented test {other}"))
                })
            }
        };
        out.push(result);
    }
}
