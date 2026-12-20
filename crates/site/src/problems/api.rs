use crate::client::SiteClient;
use crate::forms::set_field;
use crate::problems::learn::{
    chapters_as_sets, course_html, lesson_detail, open_chapter, parse_chapters,
};
use crate::problems::models::{
    CODE_PROGRAM_PATH, Category, Level, Problem, ProblemDetail, ProgramSet, TRACKS_HOME_PATH, Track,
};
use crate::problems::nav::{category_html, get_html, set_page_html, track_page_html};
use crate::problems::paging::{find_problem, list_all_problems, list_problem_page};
use crate::problems::parse::{
    parse_categories, parse_levels, parse_problem_detail, parse_sets, parse_tracks,
};
use crate::{ErrorCode, SiteError, SiteResult};

/// Lists programming levels (Prime 100 is excluded by VALID_LEVELS).
pub async fn list_levels(client: &SiteClient) -> SiteResult<Vec<Level>> {
    let html = get_html(client, TRACKS_HOME_PATH, "programming levels").await?;
    Ok(parse_levels(&html))
}

/// Lists categories for a level.
pub async fn list_categories(client: &SiteClient, level: i32) -> SiteResult<Vec<Category>> {
    let html = category_html(client, level).await?;
    Ok(parse_categories(&html))
}

/// Lists tracks in a category.
pub async fn list_tracks(
    client: &SiteClient,
    level: i32,
    category_index: usize,
) -> SiteResult<Vec<Track>> {
    let html = track_page_html(client, level, category_index).await?;
    Ok(parse_tracks(&html))
}

/// The Level-1 course page when it holds tutorial chapters.
async fn level1_course(
    client: &SiteClient,
    category_index: usize,
    track_index: usize,
) -> SiteResult<Option<String>> {
    let html = course_html(client, category_index, track_index).await?;
    Ok((!parse_chapters(&html).is_empty()).then_some(html))
}

/// Lists sets in a track (level 1 tutorial chapters map to sets).
pub async fn list_sets(
    client: &SiteClient,
    level: i32,
    category_index: usize,
    track_index: usize,
) -> SiteResult<Vec<ProgramSet>> {
    if level == 1 {
        let html = course_html(client, category_index, track_index).await?;
        let chapters = parse_chapters(&html);
        if !chapters.is_empty() {
            return Ok(chapters_as_sets(&chapters));
        }
        return Ok(parse_sets(&html));
    }
    let html = set_page_html(client, level, category_index, track_index).await?;
    Ok(parse_sets(&html))
}

/// Lists problems in a set (all pages, or a single 0-based page).
pub async fn list_problems(
    client: &SiteClient,
    level: i32,
    category_index: usize,
    track_index: usize,
    set_index: usize,
    page: Option<usize>,
) -> SiteResult<Vec<Problem>> {
    if level == 1 {
        if let Some(course) = level1_course(client, category_index, track_index).await? {
            if let Some(page) = page.filter(|page| *page != 0) {
                return Err(SiteError::problems(format!(
                    "page {page} out of range for a lesson"
                )));
            }
            let (chapter, lesson_html) = open_chapter(
                client,
                category_index,
                track_index,
                set_index,
                Some(&course),
            )
            .await?;
            let detail = lesson_detail(&lesson_html, &chapter);
            return Ok(vec![Problem {
                index: 0,
                title: if detail.title.is_empty() {
                    chapter.title
                } else {
                    detail.title
                },
                program_id: detail.program_id,
                solved_by: None,
                button_id: String::new(),
            }]);
        }
    }
    match page {
        None => list_all_problems(client, level, category_index, track_index, set_index).await,
        Some(page) => {
            list_problem_page(client, level, category_index, track_index, set_index, page).await
        }
    }
}

/// Fetches a problem detail page (statement + captcha), searching all list pages.
pub async fn get_problem_detail(
    client: &SiteClient,
    level: i32,
    category_index: usize,
    track_index: usize,
    set_index: usize,
    problem_index: Option<usize>,
    program_id: Option<u64>,
) -> SiteResult<ProblemDetail> {
    if level == 1 {
        if let Some(course) = level1_course(client, category_index, track_index).await? {
            if problem_index.is_some() == program_id.is_some() {
                return Err(SiteError::problems(
                    "give exactly one of problem_index / program_id",
                ));
            }
            if problem_index.is_some_and(|index| index != 0) {
                return Err(SiteError::problems(
                    "Level 1 lessons are single-unit; use --problem 0",
                ));
            }
            let (chapter, lesson_html) = open_chapter(
                client,
                category_index,
                track_index,
                set_index,
                Some(&course),
            )
            .await?;
            let detail = lesson_detail(&lesson_html, &chapter);
            if let Some(wanted) = program_id {
                if detail.program_id.is_some() && detail.program_id != Some(wanted) {
                    return Err(SiteError::problems(format!(
                        "ProgramID {wanted} is not this lesson ({:?})",
                        detail.program_id
                    )));
                }
            }
            return Ok(detail);
        }
    }
    let (problem, page_view_state) = find_problem(
        client,
        level,
        category_index,
        track_index,
        set_index,
        problem_index,
        program_id,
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
            ErrorCode::Problems,
        )
        .await?;
    Ok(parse_problem_detail(&detail_html))
}
