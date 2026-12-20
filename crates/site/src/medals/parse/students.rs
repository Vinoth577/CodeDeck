//! Student medal rows from the reputation table.

use codedeck_parsers::{HtmlChild, HtmlDocument, parse_html};

use super::int_of;
use crate::ids::tables;
use crate::medals::{MedalCounts, StudentMedal};

fn student_row_ids(document: &HtmlDocument) -> Vec<usize> {
    let tbody = document.first_where(document.root(), |node| {
        node.attrs
            .get("id")
            .is_some_and(|id| id == &format!("{}_data", tables::MEDALS))
    });
    let scope = tbody.unwrap_or(document.root());
    document
        .iter_nodes(scope)
        .into_iter()
        .filter(|id| {
            document
                .node(*id)
                .is_some_and(|node| node.tag == "tr" && node.attrs.contains_key("data-ri"))
        })
        .collect()
}

fn row_cell_ids(document: &HtmlDocument, row: usize) -> Vec<usize> {
    let Some(node) = document.node(row) else {
        return Vec::new();
    };
    node.children
        .iter()
        .filter_map(|child| match child {
            HtmlChild::Element(id) if document.node(*id).is_some_and(|cell| cell.tag == "td") => {
                Some(*id)
            }
            _ => None,
        })
        .collect()
}

fn medal_counts(vals: &[String]) -> MedalCounts {
    MedalCounts {
        gold: vals.get(2).map_or(0, |value| int_of(value)),
        silver: vals.get(3).map_or(0, |value| int_of(value)),
        bronze: vals.get(4).map_or(0, |value| int_of(value)),
    }
}

fn parse_student_row(document: &HtmlDocument, row: usize) -> Option<StudentMedal> {
    let cells = row_cell_ids(document, row);
    if cells.len() < 2 {
        return None;
    }
    let raw = document.raw_text(cells[0]);
    let lines: Vec<&str> = raw
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let (name, branch, registration) = if lines.len() >= 3 {
        (
            lines[0].to_owned(),
            lines[1].to_owned(),
            lines[2].to_owned(),
        )
    } else {
        let text = document.text_of(cells[0], false);
        let tokens: Vec<&str> = text.split_whitespace().collect();
        if tokens.len() < 3 {
            return None;
        }
        (
            tokens[..tokens.len() - 2].join(" "),
            tokens[tokens.len() - 2].to_owned(),
            tokens[tokens.len() - 1].to_owned(),
        )
    };
    let nested = document.first_where(cells[1], |node| node.tag == "tr");
    let vals: Vec<String> = match nested {
        Some(nested) => document.cells_of(nested),
        None => {
            let all = document.cells_of(row);
            all.into_iter().skip(1).collect()
        }
    };
    let rank = document
        .node(row)
        .and_then(|node| node.attrs.get("data-ri"))
        .map_or(0, |value| int_of(value))
        + 1;
    Some(StudentMedal {
        rank,
        name,
        branch,
        registration,
        level: vals.first().cloned().unwrap_or_default(),
        school: vals.get(1).map_or(0, |value| int_of(value)),
        counts: medal_counts(&vals),
    })
}

/// Parses student rows from a full page or Ajax row fragment.
#[must_use]
pub fn parse_student_rows(fragment: &str) -> Vec<StudentMedal> {
    let document = parse_html(fragment);
    student_row_ids(&document)
        .into_iter()
        .filter_map(|row| parse_student_row(&document, row))
        .collect()
}
