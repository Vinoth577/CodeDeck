//! Language matching and solution filtering for editor pages.

use std::collections::BTreeMap;

use crate::solver::models::Editor;

fn match_language_value(editor: &Editor, lang: &str) -> Option<String> {
    for option in &editor.languages {
        if lang == option.value || lang.eq_ignore_ascii_case(&option.label) {
            return Some(option.value.clone());
        }
    }
    let lowered = lang.to_ascii_lowercase();
    for option in &editor.languages {
        if option.label.to_ascii_lowercase().starts_with(&lowered) {
            return Some(option.value.clone());
        }
    }
    None
}

/// Resolves a language hint (value or label prefix) to an editor option value.
#[must_use]
pub fn resolve_language(editor: &Editor, lang: Option<&str>) -> Option<String> {
    let Some(lang) = lang else {
        return editor.selected_language.clone();
    };
    Some(match_language_value(editor, lang).unwrap_or_else(|| lang.to_owned()))
}

/// Filters the editor's View Solution code by a language hint.
#[must_use]
pub fn solutions_for(editor: &Editor, lang: Option<&str>) -> BTreeMap<String, String> {
    let Some(lang) = lang else {
        return editor.solutions.clone();
    };
    let value = match_language_value(editor, lang).unwrap_or_else(|| lang.to_owned());
    let wanted_source = editor
        .languages
        .iter()
        .find(|option| option.value == value)
        .map(|option| option.label.clone())
        .unwrap_or_else(|| lang.to_owned());
    let wanted = wanted_source
        .split_whitespace()
        .next()
        .unwrap_or(&wanted_source)
        .to_ascii_lowercase();
    editor
        .solutions
        .iter()
        .filter(|(key, _)| key.to_ascii_lowercase() == wanted)
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}
