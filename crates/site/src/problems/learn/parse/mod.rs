//! Pure parsing helpers for Level-1 learning pages.

use std::sync::LazyLock;

use codedeck_parsers::parse_html;
use regex::Regex;
use serde::Serialize;

use crate::problems::models::{Chapter, LANGUAGE_RE};
use crate::solver::editor::find_txtcode;

pub const UNIT_SELECT_ID: &str = "j_id_3o_input";
pub const UNIT_SELECT_SOURCE: &str = "j_id_3o";

static CHAPTER_BUTTON_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^j_id_4i:(cttbl|completedtbl):(\d+):j_id_(4q|4z)$")
        .expect("chapter button regex is valid")
});
static UNITS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Units:\s*(\d+)").expect("units regex is valid"));
pub(super) const THEME_TOKENS: [&str; 25] = [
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
mod lesson;

pub use lesson::lesson_detail;

/// Parses chapter unit options from the completed-summary selector.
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
mod tests;
