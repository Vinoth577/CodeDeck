use std::sync::LazyLock;

use codedeck_parsers::{find_poll_id, is_success, is_terminal, result_text};
use regex::Regex;

use crate::client::SiteClient;
use crate::forms::set_field;
use crate::partial::{partial_updates_checked, update_value};
use crate::solver::models::{Editor, RunResult};
use crate::solver::payload::{apply_view_state, form_values, pf_list, post_partial, post_snapshot};
use crate::solver::poll::{PollSpec, poll_run};
use crate::{SiteError, SiteResult};

const DEFAULT_POLL_ID: &str = "j_id_9c";

static TEXTAREA_NAME_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"<textarea[^>]+name="([^"]+)""#).expect("textarea name regex is valid")
});

fn parse_updates(xml: &str) -> SiteResult<Vec<(String, String)>> {
    partial_updates_checked(xml).map_err(|error| SiteError::solver(error.message))
}

async fn toggle_custom(client: &SiteClient, editor: &mut Editor) -> SiteResult<(String, String)> {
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
        codedeck_http::submit_field("code_SUBMIT"),
        (
            codedeck_http::VIEWSTATE_FIELD.to_owned(),
            editor.view_state.clone(),
        ),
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

fn override_value<'a>(
    editor: &Editor,
    code: Option<&'a str>,
    blanks: Option<&'a [String]>,
    language: Option<&'a str>,
) -> SiteResult<Vec<(String, String)>> {
    let run_button = editor
        .run_button
        .clone()
        .ok_or_else(|| SiteError::solver("editor has no Run button"))?;
    let mut overrides = vec![
        (run_button.clone(), run_button),
        (
            "langs_input".to_owned(),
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
                .unwrap_or_else(|| "txtCode".to_owned()),
            code.unwrap_or_default().to_owned(),
        ));
    } else {
        let provided = blanks.unwrap_or(&[]);
        if provided.len() != editor.blank_fields.len() {
            return Err(SiteError::solver(format!(
                "multifib run needs {} blanks (got {})",
                editor.blank_fields.len(),
                provided.len()
            )));
        }
        for (name, value) in editor.blank_fields.iter().zip(provided) {
            overrides.push((name.clone(), value.clone()));
        }
    }
    Ok(overrides)
}

async fn run_overrides(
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
        set_field(&mut overrides, "customtc_input", "on");
        set_field(&mut overrides, &input_field, input);
        set_field(&mut overrides, &output_field, expected);
    }
    Ok(overrides)
}

pub(super) async fn post_run(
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

fn validate_run(editor: &Editor, code: Option<&str>, blanks: Option<&[String]>) -> SiteResult<()> {
    if editor.run_button.is_none() {
        return Err(SiteError::solver("editor has no Run button"));
    }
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

async fn start_run(
    client: &SiteClient,
    editor: &mut Editor,
    overrides: &[(String, String)],
    code: Option<&str>,
    language: Option<&str>,
) -> SiteResult<(String, String)> {
    if editor.kind == "free" {
        post_snapshot(client, editor, code.unwrap_or_default(), language).await?;
    }
    let run_button = editor
        .run_button
        .clone()
        .ok_or_else(|| SiteError::solver("editor has no Run button"))?;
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

/// Inputs for one Run request (real evaluation or custom test).
pub struct RunSpec<'a> {
    pub code: Option<&'a str>,
    pub blanks: Option<&'a [String]>,
    pub language: Option<&'a str>,
    pub custom: Option<(&'a str, &'a str)>,
    pub timeout_s: f64,
    pub poll_interval_s: f64,
}

/// Runs code/blanks (custom test if given, else real evaluation).
pub async fn run_solution(
    client: &SiteClient,
    editor: &mut Editor,
    spec: &RunSpec<'_>,
) -> SiteResult<RunResult> {
    validate_run(editor, spec.code, spec.blanks)?;
    let overrides = run_overrides(
        client,
        editor,
        spec.code,
        spec.blanks,
        spec.language,
        spec.custom,
    )
    .await?;
    let (xml, text) = start_run(client, editor, &overrides, spec.code, spec.language).await?;
    if is_terminal(&text) {
        return Ok(RunResult {
            text: text.clone(),
            success: is_success(&text),
            custom: spec.custom.is_some(),
            polls: 0,
        });
    }
    let poll_id = find_poll_id(&[&xml]).unwrap_or_else(|| DEFAULT_POLL_ID.to_owned());
    poll_run(
        client,
        editor,
        PollSpec {
            overrides: &overrides,
            poll_id: &poll_id,
            initial_text: text,
            timeout_s: spec.timeout_s,
            poll_interval_s: spec.poll_interval_s,
            custom: spec.custom.is_some(),
        },
    )
    .await
}

/// Ajax Save for free editors; returns the server message text.
pub async fn save_solution(
    client: &SiteClient,
    editor: &mut Editor,
    code: &str,
    language: Option<&str>,
) -> SiteResult<String> {
    if editor.kind != "free" || editor.save_button.is_none() {
        return Err(SiteError::solver("this editor has no Save button"));
    }
    post_snapshot(client, editor, code, language).await?;
    let save_button = editor.save_button.clone().unwrap_or_default();
    let code_field = editor
        .code_field
        .clone()
        .unwrap_or_else(|| "txtCode".to_owned());
    let overrides = vec![
        (save_button.clone(), save_button.clone()),
        (code_field.clone(), code.to_owned()),
        (
            "langs_input".to_owned(),
            language
                .map(str::to_owned)
                .or_else(|| editor.selected_language.clone())
                .unwrap_or_default(),
        ),
    ];
    let mut data = form_values(editor, &overrides);
    set_field(&mut data, codedeck_http::PARTIAL_AJAX, "true");
    set_field(&mut data, codedeck_http::PARTIAL_SOURCE, &save_button);
    let execute = editor
        .save_execute
        .clone()
        .unwrap_or_else(|| format!("{code_field} {save_button}"));
    set_field(
        &mut data,
        codedeck_http::PARTIAL_EXECUTE,
        &pf_list(&execute),
    );
    set_field(&mut data, codedeck_http::PARTIAL_RENDER, "srmsg");
    let xml = post_partial(client, editor, &data, "save").await?;
    apply_view_state(editor, &xml)?;
    let updates = parse_updates(&xml)?;
    Ok(result_text(&updates))
}
