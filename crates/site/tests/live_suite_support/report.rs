//! Live-suite pass/fail notes (JSON + Markdown) written outside the repo diff.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct TestResult {
    pub batch: String,
    pub test: String,
    pub account: Option<String>,
    pub passed: bool,
    pub duration_ms: u64,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct RunReport {
    pub started_at: String,
    pub finished_at: String,
    pub accounts: usize,
    pub batches: Vec<String>,
    pub results: Vec<TestResult>,
}

impl RunReport {
    pub fn passed(&self) -> usize {
        self.results.iter().filter(|result| result.passed).count()
    }

    pub fn failed(&self) -> usize {
        self.results.len() - self.passed()
    }
}

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

/// Human-readable UTC timestamp with no external time crate.
pub fn utc_timestamp(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let day_seconds = seconds % 86_400;
    let (hour, minute, second) = (
        day_seconds / 3600,
        (day_seconds % 3600) / 60,
        day_seconds % 60,
    );
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = year + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

fn compact_stamp(seconds: u64) -> String {
    let full = utc_timestamp(seconds);
    full.chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .take(15)
        .collect()
}

fn clean(value: &str) -> String {
    value
        .replace('|', "/")
        .replace(['\n', '\r'], " ")
        .trim()
        .chars()
        .take(240)
        .collect()
}

fn summary_line(report: &RunReport) -> String {
    format!(
        "**Result:** {} passed, {} failed, {} total across {} batches and {} accounts.",
        report.passed(),
        report.failed(),
        report.results.len(),
        report.batches.len(),
        report.accounts
    )
}

fn markdown(report: &RunReport) -> String {
    let mut out = String::new();
    out.push_str("# CodeDeck live suite notes\n\n");
    out.push_str(&format!(
        "- Started: {}\n- Finished: {}\n- Batches: {}\n- Accounts: {}\n\n",
        report.started_at,
        report.finished_at,
        report.batches.join(", "),
        report.accounts
    ));
    out.push_str(&summary_line(report));
    out.push_str("\n\n| Batch | Test | Account | Status | ms | Note |\n");
    out.push_str("|---|---|---|---|---:|---|\n");
    for result in &report.results {
        let status = if result.passed { "PASS" } else { "FAIL" };
        out.push_str(&format!(
            "| {} | {} | {} | {status} | {} | {} |\n",
            result.batch,
            result.test,
            result.account.as_deref().unwrap_or("-"),
            result.duration_ms,
            clean(&result.detail)
        ));
    }
    out
}

fn report_dir() -> PathBuf {
    std::env::var_os("CODDECK_LIVE_REPORT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("logs/live-suite"))
}

fn write_pair(dir: &Path, stamp: &str, json: &str, markdown_text: &str) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
    let json_path = dir.join(format!("run-{stamp}.json"));
    let md_path = dir.join(format!("run-{stamp}.md"));
    fs::write(&json_path, json)
        .map_err(|error| format!("cannot write {}: {error}", json_path.display()))?;
    fs::write(&md_path, markdown_text)
        .map_err(|error| format!("cannot write {}: {error}", md_path.display()))?;
    for (name, body) in [("latest.json", json), ("latest.md", markdown_text)] {
        let latest = dir.join(name);
        fs::write(&latest, body)
            .map_err(|error| format!("cannot write {}: {error}", latest.display()))?;
    }
    Ok(())
}

/// Writes timestamped JSON + Markdown notes and refreshes `latest.*`.
pub fn write_report(report: &RunReport) -> Result<(PathBuf, PathBuf), String> {
    let dir = report_dir();
    let json = serde_json::to_string_pretty(report)
        .map_err(|error| format!("cannot encode report: {error}"))?;
    let md = markdown(report);
    let stamp = compact_stamp(unix_seconds());
    write_pair(&dir, &stamp, &json, &md)?;
    Ok((
        dir.join(format!("run-{stamp}.json")),
        dir.join(format!("run-{stamp}.md")),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_reports_status_and_sanitizes_detail() {
        let report = RunReport {
            started_at: "2026-01-01T00:00:00Z".to_owned(),
            finished_at: "2026-01-01T00:00:01Z".to_owned(),
            accounts: 1,
            batches: vec!["auth-profile".to_owned()],
            results: vec![
                TestResult {
                    batch: "auth-profile".to_owned(),
                    test: "login_session_identity".to_owned(),
                    account: Some("123***012".to_owned()),
                    passed: true,
                    duration_ms: 12,
                    detail: "ok".to_owned(),
                },
                TestResult {
                    batch: "auth-profile".to_owned(),
                    test: "profile_load_and_resume".to_owned(),
                    account: Some("123***012".to_owned()),
                    passed: false,
                    duration_ms: 34,
                    detail: "line1\nline2 | pipe".to_owned(),
                },
            ],
        };
        assert_eq!(report.passed(), 1);
        assert_eq!(report.failed(), 1);
        let text = markdown(&report);
        assert!(text.contains("**Result:** 1 passed, 1 failed, 2 total"));
        assert!(
            text.contains("| auth-profile | login_session_identity | 123***012 | PASS | 12 | ok |")
        );
        assert!(text.contains("| FAIL | 34 | line1 line2 / pipe |"));
        assert!(!text.contains("line1\nline2"));
    }
}
