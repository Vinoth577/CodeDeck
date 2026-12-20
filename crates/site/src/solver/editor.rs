use std::collections::BTreeMap;
use std::sync::LazyLock;

use codedeck_parsers::{HtmlChild, HtmlDocument, parse_html};
use regex::Regex;

use crate::forms::{find_form_with_field, form_view_state};
use crate::solver::models::{Editor, Language};
use crate::{ErrorCode, SiteError, SiteResult};

const SOLUTION_PANEL_ID: &str = "solndiv";
const MULTIFIB_PANEL_ID: &str = "multifibpanel";

static SNAP_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"cw\("Poll","[^"]+",\{id:"([^"]+)"[^}]{0,200}?PrimeFaces\.ab\(\{s:"([^"]+)",f:"[^"]+",p:"([^"]*)",u:"([^"]*)""#,
    )
    .expect("snapshot regex is valid")
});
static EXEC_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\bp:"([^"]*)""#).expect("execute regex is valid"));
static RENDER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\bu:"([^"]*)""#).expect("render regex is valid"));

/// `(poll_id, execute, render)` of the editor snapshot poll, if any.
#[must_use]
pub fn snapshot_config(html: &str) -> Option<(String, String, String)> {
    for captures in SNAP_RE.captures_iter(html) {
        let poll_id = &captures[1];
        let source = &captures[2];
        if poll_id.to_ascii_lowercase().contains("snap")
            || source.to_ascii_lowercase().contains("snap")
        {
            return Some((
                poll_id.to_owned(),
                captures[3].to_owned(),
                captures[4].to_owned(),
            ));
        }
    }
    None
}

/// Collects `(name, text, inside #codediv)` for every named textarea.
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
    if let Some((name, code, _)) = found.iter().find(|(name, _, _)| name == "txtCode") {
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
    find_code_field(html).and_then(|(name, code)| (name == "txtCode").then_some(code))
}

