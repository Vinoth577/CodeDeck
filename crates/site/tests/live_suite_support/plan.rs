//! Planned batches, test definitions, selection and execution counts.

use super::batches;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BatchId {
    AuthProfile,
    ProgrammingBrowse,
    LearnSolved,
    SolverRead,
    Leaderboards,
    Medals,
    Stats,
    Daily,
    Mutations,
}

impl BatchId {
    pub const READ_ONLY: [BatchId; 8] = [
        Self::AuthProfile,
        Self::ProgrammingBrowse,
        Self::LearnSolved,
        Self::SolverRead,
        Self::Leaderboards,
        Self::Medals,
        Self::Stats,
        Self::Daily,
    ];

    pub const ALL: [BatchId; 9] = [
        Self::AuthProfile,
        Self::ProgrammingBrowse,
        Self::LearnSolved,
        Self::SolverRead,
        Self::Leaderboards,
        Self::Medals,
        Self::Stats,
        Self::Daily,
        Self::Mutations,
    ];

    /// Stable index in the full list; read-only batches are 0..8.
    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|item| *item == self)
            .expect("batch is in ALL")
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::AuthProfile => "auth-profile",
            Self::ProgrammingBrowse => "programming",
            Self::LearnSolved => "learn",
            Self::SolverRead => "solver",
            Self::Leaderboards => "leaderboards",
            Self::Medals => "medals",
            Self::Stats => "stats",
            Self::Daily => "daily",
            Self::Mutations => "mutations",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::AuthProfile => "Auth + profile",
            Self::ProgrammingBrowse => "Programming > Levels/browse",
            Self::LearnSolved => "Programming > Level 1 + solved",
            Self::SolverRead => "Solver read-only (editor/solution)",
            Self::Leaderboards => "Leaderboards",
            Self::Medals => "Team Medals",
            Self::Stats => "Stats (MCQ/code/score/time)",
            Self::Daily => "Daily Challenge/Test show",
            Self::Mutations => "Mutations (gated)",
        }
    }

    pub fn is_mutation(self) -> bool {
        self == Self::Mutations
    }

    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|batch| batch.key().eq_ignore_ascii_case(raw.trim()))
    }

    /// Active layout: 8 read-only batches, or 9 when mutations are enabled.
    pub fn base_layout(include_mutations: bool) -> &'static [BatchId] {
        if include_mutations {
            &Self::ALL
        } else {
            &Self::READ_ONLY
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Scope {
    /// Runs once per batch using the first authenticated account.
    Batch,
    /// Runs once for every account assigned to the batch.
    PerAccount,
}

pub struct TestSpec {
    pub name: &'static str,
    pub summary: &'static str,
    pub scope: Scope,
}

pub const LOGIN_TEST: TestSpec = TestSpec {
    name: "login_session_identity",
    summary: "login + is_authenticated + identify matches the account",
    scope: Scope::PerAccount,
};

pub fn tests_for(batch: BatchId) -> &'static [TestSpec] {
    match batch {
        BatchId::AuthProfile => batches::auth_profile::TESTS,
        BatchId::ProgrammingBrowse => batches::programming::TESTS,
        BatchId::LearnSolved => batches::learn_solved::TESTS,
        BatchId::SolverRead => batches::solver_read::TESTS,
        BatchId::Leaderboards => batches::leaderboards::TESTS,
        BatchId::Medals => batches::medals::TESTS,
        BatchId::Stats => batches::stats::TESTS,
        BatchId::Daily => batches::daily::TESTS,
        BatchId::Mutations => batches::mutations::TESTS,
    }
}

pub fn mutations_enabled() -> bool {
    matches!(
        std::env::var("CODDECK_LIVE_MUTATIONS")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str(),
        "1" | "true" | "yes"
    )
}

/// Parses `CODDECK_LIVE_BATCH` (comma-separated keys); unset selects all.
pub fn selected_batches() -> Vec<BatchId> {
    let Ok(raw) = std::env::var("CODDECK_LIVE_BATCH") else {
        return BatchId::ALL.to_vec();
    };
    let mut selected = Vec::new();
    for token in raw
        .split(',')
        .map(str::trim)
        .filter(|token| !token.is_empty())
    {
        if let Some(batch) = BatchId::parse(token)
            && !selected.contains(&batch)
        {
            selected.push(batch);
        }
    }
    selected
}

pub fn account_count_for(index: usize, total_accounts: usize, batch_count: usize) -> usize {
    (index..total_accounts).step_by(batch_count).count()
}

fn executions(tests: &[TestSpec], accounts: usize) -> usize {
    tests
        .iter()
        .map(|test| match test.scope {
            Scope::Batch => 1,
            Scope::PerAccount => accounts,
        })
        .sum()
}

#[derive(Debug)]
pub struct PlanLine {
    pub batch: &'static str,
    pub accounts: usize,
    pub login_executions: usize,
    pub feature_tests: usize,
    pub feature_executions: usize,
}

pub fn plan_lines(total_accounts: usize, include_mutations: bool) -> Vec<PlanLine> {
    let layout = BatchId::base_layout(include_mutations);
    layout
        .iter()
        .map(|batch| {
            let accounts = account_count_for(batch.index(), total_accounts, layout.len());
            let tests = if batch.is_mutation() && !include_mutations {
                &[]
            } else {
                tests_for(*batch)
            };
            PlanLine {
                batch: batch.key(),
                accounts,
                login_executions: accounts,
                feature_tests: tests.len(),
                feature_executions: executions(tests, accounts),
            }
        })
        .collect()
}

fn totals(lines: &[PlanLine]) -> (usize, usize, usize) {
    let logins = lines.iter().map(|line| line.login_executions).sum();
    let defs = lines.iter().map(|line| line.feature_tests + 1).sum();
    let execs = lines
        .iter()
        .map(|line| line.login_executions + line.feature_executions)
        .sum();
    (logins, defs, execs)
}

fn table(out: &mut String, lines: &[PlanLine], label: &str) {
    out.push_str(&format!("\n{label}\n"));
    out.push_str("batch            accts login  defs execs\n");
    for line in lines {
        out.push_str(&format!(
            "{:<16} {:>5} {:>5} {:>5} {:>5}\n",
            line.batch,
            line.accounts,
            line.login_executions,
            line.feature_tests,
            line.feature_executions
        ));
    }
    let (logins, defs, execs) = totals(lines);
    out.push_str(&format!(
        "TOTAL: login executions={logins}, definitions={defs}, executions={execs}\n"
    ));
}

pub fn plan_text(total_accounts: usize) -> String {
    let read_only = plan_lines(total_accounts, false);
    let full = plan_lines(total_accounts, true);
    let mut out = format!(
        "Live suite plan: {} accounts; default = {} read-only batches; \
         CODDECK_LIVE_MUTATIONS=1 adds 1 gated batch\n",
        total_accounts,
        BatchId::READ_ONLY.len()
    );
    table(&mut out, &read_only, "READ-ONLY");
    table(&mut out, &full, "WITH GATED MUTATIONS");
    out
}
