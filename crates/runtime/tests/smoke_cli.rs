//! Edge-case tests for the `codedeck-smoke` validation CLI.
//!
//! The CLI is a developer smoke tool over `ProductApi`: it must never panic,
//! must emit JSON on stdout for results and single-line JSON errors on
//! stderr, and must reject malformed or ambiguous flag combinations as
//! usage errors instead of silently ignoring or overwriting them.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn temp_state() -> PathBuf {
    std::env::temp_dir().join(format!(
        "codedeck-smoke-test-{}-{}.json",
        std::process::id(),
        NEXT_ID.fetch_add(1, Ordering::Relaxed)
    ))
}

fn run_with_state(state: &Path, args: &[&str]) -> Output {
    let mut full: Vec<OsString> = vec![
        OsString::from("--state-file"),
        state.as_os_str().to_os_string(),
    ];
    full.extend(args.iter().map(OsString::from));
    Command::new(env!("CARGO_BIN_EXE_codedeck-smoke"))
        .args(&full)
        .output()
        .expect("run codedeck-smoke")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn assert_usage_error(output: &Output) {
    assert_eq!(output.status.code(), Some(1), "stderr: {}", stderr(output));
    assert!(stdout(output).is_empty(), "errors must not print to stdout");
    let err = stderr(output);
    assert!(err.contains("\"code\":\"usage\""), "stderr: {err}");
    assert!(!err.contains("panicked"), "stderr: {err}");
}

#[test]
fn search_and_lookup_happy_paths() {
    let state = temp_state();
    let search = run_with_state(
        &state,
        &["--search", "Intelligent Boy Marks", "--page-size", "3"],
    );
    assert_eq!(search.status.code(), Some(0));
    assert!(stderr(&search).is_empty());
    let out = stdout(&search);
    assert!(
        out.contains("Intelligent Boy Marks"),
        "search output: {out}"
    );
    assert!(out.contains("\"total\":"), "search output: {out}");

    let statement = run_with_state(&state, &["--statement", "10167"]);
    assert_eq!(statement.status.code(), Some(0));
    assert!(stdout(&statement).contains("10167"));

    let unknown = run_with_state(&state, &["--statement", "999999999"]);
    assert_eq!(unknown.status.code(), Some(0));
    assert!(stdout(&unknown).contains("\"value\": null"));

    let _ = std::fs::remove_file(&state);
}

#[test]
fn bookmark_and_note_round_trip_through_state_file() {
    let state = temp_state();
    for args in [
        vec!["--bookmark-add", "10167"],
        vec!["--note-set", "10167", "--text", "check the edge cases"],
    ] {
        let out = run_with_state(&state, &args);
        assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
        assert!(stdout(&out).contains("\"ok\": true"));
    }
    let bookmarks = run_with_state(&state, &["--bookmarks"]);
    assert!(stdout(&bookmarks).contains("10167"));
    let note = run_with_state(&state, &["--note-get", "10167"]);
    assert!(stdout(&note).contains("check the edge cases"));

    let _ = std::fs::remove_file(&state);
}

#[test]
fn duplicate_singleton_flags_are_usage_errors() {
    let state = temp_state();
    let dup_state = Command::new(env!("CARGO_BIN_EXE_codedeck-smoke"))
        .args(["--state-file", state.to_str().expect("path")])
        .args(["--state-file", state.to_str().expect("path")])
        .args(["--bookmarks"])
        .output()
        .expect("run codedeck-smoke");
    assert_usage_error(&dup_state);

    assert_usage_error(&run_with_state(
        &state,
        &["--search", "x", "--page", "1", "--page", "2"],
    ));
    assert_usage_error(&run_with_state(
        &state,
        &["--note-set", "10167", "--text", "a", "--text", "b"],
    ));
    let _ = std::fs::remove_file(&state);
}

#[test]
fn orphan_operation_flags_are_usage_errors() {
    let state = temp_state();
    assert_usage_error(&run_with_state(
        &state,
        &["--bookmarks", "--text", "orphan"],
    ));
    assert_usage_error(&run_with_state(&state, &["--bookmarks", "--page", "2"]));
    assert_usage_error(&run_with_state(
        &state,
        &["--bookmarks", "--page-size", "2"],
    ));
    let _ = std::fs::remove_file(&state);
}

#[test]
fn flag_like_and_missing_values_are_usage_errors() {
    let state = temp_state();
    // `--bookmarks` must not be swallowed as the search query value.
    assert_usage_error(&run_with_state(&state, &["--search", "--bookmarks"]));
    assert_usage_error(&run_with_state(&state, &["--search"]));
    assert_usage_error(&run_with_state(&state, &["--search", "x", "--bookmarks"]));
    let _ = std::fs::remove_file(&state);
}

#[test]
fn invalid_ids_and_dates_are_usage_errors() {
    let state = temp_state();
    for args in [
        vec!["--statement", ""],
        vec!["--statement", "10 167"],
        vec!["--statement", "../10167"],
        vec!["--streak-current", "2023-02-29"],
        vec!["--streak-current", "2026-13-01"],
        vec!["--streak-current", "not-a-date"],
    ] {
        assert_usage_error(&run_with_state(&state, &args));
    }
    let leap = run_with_state(&state, &["--streak-current", "2024-02-29"]);
    assert_eq!(leap.status.code(), Some(0), "stderr: {}", stderr(&leap));
    let _ = std::fs::remove_file(&state);
}

#[cfg(unix)]
#[test]
fn non_utf8_arguments_error_instead_of_panicking() {
    use std::os::unix::ffi::OsStringExt;

    let state = temp_state();
    let output = Command::new(env!("CARGO_BIN_EXE_codedeck-smoke"))
        .args(["--state-file", state.to_str().expect("path")])
        .arg(OsString::from_vec(b"--search".to_vec()))
        .arg(OsString::from_vec(vec![0xff, 0xfe]))
        .output()
        .expect("run codedeck-smoke");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("\"code\":\"usage\""));
    assert!(!stderr(&output).contains("panicked"));
    let _ = std::fs::remove_file(&state);
}

#[test]
fn malformed_state_file_is_a_safe_state_error() {
    let state = temp_state();
    std::fs::write(&state, b"not json at all").expect("seed malformed state");
    let out = run_with_state(&state, &["--bookmarks"]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("\"code\":\"state\""), "stderr: {err}");
    assert!(
        !err.contains("not json at all"),
        "state contents leaked: {err}"
    );
    assert!(
        !err.contains(&state.display().to_string()),
        "state path leaked: {err}"
    );
    let _ = std::fs::remove_file(&state);
}

#[test]
fn captcha_missing_file_is_a_typed_error() {
    let missing = temp_state();
    let output = Command::new(env!("CARGO_BIN_EXE_codedeck-smoke"))
        .args(["--captcha", missing.to_str().expect("path")])
        .output()
        .expect("run codedeck-smoke");
    assert_eq!(output.status.code(), Some(1));
    let err = stderr(&output);
    assert!(err.contains("\"code\":\"captcha_input\""), "stderr: {err}");
    assert!(!err.contains(&missing.display().to_string()));
}
