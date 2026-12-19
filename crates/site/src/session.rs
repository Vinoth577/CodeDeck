use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;

use crate::client::{
    BASE_URLS, GATE_PASSWORD_PLACEHOLDER, HOME_PATH, LOGIN_PAGE_PATH, LOGIN_PATH, SiteClient,
    has_saved_cookies, saved_base_url,
};
use crate::credentials::{get_password, saved_username};
use crate::{ErrorCode, SiteError, SiteResult};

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
const LOGIN_REJECTED_MARKERS: [&str; 3] = ["not valid", "invalid login", "login failed"];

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
    let response = client.get(HOME_PATH).await.ok()?;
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
pub async fn is_authenticated(client: &SiteClient) -> bool {
    authenticated_home(client).await.is_some()
}

/// Reads name and roll number from the authenticated page header.
pub async fn identify(client: &SiteClient) -> Option<Account> {
    let text = authenticated_home(client).await?;
    parse_account(&text)
}

/// Container FORM login against `/j_security_check`, matching browser flow.
pub async fn login(client: &SiteClient, username: &str, password: &str) -> SiteResult<()> {
    if username.is_empty() || password.is_empty() {
        return Err(SiteError::auth("username and password are required"));
    }
    client.get(LOGIN_PAGE_PATH).await.map_err(|error| {
        SiteError::auth(format!("cannot reach the login page: {}", error.message))
    })?;
    let fields = vec![
        ("j_username".to_owned(), username.to_owned()),
        ("j_password".to_owned(), password.to_owned()),
    ];
    let base = client.base_url();
    let headers = [
        ("Referer", format!("{base}{LOGIN_PAGE_PATH}")),
        ("Origin", base),
    ];
    let response = client
        .post_form_no_redirect(LOGIN_PATH, &fields, &headers)
        .await
        .map_err(|error| SiteError::auth(format!("login request failed: {}", error.message)))?;
    let status = response.status();
    let redirect = status.is_redirection();
    let location = response
        .headers()
        .get("location")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let body = response
        .text()
        .await
        .map_err(|error| SiteError::auth(format!("login response failed: {error}")))?;
    let lower = body.to_lowercase();
    let rejected = LOGIN_REJECTED_MARKERS
        .iter()
        .any(|marker| lower.contains(marker));
    let still_login = body.contains("name=\"j_password\"");
    if rejected || (still_login && !redirect) {
        return Err(SiteError::new(
            ErrorCode::RejectedLogin,
            "the site rejected that login id / password (\"Not Valid\")",
        ));
    }
    if status.as_u16() >= 500 {
        return Err(SiteError::auth(format!(
            "login endpoint returned HTTP {}",
            status.as_u16()
        )));
    }
    if let Some(location) = location.filter(|_| redirect) {
        client.get(&location).await.map_err(|error| {
            SiteError::auth(format!("login redirect failed: {}", error.message))
        })?;
    }
    Ok(())
}

async fn not_authenticated_reason(client: &SiteClient) -> String {
    match client.get(HOME_PATH).await {
        Err(error) => format!(
            "login was accepted but the follow-up request failed: {}",
            error.message
        ),
        Ok(response) => {
            let url = response.url().clone();
            let status = response.status();
            let at_login = response
                .text()
                .await
                .map(|text| text.contains("name=\"j_password\""))
                .unwrap_or(false);
            if at_login {
                format!("login was accepted but {url} still shows the login page")
            } else {
                format!(
                    "login was accepted but {url} is not authenticated (HTTP {})",
                    status.as_u16()
                )
            }
        }
    }
}

/// Logs in on whichever host keeps the session, saving cookies on success.
pub async fn authenticate(username: &str, password: &str) -> SiteResult<Account> {
    let mut failures = Vec::new();
    for base in BASE_URLS {
        let client = SiteClient::new(Some(base))?;
        match login(&client, username, password).await {
            Ok(()) => {}
            Err(error) if error.code == ErrorCode::RejectedLogin => return Err(error),
            Err(error) => {
                failures.push(format!("{base}: {}", error.message));
                continue;
            }
        }
        if let Some(text) = authenticated_home(&client).await {
            let account = parse_account(&text).unwrap_or_else(|| Account {
                username: username.to_owned(),
                name: None,
                display: None,
                login_id: None,
            });
            client.save_cookies()?;
            return Ok(account);
        }
        failures.push(format!(
            "{base}: {}",
            not_authenticated_reason(&client).await
        ));
    }
    Err(SiteError::auth(if failures.is_empty() {
        "login failed".to_owned()
    } else {
        failures.join(" | ")
    }))
}

/// Reuses persisted cookies and falls back to a fresh login when needed.
pub async fn ensure_session(
    client: &mut SiteClient,
    username: Option<&str>,
    password: Option<&str>,
) -> SiteResult<Option<Account>> {
    client.adopt_saved_session()?;
    if let Some(text) = authenticated_home(client).await {
        return Ok(parse_account(&text));
    }
    if let (Some(user), Some(secret)) = (username, password) {
        if !user.is_empty() && !secret.is_empty() {
            let account = authenticate(user, secret).await?;
            client.adopt_saved_session()?;
            return Ok(Some(account));
        }
    }
    Ok(None)
}

/// Resolves an authenticated client from the shared skillrack-cli session store.
pub async fn connect() -> SiteResult<(SiteClient, Account)> {
    let username = saved_username();
    let password = get_password(username.as_deref());
    let mut client = SiteClient::new(Some(&saved_base_url()))?;
    let account = ensure_session(&mut client, username.as_deref(), password.as_deref()).await?;
    match account {
        Some(account) => Ok((client, account)),
        None => Err(SiteError::auth(
            "not logged in or session expired and no stored password -- run 'login'",
        )),
    }
}

/// Status summary for local storage without touching the network.
#[must_use]
pub fn storage_snapshot() -> serde_json::Value {
    let username = saved_username();
    let has_password = get_password(username.as_deref()).is_some();
    serde_json::json!({
        "config_dir": crate::config::config_dir().display().to_string(),
        "config_file": crate::config::config_path().exists(),
        "cookies": has_saved_cookies(),
        "username": username,
        "credential_store": crate::credentials::backend_name(),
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
