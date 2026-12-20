//! Problem list/category/track/set/row parsing.

use codedeck_parsers::{HtmlDocument, parse_html};
use regex::Regex;

use crate::problems::models::{
    CATEGORY_BUTTON_RE, COUNT_RE, Category, LANGUAGE_RE, Level, PROBLEM_BUTTON_RE,
    PROBLEM_TITLE_RE, Problem, ProgramSet, SET_BUTTON_RE, SOLVED_BY_RE, TRACK_BUTTON_RE, Track,
};

/// Walks every node whose `id` matches `button_re` and builds one item per
/// match from its enclosing card. Results are sorted by the extracted index.
fn cards<T>(
    html: &str,
    button_re: &Regex,
    mut build: impl FnMut(&HtmlDocument, usize, usize, &str) -> T,
    index_of: impl Fn(&T) -> usize,
) -> Vec<T> {
    let document = parse_html(html);
    let mut items = Vec::new();
    for id in document.iter_nodes(document.root()) {
        let Some(node) = document.node(id) else {
            continue;
        };
        let button_id = node.attrs.get("id").cloned().unwrap_or_default();
        let Some(captures) = button_re.captures(&button_id) else {
            continue;
        };
        let index = captures[1].parse().unwrap_or_default();
        let card = document.card_of(id).unwrap_or(id);
        items.push(build(&document, card, index, &button_id));
    }
    items.sort_by_key(index_of);
    items
}

/// Parses the programming-level cards from `trackshome.xhtml`.
#[must_use]
pub fn parse_levels(html: &str) -> Vec<Level> {
    let document = parse_html(html);
    let mut levels = Vec::new();
    for id in document.iter_nodes(document.root()) {
        let Some(node) = document.node(id) else {
            continue;
        };
        if node.tag != "a" {
            continue;
        }
        let href = node.attrs.get("href").cloned().unwrap_or_default();
        let parsed = url::Url::parse("https://skillrack.invalid")
            .and_then(|base| base.join(&href))
            .ok();
        let is_lev1 = parsed
            .as_ref()
            .is_some_and(|url| url.path().ends_with("/lev1.xhtml"));
        let lev_param = parsed
            .as_ref()
            .and_then(|url| url.query_pairs().find(|(key, _)| key == "lev"))
            .and_then(|(_, value)| value.parse::<i32>().ok());
        if !is_lev1 && lev_param.is_none() {
            continue;
        }
        let label = document
            .card_of(id)
            .and_then(|card| {
                document.first_where(card, |node| {
                    node.tag == "div"
                        && node.attrs.get("class").is_some_and(|class| {
                            class.split_whitespace().any(|part| part == "header")
                        })
                })
            })
            .map_or_else(String::new, |header| document.text_of(header, false));
        if label.is_empty() || !label.starts_with("Level") {
            continue;
        }
        levels.push(Level {
            label,
            lev: Some(if is_lev1 {
                1
            } else {
                lev_param.unwrap_or_default()
            }),
            href,
        });
    }
    levels
}

/// Parses category cards, sorted by component index.
#[must_use]
pub fn parse_categories(html: &str) -> Vec<Category> {
    cards(
        html,
        &CATEGORY_BUTTON_RE,
        |document, card, index, button_id| {
            let (title, label) = document.header_text(card);
            Category {
                index,
                title,
                description: document.description_of(card),
                label,
                button_id: button_id.to_owned(),
            }
        },
        |item| item.index,
    )
}

/// Parses track cards, sorted by component index.
#[must_use]
pub fn parse_tracks(html: &str) -> Vec<Track> {
    cards(
        html,
        &TRACK_BUTTON_RE,
        |document, card, index, button_id| {
            let (title, _label) = document.header_text(card);
            Track {
                index,
                title,
                description: document.description_of(card),
                button_id: button_id.to_owned(),
            }
        },
        |item| item.index,
    )
}

/// Parses program-set cards, sorted by component index.
#[must_use]
pub fn parse_sets(html: &str) -> Vec<ProgramSet> {
    cards(
        html,
        &SET_BUTTON_RE,
        |document, card, index, button_id| {
            let title = document
                .first_where(card, |node| node.tag == "b")
                .map_or_else(String::new, |bold| document.text_of(bold, false));
            let text = document.text_of(card, false);
            ProgramSet {
                index,
                title,
                language: LANGUAGE_RE
                    .captures(&text)
                    .map(|captures| captures[1].to_owned()),
                challenges_count: COUNT_RE
                    .captures(&text)
                    .and_then(|captures| captures[1].parse().ok()),
                button_id: button_id.to_owned(),
                status: None,
            }
        },
        |item| item.index,
    )
}

/// Parses problem rows, sorted by component index.
#[must_use]
pub fn parse_problems(html: &str) -> Vec<Problem> {
    cards(
        html,
        &PROBLEM_BUTTON_RE,
        |document, card, index, button_id| {
            let raw_title = document
                .first_where(card, |node| node.tag == "b")
                .map_or_else(String::new, |bold| document.text_of(bold, false));
            let title_captures = PROBLEM_TITLE_RE.captures(&raw_title);
            let title = title_captures
                .as_ref()
                .map_or(raw_title.clone(), |caps| caps[1].trim().to_owned());
            let program_id = title_captures
                .as_ref()
                .and_then(|caps| caps[2].parse().ok());
            let text = document.text_of(card, false);
            let solved_by = SOLVED_BY_RE
                .captures(&text)
                .and_then(|caps| caps[1].replace(',', "").parse().ok());
            Problem {
                index,
                title,
                program_id,
                solved_by,
                button_id: button_id.to_owned(),
            }
        },
        |item| item.index,
    )
}
