use std::collections::BTreeMap;

use html_escape::decode_html_entities;

const VOID_TAGS: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HtmlChild {
    Element(usize),
    Text(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HtmlNode {
    pub tag: String,
    pub attrs: BTreeMap<String, String>,
    pub children: Vec<HtmlChild>,
    pub parent: Option<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HtmlDocument {
    nodes: Vec<HtmlNode>,
}

impl HtmlDocument {
    #[must_use]
    pub fn root(&self) -> usize {
        0
    }

    #[must_use]
    pub fn node(&self, id: usize) -> Option<&HtmlNode> {
        self.nodes.get(id)
    }

    /// Returns a node and all descendants in source order.
    #[must_use]
    pub fn iter_nodes(&self, start: usize) -> Vec<usize> {
        let mut output = Vec::new();
        let mut pending = vec![start];
        while let Some(id) = pending.pop() {
            let Some(node) = self.node(id) else {
                continue;
            };
            output.push(id);
            pending.extend(node.children.iter().rev().filter_map(|child| match child {
                HtmlChild::Element(child_id) => Some(*child_id),
                HtmlChild::Text(_) => None,
            }));
        }
        output
    }

    /// Returns the first node matching `predicate`, including `start`.
    #[must_use]
    pub fn first_where<F>(&self, start: usize, mut predicate: F) -> Option<usize>
    where
        F: FnMut(&HtmlNode) -> bool,
    {
        self.iter_nodes(start)
            .into_iter()
            .find(|id| self.node(*id).is_some_and(&mut predicate))
    }

    /// Returns all `tr` descendants in source order.
    #[must_use]
    pub fn rows_of(&self, tbody: usize) -> Vec<usize> {
        self.iter_nodes(tbody)
            .into_iter()
            .filter(|id| self.node(*id).is_some_and(|node| node.tag == "tr"))
            .collect()
    }

    /// Returns `tr` descendants under the first matching node.
    #[must_use]
    pub fn rows_where<F>(&self, predicate: F) -> Vec<usize>
    where
        F: FnMut(&HtmlNode) -> bool,
    {
        self.first_where(self.root(), predicate)
            .map_or_else(Vec::new, |id| self.rows_of(id))
    }

    /// Returns classes on a node, split on ASCII or Unicode whitespace.
    #[must_use]
    pub fn classes_of(&self, id: usize) -> Vec<&str> {
        self.node(id)
            .and_then(|node| node.attrs.get("class"))
            .map_or_else(Vec::new, |classes| classes.split_whitespace().collect())
    }

    /// Finds the nearest `ui-card` or `card` ancestor, including `id`.
    #[must_use]
    pub fn card_of(&self, id: usize) -> Option<usize> {
        let mut current = Some(id);
        while let Some(node_id) = current {
            let node = self.node(node_id)?;
            let classes = self.classes_of(node_id);
            if classes.contains(&"ui-card") || classes.contains(&"card") {
                return Some(node_id);
            }
            current = node.parent;
        }
        None
    }

    /// Descendant text with whitespace collapsed like the Python helper.
    #[must_use]
    pub fn text_of(&self, id: usize, skip_labels: bool) -> String {
        let mut parts = Vec::new();
        self.collect_text(id, skip_labels, &mut parts);
        parts
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Descendant text with line breaks and inner whitespace preserved.
    #[must_use]
    pub fn raw_text(&self, id: usize) -> String {
        let mut parts = Vec::new();
        self.collect_text(id, false, &mut parts);
        let text = parts.concat();
        text.split('\n')
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_owned()
    }

    /// Text of direct `td` children of a row.
    #[must_use]
    pub fn cells_of(&self, row: usize) -> Vec<String> {
        let Some(node) = self.node(row) else {
            return Vec::new();
        };
        node.children
            .iter()
            .filter_map(|child| match child {
                HtmlChild::Element(id) if self.node(*id).is_some_and(|cell| cell.tag == "td") => {
                    Some(self.text_of(*id, false))
                }
                _ => None,
            })
            .collect()
    }

    /// Extracts a `div.ui.header` title and separates descendant label pills.
    #[must_use]
    pub fn header_text(&self, card: usize) -> (String, Option<String>) {
        let Some(header) = self.first_where(card, |node| {
            node.tag == "div"
                && node
                    .attrs
                    .get("class")
                    .is_some_and(|v| v.split_whitespace().any(|class| class == "header"))
        }) else {
            return (String::new(), None);
        };
        let labels = self
            .iter_nodes(header)
            .into_iter()
            .filter(|id| {
                self.node(*id).is_some_and(|node| {
                    node.tag == "span"
                        && node
                            .attrs
                            .get("class")
                            .is_some_and(|v| v.split_whitespace().any(|class| class == "label"))
                })
            })
            .map(|id| self.text_of(id, false))
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>();
        let label = if labels.is_empty() {
            None
        } else {
            Some(labels.join(" "))
        };
        (self.text_of(header, true), label)
    }

    /// Text from the first descendant paragraph.
    #[must_use]
    pub fn description_of(&self, card: usize) -> String {
        self.first_where(card, |node| node.tag == "p")
            .map_or_else(String::new, |id| self.text_of(id, false))
    }

    /// Walks descendants iteratively so deep markup cannot overflow the stack.
    fn collect_text(&self, id: usize, skip_labels: bool, output: &mut Vec<String>) {
        enum Step<'a> {
            Node(usize),
            Text(&'a str),
        }
        let mut stack: Vec<Step<'_>> = vec![Step::Node(id)];
        while let Some(step) = stack.pop() {
            match step {
                Step::Text(text) => output.push(text.to_owned()),
                Step::Node(id) => {
                    let Some(node) = self.node(id) else {
                        continue;
                    };
                    if ["script", "style", "button", "select", "textarea"]
                        .contains(&node.tag.as_str())
                    {
                        continue;
                    }
                    if skip_labels
                        && node.tag == "span"
                        && node.attrs.get("class").is_some_and(|value| {
                            value.split_whitespace().any(|class| class == "label")
                        })
                    {
                        continue;
                    }
                    // Reversed so the stack yields children in document order.
                    for child in node.children.iter().rev() {
                        match child {
                            HtmlChild::Element(child_id) => stack.push(Step::Node(*child_id)),
                            HtmlChild::Text(text) => stack.push(Step::Text(text)),
                        }
                    }
                }
            }
        }
    }
}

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

fn append_text(document: &mut HtmlDocument, parent: usize, raw: &str, decode_refs: bool) {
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

fn parse_start_tag(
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

fn parse_end_tag(input: &str, start: usize) -> Option<(String, usize)> {
    let end = tag_end(input, start)?;
    let body = input.get(start + 2..end.checked_sub(1)?)?;
    let mut cursor = 0;
    let tag = read_token(body, &mut cursor, |byte| byte.is_ascii_whitespace())?;
    Some((tag.to_ascii_lowercase(), end))
}

fn read_token<F>(input: &str, cursor: &mut usize, stop: F) -> Option<String>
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

fn skip_whitespace(input: &str, cursor: &mut usize) {
    while input
        .as_bytes()
        .get(*cursor)
        .is_some_and(u8::is_ascii_whitespace)
    {
        *cursor += 1;
    }
}

fn tag_end(input: &str, start: usize) -> Option<usize> {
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

fn find_raw_end(input: &str, start: usize, tag: &str) -> Option<usize> {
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
