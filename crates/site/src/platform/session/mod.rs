use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;

use crate::ids::paths;
use crate::platform::client::{GATE_PASSWORD_PLACEHOLDER, SiteClient, has_saved_cookies};
use crate::platform::credentials::{get_password, saved_username};

static IDENTITY_RE: LazyLock<Regex> = LazyLock::new(|| {
    // Tolerates an optional "(DD.MM.YYYY)" after the name, case differences and
    // alphanumeric rolls, so header variants like
    // "NAME (01.02.2005)-113224041144@vec" still yield name/roll/college.
    Regex::new(r"(?i)([A-Z][A-Z0-9 .&'-]{1,60}?)(?:\s*\([0-9.]+\))?-([0-9A-Z]{6,})@([A-Z]{2,})")
        .expect("static identity regex is valid")
});

pub(crate) fn identity_regex() -> &'static Regex {
    &IDENTITY_RE
}

/// Account identity parsed from the authenticated page header.
#[derive(Clone, Debug, Serialize)]
pub struct Account {
    pub username: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub login_id: Option<String>,
}

async fn authenticated_home(client: &SiteClient) -> Option<String> {
    let response = client.get(paths::HOME).await.ok()?;
    if response.status() != reqwest::StatusCode::OK {
        return None;
    }
    let text = response.text().await.ok()?;
    (text.contains("Logout") && !text.contains(GATE_PASSWORD_PLACEHOLDER)).then_some(text)
}

fn parse_account(text: &str) -> Option<Account> {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let matched = IDENTITY_RE.captures(&collapsed)?;
    let name = matched.get(1)?.as_str().trim().to_owned();
    let roll = matched.get(2)?.as_str().to_owned();
    let college = matched.get(3)?.as_str().to_owned();
    Some(Account {
        username: roll.clone(),
        name: Some(name.clone()),
        display: Some(format!("{name}-{roll}")),
        login_id: Some(format!("{roll}@{college}")),
    })
}

/// Whether the client currently holds an authenticated SkillRack session.
mod auth;

pub use auth::{authenticate, connect, ensure_session, login};

pub async fn is_authenticated(client: &SiteClient) -> bool {
    authenticated_home(client).await.is_some()
}

/// Reads name and roll number from the authenticated page header.
pub async fn identify(client: &SiteClient) -> Option<Account> {
    let text = authenticated_home(client).await?;
    parse_account(&text)
}

/// Container FORM login against `/j_security_check`, matching browser flow.
pub fn storage_snapshot() -> serde_json::Value {
    let username = saved_username();
    let has_password = get_password(username.as_deref()).is_some();
    serde_json::json!({
        "config_dir": crate::platform::config::config_dir().display().to_string(),
        "config_file": crate::platform::config::config_path().exists(),
        "cookies": has_saved_cookies(),
        "username": username,
        "credential_store": crate::platform::credentials::backend_name(),
        "password_stored": has_password,
    })
}

#[cfg(test)]
mod identity_tests {
    use super::parse_account;

    #[test]
    fn parses_classic_header_identity() {
        let account = parse_account("TEST USER-123456@vec").expect("identity");
        assert_eq!(account.username, "123456");
        assert_eq!(account.name.as_deref(), Some("TEST USER"));
        assert_eq!(account.login_id.as_deref(), Some("123456@vec"));
    }

    #[test]
    fn parses_identity_with_date_and_vec_roll() {
        let account =
            parse_account("SOME STUDENT NAME (01.02.2005)-25VEC061@VEC").expect("identity");
        assert_eq!(account.username, "25VEC061");
        assert_eq!(account.name.as_deref(), Some("SOME STUDENT NAME"));
        assert_eq!(account.login_id.as_deref(), Some("25VEC061@VEC"));
    }
}
