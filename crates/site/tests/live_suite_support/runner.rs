//! Batch runner: mandatory login phase per batch, then batch-specific tests.

use std::sync::Arc;
use std::time::{Duration, Instant};

use codedeck_site::{SiteClient, identify, is_authenticated, login};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use super::accounts::VerifiedAccount;
use super::batches;
use super::plan::{self, BatchId, LOGIN_TEST};
use super::report::TestResult;

pub struct Session {
    pub label: String,
    pub account: VerifiedAccount,
    pub client: SiteClient,
}

pub async fn record<F>(batch: BatchId, test: &str, account: Option<&str>, future: F) -> TestResult
where
    F: Future<Output = Result<String, String>>,
{
    let started = Instant::now();
    let outcome = future.await;
    let (passed, detail) = match outcome {
        Ok(detail) => (true, detail),
        Err(detail) => (false, detail),
    };
    TestResult {
        batch: batch.key().to_owned(),
        test: test.to_owned(),
        account: account.map(str::to_owned),
        passed,
        duration_ms: started.elapsed().as_millis() as u64,
        detail,
    }
}

async fn login_once(account: &VerifiedAccount) -> Result<Session, (bool, String)> {
    let client =
        SiteClient::new(None).map_err(|error| (false, format!("client: {}", error.message)))?;
    login(&client, &account.username(), &account.password())
        .await
        .map_err(|error| (false, format!("login: {}", error.message)))?;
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
        return Err((
            true,
            "login accepted but session is not authenticated".to_owned(),
        ));
    }
    let identity = identify(&client)
        .await
        .ok_or_else(|| (false, "identity missing from authenticated page".to_owned()))?;
    if !identity.username.eq_ignore_ascii_case(account.reg.trim()) {
        return Err((
            false,
            format!("identity mismatch for account {}", account.label()),
        ));
    }
    Ok(Session {
        label: account.label(),
        account: account.clone(),
        client,
    })
}

async fn login_with_retry(account: &VerifiedAccount) -> Result<Session, String> {
    match login_once(account).await {
        Ok(session) => Ok(session),
        Err((true, first)) => {
            tokio::time::sleep(Duration::from_secs(2)).await;
            login_once(account)
                .await
                .map_err(|(_, second)| format!("{first}; retry: {second}"))
        }
        Err((false, message)) => Err(message),
    }
}

fn concurrency() -> usize {
    std::env::var("CODDECK_LIVE_CONCURRENCY")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(4)
        .max(1)
}

type LoginOutcome = (usize, String, u64, Result<Session, String>);

fn login_result(
    batch: BatchId,
    label: &str,
    duration_ms: u64,
    outcome: &Result<Session, String>,
) -> TestResult {
    let (passed, detail) = match outcome {
        Ok(_) => (true, "authenticated; identity matches account".to_owned()),
        Err(message) => (false, message.clone()),
    };
    TestResult {
        batch: batch.key().to_owned(),
        test: LOGIN_TEST.name.to_owned(),
        account: Some(label.to_owned()),
        passed,
        duration_ms,
        detail,
    }
}

async fn spawn_login(
    tasks: &mut JoinSet<LoginOutcome>,
    account: VerifiedAccount,
    index: usize,
    semaphore: Arc<Semaphore>,
) {
    tasks.spawn(async move {
        let label = account.label();
        let started = Instant::now();
        let permit = semaphore.acquire_owned().await.ok();
        let outcome = login_with_retry(&account).await;
        drop(permit);
        (index, label, started.elapsed().as_millis() as u64, outcome)
    });
}

async fn login_phase(
    accounts: Vec<VerifiedAccount>,
    batch: BatchId,
) -> (Vec<Session>, Vec<(usize, TestResult)>) {
    let semaphore = Arc::new(Semaphore::new(concurrency()));
    let mut tasks = JoinSet::new();
    for (index, account) in accounts.into_iter().enumerate() {
        spawn_login(&mut tasks, account, index, semaphore.clone()).await;
    }
    let mut sessions = Vec::new();
    let mut results = Vec::new();
    while let Some(joined) = tasks.join_next().await {
        match joined {
            Ok((index, label, duration_ms, outcome)) => {
                let result = login_result(batch, &label, duration_ms, &outcome);
                results.push((index, result));
                if let Ok(session) = outcome {
                    sessions.push((index, session));
                }
            }
            Err(error) => results.push((
                usize::MAX,
                TestResult {
                    batch: batch.key().to_owned(),
                    test: LOGIN_TEST.name.to_owned(),
                    account: None,
                    passed: false,
                    duration_ms: 0,
                    detail: format!("login task panicked: {error}"),
                },
            )),
        }
    }
    results.sort_by_key(|(index, _)| *index);
    sessions.sort_by_key(|(index, _)| *index);
    (
        sessions.into_iter().map(|(_, session)| session).collect(),
        results,
    )
}

async fn run_features(batch: BatchId, sessions: &[Session], out: &mut Vec<TestResult>) {
    match batch {
        BatchId::AuthProfile => batches::auth_profile::run(batch, sessions, out).await,
        BatchId::ProgrammingBrowse => batches::programming::run(batch, sessions, out).await,
        BatchId::LearnSolved => batches::learn_solved::run(batch, sessions, out).await,
        BatchId::SolverRead => batches::solver_read::run(batch, sessions, out).await,
        BatchId::Leaderboards => batches::leaderboards::run(batch, sessions, out).await,
        BatchId::Medals => batches::medals::run(batch, sessions, out).await,
        BatchId::Stats => batches::stats::run(batch, sessions, out).await,
        BatchId::Daily => batches::daily::run(batch, sessions, out).await,
        BatchId::Mutations => batches::mutations::run(batch, sessions, out).await,
    }
}

/// Logs in every assigned account, then runs the batch's feature tests.
pub async fn run_batch(batch: BatchId, accounts: Vec<VerifiedAccount>) -> Vec<TestResult> {
    let (sessions, login) = login_phase(accounts, batch).await;
    let mut out: Vec<TestResult> = login.into_iter().map(|(_, result)| result).collect();
    let specs = plan::tests_for(batch);
    if batch.is_mutation() && !plan::mutations_enabled() {
        return out;
    }
    if sessions.is_empty() && !specs.is_empty() {
        for spec in specs {
            out.push(TestResult {
                batch: batch.key().to_owned(),
                test: spec.name.to_owned(),
                account: None,
                passed: false,
                duration_ms: 0,
                detail: "no authenticated session in batch".to_owned(),
            });
        }
        return out;
    }
    run_features(batch, &sessions, &mut out).await;
    out
}
