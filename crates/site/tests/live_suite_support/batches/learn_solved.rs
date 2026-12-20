//! Level-1 learn batch plus solved views (tracks/tutorials/tests).

use codedeck_site::SolvedKind;

use crate::live_suite_support::plan::{BatchId, Scope, TestSpec};
use crate::live_suite_support::report::TestResult;
use crate::live_suite_support::runner::{Session, record};

mod checks;

pub const TESTS: &[TestSpec] = &[
    spec("level1_categories", "list Level-1 tutorial categories"),
    spec("level1_tracks", "list Level-1 tutorial tracks"),
    spec("level1_sets", "list Level-1 chapters as sets"),
    spec("level1_lesson_list", "list the first Level-1 lesson"),
    spec("level1_lesson_detail", "fetch Level-1 lesson detail"),
    spec(
        "level1_units_state",
        "harvest a completed chapter, or accept in-progress gate",
    ),
    spec("solved_tracks", "view solved Programming Tracks"),
    spec("solved_tutorials", "view solved Tutorials"),
    spec("solved_tests", "view solved Tests"),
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
    let mut cache: Option<checks::Level1Path> = None;
    macro_rules! run {
        ($name:expr, $future:expr) => {
            record(batch, $name, Some(&session.label), $future).await
        };
    }
    for spec in TESTS {
        let result = match spec.name {
            "level1_categories" => run!(spec.name, checks::check_categories(client)),
            "level1_tracks" => run!(spec.name, checks::check_tracks(client, &mut cache)),
            "level1_sets" => run!(spec.name, checks::check_sets(client, &mut cache)),
            "level1_lesson_list" => run!(spec.name, checks::check_lesson_list(client, &mut cache)),
            "level1_lesson_detail" => {
                run!(spec.name, checks::check_lesson_detail(client, &mut cache))
            }
            "level1_units_state" => run!(spec.name, checks::check_units(client, &mut cache)),
            "solved_tracks" => run!(spec.name, checks::check_solved(client, SolvedKind::Tracks)),
            "solved_tutorials" => run!(
                spec.name,
                checks::check_solved(client, SolvedKind::Tutorials)
            ),
            "solved_tests" => run!(spec.name, checks::check_solved(client, SolvedKind::Tests)),
            other => run!(spec.name, async {
                Err(format!("unimplemented test {other}"))
            }),
        };
        out.push(result);
    }
}
