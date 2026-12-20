use serde_json::{Value, json};

use crate::config::{config_path, credentials_path, read_json_object, write_json_private};

pub const SERVICE: &str = "skillrack-cli";
pub const MODES: [&str; 3] = ["auto", "keyring", "file"];

/// Active credential backend mode from `SKILLRACK_CREDENTIAL_STORE`.
#[must_use]
pub fn credential_store_mode() -> &'static str {
    static MODES_LIST: [&str; 3] = MODES;
    let Ok(raw) = std::env::var("SKILLRACK_CREDENTIAL_STORE") else {
        return "auto";
    };
    let lowered = raw.trim().to_ascii_lowercase();
    MODES_LIST
        .iter()
        .copied()
        .find(|mode| *mode == lowered)
        .unwrap_or("auto")
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
mod desktop_keyring {
    use keyring::{Entry, Error};

    use super::SERVICE;

    pub fn available() -> bool {
        let Ok(entry) = Entry::new(SERVICE, "__codedeck_probe__") else {
            return false;
        };
        matches!(entry.get_password(), Ok(_) | Err(Error::NoEntry))
    }

    pub fn get(user: &str) -> Option<String> {
        Entry::new(SERVICE, user)
            .ok()
            .and_then(|entry| entry.get_password().ok())
            .filter(|password| !password.is_empty())
    }

    pub fn set(user: &str, password: &str) -> bool {
        Entry::new(SERVICE, user)
            .ok()
            .is_some_and(|entry| entry.set_password(password).is_ok())
    }

    pub fn delete(user: &str) -> bool {
        Entry::new(SERVICE, user)
            .ok()
            .is_some_and(|entry| entry.delete_credential().is_ok())
    }

