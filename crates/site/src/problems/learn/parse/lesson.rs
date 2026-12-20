//! Lesson statement/panel extraction.

use codedeck_parsers::{HtmlChild, parse_html};

use crate::problems::models::ProblemDetail;
use crate::problems::parse::parse_problem_detail;

use super::{Chapter, THEME_TOKENS, UNIT_SELECT_ID};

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
pub(super) fn char_window(text: &str, start: usize, end: usize) -> &str {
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
