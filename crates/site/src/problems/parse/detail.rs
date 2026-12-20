//! Problem detail page parsing (statement + captcha image).

use codedeck_parsers::parse_html;

use crate::problems::models::{PROGRAM_ID_RE, ProblemDetail, TIME_LIMIT_RE};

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
        // Exact set: ribbon labels ("ui ribbon label violet") must not match.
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
