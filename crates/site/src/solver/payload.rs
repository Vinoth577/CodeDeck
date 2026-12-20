use crate::client::SiteClient;
use crate::forms::set_field;
use crate::partial::viewstate_of_partial;
use crate::problems::models::CODE_PROGRAM_PATH;
use crate::solver::models::Editor;
use crate::{ErrorCode, SiteResult};

/// PrimeFaces joins execute/render component ids with spaces.
#[must_use]
pub fn pf_list(value: &str) -> String {
    value
        .replace(',', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whole-form fields with the clicked button and overrides applied.
#[must_use]
pub fn form_values(editor: &Editor, overrides: &[(String, String)]) -> Vec<(String, String)> {
    let mut data: Vec<(String, String)> = Vec::new();
    for (name, value) in &editor.form_fields {
        if name == codedeck_http::VIEWSTATE_FIELD || name.ends_with("_SUBMIT") {
            set_field(&mut data, name, value);
        }
    }
    for (name, value) in overrides {
        set_field(&mut data, name, value);
    }
    set_field(
        &mut data,
        codedeck_http::VIEWSTATE_FIELD,
        &editor.view_state,
    );
    data
}

/// Posts a partial request to the editor's own action page.
pub async fn post_partial(
    client: &SiteClient,
    editor: &Editor,
    data: &[(String, String)],
    what: &str,
) -> SiteResult<String> {
    let path = if editor.action.is_empty() {
        CODE_PROGRAM_PATH
    } else {
        editor.action.as_str()
    };
    client.post_text(path, data, what, ErrorCode::Solver).await
}

/// Applies the latest ViewState from a partial response to the editor.
pub fn apply_view_state(editor: &mut Editor, xml: &str) -> SiteResult<()> {
    editor.view_state = viewstate_of_partial(xml, &editor.view_state)?;
    Ok(())
}

/// Fires the editor snapshot poll so the server stores txtCode first.
pub async fn post_snapshot(
    client: &SiteClient,
    editor: &mut Editor,
    code: &str,
    language: Option<&str>,
) -> SiteResult<()> {
    let Some(poll_id) = editor.snapshot_poll.clone() else {
        return Ok(());
    };
    let language = language
        .map(str::to_owned)
        .or_else(|| editor.selected_language.clone())
        .unwrap_or_default();
    let code_field = editor
        .code_field
        .clone()
        .unwrap_or_else(|| "txtCode".to_owned());
    let overrides = vec![
        (code_field.clone(), code.to_owned()),
        ("langs_input".to_owned(), language),
        (poll_id.clone(), poll_id.clone()),
    ];
    let mut data = form_values(editor, &overrides);
    set_field(&mut data, codedeck_http::PARTIAL_AJAX, "true");
    set_field(&mut data, codedeck_http::PARTIAL_SOURCE, &poll_id);
    let execute = editor
        .snapshot_execute
        .clone()
        .unwrap_or_else(|| format!("{code_field} {poll_id}"));
    let render = editor
        .snapshot_render
        .clone()
        .unwrap_or_else(|| format!("{code_field} srmsg"));
    set_field(
        &mut data,
        codedeck_http::PARTIAL_EXECUTE,
        &pf_list(&execute),
    );
    set_field(&mut data, codedeck_http::PARTIAL_RENDER, &pf_list(&render));
    let xml = post_partial(client, editor, &data, "snapshot").await?;
    apply_view_state(editor, &xml)
}