fn collect_all_text(document: &HtmlDocument, id: usize, output: &mut String) {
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

fn inner_text(document: &HtmlDocument, id: usize) -> String {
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

fn languages(document: &HtmlDocument) -> (Vec<Language>, Option<String>) {
    let select = document.iter_nodes(document.root()).into_iter().find(|id| {
        document.node(*id).is_some_and(|node| {
            node.tag == "select"
                && (node.attrs.get("id").is_some_and(|id| id == "langs_input")
                    || node
                        .attrs
                        .get("name")
                        .is_some_and(|name| name == "langs_input"))
        })
    });
    let Some(select) = select else {
        return (Vec::new(), None);
    };
    let mut languages = Vec::new();
    let mut selected = None;
    for id in document.iter_nodes(select) {
        let Some(node) = document.node(id) else {
            continue;
        };
        if node.tag != "option" {
            continue;
        }
        let value = node.attrs.get("value").cloned().unwrap_or_default();
        languages.push(Language {
            value: value.clone(),
            label: document.text_of(id, false),
        });
        if node.attrs.contains_key("selected") {
            selected = Some(value);
        }
    }
    if selected.is_none() {
        selected = languages.first().map(|language| language.value.clone());
    }
    (languages, selected)
}

struct ButtonInfo {
    id: Option<String>,
    execute: Option<String>,
    render: Option<String>,
}

fn find_button_by_label(document: &HtmlDocument, form_id: &str, label: &str) -> Option<ButtonInfo> {
    let form = document
        .iter_nodes(document.root())
        .into_iter()
        .find(|id| {
            document.node(*id).is_some_and(|node| {
                node.tag == "form" && node.attrs.get("id").is_some_and(|id| id == form_id)
            })
        })?;
    for id in document.iter_nodes(form) {
        let Some(node) = document.node(id) else {
            continue;
        };
        if node.tag != "button" || !inner_text(document, id).eq_ignore_ascii_case(label) {
            continue;
        }
        let button_id = node
            .attrs
            .get("id")
            .filter(|value| !value.is_empty())
            .or_else(|| node.attrs.get("name"))
            .cloned();
        let onclick = node.attrs.get("onclick").map_or("", String::as_str);
        return Some(ButtonInfo {
            id: button_id,
            execute: EXEC_RE
                .captures(onclick)
                .map(|captures| captures[1].to_owned()),
            render: RENDER_RE
                .captures(onclick)
                .map(|captures| captures[1].to_owned()),
        });
    }
    None
}

fn solutions_of(document: &HtmlDocument) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let Some(panel) = document.iter_nodes(document.root()).into_iter().find(|id| {
        document
            .node(*id)
            .and_then(|node| node.attrs.get("id"))
            .is_some_and(|id| id == SOLUTION_PANEL_ID)
    }) else {
        return found;
    };
    for id in document.iter_nodes(panel) {
        let Some(node) = document.node(id) else {
            continue;
        };
        let Some(node_id) = node.attrs.get("id") else {
            continue;
        };
        if node.tag != "div" || !node_id.starts_with("soln") || node_id == SOLUTION_PANEL_ID {
            continue;
        }
        let code_node = document.iter_nodes(id).into_iter().find(|candidate| {
            document
                .node(*candidate)
                .is_some_and(|node| ["pre", "code"].contains(&node.tag.as_str()))
        });
        let mut code = String::new();
        collect_all_text(document, code_node.unwrap_or(id), &mut code);
        let code = code.trim().to_owned();
        if !code.is_empty() {
            found.insert(node_id[4..].to_owned(), code);
        }
    }
    found
}

fn multifib_template(document: &HtmlDocument) -> (String, Vec<String>) {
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

/// Parses the editor page into either the free-code or multifib shape.
pub fn parse_editor(html: &str) -> SiteResult<Editor> {
    let form = find_form_with_field(html, "langs_input")
        .or_else(|| find_form_with_field(html, codedeck_http::VIEWSTATE_FIELD))
        .ok_or_else(|| SiteError::solver("not an editor page (captcha not accepted?)"))?;
    if form
        .fields
        .iter()
        .any(|field| field.name == crate::problems::models::CAPTCHA_FIELD)
    {
        return Err(SiteError::solver(
            "not an editor page (captcha not accepted?)",
        ));
    }
    let fields: BTreeMap<String, String> = form
        .fields
        .iter()
        .map(|field| (field.name.clone(), field.value.clone()))
        .collect();
    let view_state = form_view_state(&form, ErrorCode::Solver)?;
    let snap = snapshot_config(html);
    let document = parse_html(html);
    let (languages, selected) = languages(&document);
    let run = find_button_by_label(&document, &form.id, "Run");
    let save = find_button_by_label(&document, &form.id, "Save");
    let mut editor = Editor {
        kind: String::new(),
        view_state,
        action: form.action.clone().unwrap_or_default(),
        languages,
        selected_language: selected,
        code_field: None,
        initial_code: String::new(),
        blank_fields: Vec::new(),
        save_button: save.as_ref().and_then(|info| info.id.clone()),
        run_button: run.as_ref().and_then(|info| info.id.clone()),
        custom_toggle: fields
            .contains_key("customtc_input")
            .then(|| "customtc".to_owned()),
        run_execute: run.as_ref().and_then(|info| info.execute.clone()),
        run_render: run.as_ref().and_then(|info| info.render.clone()),
        save_execute: save.as_ref().and_then(|info| info.execute.clone()),
        form_fields: fields,
        snapshot_poll: snap.as_ref().map(|value| value.0.clone()),
        snapshot_execute: snap.as_ref().map(|value| value.1.clone()),
        snapshot_render: snap.as_ref().map(|value| value.2.clone()),
        solutions: solutions_of(&document),
    };
    let code_field = find_code_field(html);
    if editor.form_fields.contains_key("txtCode") || code_field.is_some() {
        let (name, code) = code_field.unwrap_or_else(|| ("txtCode".to_owned(), String::new()));
        editor.kind = "free".to_owned();
        editor.code_field = Some(name);
        editor.initial_code = code;
        return Ok(editor);
    }
    let (template, blanks) = multifib_template(&document);
    if blanks.is_empty() {
        return Err(SiteError::solver(
            "editor page has neither txtCode nor blank fields",
        ));
    }
    editor.kind = "multifib".to_owned();
    editor.initial_code = template;
    editor.blank_fields = blanks;
    Ok(editor)
}
