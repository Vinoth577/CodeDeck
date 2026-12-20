//! Pure parsing helpers for Level-1 learning pages.

use std::sync::LazyLock;

use codedeck_parsers::{HtmlChild, parse_html};
use regex::Regex;
use serde::Serialize;

use crate::problems::models::{Chapter, LANGUAGE_RE, ProblemDetail};
use crate::problems::parse::parse_problem_detail;
use crate::solver::editor::find_txtcode;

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
/// Byte window snapped inward to UTF-8 char boundaries.
fn char_window(text: &str, start: usize, end: usize) -> &str {
    let mut start = start.min(text.len());
    let mut end = end.min(text.len());
    while start < end && !text.is_char_boundary(start) {
        start += 1;
    }
    while end > start && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[start..end]
}

/// Lesson detail from a completed summary or an in-progress captcha gate.
pub fn lesson_detail(html: &str, chapter: &Chapter) -> ProblemDetail {
    if crate::problems::models::is_captcha_gate(html) {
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
            char_window(&full_text, index.saturating_sub(800), index + 800)
                .trim()
                .to_owned()
        } else {
            let len = full_text.len();
            char_window(&full_text, len.saturating_sub(1200), len)
                .trim()
                .to_owned()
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

pub(super) fn lesson_from_html(label: &str, source_html: &str) -> UnitLesson {
    UnitLesson {
        label: label.to_owned(),
        code: find_txtcode(source_html).unwrap_or_default(),
        statement: statement_after_label(&codedeck_parsers::html_to_text(source_html), label),
    }
}

#[cfg(test)]
mod tests {
    use super::char_window;

    #[test]
    fn unit_select_id_is_the_source_input() {
        assert_eq!(
            super::UNIT_SELECT_ID,
            format!("{}_input", super::UNIT_SELECT_SOURCE)
        );
    }

    #[test]
    fn char_window_snaps_to_utf8_boundaries() {
        let text = "aé日b";
        assert_eq!(char_window(text, 1, 4), "é");
        assert_eq!(char_window(text, 0, 2), "a");
        assert_eq!(char_window(text, 2, 7), "日b");
        assert_eq!(char_window(text, 0, 99), text);
        assert_eq!(char_window(text, 9, 99), "");
    }
}
