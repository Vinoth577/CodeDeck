use std::path::{Component, Path};

use serde_json::Value;

use super::search::normalize;
use super::*;

pub(super) fn parse_statement(
    path: &str,
    markdown: &str,
) -> Result<(Frontmatter, String), ContentError> {
    let invalid = |message: String| ContentError::Statement {
        path: path.to_owned(),
        message,
    };
    let remainder = markdown
        .strip_prefix("---\n")
        .ok_or_else(|| invalid("missing opening --- delimiter".to_owned()))?;
    let (frontmatter_text, body) = remainder
        .split_once("\n---\n")
        .or_else(|| remainder.split_once("\n---\r\n"))
        .ok_or_else(|| invalid("missing closing --- delimiter".to_owned()))?;
    let mut values = serde_json::Map::new();
    for (line_number, line) in frontmatter_text.lines().enumerate() {
        let (key, raw_value) = line
            .split_once(':')
            .ok_or_else(|| invalid(format!("frontmatter line {} has no colon", line_number + 1)))?;
        let key = key.trim();
        if key.is_empty() {
            return Err(invalid(format!(
                "frontmatter line {} has an empty key",
                line_number + 1
            )));
        }
        if values.contains_key(key) {
            return Err(invalid(format!("duplicate frontmatter key {key:?}")));
        }
        let value = parse_scalar(raw_value.trim())
            .map_err(|message| invalid(format!("frontmatter key {key:?}: {message}")))?;
        values.insert(key.to_owned(), value);
    }
    let metadata: Frontmatter = serde_json::from_value(Value::Object(values))
        .map_err(|error| invalid(error.to_string()))?;
    if metadata.title.trim().is_empty() {
        return Err(invalid("title must not be empty".to_owned()));
    }
    Ok((metadata, body.trim().to_owned()))
}

pub(super) fn parse_scalar(raw: &str) -> Result<Value, String> {
    if raw.is_empty() || raw == "null" || raw == "~" {
        return Ok(Value::Null);
    }
    if raw.starts_with('[') {
        return parse_inline_array(raw);
    }
    if raw.starts_with('"') {
        return serde_json::from_str::<String>(raw)
            .map(Value::String)
            .map_err(|error| error.to_string());
    }
    if raw.starts_with('\'') && raw.ends_with('\'') && raw.len() >= 2 {
        return Ok(Value::String(raw[1..raw.len() - 1].replace("''", "'")));
    }
    if raw == "true" {
        return Ok(Value::Bool(true));
    }
    if raw == "false" {
        return Ok(Value::Bool(false));
    }
    if let Ok(value) = raw.parse::<i64>() {
        return Ok(Value::from(value));
    }
    if let Ok(value) = raw.parse::<u64>() {
        return Ok(Value::from(value));
    }
    if raw.starts_with('{') || raw.starts_with('|') || raw.starts_with('>') {
        return Err("unsupported YAML mapping or block scalar".to_owned());
    }
    Ok(Value::String(raw.to_owned()))
}

pub(super) fn parse_inline_array(raw: &str) -> Result<Value, String> {
    if !raw.ends_with(']') {
        return Err("unterminated inline array".to_owned());
    }
    let inner = &raw[1..raw.len() - 1];
    if inner.trim().is_empty() {
        return Ok(Value::Array(Vec::new()));
    }
    let mut parts = Vec::new();
    let mut start = 0;
    let mut quote = None;
    let mut escaped = false;
    for (index, character) in inner.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if character == '\\' && quote == Some('"') {
            escaped = true;
            continue;
        }
        if matches!(character, '"' | '\'') {
            if quote == Some(character) {
                quote = None;
            } else if quote.is_none() {
                quote = Some(character);
            }
        } else if character == ',' && quote.is_none() {
            parts.push(inner[start..index].trim());
            start = index + 1;
        }
    }
    if quote.is_some() {
        return Err("unterminated quoted array value".to_owned());
    }
    parts.push(inner[start..].trim());
    parts
        .into_iter()
        .map(parse_scalar)
        .collect::<Result<Vec<_>, _>>()
        .map(Value::Array)
}

pub(super) fn validate_content_path(path: &str, expected_root: &str) -> Result<(), ContentError> {
    let candidate = Path::new(path);
    if candidate
        .components()
        .any(|part| !matches!(part, Component::Normal(_)))
        || candidate
            .components()
            .next()
            .map(Component::as_os_str)
            .is_none_or(|root| root != expected_root)
    {
        return Err(ContentError::InvalidPath(path.to_owned()));
    }
    Ok(())
}

pub(super) fn statement_excerpt(body: &str) -> String {
    let mut lines = Vec::new();
    let mut fenced = false;
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced || trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        lines.push(trimmed);
    }
    let mut excerpt = lines
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if excerpt.chars().count() > 140 {
        excerpt = excerpt
            .chars()
            .take(137)
            .collect::<String>()
            .trim_end()
            .to_owned()
            + "...";
    }
    excerpt
}

pub(super) fn language_for_extension(extension: &str) -> String {
    extension.to_owned()
}

pub(super) fn solution_extension_rank(path: &str) -> usize {
    match Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
    {
        Some("py") => 0,
        Some("java") => 1,
        Some("cpp") => 2,
        Some("c") => 3,
        Some("sql") => 4,
        Some("blanks") => 5,
        _ => usize::MAX,
    }
}

pub(super) fn tags_for(metadata: &Frontmatter) -> Vec<String> {
    let mut tags = Vec::new();
    for value in [metadata.contract.as_deref(), metadata.shape.as_deref()]
        .into_iter()
        .flatten()
    {
        let normalized = normalize(value);
        if !normalized.is_empty() {
            tags.push(normalized);
        }
    }
    if let Some(language) = &metadata.language_used {
        tags.push(normalize(language));
    }
    for language in &metadata.languages_available {
        tags.push(normalize(language));
    }
    tags.sort();
    tags.dedup();
    tags
}
