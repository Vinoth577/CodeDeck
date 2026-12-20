//! Daily batch: DC/DT show states and read-only captcha-gate open.

use codedeck_site::{DailyKind, ErrorCode, SiteClient, get_daily, open_daily};

use super::{captcha_options, site_err};
use crate::live_suite_support::plan::{BatchId, Scope, TestSpec};
use crate::live_suite_support::report::TestResult;
use crate::live_suite_support::runner::{Session, record};

pub const TESTS: &[TestSpec] = &[
    spec(
        "daily_challenge_show",
        "show today's Daily Challenge valid state",
    ),
    spec("daily_test_show", "show today's Daily Test valid state"),
    spec(
        "daily_challenge_open_state",
        "open the DC captcha gate or accept valid state",
    ),
];

const fn spec(name: &'static str, summary: &'static str) -> TestSpec {
    TestSpec {
        name,
        summary,
        scope: Scope::Batch,
    }
}

fn valid_gate(error: &codedeck_site::SiteError) -> bool {
    error.code == ErrorCode::Daily
        && error.details.as_ref().is_some_and(|details| {
            details.get("required").is_some() && details.get("solved").is_some()
        })
}

fn completed_error(error: &codedeck_site::SiteError) -> bool {
    error.code == ErrorCode::Daily
        && error.details.as_ref().is_some_and(|details| {
            details.get("kind").is_some() && details.get("agreement").is_none()
        })
}

fn agreement_pending(error: &codedeck_site::SiteError) -> bool {
    error.code == ErrorCode::Daily
        && error
            .details
            .as_ref()
            .and_then(|details| details.get("agreement"))
            .and_then(serde_json::Value::as_bool)
            == Some(true)
}

async fn check_show(client: &SiteClient, kind: DailyKind) -> Result<String, String> {
    match get_daily(client, kind).await {
        Ok(program) => {
            if program.kind != kind.as_str() || program.label != kind.label() {
                return Err(format!(
                    "unexpected program identity {} / {}",
                    program.kind, program.label
                ));
            }
            if program.completed {
                if program.detail.is_some() {
                    return Err("completed daily page still carried a detail".to_owned());
                }
                return Ok(format!("{} completed state", kind.as_str()));
            }
            let detail = program
                .detail
                .as_ref()
                .ok_or("active daily page has no detail")?;
            if detail.program_id.is_none() || !detail.captcha_present {
                return Err(format!(
                    "{} detail missing ProgramID/captcha",
                    kind.as_str()
                ));
            }
            Ok(format!(
                "{} active; ProgramID present; statement={}",
                kind.as_str(),
                !detail.statement.is_empty()
            ))
        }
        Err(error) if valid_gate(&error) => {
            let details = error.details.as_ref();
            let required = details
                .and_then(|value| value.get("required"))
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(0);
            let solved = details
                .and_then(|value| value.get("solved"))
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(0);
            Ok(format!(
                "{} gate state solved={solved} required={required}",
                kind.as_str()
            ))
        }
        Err(error) if agreement_pending(&error) => Ok(format!(
            "{} user agreement pending; not accepted in read-only run",
            kind.as_str()
        )),
        Err(error) => Err(site_err(error)),
    }
}

async fn check_open_challenge(client: &SiteClient) -> Result<String, String> {
    match open_daily(client, DailyKind::Challenge, &captcha_options()).await {
        Ok(editor) => {
            if editor.languages.is_empty() || editor.run_button.is_none() {
                return Err("daily editor missing languages or Run button".to_owned());
            }
            Ok(format!(
                "daily editor opened; kind={} languages={}",
                editor.kind,
                editor.languages.len()
            ))
        }
        Err(error) if valid_gate(&error) => Ok("DC gate state; no editor to open".to_owned()),
        Err(error) if completed_error(&error) => {
            Ok("DC already completed; no editor to open".to_owned())
        }
        Err(error) if agreement_pending(&error) => {
            Ok("DC user agreement pending; not accepted in read-only run".to_owned())
        }
        Err(error) if error.code == ErrorCode::CaptchaRequired => {
            Ok("captcha decode unavailable; image saved outside repo".to_owned())
        }
        Err(error) => Err(site_err(error)),
    }
}

pub async fn run(batch: BatchId, sessions: &[Session], out: &mut Vec<TestResult>) {
    let session = &sessions[0];
    let client = &session.client;
    for spec in TESTS {
        let result = match spec.name {
            "daily_challenge_show" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_show(client, DailyKind::Challenge),
                )
                .await
            }
            "daily_test_show" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_show(client, DailyKind::Test),
                )
                .await
            }
            "daily_challenge_open_state" => {
                record(
                    batch,
                    spec.name,
                    Some(&session.label),
                    check_open_challenge(client),
                )
                .await
            }
            other => {
                record(batch, other, Some(&session.label), async {
                    Err(format!("unimplemented test {other}"))
                })
                .await
            }
        };
        out.push(result);
    }
}
