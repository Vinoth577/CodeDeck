use std::io::BufRead;

use serde_json::{Value, json};

use crate::cli::args::{Options, flag, opt, usage};
use crate::cli::{persist, to_value};
use crate::{
    Account, ErrorCode, SiteError, SiteResult, authenticate, forget_password, forget_username,
    get_password,
};

fn read_password_stdin() -> SiteResult<String> {
    let stdin = std::io::stdin();
    let mut lock = stdin.lock();
    let mut line = String::new();
    let read = lock
        .read_line(&mut line)
        .map_err(|error| SiteError::io(format!("cannot read password from stdin: {error}")))?;
    if read == 0 {
        return Err(usage("no password on stdin"));
    }
    while line.ends_with('\n') || line.ends_with('\r') {
        line.pop();
    }
    Ok(line)
}

fn decorate_rejected(error: SiteError, username: &str) -> SiteError {
    if error.code != ErrorCode::RejectedLogin || username.contains('@') {
        return error;
    }
    let message = format!(
        "{} (this id has no college suffix -- try 123456789012@vec)",
        error.message
    );
    SiteError::new(error.code, message)
}

fn store_login(username: &str, account: &Account, password: &str) -> SiteResult<String> {
    let mut stored_in = crate::store_password(username, password)?;
    if let Some(login_id) = account.login_id.as_deref()
        && login_id != username
    {
        stored_in = crate::store_password(login_id, password)?;
    }
    Ok(stored_in)
}

/// Authenticates once (never retries a rejected password) and stores credentials.
pub async fn login(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &[opt("--user"), flag("--password-stdin")])?;
    let username = opts
        .value("--user")
        .map(str::to_owned)
        .or_else(crate::platform::credentials::saved_username)
        .ok_or_else(|| usage("missing --user and no saved login id"))?;
    let password = if opts.has("--password-stdin") {
        read_password_stdin()?
    } else {
        std::env::var("SKILLRACK_PASSWORD").unwrap_or_default()
    };
    if password.is_empty() {
        return Err(usage(
            "an empty password is not allowed; pass --password-stdin or set SKILLRACK_PASSWORD",
        ));
    }
    let account = authenticate(&username, &password)
        .await
        .map_err(|error| decorate_rejected(error, &username))?;
    let stored_in = store_login(&username, &account, &password)?;
    Ok(json!({
        "logged_in": true,
        "account": to_value(&account)?,
        "stored_in": stored_in,
        "cookies_path": crate::cookies_path().display().to_string(),
        "credential_store": crate::backend_name(),
    }))
}

/// Removes stored password, cached cookies, and remembered login id.
pub async fn logout(raw: &[String]) -> SiteResult<Value> {
    Options::parse(raw, &[])?;
    let removed_password = forget_password(None);
    let removed_cookies = crate::platform::client::clear_cookies()?;
    let removed_username = forget_username()?;
    Ok(json!({
        "password_removed": removed_password,
        "cookies_removed": removed_cookies,
        "username_removed": removed_username,
    }))
}

/// Local storage snapshot without touching the network.
pub async fn status(raw: &[String]) -> SiteResult<Value> {
    Options::parse(raw, &[])?;
    Ok(crate::platform::session::storage_snapshot())
}

/// Shows the authenticated account behind the cached/stored session.
pub async fn whoami(raw: &[String]) -> SiteResult<Value> {
    Options::parse(raw, &[])?;
    let username = crate::platform::credentials::saved_username();
    if username.is_none() && !crate::platform::client::has_saved_cookies() {
        return Err(SiteError::auth("not logged in -- run 'login' first"));
    }
    let (client, account) = crate::platform::session::connect().await?;
    persist(&client);
    let stored = get_password(username.as_deref()).is_some();
    Ok(json!({
        "account": to_value(&account)?,
        "authenticated": true,
        "stored_password": stored,
        "credential_store": crate::backend_name(),
    }))
}

fn profile_password(opts: &Options) -> SiteResult<String> {
    if opts.has("--password-stdin") {
        let password = read_password_stdin()?;
        if password.is_empty() {
            return Err(usage("empty password on stdin"));
        }
        return Ok(password);
    }
    let username = crate::platform::credentials::saved_username();
    get_password(username.as_deref())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            SiteError::auth(
                "no password available to unlock the profile gate -- run 'login' once or pass --password-stdin",
            )
        })
}

/// Unlocks the profile gate once and returns parsed profile + resume.
pub async fn profile(raw: &[String]) -> SiteResult<Value> {
    let Some((sub, rest)) = raw.split_first() else {
        return Err(usage("missing profile subcommand (expected: show)"));
    };
    if sub != "show" {
        return Err(usage(format!(
            "unknown profile subcommand {sub:?} (expected: show)"
        )));
    }
    let opts = Options::parse(rest, &[flag("--raw"), flag("--password-stdin")])?;
    let password = profile_password(&opts)?;
    let (client, _account) = crate::platform::session::connect().await?;
    let result = if opts.has("--raw") {
        let html = crate::profile::unlock_profile(&client, &password).await?;
        let info = crate::profile::parse_profile(&html);
        let resume = crate::profile::fetch_resume(&client, info.profile_url.as_deref()).await?;
        json!({
            "profile": to_value(&info)?,
            "resume": to_value(&resume)?,
            "raw_html": html,
        })
    } else {
        let (info, resume) = crate::profile::load_profile(&client, &password).await?;
        json!({"profile": to_value(&info)?, "resume": to_value(&resume)?})
    };
    persist(&client);
    Ok(result)
}
