use crate::problems::models::{
    CATEGORY_BUTTON_RE, COUNT_RE, Category, LANGUAGE_RE, Level, PROBLEM_BUTTON_RE,
    PROBLEM_TITLE_RE, PROGRAM_ID_RE, Problem, ProblemDetail, ProgramSet, SET_BUTTON_RE,
    SOLVED_BY_RE, TIME_LIMIT_RE, TRACK_BUTTON_RE, Track,
};
use codedeck_parsers::parse_html;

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
    let document = parse_html(html);
    let mut items = Vec::new();
    for id in document.iter_nodes(document.root()) {
        let Some(node) = document.node(id) else {
            continue;
        };
        let button_id = node.attrs.get("id").cloned().unwrap_or_default();
        let Some(captures) = CATEGORY_BUTTON_RE.captures(&button_id) else {
            continue;
        };
        let index = captures[1].parse().unwrap_or_default();
        let card = document.card_of(id).unwrap_or(id);
        let (title, label) = document.header_text(card);
        items.push(Category {
            index,
            title,
            description: document.description_of(card),
            label,
            button_id,
        });
    }
    items.sort_by_key(|item| item.index);
    items
}

/// Parses track cards, sorted by component index.
#[must_use]
pub fn parse_tracks(html: &str) -> Vec<Track> {
    let document = parse_html(html);
    let mut items = Vec::new();
    for id in document.iter_nodes(document.root()) {
        let Some(node) = document.node(id) else {
            continue;
        };
        let button_id = node.attrs.get("id").cloned().unwrap_or_default();
        let Some(captures) = TRACK_BUTTON_RE.captures(&button_id) else {
            continue;
        };
        let index = captures[1].parse().unwrap_or_default();
        let card = document.card_of(id).unwrap_or(id);
        let (title, _label) = document.header_text(card);
        items.push(Track {
            index,
            title,
            description: document.description_of(card),
            button_id,
        });
    }
    items.sort_by_key(|item| item.index);
    items
}

/// Parses program-set cards, sorted by component index.
#[must_use]
pub fn parse_sets(html: &str) -> Vec<ProgramSet> {
    let document = parse_html(html);
    let mut items = Vec::new();
    for id in document.iter_nodes(document.root()) {
        let Some(node) = document.node(id) else {
            continue;
        };
        let button_id = node.attrs.get("id").cloned().unwrap_or_default();
        let Some(captures) = SET_BUTTON_RE.captures(&button_id) else {
            continue;
        };
        let index = captures[1].parse().unwrap_or_default();
        let card = document.card_of(id).unwrap_or(id);
        let title = document
            .first_where(card, |node| node.tag == "b")
            .map_or_else(String::new, |bold| document.text_of(bold, false));
        let text = document.text_of(card, false);
        items.push(ProgramSet {
            index,
            title,
            language: LANGUAGE_RE
                .captures(&text)
                .map(|captures| captures[1].to_owned()),
            challenges_count: COUNT_RE
                .captures(&text)
                .and_then(|captures| captures[1].parse().ok()),
            button_id,
            status: None,
        });
    }
    items.sort_by_key(|item| item.index);
    items
}

/// Parses problem rows, sorted by component index.
#[must_use]
pub fn parse_problems(html: &str) -> Vec<Problem> {
    let document = parse_html(html);
    let mut items = Vec::new();
    for id in document.iter_nodes(document.root()) {
        let Some(node) = document.node(id) else {
            continue;
        };
        let button_id = node.attrs.get("id").cloned().unwrap_or_default();
        let Some(captures) = PROBLEM_BUTTON_RE.captures(&button_id) else {
            continue;
        };
        let index = captures[1].parse().unwrap_or_default();
        let card = document.card_of(id).unwrap_or(id);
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
        items.push(Problem {
            index,
            title,
            program_id,
            solved_by,
            button_id,
        });
    }
    items.sort_by_key(|item| item.index);
    items
}

