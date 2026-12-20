//! Solver read-only batch: open editor (captcha), View Solution, Level-1 tutor state.

use codedeck_site::{
    Editor, EditorTarget, SiteClient, list_categories, list_sets, list_tracks, open_editor,
    solutions_for,
};

use super::{ProblemPath, captcha_options, discover_problem, site_err};
use crate::live_suite_support::plan::{BatchId, Scope, TestSpec};
use crate::live_suite_support::report::TestResult;
use crate::live_suite_support::runner::{Session, record};

pub const TESTS: &[TestSpec] = &[
    spec(
        "open_catalogue_editor",
        "open a catalogue editor after solving captcha",
    ),
    spec(
        "editor_view_solution",
        "inspect View Solution code when the editor exposes it",
    ),
    spec(
        "level1_tutor_editor_state",
        "open a Level-1 learning editor or accept completed state",
    ),
];

const fn spec(name: &'static str, summary: &'static str) -> TestSpec {
    TestSpec {
        name,
        summary,
        scope: Scope::Batch,
    }
}

struct SolverCache {
    path: Option<ProblemPath>,
    editor: Option<Editor>,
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

async fn open_for_path(client: &SiteClient, path: &ProblemPath) -> Result<Editor, String> {
    open_editor(client, &target_for_path(path), &captcha_options())
        .await
        .map_err(site_err)
}

async fn ensure_editor(client: &SiteClient, cache: &mut SolverCache) -> Result<Editor, String> {
    if let Some(editor) = &cache.editor {
        return Ok(editor.clone());
    }
    let path = match &cache.path {
        Some(path) => path.clone(),
        None => {
            let path = discover_problem(client).await?;
            cache.path = Some(path.clone());
            path
        }
    };
    let editor = open_for_path(client, &path).await?;
    cache.editor = Some(editor.clone());
    Ok(editor)
}

fn editor_summary(editor: &Editor) -> String {
    format!(
        "kind={} languages={} run_button={} custom_toggle={} solutions={}",
        editor.kind,
        editor.languages.len(),
        editor.run_button.is_some(),
        editor.custom_toggle.is_some(),
        editor.solutions.len()
    )
}

async fn check_open(client: &SiteClient, cache: &mut SolverCache) -> Result<String, String> {
    let editor = ensure_editor(client, cache).await?;
    if editor.kind != "free" && editor.kind != "multifib" {
        return Err(format!("unexpected editor kind {:?}", editor.kind));
    }
    if editor.languages.is_empty() {
        return Err("editor has no language options".to_owned());
    }
    if editor.run_button.is_none() {
        return Err("editor has no Run button".to_owned());
    }
    if editor.kind == "free" && editor.code_field.is_none() {
        return Err("free editor has no code field".to_owned());
    }
    Ok(editor_summary(&editor))
}

async fn check_solution(client: &SiteClient, cache: &mut SolverCache) -> Result<String, String> {
    let editor = ensure_editor(client, cache).await?;
    if editor.solutions.is_empty() {
        return Ok(format!(
            "editor opened (kind={}, languages={}); no View Solution code exposed for this problem",
            editor.kind,
            editor.languages.len()
        ));
    }
    let language = editor
        .languages
        .iter()
        .find(|option| option.value == editor.selected_language.clone().unwrap_or_default())
        .or_else(|| editor.languages.first())
        .map(|option| option.value.clone());
    let filtered = solutions_for(&editor, language.as_deref());
    let sample = filtered
        .values()
        .next()
        .or_else(|| editor.solutions.values().next())
        .ok_or("solution map is unexpectedly empty")?;
    if sample.trim().is_empty() {
        return Err("solution code is blank".to_owned());
    }
    Ok(format!(
        "{} solution languages; selected-filter={} entries",
        editor.solutions.len(),
        filtered.len()
    ))
}

async fn check_level1_tutor(client: &SiteClient) -> Result<String, String> {
    let categories = list_categories(client, 1).await.map_err(site_err)?;
    let category = categories.first().ok_or("no Level-1 categories")?.index;
    let tracks = list_tracks(client, 1, category).await.map_err(site_err)?;
    let track = tracks.first().ok_or("no Level-1 tracks")?.index;
    let sets = list_sets(client, 1, category, track)
        .await
        .map_err(site_err)?;
    let learning = sets
        .iter()
        .find(|item| item.status.as_deref() == Some("learning"));
    let (index, is_learning) = match learning {
        Some(item) => (item.index, true),
        None => (sets.first().ok_or("no Level-1 chapters")?.index, false),
    };
    let target = EditorTarget {
        level: 1,
        category,
        track,
        set_index: index,
        problem: Some(0),
        program_id: None,
    };
    match open_editor(client, &target, &captcha_options()).await {
        Ok(editor) => Ok(format!(
            "opened Level-1 editor: {}",
            editor_summary(&editor)
        )),
        Err(error) if !is_learning && error.message.contains("already completed") => {
            Ok("completed chapter correctly refused editor open".to_owned())
        }
        Err(error) => Err(site_err(error)),
    }
}

pub async fn run(batch: BatchId, sessions: &[Session], out: &mut Vec<TestResult>) {
    let session = &sessions[0];
    let client = &session.client;
    let mut cache = SolverCache {
        path: None,
        editor: None,
    };
    for spec in TESTS {
        let result = match spec.name {
            "open_catalogue_editor" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_open(client, &mut cache),
                )
                .await
            }
            "editor_view_solution" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_solution(client, &mut cache),
                )
                .await
            }
            "level1_tutor_editor_state" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_level1_tutor(client),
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
