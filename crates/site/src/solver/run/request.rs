//! Run request construction, validation and posting.

use super::toggle_custom;
use codedeck_http::pf_list;
use codedeck_parsers::result_text;

use crate::ids::fields;
use crate::platform::client::SiteClient;
use crate::platform::forms::set_field;
use crate::solver::models::Editor;
use crate::solver::payload::{apply_view_state, form_values, post_partial, post_snapshot};
use crate::solver::run::parse_updates;
use crate::{SiteError, SiteResult};

fn override_value<'a>(
    editor: &Editor,
    code: Option<&'a str>,
    blanks: Option<&'a [String]>,
    language: Option<&'a str>,
) -> SiteResult<Vec<(String, String)>> {
    let run_button = run_button(editor)?;
    let mut overrides = vec![
        (run_button.clone(), run_button),
        (
            fields::LANGS_INPUT.to_owned(),
            language
                .map(str::to_owned)
                .or_else(|| editor.selected_language.clone())
                .unwrap_or_default(),
        ),
    ];
    if editor.kind == "free" {
        overrides.push((
            editor
                .code_field
                .clone()
                .unwrap_or_else(|| fields::TXT_CODE.to_owned()),
            code.unwrap_or_default().to_owned(),
        ));
    } else {
        for (name, value) in editor.blank_fields.iter().zip(blanks.unwrap_or(&[])) {
            overrides.push((name.clone(), value.clone()));
        }
    }
    Ok(overrides)
}

pub(super) async fn run_overrides(
    client: &SiteClient,
    editor: &mut Editor,
    code: Option<&str>,
    blanks: Option<&[String]>,
    language: Option<&str>,
    custom: Option<(&str, &str)>,
) -> SiteResult<Vec<(String, String)>> {
    let mut overrides = override_value(editor, code, blanks, language)?;
    if let Some((input, expected)) = custom {
        let (input_field, output_field) = toggle_custom(client, editor).await?;
        set_field(&mut overrides, fields::CUSTOM_TC_INPUT, "on");
        set_field(&mut overrides, &input_field, input);
        set_field(&mut overrides, &output_field, expected);
    }
    Ok(overrides)
}

pub(crate) async fn post_run(
    client: &SiteClient,
    editor: &mut Editor,
    overrides: &[(String, String)],
    source: &str,
    execute: &str,
    render: &str,
    what: &str,
) -> SiteResult<(String, String)> {
    let mut data = form_values(editor, overrides);
    set_field(&mut data, codedeck_http::PARTIAL_AJAX, "true");
    set_field(&mut data, codedeck_http::PARTIAL_SOURCE, source);
    set_field(&mut data, codedeck_http::PARTIAL_EXECUTE, execute);
    set_field(&mut data, codedeck_http::PARTIAL_RENDER, render);
    let xml = post_partial(client, editor, &data, what).await?;
    apply_view_state(editor, &xml)?;
    let updates = parse_updates(&xml)?;
    let text = result_text(&updates);
    Ok((xml, text))
}

/// The Run button id; every run path needs it.
pub(super) fn run_button(editor: &Editor) -> SiteResult<String> {
    editor
        .run_button
        .clone()
        .ok_or_else(|| SiteError::solver("editor has no Run button"))
}

pub(super) fn validate_run(
    editor: &Editor,
    code: Option<&str>,
    blanks: Option<&[String]>,
) -> SiteResult<()> {
    run_button(editor)?;
    if editor.kind == "free" && code.is_none() {
        return Err(SiteError::solver("free editor run needs code="));
    }
    if editor.kind == "multifib"
        && blanks.is_none_or(|values| values.len() != editor.blank_fields.len())
    {
        return Err(SiteError::solver(format!(
            "multifib run needs {} blanks (got {})",
            editor.blank_fields.len(),
            blanks.map_or(0, <[String]>::len)
        )));
    }
    Ok(())
}

pub(super) async fn start_run(
    client: &SiteClient,
    editor: &mut Editor,
    overrides: &[(String, String)],
    code: Option<&str>,
    language: Option<&str>,
) -> SiteResult<(String, String)> {
    if editor.kind == "free" {
        post_snapshot(client, editor, code.unwrap_or_default(), language).await?;
    }
    let run_button = run_button(editor)?;
    let execute_source = editor
        .run_execute
        .clone()
        .unwrap_or_else(|| format!("codeeditorpanel,{run_button}"));
    let render_source = editor
        .run_render
        .clone()
        .unwrap_or_else(|| "progresspanel,srmsg".to_owned());
    post_run(
        client,
        editor,
        overrides,
        &run_button,
        &pf_list(&execute_source),
        &pf_list(&render_source),
        "run",
    )
    .await
}
