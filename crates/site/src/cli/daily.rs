//! `daily show|open|solve`: Daily Challenge (DC) and Daily Test (DT).

use serde_json::{Value, json};

use crate::SiteResult;
use crate::cli::args::{Options, Spec, opt, usage};
use crate::cli::solver::{
    CAPTCHA_SPECS, SOLVE_SPECS, captcha_options, editor_summary, read_solve_inputs, submit,
};
use crate::cli::{connect_client, persist, to_value};
use crate::daily::{DailyKind, get_daily, open_daily};

const KIND_SPEC: Spec = opt("--kind");
const SHOW_SPECS: [Spec; 3] = [KIND_SPEC, opt("--captcha-out"), opt("--captcha-dir")];

fn kind(opts: &Options) -> SiteResult<DailyKind> {
    DailyKind::parse(opts.value("--kind").unwrap_or("DC"))
}

fn spec_list(extra: &[Spec]) -> Vec<Spec> {
    let mut specs = vec![KIND_SPEC];
    specs.extend_from_slice(extra);
    specs
}

/// Prints today's daily program (statement + captcha).
pub async fn show(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &SHOW_SPECS)?;
    let client = connect_client().await?;
    let program = get_daily(&client, kind(&opts)?).await?;
    persist(&client);
    if program.completed {
        return Ok(json!({
            "kind": program.kind,
            "label": program.label,
            "completed": true,
        }));
    }
    let detail = program.detail.as_ref();
    let saved = match detail {
        Some(detail) => crate::solver::entry::save_captcha_choice(
            detail,
            opts.value("--captcha-out"),
            opts.value("--captcha-dir"),
        )?,
        None => None,
    };
    Ok(json!({
        "kind": program.kind,
        "label": program.label,
        "completed": false,
        "detail": detail.map(to_value).transpose()?,
        "captcha_saved": saved.map(|path| path.display().to_string()),
    }))
}

/// Unlocks the daily editor read-only (captcha gate only).
pub async fn open(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &spec_list(&CAPTCHA_SPECS))?;
    let client = connect_client().await?;
    let editor = open_daily(&client, kind(&opts)?, &captcha_options(&opts)?).await?;
    persist(&client);
    let summary = editor_summary(&editor)?;
    Ok(json!({"editor": summary}))
}

/// Opens the daily editor and Saves or Runs a solution.
///
/// A real run submits today's attempt; use `--custom-input/--custom-expected`
/// for a non-submitting custom test.
pub async fn solve(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &spec_list(&SOLVE_SPECS))?;
    let inputs = read_solve_inputs(&opts)?;
    let client = connect_client().await?;
    let mut editor = open_daily(&client, kind(&opts)?, &captcha_options(&opts)?).await?;
    persist(&client);
    let outcome = submit(&client, &opts, &mut editor, inputs).await;
    persist(&client);
    outcome
}

/// Dispatches the `daily` command group.
pub async fn dispatch(raw: &[String]) -> SiteResult<Value> {
    let Some((sub, rest)) = raw.split_first() else {
        return Err(usage("missing daily subcommand (show, open or solve)"));
    };
    match sub.as_str() {
        "show" => show(rest).await,
        "open" => open(rest).await,
        "solve" => solve(rest).await,
        other => Err(usage(format!(
            "unknown daily subcommand {other:?} (expected show, open or solve)"
        ))),
    }
}
