use std::fs;
use std::path::{Path, PathBuf};

use codedeck_captcha::solve_captcha_png;
use serde_json::json;

use crate::client::SiteClient;
use crate::config::expand_home;
use crate::forms::{find_form_with_field, form_view_state, set_field};
use crate::problems::learn::{TUTORPROGRAM_PATH, course_html, open_chapter, parse_chapters};
use crate::problems::models::{CODE_PROGRAM_PATH, ProblemDetail};
use crate::problems::parse::parse_problem_detail;
use crate::solver::editor::parse_editor;
use crate::solver::models::Editor;
use crate::time::timestamp;
use crate::{ErrorCode, SiteError, SiteResult};

const DEFAULT_CAPTCHA_DIR: &str = "captcha-shots";

/// Which problem/lesson to open in the solver.
#[derive(Clone, Debug)]
pub struct EditorTarget {
    pub level: i32,
    pub category: usize,
    pub track: usize,
    pub set_index: usize,
    pub problem: Option<usize>,
    pub program_id: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct CaptchaOptions<'a> {
    pub answer: Option<u32>,
    pub captcha_out: Option<&'a str>,
    pub captcha_dir: Option<&'a str>,
}

fn default_dir() -> PathBuf {
    std::env::var("SKILLRACK_CAPTCHA_DIR")
        .ok()
        .filter(|value| !value.is_empty())
        .map_or_else(
            || PathBuf::from(DEFAULT_CAPTCHA_DIR),
            |value| expand_home(&value),
        )
}

fn safe_tag(program_id: Option<u64>) -> String {
    let raw = program_id.map_or_else(|| "unknown".to_owned(), |id| id.to_string());
    let cleaned: String = raw
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-') {
                ch
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('-');
    if trimmed.is_empty() {
        "unknown".to_owned()
    } else {
        trimmed.to_owned()
    }
}

pub(crate) fn save_captcha_image(
    png: &[u8],
    directory: Option<&str>,
    program_id: Option<u64>,
) -> SiteResult<PathBuf> {
    let folder = directory.map_or_else(default_dir, expand_home);
    fs::create_dir_all(&folder)
        .map_err(|error| SiteError::io(format!("cannot create {}: {error}", folder.display())))?;
    let base = format!("captcha-{}-{}", safe_tag(program_id), timestamp());
    let mut path = folder.join(format!("{base}.png"));
    let mut sequence = 1usize;
    while path.exists() {
        path = folder.join(format!("{base}-{sequence}.png"));
        sequence += 1;
    }
    fs::write(&path, png)
        .map_err(|error| SiteError::io(format!("cannot write {}: {error}", path.display())))?;
    Ok(path)
}

/// Saves the detail page's captcha when a destination was requested.
pub(crate) fn save_captcha_choice(
    detail: &ProblemDetail,
    captcha_out: Option<&str>,
    captcha_dir: Option<&str>,
) -> SiteResult<Option<PathBuf>> {
    if captcha_out.is_none() && captcha_dir.is_none() {
        return Ok(None);
    }
    let Some(png) = detail.captcha_png.as_deref() else {
        return Err(SiteError::new(
            ErrorCode::Problems,
            "no captcha image on the detail page",
        ));
    };
    let saved = if let Some(target) = captcha_out {
        save_captcha_out(png, target)?
    } else {
        save_captcha_image(png, captcha_dir, detail.program_id)?
    };
    Ok(Some(saved))
}

pub(crate) fn save_captcha_out(png: &[u8], target: &str) -> SiteResult<PathBuf> {
    let path = expand_home(target);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            SiteError::io(format!("cannot create {}: {error}", parent.display()))
        })?;
    }
    fs::write(&path, png)
        .map_err(|error| SiteError::io(format!("cannot write {}: {error}", path.display())))?;
    Ok(path)
}

fn resolve_answer(detail: &ProblemDetail, options: &CaptchaOptions<'_>) -> SiteResult<u32> {
    if let Some(answer) = options.answer {
        return Ok(answer);
    }
    let Some(png) = detail.captcha_png.as_deref() else {
        return Err(SiteError::solver(
            "captcha decode failed -- pass --captcha <answer>",
        ));
    };
    if let Some(answer) = solve_captcha_png(png) {
        return Ok(answer);
    }
    let saved = if let Some(target) = options.captcha_out {
        save_captcha_out(png, target)?
    } else {
        save_captcha_image(png, options.captcha_dir, detail.program_id)?
    };
    let directory = saved
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let message = format!(
        "captcha decode failed; raw image saved to {} (folder: {}) -- solve it and pass --captcha <answer>",
        saved.display(),
        directory.display()
    );
    Err(
        SiteError::new(ErrorCode::CaptchaRequired, message).with_details(json!({
            "image_path": saved.display().to_string(),
            "directory": directory.display().to_string(),
            "program_id": detail.program_id,
        })),
    )
}