/// Parses the problem detail page (statement and captcha image).
#[must_use]
pub fn parse_problem_detail(html: &str) -> ProblemDetail {
    let document = parse_html(html);
    let text = document.text_of(document.root(), false);
    let program_id = PROGRAM_ID_RE
        .captures(&text)
        .and_then(|caps| caps[1].parse().ok());
    let time_limit_ms = TIME_LIMIT_RE
        .captures(&text)
        .and_then(|caps| caps[1].parse().ok());
    let ribbon = document.first_where(document.root(), |node| {
        node.attrs
            .get("class")
            .is_some_and(|class| class.split_whitespace().any(|part| part == "ribbon"))
    });
    let card = document
        .first_where(document.root(), |node| {
            node.attrs.get("id").is_some_and(|id| id == "j_id_6l")
        })
        .unwrap_or(document.root());
    let title_node = document.iter_nodes(card).into_iter().find(|id| {
        let Some(node) = document.node(*id) else {
            return false;
        };
        if node.tag != "div" {
            return false;
        }
        let classes: std::collections::BTreeSet<&str> =
            document.classes_of(*id).into_iter().collect();
        if classes != ["label", "ui"].into_iter().collect() {
            return false;
        }
        let text = document.text_of(*id, false);
        !text.is_empty() && !text.starts_with("ProgramID") && !text.starts_with("Max Execution")
    });
    let mut paragraphs: Vec<String> = document
        .iter_nodes(card)
        .into_iter()
        .filter_map(|id| {
            let node = document.node(id)?;
            (node.tag == "p")
                .then(|| document.text_of(id, false))
                .filter(|value| !value.is_empty())
        })
        .collect();
    let pre_blocks: Vec<String> = document
        .iter_nodes(card)
        .into_iter()
        .filter_map(|id| {
            let node = document.node(id)?;
            (node.tag == "pre")
                .then(|| document.raw_text(id))
                .filter(|value| !value.is_empty())
        })
        .collect();
    if !pre_blocks.is_empty() {
        paragraphs.push(format!("Example program:\n{}", pre_blocks.join("\n")));
    }
    let mut detail = ProblemDetail {
        program_id,
        title: title_node.map_or_else(String::new, |id| document.text_of(id, false)),
        set_title: ribbon.map(|id| document.text_of(id, false)),
        time_limit_ms,
        statement: paragraphs.join("\n\n"),
        captcha_present: false,
        captcha_png: None,
    };
    for id in document.iter_nodes(document.root()) {
        let Some(node) = document.node(id) else {
            continue;
        };
        if node.tag != "img" {
            continue;
        }
        let Some(src) = node.attrs.get("src") else {
            continue;
        };
        if let Some(png) = decode_captcha_png(src) {
            detail.captcha_present = true;
            detail.captcha_png = png;
            break;
        }
        if src.starts_with("data:image/png;base64,") {
            detail.captcha_present = true;
            break;
        }
    }
    detail
}

fn decode_captcha_png(src: &str) -> Option<Option<Vec<u8>>> {
    if !src.starts_with("data:image/png;base64,") {
        return None;
    }
    let payload = src.split_once(',').map_or("", |(_, value)| value);
    let compact: String = payload.chars().filter(|ch| !ch.is_whitespace()).collect();
    let padding = (4 - compact.len() % 4) % 4;
    let padded = format!("{}{}", compact, "=".repeat(padding));
    Some(base64::Engine::decode(&base64::engine::general_purpose::STANDARD, padded).ok())
}

/// Returns the level path for a valid level number.
pub fn level_url(level: i32) -> crate::SiteResult<String> {
    if !crate::problems::models::VALID_LEVELS.contains(&level) {
        return Err(crate::SiteError::problems(format!(
            "invalid level {level} (expected one of {:?})",
            crate::problems::models::VALID_LEVELS
        )));
    }
    if level == 1 {
        Ok("/faces/candidate/lev1.xhtml".to_owned())
    } else {
        Ok(format!(
            "{}?gt=CODETRACK&lev={level}",
            crate::problems::models::GROUP_PATH
        ))
    }
}
