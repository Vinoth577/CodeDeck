use std::sync::LazyLock;

use codedeck_parsers::{HtmlChild, HtmlDocument, parse_html};
use regex::Regex;

use crate::medals::{BranchMedal, MedalCounts, MedalsResult, StudentMedal, TABLE_ID, TeamMedal};

static ROWCOUNT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"rowCount:(\d+)").expect("rowcount regex is valid"));
static ROWS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"rows:(\d+)").expect("rows regex is valid"));
static FILTER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"id="(rptbl:[^"]*:filter)""#).expect("filter regex is valid"));

fn int_of(text: &str) -> u64 {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    digits.parse().unwrap_or(0)
}

fn has_class(document: &HtmlDocument, id: usize, wanted: &str) -> bool {
    document.classes_of(id).contains(&wanted)
}

fn stat_counts(document: &HtmlDocument, card: usize) -> MedalCounts {
    let mut counts = MedalCounts::default();
    for id in document.iter_nodes(card) {
        let Some(node) = document.node(id) else {
            continue;
        };
        if node.tag != "div" || !has_class(document, id, "statistic") {
            continue;
        }
        let label = document.first_where(id, |node| {
            node.tag == "div"
                && node
                    .attrs
                    .get("class")
                    .is_some_and(|class| class.split_whitespace().any(|part| part == "label"))
        });
        let value = document.first_where(id, |node| {
            node.tag == "div"
                && node
                    .attrs
                    .get("class")
                    .is_some_and(|class| class.split_whitespace().any(|part| part == "value"))
        });
        let name = label.map_or_else(String::new, |id| {
            document.text_of(id, false).to_ascii_lowercase()
        });
        let num = value.map_or(0, |id| int_of(&document.text_of(id, false)));
        if name.contains("gold") {
            counts.gold = num;
        } else if name.contains("silver") {
            counts.silver = num;
        } else if name.contains("bronze") {
            counts.bronze = num;
        }
    }
    counts
}

struct Sections {
    own: Vec<usize>,
    branch: Vec<usize>,
    team: Vec<usize>,
}

fn section_cards(document: &HtmlDocument) -> Sections {
    let mut out = Sections {
        own: Vec::new(),
        branch: Vec::new(),
        team: Vec::new(),
    };
    let mut current = 0usize;
    for id in document.iter_nodes(document.root()) {
        let Some(node) = document.node(id) else {
            continue;
        };
        if node.tag != "div" {
            continue;
        }
        if has_class(document, id, "ribbon") {
            let label = document.text_of(id, false).to_ascii_lowercase();
            if label.contains("branch") {
                current = 1;
            } else if label.contains("team") {
                current = 2;
            }
        } else if has_class(document, id, "card") {
            match current {
                0 => out.own.push(id),
                1 => out.branch.push(id),
                _ => out.team.push(id),
            }
        }
    }
    out
}

fn card_label(document: &HtmlDocument, card: usize, wanted: &[&str]) -> Option<String> {
    for id in document.iter_nodes(card) {
        let Some(node) = document.node(id) else {
            continue;
        };
        if node.tag != "span" || !has_class(document, id, "label") {
            continue;
        }
        let classes = document.classes_of(id);
        if wanted.iter().all(|want| classes.contains(want)) {
            let text = document.text_of(id, false);
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    None
}

fn parse_team_card(document: &HtmlDocument, card: usize) -> Option<TeamMedal> {
    let team = card_label(document, card, &["black"])?;
    let counts = stat_counts(document, card);
    let staff_text = card_label(document, card, &["grey", "circular"]).unwrap_or_default();
    let staff = staff_text
        .split('/')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect();
    Some(TeamMedal {
        team,
        staff,
        counts,
    })
}

fn parse_branch_card(document: &HtmlDocument, card: usize) -> Option<BranchMedal> {
    let branch = card_label(document, card, &["black"])?;
    let counts = stat_counts(document, card);
    Some(BranchMedal { branch, counts })
}

/// Parses own/branch/team medal cards from the full reputation page.
#[must_use]
pub fn parse_summary(html: &str) -> MedalsResult {
    let document = parse_html(html);
    let sections = section_cards(&document);
    let own = sections
        .own
        .first()
        .map_or_else(MedalCounts::default, |card| stat_counts(&document, *card));
    let branches = sections
        .branch
        .iter()
        .filter_map(|card| parse_branch_card(&document, *card))
        .collect();
    let teams = sections
        .team
        .iter()
        .filter_map(|card| parse_team_card(&document, *card))
        .collect();
    MedalsResult {
        own,
        branches,
        teams,
        students: Vec::new(),
        filter_text: None,
    }
}

fn student_row_ids(document: &HtmlDocument) -> Vec<usize> {
    let tbody = document.first_where(document.root(), |node| {
        node.attrs
            .get("id")
            .is_some_and(|id| id == &format!("{TABLE_ID}_data"))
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

/// Discovers the `rptbl` column filter input id.
#[must_use]
pub fn find_filter_field(html: &str) -> String {
    FILTER_RE.captures(html).map_or_else(
        || "rptbl:j_id_44:filter".to_owned(),
        |caps| caps[1].to_owned(),
    )
}

/// Total row count from the paginator config, else zero.
#[must_use]
pub fn row_count_of(html: &str) -> usize {
    ROWCOUNT_RE
        .captures(html)
        .and_then(|caps| caps[1].parse().ok())
        .unwrap_or(0)
}

/// Rows per page from the paginator config, else 50.
#[must_use]
pub fn rows_per_page_of(html: &str) -> usize {
    ROWS_RE
        .captures(html)
        .and_then(|caps| caps[1].parse().ok())
        .unwrap_or(50)
}