pub(crate) async fn submit_captcha(
    client: &SiteClient,
    page_html: &str,
    detail: &ProblemDetail,
    options: &CaptchaOptions<'_>,
    fallback_path: &str,
) -> SiteResult<Editor> {
    let Some(form) = find_form_with_field(page_html, crate::problems::models::CAPTCHA_FIELD) else {
        return Err(SiteError::solver("detail page has no captcha form"));
    };
    let answer = resolve_answer(detail, options)?;
    let view_state = form_view_state(&form, ErrorCode::Solver)?;
    let mut data = vec![
        (
            crate::problems::models::CAPTCHA_FIELD.to_owned(),
            answer.to_string(),
        ),
        ("proceedbtn".to_owned(), String::new()),
        codedeck_http::submit_field("code_SUBMIT"),
    ];
    set_field(&mut data, codedeck_http::VIEWSTATE_FIELD, &view_state);
    let target = form
        .action
        .clone()
        .filter(|action| !action.is_empty())
        .unwrap_or_else(|| fallback_path.to_owned());
    let editor_html = client
        .post_text(&target, &data, "captcha submit", ErrorCode::Solver)
        .await?;
    if editor_html.contains("Incorrect Captcha") {
        return Err(SiteError::solver("incorrect captcha answer"));
    }
    parse_editor(&editor_html)
}

async fn open_generic_editor(
    client: &SiteClient,
    target: &EditorTarget,
    options: &CaptchaOptions<'_>,
) -> SiteResult<Editor> {
    let (problem, page_view_state) = crate::problems::paging::find_problem(
        client,
        target.level,
        target.category,
        target.track,
        target.set_index,
        target.problem,
        target.program_id,
    )
    .await?;
    let mut data = vec![codedeck_http::submit_field("pcform_SUBMIT")];
    set_field(&mut data, codedeck_http::VIEWSTATE_FIELD, &page_view_state);
    set_field(&mut data, &problem.button_id, &problem.button_id);
    let detail_html = client
        .post_text(
            CODE_PROGRAM_PATH,
            &data,
            &format!("problem {:?}", problem.program_id),
            ErrorCode::Solver,
        )
        .await?;
    let detail = parse_problem_detail(&detail_html);
    submit_captcha(client, &detail_html, &detail, options, CODE_PROGRAM_PATH).await
}

/// List -> detail -> captcha submit -> editor (marks nothing solved).
pub async fn open_editor(
    client: &SiteClient,
    target: &EditorTarget,
    options: &CaptchaOptions<'_>,
) -> SiteResult<Editor> {
    crate::problems::models::exactly_one_selector(target.problem, target.program_id)
        .map_err(|error| SiteError::solver(error.message))?;
    if target.level == 1 {
        let course = course_html(client, target.category, target.track).await?;
        if !parse_chapters(&course).is_empty() {
            return open_tutor_editor(client, target, options, &course).await;
        }
    }
    open_generic_editor(client, target, options).await
}

async fn open_tutor_editor(
    client: &SiteClient,
    target: &EditorTarget,
    options: &CaptchaOptions<'_>,
    course: &str,
) -> SiteResult<Editor> {
    if target.problem.is_some_and(|index| index != 0) {
        return Err(SiteError::solver(
            "Level 1 lessons are single-unit; use --problem 0",
        ));
    }
    let (chapter, gate_html) = open_chapter(
        client,
        target.category,
        target.track,
        target.set_index,
        Some(course),
    )
    .await?;
    if !crate::problems::models::is_captcha_gate(&gate_html) {
        return Err(SiteError::solver(format!(
            "chapter already completed (summary view), nothing to solve: {}",
            chapter.title
        )));
    }
    let detail = parse_problem_detail(&gate_html);
    if let Some(wanted) = target.program_id
        && detail.program_id.is_some()
        && detail.program_id != Some(wanted)
    {
        return Err(SiteError::solver(format!(
            "ProgramID {:?} is not this lesson ({wanted})",
            detail.program_id
        )));
    }
    let mut editor =
        submit_captcha(client, &gate_html, &detail, options, TUTORPROGRAM_PATH).await?;
    editor.snapshot_poll = None;
    Ok(editor)
}
