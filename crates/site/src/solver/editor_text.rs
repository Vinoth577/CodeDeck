//! Textarea discovery and multifib template helpers.

use codedeck_parsers::{HtmlChild, HtmlDocument, parse_html};

use crate::ids::fields;

const MULTIFIB_PANEL_ID: &str = "multifibpanel";

fn collect_textareas(
    document: &HtmlDocument,
    id: usize,
    divs: &mut Vec<String>,
    found: &mut Vec<(String, String, bool)>,
) {
    let Some(node) = document.node(id) else {
        return;
    };
    if node.tag == "div" {
        divs.push(node.attrs.get("id").cloned().unwrap_or_default());
    }
    if node.tag == "textarea" {
        let name = node
            .attrs
            .get("name")
            .or_else(|| node.attrs.get("id"))
            .cloned()
            .unwrap_or_default();
        if !name.is_empty() {
            let mut text = String::new();
            collect_all_text(document, id, &mut text);
            found.push((name, text, divs.iter().any(|div| div == "codediv")));
        }
    }
    for child in &node.children {
        if let HtmlChild::Element(child_id) = child {
            collect_textareas(document, *child_id, divs, found);
        }
    }
    if node.tag == "div" {
        divs.pop();
    }
}

/// Finds the free-editor code textarea: `(field name, initial code)`.
///
/// Most tracks name it `txtCode`; the daily challenge/test pages use a
/// generated name (e.g. `nzqydny1797758772869`) inside `#codediv`.
#[must_use]
pub fn find_code_field(html: &str) -> Option<(String, String)> {
    let document = parse_html(html);
    let mut found = Vec::new();
    collect_textareas(&document, document.root(), &mut Vec::new(), &mut found);
    if found.is_empty() {
        return None;
    }
    if let Some((name, code, _)) = found.iter().find(|(name, _, _)| name == fields::TXT_CODE) {
        return Some((name.clone(), code.clone()));
    }
    found
        .into_iter()
        .find(|(_, _, in_codediv)| *in_codediv)
        .map(|(name, code, _)| (name, code))
}

/// Finds the value of the hidden `txtCode` textarea, preserving whitespace.
#[must_use]
pub fn find_txtcode(html: &str) -> Option<String> {
    find_code_field(html).and_then(|(name, code)| (name == fields::TXT_CODE).then_some(code))
}

pub(super) fn collect_all_text(document: &HtmlDocument, id: usize, output: &mut String) {
    let Some(node) = document.node(id) else {
        return;
    };
    for child in &node.children {
        match child {
            HtmlChild::Text(text) => output.push_str(text),
            HtmlChild::Element(child_id) => collect_all_text(document, *child_id, output),
        }
    }
}

pub(super) fn inner_text(document: &HtmlDocument, id: usize) -> String {
    let mut parts = Vec::new();
    collect_inner(document, id, &mut parts);
    parts
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn collect_inner(document: &HtmlDocument, id: usize, parts: &mut Vec<String>) {
    let Some(node) = document.node(id) else {
        return;
    };
    for child in &node.children {
        match child {
            HtmlChild::Text(text) => parts.push(text.clone()),
            HtmlChild::Element(child_id) => {
                let tag = document
                    .node(*child_id)
                    .map(|node| node.tag.as_str())
                    .unwrap_or("");
                if tag != "script" && tag != "style" {
                    collect_inner(document, *child_id, parts);
                }
            }
        }
    }
}

pub(super) fn multifib_template(document: &HtmlDocument) -> (String, Vec<String>) {
    let Some(panel) = document.iter_nodes(document.root()).into_iter().find(|id| {
        document
            .node(*id)
            .and_then(|node| node.attrs.get("id"))
            .is_some_and(|id| id == MULTIFIB_PANEL_ID)
    }) else {
        return (String::new(), Vec::new());
    };
    let mut parts = String::new();
    let mut blanks = Vec::new();
    walk_multifib(document, panel, &mut parts, &mut blanks);
    (parts, blanks)
}

fn walk_multifib(document: &HtmlDocument, id: usize, parts: &mut String, blanks: &mut Vec<String>) {
    let Some(node) = document.node(id) else {
        return;
    };
    for child in &node.children {
        let HtmlChild::Element(child_id) = child else {
            continue;
        };
        let Some(child_node) = document.node(*child_id) else {
            continue;
        };
        if child_node.tag == "input"
            && child_node.attrs.get("type").map_or("text", String::as_str) == "text"
        {
            let name = child_node.attrs.get("name").cloned().unwrap_or_default();
            if !name.is_empty() {
                parts.push_str(&format!("{{{}}}", blanks.len()));
                blanks.push(name);
            }
            continue;
        }
        if child_node.tag == "pre" {
            parts.push_str(&document.text_of(*child_id, false));
            continue;
        }
        if child_node.tag == "script" {
            continue;
        }
        walk_multifib(document, *child_id, parts, blanks);
    }
}
