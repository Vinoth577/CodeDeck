//! Solver entry flows (generic problem editor and Level-1 lessons).

use crate::ids::{forms, paths};
use crate::platform::client::SiteClient;
use crate::platform::forms::set_field;
use crate::problems::learn::{course_html, open_chapter, parse_chapters};
use crate::problems::parse::parse_problem_detail;
use crate::{ErrorCode, SiteError, SiteResult};

use crate::solver::models::Editor;

use super::CaptchaOptions;
use super::EditorTarget;
use super::captcha::submit_captcha;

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
    let mut data = vec![codedeck_http::submit_field(forms::PC_FORM)];
    set_field(&mut data, codedeck_http::VIEWSTATE_FIELD, &page_view_state);
    set_field(&mut data, &problem.button_id, &problem.button_id);
    let detail_html = client
        .post_text(
            paths::CODE_PROGRAM,
            &data,
            &format!("problem {:?}", problem.program_id),
            ErrorCode::Solver,
        )
        .await?;
    let detail = parse_problem_detail(&detail_html);
    submit_captcha(client, &detail_html, &detail, options, paths::CODE_PROGRAM).await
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
        submit_captcha(client, &gate_html, &detail, options, paths::TUTOR_PROGRAM).await?;
    editor.snapshot_poll = None;
    Ok(editor)
}
