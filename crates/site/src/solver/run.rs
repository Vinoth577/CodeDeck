use std::collections::BTreeMap;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use codedeck_parsers::{find_poll_id, is_success, is_terminal, result_text};
use regex::Regex;

use crate::client::SiteClient;
use crate::forms::set_field;
use crate::partial::{partial_updates_checked, update_value};
use crate::solver::models::{Editor, RunResult};
use crate::solver::payload::{apply_view_state, form_values, pf_list, post_partial, post_snapshot};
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
        ("jakarta.faces.partial.ajax".to_owned(), "true".to_owned()),
        ("jakarta.faces.source".to_owned(), toggle.clone()),
        ("jakarta.faces.partial.execute".to_owned(), toggle.clone()),
        (
            "jakarta.faces.partial.render".to_owned(),
            "customtcpanel".to_owned(),
        ),
        (format!("{toggle}_input"), "on".to_owned()),
        ("code_SUBMIT".to_owned(), "1".to_owned()),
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
        overrides.push(("txtCode".to_owned(), code.unwrap_or_default().to_owned()));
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

async fn post_run(
    client: &SiteClient,
    editor: &mut Editor,
    overrides: &[(String, String)],
    source: &str,
    execute: &str,
    render: &str,
    what: &str,
) -> SiteResult<(String, String)> {
    let mut data = form_values(editor, overrides);
    set_field(&mut data, "jakarta.faces.partial.ajax", "true");
    set_field(&mut data, "jakarta.faces.source", source);
    set_field(&mut data, "jakarta.faces.partial.execute", execute);
    set_field(&mut data, "jakarta.faces.partial.render", render);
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

struct PollSpec<'a> {
    overrides: &'a [(String, String)],
    poll_id: &'a str,
    initial_text: String,
    timeout_s: f64,
    poll_interval_s: f64,
    custom: bool,
}

async fn poll_run(
    client: &SiteClient,
    editor: &mut Editor,
    spec: PollSpec<'_>,
) -> SiteResult<RunResult> {
    let mut polls = 0usize;
    let mut last_text = spec.initial_text;
    let deadline = Instant::now() + Duration::from_secs_f64(spec.timeout_s.max(0.0));
    while Instant::now() < deadline {
        tokio::time::sleep(Duration::from_secs_f64(spec.poll_interval_s.max(0.0))).await;
        let mut poll_overrides = spec.overrides.to_vec();
        let poll_id = spec.poll_id;
        set_field(&mut poll_overrides, poll_id, poll_id);
        let (_xml, text) = post_run(
            client,
            editor,
            &poll_overrides,
            poll_id,
            poll_id,
            "progresspanel hintsoln",
            "run poll",
        )
        .await?;
        last_text = text;
        polls += 1;
        if is_terminal(&last_text) {
            return Ok(RunResult {
                text: last_text.clone(),
                success: is_success(&last_text),
                custom: spec.custom,
                polls,
            });
        }
    }
    Ok(RunResult {
        text: last_text,
        success: None,
        custom: spec.custom,
        polls,
    })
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
    let overrides = vec![
        (save_button.clone(), save_button.clone()),
        ("txtCode".to_owned(), code.to_owned()),
        (
            "langs_input".to_owned(),
            language
                .map(str::to_owned)
                .or_else(|| editor.selected_language.clone())
                .unwrap_or_default(),
        ),
    ];
    let mut data = form_values(editor, &overrides);
    set_field(&mut data, "jakarta.faces.partial.ajax", "true");
    set_field(&mut data, "jakarta.faces.source", &save_button);
    let execute = editor
        .save_execute
        .clone()
        .unwrap_or_else(|| format!("txtCode {save_button}"));
    set_field(
        &mut data,
        "jakarta.faces.partial.execute",
        &pf_list(&execute),
    );
    set_field(&mut data, "jakarta.faces.partial.render", "srmsg");
    let xml = post_partial(client, editor, &data, "save").await?;
    apply_view_state(editor, &xml)?;
    let updates = parse_updates(&xml)?;
    Ok(result_text(&updates))
}

/// Resolves a language hint (value or label prefix) to an editor option value.
#[must_use]
pub fn resolve_language(editor: &Editor, lang: Option<&str>) -> Option<String> {
    let Some(lang) = lang else {
        return editor.selected_language.clone();
    };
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
    Some(lang.to_owned())
}

/// Filters the editor's View Solution code by a language hint.
#[must_use]
pub fn solutions_for(editor: &Editor, lang: Option<&str>) -> BTreeMap<String, String> {
    let Some(lang) = lang else {
        return editor.solutions.clone();
    };
    let mut value = lang.to_owned();
    for option in &editor.languages {
        let lower_lang = lang.to_ascii_lowercase();
        let lower_label = option.label.to_ascii_lowercase();
        if lang == option.value || lower_lang == lower_label || lower_label.starts_with(&lower_lang)
        {
            value = option.value.clone();
            break;
        }
    }
    let label = editor
        .languages
        .iter()
        .find(|option| option.value == value)
        .map(|option| option.label.clone());
    let wanted_source = label.unwrap_or_else(|| lang.to_owned());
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
