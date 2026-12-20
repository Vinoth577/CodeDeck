//! Tag and attribute tokenizer internals.

use std::collections::BTreeMap;

use html_escape::decode_html_entities;

use super::{HtmlChild, HtmlDocument};

pub(super) fn append_text(
    document: &mut HtmlDocument,
    parent: usize,
    raw: &str,
    decode_refs: bool,
) {
    if raw.is_empty() {
        return;
    }
    let value = if decode_refs {
        decode_character_references(raw)
    } else {
        raw.to_owned()
    };
    if !value.is_empty() {
        document.nodes[parent].children.push(HtmlChild::Text(value));
    }
}

pub(super) fn parse_start_tag(
    input: &str,
    start: usize,
) -> Option<(String, BTreeMap<String, String>, bool, usize)> {
    let end = tag_end(input, start)?;
    let body = input.get(start + 1..end.checked_sub(1)?)?;
    let mut cursor = 0;
    let tag = read_token(body, &mut cursor, |byte| {
        byte.is_ascii_whitespace() || byte == b'/'
    })?;
    if !tag
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b':'))
    {
        return None;
    }
    let tag = tag.to_ascii_lowercase();
    let mut attrs = BTreeMap::new();
    let mut self_closing = false;
    while cursor < body.len() {
        skip_whitespace(body, &mut cursor);
        if cursor >= body.len() {
            break;
        }
        if body.as_bytes()[cursor] == b'/' {
            self_closing = true;
            cursor += 1;
            continue;
        }
        let Some(name) = read_token(body, &mut cursor, |byte| {
            byte.is_ascii_whitespace() || matches!(byte, b'=' | b'/' | b'>')
        }) else {
            cursor += 1;
            continue;
        };
        let name = name.to_ascii_lowercase();
        skip_whitespace(body, &mut cursor);
        let value = if body.as_bytes().get(cursor) == Some(&b'=') {
            cursor += 1;
            skip_whitespace(body, &mut cursor);
            parse_attribute_value(body, &mut cursor)
        } else {
            String::new()
        };
        attrs.insert(name, decode_character_references(&value));
    }
    Some((tag, attrs, self_closing, end))
}

fn parse_attribute_value(body: &str, cursor: &mut usize) -> String {
    let Some(quote @ (b'\'' | b'"')) = body.as_bytes().get(*cursor).copied() else {
        return read_token(body, cursor, |byte| byte.is_ascii_whitespace()).unwrap_or_default();
    };
    *cursor += 1;
    let start = *cursor;
    while body
        .as_bytes()
        .get(*cursor)
        .is_some_and(|byte| *byte != quote)
    {
        *cursor += 1;
    }
    let value = body.get(start..*cursor).unwrap_or_default().to_owned();
    if body.as_bytes().get(*cursor) == Some(&quote) {
        *cursor += 1;
    }
    value
}

pub(super) fn parse_end_tag(input: &str, start: usize) -> Option<(String, usize)> {
    let end = tag_end(input, start)?;
    let body = input.get(start + 2..end.checked_sub(1)?)?;
    let mut cursor = 0;
    let tag = read_token(body, &mut cursor, |byte| byte.is_ascii_whitespace())?;
    Some((tag.to_ascii_lowercase(), end))
}

pub(super) fn read_token<F>(input: &str, cursor: &mut usize, stop: F) -> Option<String>
where
    F: Fn(u8) -> bool,
{
    let start = *cursor;
    while input
        .as_bytes()
        .get(*cursor)
        .is_some_and(|byte| !stop(*byte))
    {
        *cursor += 1;
    }
    if *cursor == start {
        None
    } else {
        Some(input.get(start..*cursor)?.to_owned())
    }
}

pub(super) fn skip_whitespace(input: &str, cursor: &mut usize) {
    while input
        .as_bytes()
        .get(*cursor)
        .is_some_and(u8::is_ascii_whitespace)
    {
        *cursor += 1;
    }
}

pub(super) fn tag_end(input: &str, start: usize) -> Option<usize> {
    let mut quote = None;
    for (offset, byte) in input.as_bytes().iter().copied().enumerate().skip(start + 1) {
        match (quote, byte) {
            (Some(active), value) if active == value => quote = None,
            (None, b'\'' | b'"') => quote = Some(byte),
            (None, b'>') => return offset.checked_add(1),
            _ => {}
        }
    }
    None
}

pub(super) fn find_raw_end(input: &str, start: usize, tag: &str) -> Option<usize> {
    let lower = input.get(start..)?.to_ascii_lowercase();
    let marker = format!("</{tag}");
    lower.find(&marker).map(|offset| start + offset)
}

pub(crate) fn decode_character_references(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut cursor = 0;
    while cursor < input.len() {
        let Some(relative_start) = input[cursor..].find('&') else {
            output.push_str(&input[cursor..]);
            break;
        };
        let start = cursor + relative_start;
        output.push_str(&input[cursor..start]);
        let candidate_start = start + 1;
        let candidate_end = input[candidate_start..]
            .find(|character: char| {
                !(character.is_ascii_alphanumeric() || matches!(character, '#' | 'x' | 'X'))
            })
            .map_or(input.len(), |offset| candidate_start + offset);
        if candidate_end == candidate_start {
            output.push('&');
            cursor = candidate_start;
            continue;
        }
        let has_semicolon = input.as_bytes().get(candidate_end) == Some(&b';');
        let token_end = candidate_end + usize::from(has_semicolon);
        let token = &input[start..token_end];
        if has_semicolon {
            output.push_str(&decode_html_entities(token));
        } else if let Some(replacement) =
            decode_legacy_reference(&input[candidate_start..candidate_end])
        {
            output.push(replacement);
        } else {
            output.push_str(token);
        }
        cursor = token_end;
    }
    output
}

fn decode_legacy_reference(token: &str) -> Option<char> {
    match token {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some('\u{00a0}'),
        "copy" => Some('\u{00a9}'),
        "reg" => Some('\u{00ae}'),
        _ => {
            let numeric = token.strip_prefix('#')?;
            let value = if let Some(hex) = numeric
                .strip_prefix('x')
                .or_else(|| numeric.strip_prefix('X'))
            {
                u32::from_str_radix(hex, 16).ok()?
            } else {
                numeric.parse().ok()?
            };
            char::from_u32(value)
        }
    }
}
