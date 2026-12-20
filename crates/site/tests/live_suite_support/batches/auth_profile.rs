//! Auth-profile batch: profile unlock/parse + resume fetch per account.

use crate::live_suite_support::plan::{BatchId, Scope, TestSpec};
use crate::live_suite_support::report::TestResult;
use crate::live_suite_support::runner::{Session, record};

pub const TESTS: &[TestSpec] = &[TestSpec {
    name: "profile_load_and_resume",
    summary: "unlock profile gate, parse profile fields, fetch resume",
    scope: Scope::PerAccount,
}];

pub async fn run(batch: BatchId, sessions: &[Session], out: &mut Vec<TestResult>) {
    let spec = &TESTS[0];
    for session in sessions {
        let password = session.account.password();
        let result = record(batch, spec.name, Some(&session.label), async {
            let (profile, resume) = codedeck_site::load_profile(&session.client, &password)
                .await
                .map_err(super::site_err)?;
            let identity = profile.login_id.is_some()
                || profile.registration.is_some()
                || profile.user_id.is_some()
                || profile.name.is_some();
            if !identity {
                return Err("profile parsed without any identity field".to_owned());
            }
            let resume_note = match &resume {
                Some(info) => format!(
                    "resume stats={} certs={}",
                    info.stats.len(),
                    info.certificates.len()
                ),
                None => "resume=none".to_owned(),
            };
            Ok(format!(
                "profile parsed; plans={}; {resume_note}",
                profile.plans.len()
            ))
        })
        .await;
        out.push(result);
    }
}
