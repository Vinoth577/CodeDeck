//! Custom-test toggle: discovers the rendered input/output fields.

use std::sync::LazyLock;

use regex::Regex;

use crate::ids::forms;
use crate::platform::client::SiteClient;
use crate::platform::forms::set_field;
use crate::platform::partial::update_value;
use crate::solver::models::Editor;
use crate::solver::payload::{apply_view_state, post_partial};
use crate::solver::run::parse_updates;
use crate::{SiteError, SiteResult};

static TEXTAREA_NAME_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"<textarea[^>]+name="([^"]+)""#).expect("textarea name regex is valid")
});

pub(super) async fn toggle_custom(
    client: &SiteClient,
    editor: &mut Editor,
) -> SiteResult<(String, String)> {
    let Some(toggle) = editor.custom_toggle.clone() else {
        return Err(SiteError::solver("this editor has no custom-test toggle"));
    };
    let mut data = vec![
        (codedeck_http::PARTIAL_AJAX.to_owned(), "true".to_owned()),
        (codedeck_http::PARTIAL_SOURCE.to_owned(), toggle.clone()),
        (codedeck_http::PARTIAL_EXECUTE.to_owned(), toggle.clone()),
        (
            codedeck_http::PARTIAL_RENDER.to_owned(),
            "customtcpanel".to_owned(),
        ),
        (format!("{toggle}_input"), "on".to_owned()),
        codedeck_http::submit_field(forms::CODE),
    ];
    set_field(
        &mut data,
        codedeck_http::VIEWSTATE_FIELD,
        &editor.view_state,
    );
    let xml = post_partial(client, editor, &data, "custom toggle").await?;
    apply_view_state(editor, &xml)?;
    let updates = parse_updates(&xml)?;
    let panel = update_value(&updates, "customtcpanel");
    let names: Vec<String> = TEXTAREA_NAME_RE
        .captures_iter(panel)
        .filter_map(|captures| captures.get(1).map(|m| m.as_str().to_owned()))
        .collect();
    if names.len() < 2 {
        return Err(SiteError::solver(
            "custom-test panel did not render input/output fields",
        ));
    }
    Ok((names[0].clone(), names[1].clone()))
}
