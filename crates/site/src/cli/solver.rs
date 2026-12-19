use serde_json::{Value, json};

use crate::cli::args::{Options, Spec, flag, opt, usage};
use crate::cli::{connect_client, persist, to_value};
use crate::solver::{CaptchaOptions, Editor, EditorTarget, RunSpec};
use crate::{ErrorCode, SiteClient, SiteError, SiteResult};

const TARGET_SPECS: [Spec; 6] = [
    opt("--level"),
    opt("--category"),
    opt("--track"),
    opt("--set"),
    opt("--problem"),
    opt("--program-id"),
];

const CAPTCHA_SPECS: [Spec; 3] = [opt("--captcha"), opt("--captcha-out"), opt("--captcha-dir")];

const SOLVE_SPECS: [Spec; 11] = [
    opt("--file"),
    opt("--code"),
    opt("--blanks"),
    opt("--blanks-file"),
    opt("--lang"),
    opt("--custom-input"),
    opt("--custom-input-file"),
    opt("--custom-expected"),
    opt("--custom-expected-file"),
    flag("--save-only"),
    opt("--timeout"),
];

fn spec_list(extra: &[Spec]) -> Vec<Spec> {
    let mut specs = TARGET_SPECS.to_vec();
    specs.extend_from_slice(&CAPTCHA_SPECS);
    specs.extend_from_slice(extra);
    specs
}

fn target(opts: &Options) -> SiteResult<EditorTarget> {
    let level = opts.i32_req("--level")?;
    let category = opts.usize_req("--category")?;
    let track = opts.usize_req("--track")?;
    let set_index = opts.usize_req("--set")?;
    let problem = opts.usize_opt("--problem")?;
    let program_id = opts.u64_opt("--program-id")?;
    if problem.is_some() == program_id.is_some() {
        return Err(usage("give exactly one of --problem or --program-id"));
    }
    Ok(EditorTarget {
        level,
        category,
        track,
        set_index,
        problem,
        program_id,
    })
}

fn captcha_options<'a>(opts: &'a Options) -> SiteResult<CaptchaOptions<'a>> {
    let answer = match opts.value("--captcha") {
        Some(raw) => Some(raw.parse::<u32>().map_err(|_| {
            usage(format!(
                "option --captcha expects a non-negative integer (got {raw:?})"
            ))
        })?),
        None => None,
    };
    Ok(CaptchaOptions {
        answer,
        captcha_out: opts.value("--captcha-out"),
        captcha_dir: opts.value("--captcha-dir"),
    })
}

async fn open(client: &SiteClient, opts: &Options) -> SiteResult<Editor> {
    let target = target(opts)?;
    let captcha = captcha_options(opts)?;
    crate::solver::open_editor(client, &target, &captcha).await
}

fn editor_summary(editor: &Editor) -> SiteResult<Value> {
    Ok(json!({
        "kind": editor.kind,
        "languages": to_value(&editor.languages)?,
        "selected_language": editor.selected_language,
        "code_field": editor.code_field,
        "initial_code": editor.initial_code,
        "blank_fields": editor.blank_fields,
        "save_button": editor.save_button,
        "run_button": editor.run_button,
        "custom_toggle": editor.custom_toggle,
        "snapshot_poll": editor.snapshot_poll,
        "solution_languages": editor.solutions.keys().cloned().collect::<Vec<_>>(),
    }))
}

/// Opens an editor read-only; saves and runs nothing.
pub async fn editor(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &spec_list(&[]))?;
    let client = connect_client().await?;
    let editor = open(&client, &opts).await?;
    persist(&client);
    let summary = editor_summary(&editor)?;
    Ok(json!({"editor": summary}))
}

/// Returns the editor's View Solution code, optionally filtered by language.
pub async fn solution(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &spec_list(&[opt("--lang")]))?;
    let client = connect_client().await?;
    let editor = open(&client, &opts).await?;
    persist(&client);
    let lang = opts.value("--lang");
    let available: Vec<String> = editor.solutions.keys().cloned().collect();
    let filtered = crate::solver::solutions_for(&editor, lang);
    Ok(json!({
        "language": lang,
        "available": available,
        "solutions": filtered,
    }))
}

