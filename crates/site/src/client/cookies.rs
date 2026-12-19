//! Cookie persistence compatible with `skillrack-cli`'s `cookies.json`.

use reqwest::Url;
use reqwest::cookie::Jar;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{BASE_URL, BASE_URLS};
use crate::config::{cookies_path, read_json_object};
use crate::{SiteError, SiteResult};

/// Persisted cookie entry matching `skillrack-cli`'s `cookies.json` shape.
#[derive(Clone, Deserialize, Serialize)]
pub struct CookieRecord {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    #[serde(default)]
    pub secure: bool,
    #[serde(default)]
    pub expires: Option<i64>,
}

/// Cookie file document.
#[derive(Default, Deserialize, Serialize)]
struct CookiesFile {
    #[serde(default)]
    base_url: Option<String>,
    #[serde(default)]
    cookies: Vec<CookieRecord>,
}

/// Base URL from `cookies.json` when valid, else the default www host.
#[must_use]
pub fn saved_base_url() -> String {
    let value = read_json_object(&cookies_path()).get("base_url").cloned();
    match value.as_ref().and_then(Value::as_str) {
        Some(text) if BASE_URLS.contains(&text) => text.to_owned(),
        _ => BASE_URL.to_owned(),
    }
}

/// Whether `cookies.json` contains at least one cookie entry.
#[must_use]
pub fn has_saved_cookies() -> bool {
    file_cookies()
        .map(|file| !file.cookies.is_empty())
        .unwrap_or(false)
}

fn file_cookies() -> Option<CookiesFile> {
    let data = read_json_object(&cookies_path());
    let cookies = data.get("cookies")?;
    let base_url = data
        .get("base_url")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let cookies: Vec<CookieRecord> = serde_json::from_value(cookies.clone()).ok()?;
    Some(CookiesFile { base_url, cookies })
}

pub(super) fn load_cookies_from_file(jar: &Jar, base_url: &Url) -> SiteResult<Vec<CookieRecord>> {
    let Some(file) = file_cookies() else {
        return Ok(Vec::new());
    };
    let mut loaded = Vec::new();
    for record in file.cookies {
        if record.name.is_empty() {
            continue;
        }
        let mut cookie = format!("{}={}", record.name, record.value);
        if !record.domain.is_empty() {
            cookie.push_str(&format!("; Domain={}", record.domain));
        }
        cookie.push_str(&format!("; Path={}", default_path(&record.path)));
        if record.secure {
            cookie.push_str("; Secure");
        }
        jar.add_cookie_str(&cookie, base_url);
        loaded.push(record);
    }
    Ok(loaded)
}

fn default_path(path: &str) -> &str {
    if path.is_empty() { "/" } else { path }
}

pub(super) fn upsert_cookie(records: &mut Vec<CookieRecord>, record: CookieRecord) {
    if let Some(existing) = records.iter_mut().find(|item| {
        item.name == record.name && item.domain == record.domain && item.path == record.path
    }) {
        *existing = record;
    } else {
        records.push(record);
    }
}

pub(super) fn parse_set_cookie(header: &str, default_host: &str) -> Option<CookieRecord> {
    let mut parts = header.split(';');
    let pair = parts.next()?.trim();
    let (name, value) = pair.split_once('=')?;
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    let mut domain = default_host.to_owned();
    let mut path = "/".to_owned();
    let mut secure = false;
    for part in parts {
        let part = part.trim();
        if part.eq_ignore_ascii_case("secure") {
            secure = true;
            continue;
        }
        let Some((key, raw)) = part.split_once('=') else {
            continue;
        };
        match key.trim().to_ascii_lowercase().as_str() {
            "domain" => {
                let cleaned = raw.trim().trim_start_matches('.').to_owned();
                if !cleaned.is_empty() {
                    domain = cleaned;
                }
            }
            "path" if !raw.trim().is_empty() => path = raw.trim().to_owned(),
            _ => {}
        }
    }
    Some(CookieRecord {
        name: name.to_owned(),
        value: value.to_owned(),
        domain,
        path,
        secure,
        expires: None,
    })
}

/// Clears the cached cookie file; returns whether it existed.
pub fn clear_cookies() -> SiteResult<bool> {
    crate::config::forget_file(&cookies_path())
        .map_err(|error| SiteError::io(format!("cannot remove cookies: {error}")))
}
