use std::sync::LazyLock;

use codedeck_parsers::{HtmlChild, parse_html};
use regex::Regex;
use serde::Serialize;

use crate::client::SiteClient;
use crate::forms::{find_form_with_field, form_view_state};
use crate::partial::{partial_updates_checked, update_value, viewstate_of_partial};
use crate::problems::models::{Chapter, LANGUAGE_RE, ProblemDetail, ProgramSet};
use crate::problems::nav::{pick, post_button, set_page_html};
use crate::problems::parse::parse_problem_detail;
use crate::solver::editor::find_txtcode;
use crate::{ErrorCode, SiteError, SiteResult};

pub const TUTORPROGRAM_PATH: &str = "/faces/candidate/tutorprogram.xhtml";
pub const TUTORPROGRAMSUMMARY_PATH: &str = "/faces/candidate/tutorprogramsummary.xhtml";
pub const UNIT_SELECT_ID: &str = "j_id_3o_input";
pub const UNIT_SELECT_SOURCE: &str = "j_id_3o";

static CHAPTER_BUTTON_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^j_id_4i:(cttbl|completedtbl):(\d+):j_id_(4q|4z)$")
        .expect("chapter button regex is valid")
});
static UNITS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Units:\s*(\d+)").expect("units regex is valid"));
const THEME_TOKENS: [&str; 25] = [
    "ambiance",
    "chaos",
    "cobalt",
    "idle_fingers",
    "krtheme",
    "kr_theme",
    "merbivore",
    "monokai",
    "pastel",
    "solarized",
    "terminal",
    "tomorrow",
    "twilight",
    "vibrant",
    "chrome",
    "crimson_editor",
    "dawn",
    "dreamweaver",
    "eclipse",
    "github",
    "iplastic",
    "textmate",
    "xcode",
    "katzenmilch",
    "sqlserver",
];

