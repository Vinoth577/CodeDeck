use crate::client::SiteClient;
use crate::forms::{find_form_with_field, form_view_state};
use crate::partial::{partial_updates_checked, update_value, viewstate_of_partial};
use crate::problems::models::{Chapter, ProgramSet};
use crate::problems::nav::{pick, post_button, set_page_html};
use crate::{ErrorCode, SiteError, SiteResult};

mod parse;

use parse::lesson_from_html;
pub use parse::{
    UNIT_SELECT_ID, UNIT_SELECT_SOURCE, UnitLesson, lesson_detail, parse_chapters, parse_units,
};

pub const TUTORPROGRAM_PATH: &str = "/faces/candidate/tutorprogram.xhtml";
pub const TUTORPROGRAMSUMMARY_PATH: &str = "/faces/candidate/tutorprogramsummary.xhtml";

/// Level-1 course page after category -> track drill-down.
pub async fn course_html(
    client: &SiteClient,
    category_index: usize,
    track_index: usize,
) -> SiteResult<String> {
    set_page_html(client, 1, category_index, track_index).await
}

/// Opens a chapter and returns it with the lesson/summary HTML.
///
/// `html` reuses an already-fetched course page (callers that had to parse
/// it anyway), saving a duplicate GET.
pub async fn open_chapter(
    client: &SiteClient,
    category_index: usize,
    track_index: usize,
    chapter_index: usize,
    html: Option<&str>,
) -> SiteResult<(Chapter, String)> {
    let page = match html {
        Some(html) => std::borrow::Cow::Borrowed(html),
        None => std::borrow::Cow::Owned(course_html(client, category_index, track_index).await?),
    };
    let chapters = parse_chapters(&page);
    let chapter = pick(&chapters, chapter_index, |item| item.index, "chapter")?.clone();
    let lesson_html = post_button(
        client,
        &page,
        &chapter.button_id,
        TUTORPROGRAM_PATH,
        &format!("chapter {chapter_index}"),
        ErrorCode::Problems,
    )
    .await?;
    Ok((chapter, lesson_html))
}

async fn switch_unit(
    client: &SiteClient,
    action: &str,
    unit_value: &str,
    initial_code: &str,
    view_state: &str,
) -> SiteResult<(String, String)> {
    let data = vec![
        (codedeck_http::PARTIAL_AJAX.to_owned(), "true".to_owned()),
        (
            codedeck_http::PARTIAL_SOURCE.to_owned(),
            UNIT_SELECT_SOURCE.to_owned(),
        ),
        (
            codedeck_http::PARTIAL_BEHAVIOR_EVENT.to_owned(),
            "change".to_owned(),
        ),
        (
            codedeck_http::PARTIAL_EXECUTE.to_owned(),
            UNIT_SELECT_SOURCE.to_owned(),
        ),
        (codedeck_http::PARTIAL_RENDER.to_owned(), "code".to_owned()),
        (UNIT_SELECT_ID.to_owned(), unit_value.to_owned()),
        ("txtCode".to_owned(), initial_code.to_owned()),
        codedeck_http::submit_field("code_SUBMIT"),
        (
            codedeck_http::VIEWSTATE_FIELD.to_owned(),
            view_state.to_owned(),
        ),
    ];
    let xml = client
        .post_text(action, &data, "unit switch", ErrorCode::Problems)
        .await?;
    let updates = partial_updates_checked(&xml)?;
    let next_view_state = viewstate_of_partial(&xml, view_state)?;
    let fragment = update_value(&updates, "code").to_owned();
    Ok((next_view_state, fragment))
}

/// Harvests every unit's solution code from a completed Level-1 chapter.
pub async fn harvest_completed(
    client: &SiteClient,
    category_index: usize,
    track_index: usize,
    chapter_index: usize,
) -> SiteResult<(Chapter, Vec<UnitLesson>)> {
    let (chapter, html) =
        open_chapter(client, category_index, track_index, chapter_index, None).await?;
    if crate::problems::models::is_captcha_gate(&html) {
        return Err(SiteError::problems(
            "chapter is not a completed summary (in-progress gate)",
        ));
    }
    let units = parse_units(&html);
    if units.is_empty() {
        return Err(SiteError::problems("no unit selector on summary page"));
    }
    let Some(form) = find_form_with_field(&html, UNIT_SELECT_ID) else {
        return Err(SiteError::problems("summary form not found"));
    };
    let mut view_state = form_view_state(&form, ErrorCode::Problems)?;
    let selected = units
        .iter()
        .find(|unit| unit.selected)
        .unwrap_or(&units[0])
        .clone();
    let mut lessons: Vec<(String, UnitLesson)> = Vec::new();
    let initial = lesson_from_html(&selected.label, &html);
    let mut current_code = initial.code.clone();
    lessons.push((selected.value.clone(), initial));
    let action = form
        .action
        .clone()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| TUTORPROGRAMSUMMARY_PATH.to_owned());
    for unit in &units {
        if lessons.iter().any(|(value, _)| value == &unit.value) {
            continue;
        }
        let (next_view, fragment) =
            switch_unit(client, &action, &unit.value, &current_code, &view_state).await?;
        view_state = next_view;
        let lesson = lesson_from_html(&unit.label, &fragment);
        current_code = lesson.code.clone();
        lessons.push((unit.value.clone(), lesson));
    }
    let ordered = units
        .iter()
        .filter_map(|unit| {
            lessons
                .iter()
                .find(|(value, _)| value == &unit.value)
                .map(|(_, lesson)| lesson.clone())
        })
        .collect();
    Ok((chapter, ordered))
}

/// Builds Level-1 `ProgramSet` entries from chapter rows, if any.
pub(crate) fn chapters_as_sets(chapters: &[Chapter]) -> Vec<ProgramSet> {
    chapters
        .iter()
        .map(|chapter| ProgramSet {
            index: chapter.index,
            title: chapter.title.clone(),
            language: chapter.language.clone(),
            challenges_count: chapter.units,
            button_id: chapter.button_id.clone(),
            status: Some(chapter.status.clone()),
        })
        .collect()
}