    pub const fn backend_name() -> &'static str {
        if cfg!(target_os = "macos") {
            "Keyring (macOS Keychain)"
        } else if cfg!(target_os = "windows") {
            "Keyring (Windows Credential Locker)"
        } else {
            "Keyring (SecretService)"
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
mod desktop_keyring {
    pub fn available() -> bool {
        false
    }

    pub fn get(_user: &str) -> Option<String> {
        None
    }

    pub fn set(_user: &str, _password: &str) -> bool {
        false
    }

    pub fn delete(_user: &str) -> bool {
        false
    }

    pub const fn backend_name() -> &'static str {
        "unavailable"
    }
}

#[must_use]
pub fn keyring_available() -> bool {
    desktop_keyring::available()
}

/// Human-readable credential backend description.
#[must_use]
pub fn backend_name() -> String {
    let mode = credential_store_mode();
    let file = credentials_path();
    if mode == "file" {
        return format!("file ({})", file.display());
    }
    if keyring_available() {
        return desktop_keyring::backend_name().to_owned();
    }
    if mode == "keyring" {
        return "unavailable (keyring requested)".to_owned();
    }
    format!("file ({})", file.display())
}

fn accounts_map() -> serde_json::Map<String, Value> {
    match read_json_object(&credentials_path()).get("accounts") {
        Some(Value::Object(map)) => map
            .iter()
            .filter(|(key, value)| !key.is_empty() && value.is_string())
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
        _ => serde_json::Map::new(),
    }
}

/// Accounts for a read-modify-write; refuses to proceed on a corrupt file.
fn accounts_map_checked() -> crate::SiteResult<serde_json::Map<String, Value>> {
    let data = crate::config::read_json_object_checked(&credentials_path())?.unwrap_or_default();
    match data.get("accounts") {
        Some(Value::Object(map)) => Ok(map
            .iter()
            .filter(|(key, value)| !key.is_empty() && value.is_string())
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect()),
        Some(_) => Err(crate::SiteError::new(
            crate::ErrorCode::Config,
            "credentials file has a non-object \"accounts\" field".to_owned(),
        )),
        None => Ok(serde_json::Map::new()),
    }
}

fn file_get(user: &str) -> Option<String> {
    accounts_map()
        .get(user)
        .and_then(Value::as_str)
        .map(str::to_owned)
}

/// Cross-process advisory lock beside the credentials file.
fn file_lock() -> crate::SiteResult<codedeck_fs::FileLock> {
    codedeck_fs::lock_file(&credentials_path().with_file_name("credentials.json.lock"))
        .map_err(|error| crate::SiteError::io(format!("cannot lock credentials file: {error}")))
}

fn file_set(user: &str, password: &str) -> crate::SiteResult<()> {
    let _lock = file_lock()?;
    let mut accounts = accounts_map_checked()?;
    accounts.insert(user.to_owned(), Value::String(password.to_owned()));
    write_json_private(
        &credentials_path(),
        &json!({"version": 1, "accounts": Value::Object(accounts)}),
    )
}

fn file_delete(user: &str) -> bool {
    let Ok(_lock) = file_lock() else {
        return false;
    };
    let Ok(mut accounts) = accounts_map_checked() else {
        return false;
    };
    if accounts.remove(user).is_none() {
        return false;
    }
    write_json_private(
        &credentials_path(),
        &json!({"version": 1, "accounts": Value::Object(accounts)}),
    )
    .is_ok()
}

fn key_variants(user: &str) -> Vec<String> {
    let mut variants = vec![user.to_owned()];
    let bare = user.split('@').next().unwrap_or("").trim();
    if !bare.is_empty() && bare != user {
        variants.push(bare.to_owned());
    }
    variants
}

/// Remembers the login id in `config.json`.
pub fn remember_username(username: &str) -> crate::SiteResult<()> {
    let mut data = read_json_object(&config_path());
    data.insert("username".to_owned(), Value::String(username.to_owned()));
    write_json_private(&config_path(), &Value::Object(data))
}

/// Returns the saved login id, if any.
#[must_use]
pub fn saved_username() -> Option<String> {
    read_json_object(&config_path())
        .get("username")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// Removes the saved login id; returns whether one was present.
pub fn forget_username() -> crate::SiteResult<bool> {
    let mut data = read_json_object(&config_path());
    if data.remove("username").is_none() {
        return Ok(false);
    }
    write_json_private(&config_path(), &Value::Object(data))?;
    Ok(true)
}

/// Stores the password and remembers the login id, mirroring `skillrack-cli`.
pub fn store_password(username: &str, password: &str) -> crate::SiteResult<String> {
    let mode = credential_store_mode();
    if (mode == "auto" || mode == "keyring") && keyring_available() {
        if desktop_keyring::set(username, password) {
            remember_username(username)?;
            return Ok(format!("keyring ({})", backend_name()));
        }
        if mode == "keyring" {
            return Err(crate::SiteError::new(
                crate::ErrorCode::Config,
                format!(
                    "OS keyring ({}) failed to store the password",
                    backend_name()
                ),
            ));
        }
    }
    if mode == "keyring" {
        return Err(crate::SiteError::new(
            crate::ErrorCode::Config,
            "no OS keyring backend found (unset SKILLRACK_CREDENTIAL_STORE or set it to 'file')",
        ));
    }
    file_set(username, password)?;
    remember_username(username)?;
    Ok(format!(
        "file ({} , mode 0600)",
        credentials_path().display()
    ))
}

/// Reads the password from env, keyring, or the private file fallback.
#[must_use]
pub fn get_password(username: Option<&str>) -> Option<String> {
    if let Ok(env) = std::env::var("SKILLRACK_PASSWORD")
        && !env.is_empty()
    {
        return Some(env);
    }
    let user = username.map(str::to_owned).or_else(saved_username)?;
    let keys = key_variants(&user);
    let mode = credential_store_mode();
    if (mode == "auto" || mode == "keyring") && keyring_available() {
        for key in &keys {
            if let Some(password) = desktop_keyring::get(key) {
                return Some(password);
            }
        }
    }
    if mode == "auto" || mode == "file" {
        for key in &keys {
            if let Some(password) = file_get(key) {
                return Some(password);
            }
        }
    }
    None
}

/// Deletes stored passwords for the user in both keyring and file backends.
#[must_use]
pub fn forget_password(username: Option<&str>) -> bool {
    let Some(user) = username.map(str::to_owned).or_else(saved_username) else {
        return false;
    };
    let mut removed = false;
    for key in key_variants(&user) {
        removed |= desktop_keyring::delete(&key);
        removed |= file_delete(&key);
    }
    removed
}