#[derive(Clone, Debug, Serialize)]
pub struct UnitOption {
    pub value: String,
    pub label: String,
    pub selected: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct UnitLesson {
    pub label: String,
    pub code: String,
    pub statement: String,
}

/// Parses Level-1 chapter rows from both learning and completed tabs.
#[must_use]
pub fn parse_chapters(html: &str) -> Vec<Chapter> {
    let document = parse_html(html);
    let mut chapters = Vec::new();
    for id in document.iter_nodes(document.root()) {
        let Some(node) = document.node(id) else {
            continue;
        };
        if node.tag != "button" {
            continue;
        }
        let button_id = node.attrs.get("id").cloned().unwrap_or_default();
        let Some(captures) = CHAPTER_BUTTON_RE.captures(&button_id) else {
            continue;
        };
        let row = ancestor_row(&document, id);
        let title = document
            .first_where(row, |node| node.tag == "b")
            .map_or_else(String::new, |bold| document.text_of(bold, false));
        let text = document.text_of(row, false);
        let index = chapters.len();
        chapters.push(Chapter {
            index,
            title,
            language: LANGUAGE_RE.captures(&text).map(|caps| caps[1].to_owned()),
            units: UNITS_RE
                .captures(&text)
                .and_then(|caps| caps[1].parse().ok()),
            status: if &captures[1] == "cttbl" {
                "learning".to_owned()
            } else {
                "completed".to_owned()
            },
            button_id,
        });
    }
    chapters
}

fn ancestor_row(document: &codedeck_parsers::HtmlDocument, id: usize) -> usize {
    let mut current = Some(id);
    while let Some(node_id) = current {
        let Some(node) = document.node(node_id) else {
            break;
        };
        if node.tag == "tr" {
            return node_id;
        }
        current = node.parent;
    }
    id
}

/// Level-1 course page after category -> track drill-down.
pub async fn course_html(
    client: &SiteClient,
    category_index: usize,
    track_index: usize,
) -> SiteResult<String> {
    set_page_html(client, 1, category_index, track_index).await
}

/// Opens a chapter and returns it with the lesson/summary HTML.
pub async fn open_chapter(
    client: &SiteClient,
    category_index: usize,
    track_index: usize,
    chapter_index: usize,
) -> SiteResult<(Chapter, String)> {
    let html = course_html(client, category_index, track_index).await?;
    let chapters = parse_chapters(&html);
    let chapter = pick(&chapters, chapter_index, |item| item.index, "chapter")?.clone();
    let lesson_html = post_button(
        client,
        &html,
        &chapter.button_id,
        TUTORPROGRAM_PATH,
        &format!("chapter {chapter_index}"),
        ErrorCode::Problems,
    )
    .await?;
    Ok((chapter, lesson_html))
}

/// Raw text of every non-empty `<pre>` block.
#[must_use]
pub fn pre_blocks(html: &str) -> Vec<String> {
    let document = parse_html(html);
    document
        .iter_nodes(document.root())
        .into_iter()
        .filter_map(|id| {
            let node = document.node(id)?;
            (node.tag == "pre")
                .then(|| document.raw_text(id))
                .filter(|text| !text.is_empty())
        })
        .collect()
}

/// Drops UI junk lines (editor theme lists and view-mode notices).
#[must_use]
pub fn clean_lines(text: &str) -> String {
    let mut kept = Vec::new();
    for line in text.lines() {
        let tokens: Vec<String> = line
            .split_whitespace()
            .map(|token| token.trim_matches(',').to_ascii_lowercase())
            .collect();
        let theme_hits = tokens
            .iter()
            .filter(|token| THEME_TOKENS.contains(&token.as_str()))
            .count();
        if theme_hits >= 4 || line.trim() == "ONLY VIEW MODE" {
            continue;
        }
        kept.push(line.trim_end().to_owned());
    }
    kept.join("\n").trim().to_owned()
}

/// Ordered `<p>`/`<pre>` segments from the `#code` panel, cleaned.
#[must_use]
pub fn panel_segments(html: &str) -> String {
    let document = parse_html(html);
    let panel = document
        .first_where(document.root(), |node| {
            node.attrs.get("id").is_some_and(|id| id == "code")
        })
        .unwrap_or(document.root());
    let mut segments: Vec<String> = Vec::new();
    walk_panel(&document, panel, &mut segments);
    let deduped: Vec<String> = segments
        .iter()
        .enumerate()
        .filter_map(|(index, value)| {
            if index == 0 || value != &segments[index - 1] {
                Some(value.clone())
            } else {
                None
            }
        })
        .collect();
    clean_lines(&deduped.join("\n\n"))
}

fn walk_panel(document: &codedeck_parsers::HtmlDocument, id: usize, segments: &mut Vec<String>) {
    let Some(node) = document.node(id) else {
        return;
    };
    if ["script", "style", "select", "button", "textarea", "input"].contains(&node.tag.as_str()) {
        return;
    }
    if node.tag == "pre" {
        let text = document.raw_text(id);
        if !text.is_empty() {
            segments.push(text);
        }
        return;
    }
    if node.tag == "p" {
        let text = document.text_of(id, false);
        if !text.is_empty() {
            segments.push(text);
        }
        return;
    }
    for child in &node.children {
        if let HtmlChild::Element(child_id) = child {
            walk_panel(document, *child_id, segments);
        }
    }
}

/// Detail for an opened chapter (gate or completed-summary shape).
#[must_use]
pub fn lesson_detail(html: &str, chapter: &Chapter) -> ProblemDetail {
    if html.contains("capval") {
        let mut detail = parse_problem_detail(html);
        if detail.title.is_empty() {
            detail.title = chapter.title.clone();
        }
        let pres = pre_blocks(html);
        if !pres.is_empty() {
            detail.statement = format!(
                "{}\n\nExample program:\n{}",
                detail.statement,
                pres.join("\n")
            )
            .trim()
            .to_owned();
        }
        return detail;
    }
    let document = parse_html(html);
    let select = document.first_where(document.root(), |node| {
        node.tag == "select" && node.attrs.get("id").is_some_and(|id| id == UNIT_SELECT_ID)
    });
    let mut title = chapter.title.clone();
    if let Some(select) = select {
        for id in document.iter_nodes(select) {
            let Some(node) = document.node(id) else {
                continue;
            };
            if node.tag == "option" && node.attrs.contains_key("selected") {
                let text = document.text_of(id, false);
                if !text.is_empty() {
                    title = text;
                    break;
                }
            }
        }
    }
    let mut statement = panel_segments(html);
    if statement.is_empty() {
        let full_text = codedeck_parsers::html_to_text(html);
        statement = if let Some(index) = full_text.find("Hint:") {
            let start = index.saturating_sub(800);
            let end = (index + 800).min(full_text.len());
            full_text[start..end].trim().to_owned()
        } else {
            let len = full_text.len();
            full_text[len.saturating_sub(1200)..].trim().to_owned()
        };
    }
    ProblemDetail {
        program_id: None,
        title,
        set_title: Some(chapter.title.clone()),
        time_limit_ms: None,
        statement,
        captcha_present: false,
        captcha_png: None,
    }
}

/// Parses chapter unit options from the completed-summary selector.
#[must_use]
pub fn parse_units(html: &str) -> Vec<UnitOption> {
    let document = parse_html(html);
    let Some(select) = document.first_where(document.root(), |node| {
        node.tag == "select" && node.attrs.get("id").is_some_and(|id| id == UNIT_SELECT_ID)
    }) else {
        return Vec::new();
    };
    document
        .iter_nodes(select)
        .into_iter()
        .filter_map(|id| {
            let node = document.node(id)?;
            (node.tag == "option").then(|| UnitOption {
                value: node.attrs.get("value").cloned().unwrap_or_default(),
                label: document.text_of(id, false),
                selected: node.attrs.contains_key("selected"),
            })
        })
        .collect()
}

fn statement_after_label(full_text: &str, label: &str) -> String {
    match full_text.rfind(label) {
        Some(index) => full_text[index + label.len()..].trim().to_owned(),
        None => full_text.trim().to_owned(),
    }
}

fn lesson_from_html(label: &str, source_html: &str) -> UnitLesson {
    UnitLesson {
        label: label.to_owned(),
        code: find_txtcode(source_html).unwrap_or_default(),
        statement: statement_after_label(&codedeck_parsers::html_to_text(source_html), label),
    }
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
    let (chapter, html) = open_chapter(client, category_index, track_index, chapter_index).await?;
    if html.contains("capval") {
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
