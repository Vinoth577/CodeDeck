//! Daily Challenge (DC) / Daily Test (DT) over HTTP.
//!
//! Both pages live at `/faces/candidate/dailychallenge.xhtml?k=DC|DT` and
//! share the codeprogram detail + captcha + free-editor flow. The editor
//! textarea has a generated name (not `txtCode`) and the page watches
//! blur/fullscreen (`mp1`): never mirror it in a browser or send `mp1`.
//!
//! A real Run submits today's attempt and marks it completed; only run with
//! explicit approval.

mod models;
mod parse;

pub use models::{DAILY_PATH, DailyKind, DailyProgram};
pub use parse::parse_daily;

use std::path::PathBuf;

use crate::SiteResult;
use crate::client::SiteClient;
use crate::problems::models::ProblemDetail;
use crate::problems::nav::get_html;
use crate::solver::CaptchaOptions;
use crate::solver::entry::{save_captcha_image, save_captcha_out, submit_captcha};
use crate::solver::models::Editor;

/// Fetches and parses today's daily page (never unlocks anything).
pub async fn get_daily(client: &SiteClient, kind: DailyKind) -> SiteResult<DailyProgram> {
    let html = get_html(client, &kind.path(), kind.label()).await?;
    parse_daily(&html, kind)
}

/// Gets the daily page, solves the captcha gate, and returns its editor.
///
/// Unlocks the editor only; Save/Run are separate (see the solver flows).
pub async fn open_daily(
    client: &SiteClient,
    kind: DailyKind,
    options: &CaptchaOptions<'_>,
) -> SiteResult<Editor> {
    let path = kind.path();
    let html = get_html(client, &path, kind.label()).await?;
    let program = parse_daily(&html, kind)?;
    let Some(detail) = program.detail.as_ref() else {
        return Err(models::completed(kind));
    };
    submit_captcha(client, &html, detail, options, &path).await
}

/// Saves the captcha image when `--captcha-out` or `--captcha-dir` is given.
pub fn save_captcha(
    detail: &ProblemDetail,
    captcha_out: Option<&str>,
    captcha_dir: Option<&str>,
) -> SiteResult<Option<PathBuf>> {
    let Some(png) = detail.captcha_png.as_deref() else {
        return Ok(None);
    };
    if let Some(target) = captcha_out {
        return save_captcha_out(png, target).map(Some);
    }
    if captcha_dir.is_some() {
        return save_captcha_image(png, captcha_dir, detail.program_id).map(Some);
    }
    Ok(None)
}
