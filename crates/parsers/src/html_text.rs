use crate::html::decode_character_references;

/// Converts HTML to plain text using the reference CLI's deliberately simple
/// tag-stripping and line-break rules.
#[must_use]
pub fn html_to_text(html: &str) -> String {
    let without_scripts = strip_raw_blocks(html, "script");
    let without_styles = strip_raw_blocks(&without_scripts, "style");
    let with_breaks = replace_break_tags(&without_styles);
    let without_tags = strip_tags(&with_breaks);
    let decoded = decode_character_references(&without_tags);
    decoded
        .split('\n')
        .map(collapse_spaces_and_trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn strip_raw_blocks(html: &str, tag: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let opening = format!("<{tag}");
    let closing = format!("</{tag}");
    let mut output = String::with_capacity(html.len());
    let mut cursor = 0;
    while cursor < html.len() {
        let Some(offset) = lower[cursor..].find(&opening) else {
            output.push_str(&html[cursor..]);
            break;
        };
        let start = cursor + offset;
        let after_name = start + opening.len();
        if lower
            .as_bytes()
            .get(after_name)
            .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'-')
        {
            output.push_str(&html[cursor..after_name]);
            cursor = after_name;
            continue;
        }
        output.push_str(&html[cursor..start]);
        let Some(open_end_offset) = html[start..].find('>') else {
            output.push_str(&html[start..]);
            break;
        };
        let content_start = start + open_end_offset + 1;
        let Some(close_offset) = lower[content_start..].find(&closing) else {
            output.push_str(&html[start..]);
            break;
        };
        let close_start = content_start + close_offset;
        let Some(close_end_offset) = html[close_start..].find('>') else {
            output.push_str(&html[start..]);
            break;
        };
        cursor = close_start + close_end_offset + 1;
    }
    output
}

fn replace_break_tags(html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut cursor = 0;
    while cursor < html.len() {
        let Some(relative_start) = html[cursor..].find('<') else {
            output.push_str(&html[cursor..]);
            break;
        };
        let start = cursor + relative_start;
        output.push_str(&html[cursor..start]);
        let Some(relative_end) = html[start..].find('>') else {
            output.push_str(&html[start..]);
            break;
        };
        let end = start + relative_end + 1;
        let tag = html[start..end].trim().to_ascii_lowercase();
        if is_break_tag(&tag) || is_block_end_tag(&tag) {
            output.push('\n');
        } else {
            output.push_str(&html[start..end]);
        }
        cursor = end;
    }
    output
}

fn is_break_tag(tag: &str) -> bool {
    let Some(body) = tag.strip_prefix('<').and_then(|tag| tag.strip_suffix('>')) else {
        return false;
    };
    let body = body.trim();
    let body = body.strip_suffix('/').map_or(body, str::trim_end);
    body.eq_ignore_ascii_case("br")
}

fn is_block_end_tag(tag: &str) -> bool {
    let Some(body) = tag.strip_prefix("</").and_then(|tag| tag.strip_suffix('>')) else {
        return false;
    };
    let name = body.trim().to_ascii_lowercase();
    matches!(
        name.as_str(),
        "p" | "div" | "tr" | "li" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6"
    )
}

fn strip_tags(html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut cursor = 0;
    while cursor < html.len() {
        let Some(relative_start) = html[cursor..].find('<') else {
            output.push_str(&html[cursor..]);
            break;
        };
        let start = cursor + relative_start;
        output.push_str(&html[cursor..start]);
        let Some(relative_end) = html[start..].find('>') else {
            output.push_str(&html[start..]);
            break;
        };
        let end = start + relative_end + 1;
        if end > start + 2 {
            output.push(' ');
        } else {
            output.push_str(&html[start..end]);
        }
        cursor = end;
    }
    output
}

fn collapse_spaces_and_trim(line: &str) -> String {
    let line = line.trim();
    let mut output = String::with_capacity(line.len());
    let mut pending_space = false;
    for character in line.chars() {
        if matches!(character, ' ' | '\t') {
            pending_space = !output.is_empty();
        } else {
            if pending_space {
                output.push(' ');
                pending_space = false;
            }
            output.push(character);
        }
    }
    output
}
