//! Permissive HTML parser.

use std::collections::BTreeMap;

use super::VOID_TAGS;
use super::token::{append_text, find_raw_end, parse_end_tag, parse_start_tag, tag_end};
use super::{HtmlChild, HtmlDocument, HtmlNode};

/// Parses the permissive custom HTML tree used by the reference CLI.
#[must_use]
pub fn parse_html(input: &str) -> HtmlDocument {
    let mut document = HtmlDocument {
        nodes: vec![HtmlNode {
            tag: "#root".to_owned(),
            attrs: BTreeMap::new(),
            children: Vec::new(),
            parent: None,
        }],
    };
    let mut stack = vec![0];
    let mut position = 0;

    while position < input.len() {
        if !input[position..].starts_with('<') {
            let next = input[position..]
                .find('<')
                .map_or(input.len(), |offset| position + offset);
            append_text(
                &mut document,
                *stack.last().unwrap_or(&0),
                &input[position..next],
                true,
            );
            position = next;
            continue;
        }

        if input[position..].starts_with("<!--") {
            position = input[position + 4..]
                .find("-->")
                .map_or(input.len(), |offset| position + 4 + offset + 3);
            continue;
        }

        if input[position..].starts_with("</") {
            if let Some((tag, end)) = parse_end_tag(input, position) {
                if let Some(index) = stack.iter().rposition(|id| document.nodes[*id].tag == tag) {
                    stack.truncate(index);
                    if stack.is_empty() {
                        stack.push(0);
                    }
                }
                position = end;
                continue;
            }
        } else if input[position..].starts_with("<!") || input[position..].starts_with("<?") {
            position = tag_end(input, position).unwrap_or(input.len());
            continue;
        } else if let Some((tag, attrs, self_closing, end)) = parse_start_tag(input, position) {
            let parent = *stack.last().unwrap_or(&0);
            let id = document.nodes.len();
            document.nodes.push(HtmlNode {
                tag: tag.clone(),
                attrs,
                children: Vec::new(),
                parent: Some(parent),
            });
            document.nodes[parent].children.push(HtmlChild::Element(id));
            position = end;
            if !self_closing && !VOID_TAGS.contains(&tag.as_str()) {
                stack.push(id);
                if tag == "script" || tag == "style" {
                    if let Some(raw_end) = find_raw_end(input, position, &tag) {
                        append_text(&mut document, id, &input[position..raw_end], false);
                        position = raw_end;
                    } else {
                        append_text(&mut document, id, &input[position..], false);
                        position = input.len();
                    }
                }
            }
            continue;
        }

        append_text(
            &mut document,
            *stack.last().unwrap_or(&0),
            &input[position..position + 1],
            true,
        );
        position += 1;
    }
    HtmlDocument {
        nodes: document.nodes,
    }
}
