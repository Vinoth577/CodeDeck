//! Mutation batch: never runs unless CODDECK_LIVE_MUTATIONS=1 is explicit.
//!
//! These probes write to the site account (saved code / a real run), so they
//! stay behind an explicit opt-in and are excluded from the read-only plan.

use codedeck_site::{EditorTarget, RunSpec, SiteClient, open_editor, run_solution, save_solution};

use super::{ProblemPath, captcha_options, discover_problem, site_err};
use crate::live_suite_support::plan::{BatchId, Scope, TestSpec};
use crate::live_suite_support::report::TestResult;
use crate::live_suite_support::runner::{Session, record};

pub const TESTS: &[TestSpec] = &[
    spec(
        "mutation_save_initial_code",
        "save the editor's unchanged initial code",
    ),
    spec(
        "mutation_run_initial_code",
        "run the editor's initial code as a custom test",
    ),
];

const fn spec(name: &'static str, summary: &'static str) -> TestSpec {
    TestSpec {
        name,
        summary,
        scope: Scope::Batch,
    }
}

fn target_for_path(path: &ProblemPath) -> EditorTarget {
    let (problem, program_id) = match path.program_id {
        Some(id) => (None, Some(id)),
        None => (Some(path.problem_index), None),
    };
    EditorTarget {
        level: path.level,
        category: path.category,
        track: path.track,
        set_index: path.set_index,
        problem,
        program_id,
    }
}

async fn open_path(client: &SiteClient) -> Result<(ProblemPath, codedeck_site::Editor), String> {
    let path = discover_problem(client).await?;
    let editor = open_editor(client, &target_for_path(&path), &captcha_options())
        .await
        .map_err(site_err)?;
    Ok((path, editor))
}

async fn check_save(client: &SiteClient) -> Result<String, String> {
    let (_path, mut editor) = open_path(client).await?;
    if editor.kind != "free" || editor.save_button.is_none() {
        return Ok(format!(
            "editor kind={} has no free Save button; skipped",
            editor.kind
        ));
    }
    let code = editor.initial_code.clone();
    if code.is_empty() {
        return Err("free editor has no initial code to save".to_owned());
    }
    let language = editor.selected_language.clone();
    let message = save_solution(client, &mut editor, &code, language.as_deref())
        .await
        .map_err(site_err)?;
    Ok(format!("save returned: {}", message.trim()))
}

async fn check_run(client: &SiteClient) -> Result<String, String> {
    let (_path, mut editor) = open_path(client).await?;
    let blanks;
    let code;
    if editor.kind == "multifib" {
        if editor.blank_fields.is_empty() {
            return Err("multifib editor has no blank fields".to_owned());
        }
        blanks = vec![String::new(); editor.blank_fields.len()];
        code = None;
    } else {
        let initial = editor.initial_code.clone();
        if initial.is_empty() {
            return Err("editor has no initial code to run".to_owned());
        }
        code = Some(initial);
        blanks = Vec::new();
    }
    let spec = RunSpec {
        code: code.as_deref(),
        blanks: if editor.kind == "multifib" {
            Some(blanks.as_slice())
        } else {
            None
        },
        language: None,
        custom: Some(("1\n", "1\n")),
        timeout_s: 90.0,
        poll_interval_s: 1.0,
    };
    let result = run_solution(client, &mut editor, &spec)
        .await
        .map_err(site_err)?;
    Ok(format!(
        "run returned success={:?} polls={} chars={}",
        result.success,
        result.polls,
        result.text.len()
    ))
}

pub async fn run(batch: BatchId, sessions: &[Session], out: &mut Vec<TestResult>) {
    let session = &sessions[0];
    let client = &session.client;
    for spec in TESTS {
        let result = match spec.name {
            "mutation_save_initial_code" => {
                record(batch, spec.name, Some(&session.label), check_save(client)).await
            }
            "mutation_run_initial_code" => {
                record(batch, spec.name, Some(&session.label), check_run(client)).await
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
