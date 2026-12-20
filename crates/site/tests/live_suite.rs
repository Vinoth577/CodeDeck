//! Opt-in batched live suite against real SkillRack accounts.
//!
//! These tests are `#[ignore]`d so the default `cargo test` stays offline and
//! CI never logs in. Run them explicitly:
//!
//! ```sh
//! CODDECK_LIVE_ACCOUNTS_FILE=/path/to/verified.json \
//! CODDECK_LIVE_ACCOUNT_COUNT=all \
//!   cargo test -p codedeck-site --test live_suite -- --ignored --test-threads=1
//! ```
//!
//! Environment:
//! - `CODDECK_LIVE_ACCOUNTS_FILE`: external verified-account JSON (required).
//! - `CODDECK_LIVE_ACCOUNT_COUNT`: `all` (default) or a cap.
//! - `CODDECK_LIVE_ACCOUNT_FILTER`: comma-separated reg/label filter.
//! - `CODDECK_LIVE_CONCURRENCY`: max account logins in flight (default 4).
//! - `CODDECK_LIVE_BATCH`: comma-separated batch keys; unset runs all active.
//! - `CODDECK_LIVE_REPORT_DIR`: notes dir (default `logs/live-suite`, gitignored).
//! - `CODDECK_LIVE_CAPTCHA_DIR`: captcha fallback dir (default temp dir).
//! - `CODDECK_LIVE_MUTATIONS=1`: unlocks the gated mutation batch.
//!
//! Credentials are read at runtime from the external file and are never
//! printed, logged, or committed. Every real request uses a fresh in-memory
//! `SiteClient` sharing the global polite `RequestQueue` (1 req/s). Each
//! selected batch logs in its assigned accounts first, then runs its own
//! feature area. Read-only by default; mutating probes stay gated.

use std::time::{SystemTime, UNIX_EPOCH};

mod live_suite_support;

use live_suite_support::accounts::{VerifiedAccount, load_accounts, partition_accounts};
use live_suite_support::plan::{self, BatchId};
use live_suite_support::report::{RunReport, utc_timestamp, write_report};
use live_suite_support::runner::run_batch;

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

fn active_batches() -> Vec<BatchId> {
    let enabled = plan::mutations_enabled();
    let mut selected = plan::selected_batches();
    if !enabled {
        selected.retain(|batch| !batch.is_mutation());
    }
    assert!(
        !selected.is_empty(),
        "CODDECK_LIVE_BATCH selected no active batches"
    );
    selected
}

fn assigned_accounts(
    accounts: &[VerifiedAccount],
    batch: BatchId,
    include_mutations: bool,
) -> Vec<VerifiedAccount> {
    let layout = BatchId::base_layout(include_mutations);
    let position = layout
        .iter()
        .position(|item| *item == batch)
        .expect("active batch is in base layout");
    if accounts.len() < layout.len() {
        // Small filtered runs still give every selected batch a session.
        return accounts.to_vec();
    }
    partition_accounts(accounts, position, layout.len())
}

async fn run_live() {
    let Some(accounts) = load_accounts() else {
        eprintln!("CODDECK_LIVE_ACCOUNTS_FILE not set; skipping live suite");
        return;
    };
    assert!(!accounts.is_empty(), "no usable accounts in the file");
    let include_mutations = plan::mutations_enabled();
    let batches = active_batches();
    let mut report = RunReport {
        started_at: utc_timestamp(unix_now()),
        finished_at: String::new(),
        accounts: accounts.len(),
        batches: batches.iter().map(|batch| batch.key().to_owned()).collect(),
        results: Vec::new(),
    };
    for batch in &batches {
        let assigned = assigned_accounts(&accounts, *batch, include_mutations);
        eprintln!(
            "live batch {} ({}): {} accounts, {} tests",
            batch.key(),
            batch.title(),
            assigned.len(),
            plan::tests_for(*batch).len() + 1
        );
        let results = run_batch(*batch, assigned).await;
        let failed = results.iter().filter(|result| !result.passed).count();
        eprintln!(
            "live batch {}: {} passed, {failed} failed",
            batch.key(),
            results.len() - failed
        );
        report.results.extend(results);
    }
    report.finished_at = utc_timestamp(unix_now());
    finish(report);
}

fn finish(report: RunReport) {
    match write_report(&report) {
        Ok((json, markdown)) => eprintln!(
            "live report: {} passed, {} failed; notes: {} and {}",
            report.passed(),
            report.failed(),
            json.display(),
            markdown.display()
        ),
        Err(error) => panic!("could not write live report: {error}"),
    }
    let failures: Vec<String> = report
        .results
        .iter()
        .filter(|result| !result.passed)
        .map(|result| {
            format!(
                "[{}] {} ({}): {}",
                result.batch,
                result.test,
                result.account.as_deref().unwrap_or("-"),
                result.detail
            )
        })
        .collect();
    assert!(
        failures.is_empty(),
        "{} results passed, {} failed:\n{}",
        report.passed(),
        report.failed(),
        failures.join("\n")
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "live SkillRack suite; set CODDECK_LIVE_ACCOUNTS_FILE and pass --ignored"]
async fn live_batched_suite() {
    run_live().await;
}

fn print_catalog() {
    for batch in BatchId::READ_ONLY {
        println!("\n{} — {}", batch.key(), batch.title());
        println!(
            "  {:<32} {}",
            plan::LOGIN_TEST.name,
            plan::LOGIN_TEST.summary
        );
        for spec in plan::tests_for(batch) {
            println!("  {:<32} {}", spec.name, spec.summary);
        }
    }
    let mutations = BatchId::Mutations;
    println!("\n{} — {}", mutations.key(), mutations.title());
    println!(
        "  {:<32} {}",
        plan::LOGIN_TEST.name,
        plan::LOGIN_TEST.summary
    );
    for spec in plan::tests_for(mutations) {
        println!("  {:<32} {}", spec.name, spec.summary);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "prints the live suite plan without touching the network"]
async fn live_batch_plan() {
    let total = std::env::var("CODDECK_LIVE_ACCOUNT_COUNT")
        .ok()
        .and_then(|raw| raw.trim().parse::<usize>().ok())
        .unwrap_or(58)
        .min(58);
    println!("{}", plan::plan_text(total));
    print_catalog();
}

#[test]
fn plan_counts_cover_accounts_across_read_only_and_gated_layouts() {
    for total in [1usize, 3, 10, 58] {
        let read_only = plan::plan_lines(total, false);
        assert_eq!(read_only.len(), BatchId::READ_ONLY.len());
        let sum: usize = read_only.iter().map(|line| line.accounts).sum();
        assert_eq!(sum, total);
        let full = plan::plan_lines(total, true);
        assert_eq!(full.len(), BatchId::ALL.len());
        let full_sum: usize = full.iter().map(|line| line.accounts).sum();
        assert_eq!(full_sum, total);
    }
}

#[test]
fn password_and_label_helpers_stay_non_secret() {
    let account = VerifiedAccount {
        reg: "123456789012".to_owned(),
        phone: "+91 98765 43210".to_owned(),
        username: Some("123456789012@vec".to_owned()),
        login_id: None,
    };
    assert_eq!(account.username(), "123456789012@vec");
    assert_eq!(account.password(), "9876543210");
    assert_eq!(account.label(), "123***012");
    let ten_digits = VerifiedAccount {
        reg: "25vec061".to_owned(),
        phone: "98765 43210".to_owned(),
        username: None,
        login_id: Some("25vec061@vec".to_owned()),
    };
    assert_eq!(ten_digits.password(), "9876543210");
    assert_eq!(ten_digits.username(), "25vec061@vec");
}
