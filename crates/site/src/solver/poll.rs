//! Run progress polling until a terminal result or timeout.

use std::time::{Duration, Instant};

use codedeck_http::set_field;
use codedeck_parsers::{is_success, is_terminal};

use crate::SiteResult;
use crate::platform::client::SiteClient;
use crate::solver::models::{Editor, RunResult};
use crate::solver::run::post_run;

pub(super) struct PollSpec<'a> {
    pub(super) overrides: &'a [(String, String)],
    pub(super) poll_id: &'a str,
    pub(super) initial_text: String,
    pub(super) timeout_s: f64,
    pub(super) poll_interval_s: f64,
    pub(super) custom: bool,
}

pub(super) async fn poll_run(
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
