use std::error::Error;
use std::fmt::{Display, Formatter};
use std::sync::LazyLock;

use quick_xml::events::Event;
use quick_xml::reader::Reader;
use regex::Regex;

use crate::html_text::html_to_text;

const DEFAULT_POLL_ID: &str = "j_id_9c";
const TERMINAL_MARKERS: [&str; 3] = ["has passed", "did not pass", "SUCCESS"];

static GROWL_SUMMARY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"summary:\s*["']([^"']*)["']"#).expect("static growl regex is valid")
});
static POLL_WIDGET_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"cw\("Poll",[^)]*?\{id:"([^"]+)""#).expect("static poll widget regex is valid")
});
static DEFAULT_POLL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r#"id="({DEFAULT_POLL_ID})""#))
        .expect("static poll fallback regex is valid")
});

/// Malformed PrimeFaces partial-response XML.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PartialResponseError {
    message: String,
}

impl Display for PartialResponseError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for PartialResponseError {}

struct OpenUpdate {
    id: String,
    content: String,
}

/// Maps each `<update>` id to its descendant text, keeping the last duplicate.
pub fn partial_updates(xml_text: &str) -> Result<Vec<(String, String)>, PartialResponseError> {
    let mut reader = Reader::from_str(xml_text);
    reader.config_mut().trim_text(false);
    let mut updates = Vec::new();
    let mut open_updates: Vec<OpenUpdate> = Vec::new();

    loop {
        let event = reader
            .read_event()
            .map_err(|error| malformed(xml_text, error))?;
        match event {
            Event::Start(element) if element.name().as_ref() == b"update" => {
                open_updates.push(OpenUpdate {
                    id: update_id(&element).map_err(|error| malformed(xml_text, error))?,
                    content: String::new(),
                });
            }
            Event::Empty(element) if element.name().as_ref() == b"update" => {
                let id = update_id(&element).map_err(|error| malformed(xml_text, error))?;
                insert_update(&mut updates, id, String::new());
            }
            Event::End(element) if element.name().as_ref() == b"update" => {
                if let Some(update) = open_updates.pop() {
                    insert_update(&mut updates, update.id, update.content);
                }
            }
            Event::Text(text) => {
                let decoded = text.decode().map_err(|error| malformed(xml_text, error))?;
                let unescaped = quick_xml::escape::unescape(&decoded)
                    .map_err(|error| malformed(xml_text, error))?;
                append_text(&mut open_updates, &unescaped);
            }
            Event::CData(text) => {
                let decoded = text.decode().map_err(|error| malformed(xml_text, error))?;
                append_text(&mut open_updates, &decoded);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(updates)
}

/// Returns the most recent nonempty ViewState, or `fallback` when absent.
pub fn viewstate_of_partial(
    xml_text: &str,
    fallback: &str,
) -> Result<String, PartialResponseError> {
    for (update_id, content) in partial_updates(xml_text)? {
        if update_id.contains("jakarta.faces.ViewState") {
            let value = content.trim();
            if !value.is_empty() {
                return Ok(value.to_owned());
            }
        }
    }
    Ok(fallback.to_owned())
}

/// Plain-text progress panel content.
#[must_use]
pub fn progress_text(updates: &[(String, String)]) -> String {
    html_to_text(update_value(updates, "progresspanel"))
}

/// Combines progress text, growl HTML text, then raw growl summaries.
#[must_use]
pub fn result_text(updates: &[(String, String)]) -> String {
    let growl = update_value(updates, "srmsg");
    let mut parts = Vec::new();
    let progress = progress_text(updates);
    let message_text = html_to_text(growl);
    if !progress.is_empty() {
        parts.push(progress);
    }
    if !message_text.is_empty() {
        parts.push(message_text);
    }
    parts.extend(
        GROWL_SUMMARY_RE
            .captures_iter(growl)
            .filter_map(|capture| capture.get(1))
            .map(|capture| capture.as_str().to_owned())
            .filter(|summary| !summary.is_empty()),
    );
    parts.join("\n").trim().to_owned()
}

/// Reports whether any reference terminal marker occurs in `text`.
#[must_use]
pub fn is_terminal(text: &str) -> bool {
    TERMINAL_MARKERS.iter().any(|marker| text.contains(marker))
}

/// Returns the known success result, or `None` while the run is pending.
#[must_use]
pub fn is_success(text: &str) -> Option<bool> {
    if text.contains("has passed") {
        Some(true)
    } else if text.contains("did not pass") {
        Some(false)
    } else {
        None
    }
}

/// Finds a poll widget id in page or partial-response JavaScript.
#[must_use]
pub fn find_poll_id(texts: &[&str]) -> Option<String> {
    for text in texts {
        if let Some(capture) = POLL_WIDGET_RE.captures(text).and_then(|caps| caps.get(1)) {
            return Some(capture.as_str().to_owned());
        }
        if let Some(id) = poll_id_from_ajax(text) {
            return Some(id);
        }
        if let Some(capture) = DEFAULT_POLL_RE.captures(text).and_then(|caps| caps.get(1)) {
            return Some(capture.as_str().to_owned());
        }
    }
    None
}

fn update_id(element: &quick_xml::events::BytesStart<'_>) -> Result<String, quick_xml::Error> {
    let decoder = element.decoder();
    for attribute in element.attributes() {
        let attribute = attribute?;
        if attribute.key.as_ref() == b"id" {
            return attribute
                .decoded_and_normalized_value(quick_xml::XmlVersion::Implicit1_0, decoder)
                .map(|value| value.into_owned());
        }
    }
    Ok(String::new())
}

fn append_text(updates: &mut [OpenUpdate], text: &str) {
    for update in updates {
        update.content.push_str(text);
    }
}

fn insert_update(updates: &mut Vec<(String, String)>, id: String, content: String) {
    if let Some((_, existing)) = updates.iter_mut().find(|(existing, _)| *existing == id) {
        *existing = content;
    } else {
        updates.push((id, content));
    }
}

fn update_value<'a>(updates: &'a [(String, String)], id: &str) -> &'a str {
    updates
        .iter()
        .find(|(update_id, _)| update_id == id)
        .map_or("", |(_, content)| content.as_str())
}

fn malformed(xml_text: &str, error: impl Display) -> PartialResponseError {
    if xml_text.contains("<redirect") {
        return PartialResponseError {
            message: "the site expired the view (redirect) -- retry the command".to_owned(),
        };
    }
    let snippet = xml_text
        .chars()
        .take(200)
        .collect::<String>()
        .replace('\n', " ");
    PartialResponseError {
        message: format!("malformed partial response ({error}); payload starts: {snippet:?}"),
    }
}

fn poll_id_from_ajax(text: &str) -> Option<String> {
    let marker = "PrimeFaces.ab({s:\"";
    for (start, _) in text.match_indices(marker) {
        let Some(id_start) = start.checked_add(marker.len()) else {
            continue;
        };
        let Some(id_end) = text[id_start..].find('"').map(|end| end + id_start) else {
            continue;
        };
        let id = &text[id_start..id_end];
        if id.is_empty() {
            continue;
        }
        let expected = format!(",f:\"code\",p:\"{id}\"");
        if text[id_end + 1..].starts_with(&expected) {
            return Some(id.to_owned());
        }
    }
    None
}
