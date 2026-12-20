//! Opt-in live suite against real SkillRack accounts.
//!
//! These tests are `#[ignore]`d so the default `cargo test` stays offline and
//! CI never logs in. Run them explicitly:
//!
//! ```sh
//! CODDECK_LIVE_ACCOUNTS_FILE=/path/to/verified.json \
//! CODDECK_LIVE_ACCOUNT_COUNT=3 \
//!   cargo test -p codedeck-site --test live_suite -- --ignored --test-threads=1
//! ```
//!
//! Optional: `CODDECK_LIVE_ACCOUNT_FILTER` keeps accounts whose `reg` contains
//! that text (handy to re-check one account), `CODDECK_LIVE_ACCOUNT_COUNT`
//! takes a number or `all`, and `CODDECK_LIVE_CONCURRENCY` caps how many
//! accounts are in flight at once (default 4).
//!
//! Credentials are read at runtime from an external JSON file and are never
//! printed, logged or committed. Every account request goes through the shared
//! global `RequestQueue` (1 request/second), so "parallel" account tasks
//! overlap network latency but never exceed the polite site rate.
//!
//! Read-only only: login, identity, leaderboard page, solved-tracks page and
//! medals summary. Nothing is submitted or mutated.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use codedeck_site::{
    BoardKind, SiteClient, SolvedKind, fetch_board, fetch_mcq_list, fetch_medals,
    fetch_score_analysis, fetch_solved, identify, is_authenticated, login,
};
use serde::Deserialize;
use tokio::task::JoinSet;

#[derive(Clone, Deserialize)]
struct VerifiedAccount {
    reg: String,
    phone: String,
    #[serde(default)]
    login_id: Option<String>,
}

impl VerifiedAccount {
    /// Login id is the stored one, else the college suffix SkillRack uses.
    fn username(&self) -> String {
        match self.login_id.as_deref() {
            Some(id) if !id.trim().is_empty() => id.trim().to_owned(),
            _ => format!("{}@vec", self.reg.trim()),
        }
    }

    /// Password is the phone number digits, without spaces or the +91 prefix.
    fn password(&self) -> String {
        let digits: String = self.phone.chars().filter(char::is_ascii_digit).collect();
        match digits.strip_prefix("91") {
            Some(rest) if digits.len() > 10 => rest.to_owned(),
            _ => digits,
        }
    }

    /// Non-secret label for messages: enough to find the account, not enough to use it.
    fn label(&self) -> String {
        let reg = self.reg.trim();
        let prefix: String = reg.chars().take(3).collect();
        let suffix: String = reg
            .chars()
            .rev()
            .take(3)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        format!("{prefix}***{suffix}")
    }
}

fn board(key: &str) -> BoardKind {
    BoardKind::parse(key).expect("board")
}

fn accounts_file() -> Option<PathBuf> {
    std::env::var_os("CODDECK_LIVE_ACCOUNTS_FILE").map(PathBuf::from)
}

fn account_count(total: usize) -> usize {
    let Ok(raw) = std::env::var("CODDECK_LIVE_ACCOUNT_COUNT") else {
        return 3.min(total);
    };
    if raw.trim().eq_ignore_ascii_case("all") {
        return total;
    }
    raw.trim()
        .parse::<usize>()
        .map(|count| count.min(total))
        .unwrap_or(3)
}

/// Loads and samples the verified accounts; returns `None` when not configured.
fn load_accounts() -> Option<Vec<VerifiedAccount>> {
    let path = accounts_file()?;
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read accounts file {}: {error}", path.display()));
    let mut accounts: Vec<VerifiedAccount> = serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("accounts file is not the expected JSON: {error}"));
    accounts.retain(|account| !account.reg.trim().is_empty() && !account.password().is_empty());
    if let Ok(filter) = std::env::var("CODDECK_LIVE_ACCOUNT_FILTER") {
        // Comma-separated tokens; each matches the full reg or the masked label.
        let filters: Vec<String> = filter
            .split(',')
            .map(|token| token.trim().to_owned())
            .filter(|token| !token.is_empty())
            .collect();
        accounts.retain(|account| {
            let label = account.label();
            filters
                .iter()
                .any(|token| account.reg.contains(token) || label.contains(token))
        });
    }
    let count = account_count(accounts.len());
    accounts.truncate(count);
    Some(accounts)
}

/// Non-secret description of the current session state for failure messages.
async fn session_detail(client: &SiteClient) -> String {
    match client.get("/faces/ui/profile.xhtml").await {
        Ok(response) => {
            let status = response.status().as_u16();
            let path = response.url().path().to_owned();
            let text = response.text().await.unwrap_or_default();
            format!(
                "home HTTP {status} at {path} (login form: {}, logout: {}, password gate: {})",
                text.contains("name=\"j_password\""),
                text.contains("Logout"),
                text.contains("Your Current Password"),
            )
        }
        Err(error) => format!("home fetch failed: {}", error.message),
    }
}

