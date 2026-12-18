use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use codedeck_parsers::{
    HtmlChild, HtmlDocument, find_poll_id, html_to_text, is_success, is_terminal, parse_html,
    partial_updates, progress_text, result_text, viewstate_of_partial,
};
use serde_json::{Map, Value, json};

fn main() -> Result<(), Box<dyn Error>> {
    let manifest_path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("usage: cargo run --example parser_results -- MANIFEST.json")?;
    let manifest: Value = serde_json::from_slice(&fs::read(&manifest_path)?)?;
    let fixtures = manifest
        .get("fixtures")
        .and_then(Value::as_array)
        .ok_or("manifest must contain a fixtures array")?;
    let base = manifest_path
        .parent()
        .ok_or("manifest path must have a parent directory")?;

    let stdout = io::stdout();
    let mut output = stdout.lock();
    for fixture in fixtures {
        let id = fixture
            .get("id")
            .and_then(Value::as_str)
            .ok_or("fixture id must be a string")?;
        let operation = fixture
            .get("operation")
            .and_then(Value::as_str)
            .ok_or("fixture operation must be a string")?;
        let input = fixture
            .get("input")
            .and_then(Value::as_str)
            .ok_or("fixture input must be a relative path")?;
        let options = fixture.get("options").cloned().unwrap_or_else(|| json!({}));
        let source = fs::read_to_string(base.join(input))?;
        let value = parser_result(operation, &source, &options)?;
        let row = json!({"id": id, "value": value});
        writeln!(output, "{}", serde_json::to_string(&row)?)?;
    }
    Ok(())
}

fn parser_result(operation: &str, source: &str, options: &Value) -> Result<Value, Box<dyn Error>> {
    let value = match operation {
        "html.to_text" => {
            let document = parse_html(source);
            let skip_labels = options
                .get("skip_labels")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            Value::String(document.text_of(document.root(), skip_labels))
        }
        "html.raw_text" => {
            let document = parse_html(source);
            Value::String(document.raw_text(document.root()))
        }
        "html.html_to_text" => Value::String(html_to_text(source)),
        "html.tree" => {
            let document = parse_html(source);
            tree_value(&document, document.root())
        }
        "html.helpers" => html_helpers(source),
        "partial.updates" => match partial_updates(source) {
            Ok(updates) => {
                let mut map = Map::new();
                for (id, content) in updates {
                    map.insert(id, Value::String(content));
                }
                Value::Object(map)
            }
            Err(_) => json!({"error": "partial_response"}),
        },
        "partial.viewstate" => match viewstate_of_partial(
            source,
            options
                .get("fallback")
                .and_then(Value::as_str)
                .unwrap_or(""),
        ) {
            Ok(value) => Value::String(value),
            Err(_) => json!({"error": "partial_response"}),
        },
        "partial.progress_text" => match partial_updates(source) {
            Ok(updates) => Value::String(progress_text(&updates)),
            Err(_) => json!({"error": "partial_response"}),
        },
        "partial.result_text" => match partial_updates(source) {
            Ok(updates) => Value::String(result_text(&updates)),
            Err(_) => json!({"error": "partial_response"}),
        },
        "partial.is_terminal" => Value::Bool(is_terminal(source)),
        "partial.is_success" => is_success(source).map_or(Value::Null, Value::Bool),
        "partial.find_poll_id" => find_poll_id(&[source]).map_or(Value::Null, Value::String),
        _ => return Err(format!("unknown parser operation: {operation}").into()),
    };
    Ok(value)
}

fn html_helpers(source: &str) -> Value {
    let document = parse_html(source);
    let root = document.root();
    let card = document.first_where(root, |node| {
        node.attrs.get("class").is_some_and(|classes| {
            classes
                .split_whitespace()
                .any(|class| matches!(class, "ui-card" | "card"))
        })
    });
    let first_row = document.first_where(root, |node| node.tag == "tr");
    let (header_title, header_label) =
        card.map_or_else(|| (String::new(), None), |card| document.header_text(card));
    let description = card.map_or_else(String::new, |card| document.description_of(card));
    let row_count = document.rows_of(root).len();
    let first_row_cells = first_row.map_or_else(Vec::new, |row| document.cells_of(row));
    json!({
        "header_title": header_title,
        "header_label": header_label,
        "description": description,
        "row_count": row_count,
        "first_row_cells": first_row_cells,
    })
}

fn tree_value(document: &HtmlDocument, id: usize) -> Value {
    let Some(node) = document.node(id) else {
        return Value::Null;
    };
    let children = node
        .children
        .iter()
        .map(|child| match child {
            HtmlChild::Element(child_id) => tree_value(document, *child_id),
            HtmlChild::Text(text) => Value::String(text.clone()),
        })
        .collect::<Vec<_>>();
    json!({"tag": node.tag, "attrs": node.attrs, "children": children})
}
