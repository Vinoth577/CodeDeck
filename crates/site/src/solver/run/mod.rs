//! Run and save flows for the solver editor.

use crate::ids::fields;
use codedeck_http::pf_list;
use codedeck_parsers::{find_poll_id, is_success, is_terminal, result_text};

use crate::platform::client::SiteClient;
use crate::platform::forms::set_field;
use crate::platform::partial::partial_updates_checked;
use crate::solver::models::Editor;
use crate::solver::models::RunResult;
use crate::solver::payload::{apply_view_state, form_values, post_partial, post_snapshot};
use crate::solver::poll::{PollSpec, poll_run};
use crate::{SiteError, SiteResult};

mod custom;
mod request;

use custom::toggle_custom;
pub(crate) use request::post_run;
use request::{run_overrides, start_run, validate_run};

const DEFAULT_POLL_ID: &str = "j_id_9c";

fn parse_updates(xml: &str) -> SiteResult<Vec<(String, String)>> {
    partial_updates_checked(xml)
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
        .unwrap_or_else(|| fields::TXT_CODE.to_owned());
    let overrides = vec![
        (save_button.clone(), save_button.clone()),
        (code_field.clone(), code.to_owned()),
        (
            fields::LANGS_INPUT.to_owned(),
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