/// One account: login (never retried on rejection) then read-only probes.
async fn exercise_account(account: VerifiedAccount) -> Result<(), String> {
    let client = SiteClient::new(None).map_err(|error| format!("client: {}", error.message))?;
    login(&client, &account.username(), &account.password())
        .await
        .map_err(|error| format!("login: {}", error.message))?;
    // The site occasionally serves a non-authenticated page right after login;
    // a couple of re-checks distinguish that from a restricted account.
    let mut authenticated = false;
    for attempt in 0..3 {
        if is_authenticated(&client).await {
            authenticated = true;
            break;
        }
        if attempt < 2 {
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    }
    if !authenticated {
        let detail = session_detail(&client).await;
        return Err(format!(
            "login accepted but session is not authenticated: {detail}"
        ));
    }
    let identity = identify(&client)
        .await
        .ok_or_else(|| "identity missing from authenticated page".to_owned())?;
    if !identity.username.eq_ignore_ascii_case(account.reg.trim()) {
        return Err(format!(
            "identity mismatch: page user does not match account {}",
            account.label()
        ));
    }
    fetch_board(&client, board("code"), Some(0), 100)
        .await
        .map_err(|error| format!("leaderboard: {}", error.message))?;
    fetch_solved(&client, SolvedKind::Tracks)
        .await
        .map_err(|error| format!("solved: {}", error.message))?;
    fetch_medals(&client, None, false, None, 50)
        .await
        .map_err(|error| format!("medals: {}", error.message))?;
    fetch_mcq_list(&client)
        .await
        .map_err(|error| format!("mcq stats: {}", error.message))?;
    fetch_score_analysis(&client)
        .await
        .map_err(|error| format!("score stats: {}", error.message))?;
    Ok(())
}

/// Logs in once more with a fresh client when the site bounced an accepted login.
async fn exercise_with_login_retry(account: VerifiedAccount) -> Result<(), String> {
    match exercise_account(account.clone()).await {
        Ok(()) => Ok(()),
        Err(message) if message.contains("session is not authenticated") => {
            tokio::time::sleep(Duration::from_secs(2)).await;
            exercise_account(account)
                .await
                .map_err(|second| format!("{message}; retry: {second}"))
        }
        Err(message) => Err(message),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "live SkillRack suite; set CODDECK_LIVE_ACCOUNTS_FILE and pass --ignored"]
async fn live_account_suite_parallel() {
    let Some(accounts) = load_accounts() else {
        eprintln!("CODDECK_LIVE_ACCOUNTS_FILE not set; skipping live suite");
        return;
    };
    assert!(!accounts.is_empty(), "no usable accounts in the file");
    let concurrency = std::env::var("CODDECK_LIVE_CONCURRENCY")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(4)
        .max(1);
    let permits = Arc::new(tokio::sync::Semaphore::new(concurrency));

    let mut tasks = JoinSet::new();
    for account in accounts {
        let label = account.label();
        let permits = permits.clone();
        tasks.spawn(async move {
            let permit = permits.acquire_owned().await.expect("semaphore");
            let result = exercise_with_login_retry(account).await;
            drop(permit);
            (label, result)
        });
    }

    let mut failures = Vec::new();
    let mut passed = 0usize;
    while let Some(joined) = tasks.join_next().await {
        match joined {
            Ok((label, Ok(()))) => {
                passed += 1;
                eprintln!("account {label}: ok");
            }
            Ok((label, Err(message))) => failures.push(format!("account {label}: {message}")),
            Err(error) => failures.push(format!("account task panicked: {error}")),
        }
    }
    assert!(
        failures.is_empty(),
        "{passed} accounts passed, {} failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
    eprintln!("live suite: all {passed} accounts passed");
}

/// Guards the credential helpers without touching the network or the file.
#[test]
fn password_normalisation_strips_country_code_and_spaces() {
    let account = VerifiedAccount {
        reg: "123456789012".to_owned(),
        phone: "+91 98765 43210".to_owned(),
        login_id: None,
    };
    assert_eq!(account.username(), "123456789012@vec");
    assert_eq!(account.password(), "9876543210");
    assert_eq!(account.label(), "123***012");
    let ten_digits = VerifiedAccount {
        reg: "25vec061".to_owned(),
        phone: "98765 43210".to_owned(),
        login_id: Some("25vec061@vec".to_owned()),
    };
    assert_eq!(ten_digits.password(), "9876543210");
    assert_eq!(ten_digits.username(), "25vec061@vec");
}