fn read_argument(
    opts: &Options,
    literal: &str,
    file: &str,
    what: &str,
) -> SiteResult<Option<String>> {
    if let Some(path) = opts.value(file) {
        let text = std::fs::read_to_string(path).map_err(|error| {
            SiteError::new(
                ErrorCode::Io,
                format!("cannot read {what} file {path}: {error}"),
            )
        })?;
        return Ok(Some(text));
    }
    Ok(opts.value(literal).map(str::to_owned))
}

fn custom_test(opts: &Options) -> SiteResult<Option<(String, String)>> {
    let names = [
        "--custom-input",
        "--custom-input-file",
        "--custom-expected",
        "--custom-expected-file",
    ];
    if !names.iter().any(|name| opts.value(name).is_some()) {
        return Ok(None);
    }
    let input = read_argument(
        opts,
        "--custom-input",
        "--custom-input-file",
        "custom-input",
    )?
    .ok_or_else(|| usage("give --custom-input or --custom-input-file"))?;
    let expected = read_argument(
        opts,
        "--custom-expected",
        "--custom-expected-file",
        "custom-expected",
    )?
    .ok_or_else(|| usage("give --custom-expected or --custom-expected-file"))?;
    Ok(Some((input, expected)))
}

fn read_blanks(opts: &Options) -> SiteResult<Option<Vec<String>>> {
    if let Some(path) = opts.value("--blanks-file") {
        let text = std::fs::read_to_string(path).map_err(|error| {
            SiteError::new(
                ErrorCode::Io,
                format!("cannot read --blanks-file {path}: {error}"),
            )
        })?;
        let values: Vec<String> = serde_json::from_str(&text).map_err(|error| {
            usage(format!(
                "--blanks-file must be a JSON list of strings: {error}"
            ))
        })?;
        return Ok(Some(values));
    }
    Ok(opts
        .value("--blanks")
        .map(|raw| raw.split(',').map(str::to_owned).collect()))
}

fn read_timeout(opts: &Options) -> SiteResult<f64> {
    match opts.value("--timeout") {
        Some(raw) => raw
            .parse::<f64>()
            .map_err(|_| usage(format!("option --timeout expects a number (got {raw:?})"))),
        None => Ok(180.0),
    }
}

struct SolveInputs {
    code: Option<String>,
    blanks: Option<Vec<String>>,
    custom: Option<(String, String)>,
    timeout_s: f64,
}

fn read_solve_inputs(opts: &Options) -> SiteResult<SolveInputs> {
    Ok(SolveInputs {
        code: read_argument(opts, "--code", "--file", "code")?,
        blanks: read_blanks(opts)?,
        custom: custom_test(opts)?,
        timeout_s: read_timeout(opts)?,
    })
}

async fn submit(
    client: &SiteClient,
    opts: &Options,
    editor: &mut Editor,
    inputs: SolveInputs,
) -> SiteResult<Value> {
    let language = crate::solver::resolve_language(editor, opts.value("--lang"));
    let summary = editor_summary(editor)?;
    if opts.has("--save-only") {
        let Some(code) = inputs.code.as_deref() else {
            return Err(usage("save needs code: pass --code or --file"));
        };
        let text = crate::solver::save_solution(client, editor, code, language.as_deref()).await?;
        let saved = text.contains("Saved");
        return Ok(json!({"editor": summary, "mode": "save", "message": text, "saved": saved}));
    }
    let custom = inputs
        .custom
        .as_ref()
        .map(|(input, expected)| (input.as_str(), expected.as_str()));
    let spec = RunSpec {
        code: inputs.code.as_deref(),
        blanks: inputs.blanks.as_deref(),
        language: language.as_deref(),
        custom,
        timeout_s: inputs.timeout_s,
        poll_interval_s: 5.0,
    };
    let result = crate::solver::run_solution(client, editor, &spec).await?;
    let value = to_value(&result)?;
    if result.success.is_none() {
        return Err(
            SiteError::solver("run did not reach a terminal result (timeout?)")
                .with_details(json!({"result": value})),
        );
    }
    Ok(json!({"editor": summary, "mode": "run", "result": value}))
}

/// Opens the solver editor and either Saves or Runs the given solution.
pub async fn solve(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &spec_list(&SOLVE_SPECS))?;
    let inputs = read_solve_inputs(&opts)?;
    let client = connect_client().await?;
    let mut editor = open(&client, &opts).await?;
    persist(&client);
    let outcome = submit(&client, &opts, &mut editor, inputs).await;
    persist(&client);
    outcome
}
