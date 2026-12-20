use std::sync::LazyLock;

use codedeck_parsers::{HtmlDocument, parse_html};
use regex::Regex;

use crate::ids::tables;
use crate::medals::{BranchMedal, MedalCounts, MedalsResult, TeamMedal};

static FILTER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"id="(rptbl:[^"]*:filter)""#).expect("filter regex is valid"));

pub(super) fn int_of(text: &str) -> u64 {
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

mod students;

pub use students::parse_student_rows;

/// Discovers the `rptbl` column filter input id.
pub fn find_filter_field(html: &str) -> String {
    FILTER_RE.captures(html).map_or_else(
        || format!("{}:j_id_44:filter", tables::MEDALS),
        |caps| caps[1].to_owned(),
    )
}
