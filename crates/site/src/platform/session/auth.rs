//! Login and session resolution.

use crate::ids::paths;
use crate::platform::client::{BASE_URLS, SiteClient};
use crate::{ErrorCode, SiteError, SiteResult};

use super::{Account, authenticated_home, parse_account};
use crate::platform::credentials::{get_password, saved_username};

const LOGIN_REJECTED_MARKERS: [&str; 3] = ["not valid", "invalid login", "login failed"];
pub async fn login(client: &SiteClient, username: &str, password: &str) -> SiteResult<()> {
    if username.is_empty() || password.is_empty() {
        return Err(SiteError::auth("username and password are required"));
    }
    client.get(paths::LOGIN_PAGE).await.map_err(|error| {
        SiteError::auth(format!("cannot reach the login page: {}", error.message))
    })?;
    let fields = vec![
        ("j_username".to_owned(), username.to_owned()),
        ("j_password".to_owned(), password.to_owned()),
    ];
    let base = client.base_url();
    let headers = [
        ("Referer", format!("{base}{}", paths::LOGIN_PAGE)),
        ("Origin", base),
    ];
    let response = client
        .post_form_no_redirect(paths::LOGIN, &fields, &headers)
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
    match client.get(paths::HOME).await {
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
    if let (Some(user), Some(secret)) = (username, password)
        && !user.is_empty()
        && !secret.is_empty()
    {
        let account = authenticate(user, secret).await?;
        client.adopt_saved_session()?;
        return Ok(Some(account));
    }
    Ok(None)
}

/// Resolves an authenticated client from the shared skillrack-cli session store.
pub async fn connect() -> SiteResult<(SiteClient, Account)> {
    let username = saved_username();
    let password = get_password(username.as_deref());
    let mut client = SiteClient::from_saved()?;
    let account = ensure_session(&mut client, username.as_deref(), password.as_deref()).await?;
    match account {
        Some(account) => Ok((client, account)),
        None => Err(SiteError::auth(
            "not logged in or session expired and no stored password -- run 'login'",
        )),
    }
}
