use codedeck_parsers::{
    PartialResponseError, partial_updates, viewstate_of_partial as parsers_view_state,
};

use crate::{ErrorCode, SiteError, SiteResult};

/// Parses a PrimeFaces partial response into ordered `(id, content)` updates.
pub fn partial_updates_checked(xml_text: &str) -> SiteResult<Vec<(String, String)>> {
    partial_updates(xml_text).map_err(|error: PartialResponseError| {
        SiteError::new(ErrorCode::Partial, error.to_string())
    })
}

/// Latest ViewState from a partial response or the fallback.
pub fn viewstate_of_partial(xml_text: &str, fallback: &str) -> SiteResult<String> {
    parsers_view_state(xml_text, fallback)
        .map_err(|error| SiteError::new(ErrorCode::Partial, error.to_string()))
}

/// Looks up one update's raw content, failing when the component is absent.
pub fn update_value_checked<'a>(updates: &'a [(String, String)], id: &str) -> SiteResult<&'a str> {
    updates
        .iter()
        .find(|(update_id, _)| update_id == id)
        .map_or_else(
            || {
                Err(SiteError::new(
                    ErrorCode::Partial,
                    format!("partial response has no update for {id:?}"),
                ))
            },
            |(_, content)| Ok(content.as_str()),
        )
}

/// Looks up one update's raw content.
#[must_use]
pub fn update_value<'a>(updates: &'a [(String, String)], id: &str) -> &'a str {
    updates
        .iter()
        .find(|(update_id, _)| update_id == id)
        .map_or("", |(_, content)| content.as_str())
}
