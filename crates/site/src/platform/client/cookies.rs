//! Cookie persistence compatible with `skillrack-cli`'s `cookies.json`.

use reqwest::Url;
use reqwest::cookie::Jar;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{BASE_URL, BASE_URLS};
use crate::platform::config::{cookies_path, read_json_object};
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
    parse_cookies_file(&read_json_object(&cookies_path()))
}

/// Parses `cookies.json`, keeping valid records and warning on malformed ones.
fn parse_cookies_file(data: &serde_json::Map<String, Value>) -> Option<CookiesFile> {
    let cookies = data.get("cookies")?;
    let base_url = data
        .get("base_url")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let items = cookies.as_array()?;
    let mut records = Vec::new();
    for item in items {
        match serde_json::from_value::<CookieRecord>(item.clone()) {
            Ok(record) => records.push(record),
            Err(error) => eprintln!("warning: skipping malformed saved cookie: {error}"),
        }
    }
    Some(CookiesFile {
        base_url,
        cookies: records,
    })
}

pub(super) fn load_cookies_from_file(jar: &Jar, base_url: &Url) -> SiteResult<Vec<CookieRecord>> {
    let Some(file) = file_cookies() else {
        return Ok(Vec::new());
    };
    let mut loaded = Vec::new();
    for record in file.cookies {
        if record.name.is_empty() || record.expires.is_some_and(|expires| expires <= now_unix()) {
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

fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs() as i64)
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
    let mut expires: Option<i64> = None;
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
            "max-age" => {
                if let Ok(seconds) = raw.trim().parse::<i64>() {
                    expires = now_unix().checked_add(seconds);
                }
            }
            _ => {}
        }
    }
    Some(CookieRecord {
        name: name.to_owned(),
        value: value.to_owned(),
        domain,
        path,
        secure,
        expires,
    })
}

/// Clears the cached cookie file; returns whether it existed.
pub fn clear_cookies() -> SiteResult<bool> {
    crate::platform::config::forget_file(&cookies_path())
        .map_err(|error| SiteError::io(format!("cannot remove cookies: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn cookie_file_keeps_valid_records_and_skips_malformed() {
        let data = json!({
            "base_url": "https://www.skillrack.com",
            "cookies": [
                {"name": "JSESSIONID", "value": "abc", "domain": "www.skillrack.com", "path": "/"},
                {"name": "BROKEN"},
                {"value": "no-name", "domain": "www.skillrack.com", "path": "/"},
            ],
        });
        let file = parse_cookies_file(data.as_object().expect("object")).expect("file");
        assert_eq!(file.cookies.len(), 1);
        assert_eq!(file.cookies[0].name, "JSESSIONID");
        assert_eq!(file.base_url.as_deref(), Some("https://www.skillrack.com"));
    }

    #[test]
    fn cookie_file_requires_a_cookies_array() {
        let no_cookies = json!({"base_url": "x"});
        assert!(parse_cookies_file(no_cookies.as_object().expect("object")).is_none());
        let not_array = json!({"cookies": {}});
        assert!(parse_cookies_file(not_array.as_object().expect("object")).is_none());
    }

    #[test]
    fn set_cookie_max_age_becomes_an_expiry() {
        let live = parse_set_cookie("JSESSIONID=abc; Path=/; Max-Age=60", "www.skillrack.com")
            .expect("cookie");
        assert!(live.expires.is_some_and(|expires| expires > now_unix()));
        let expired = parse_set_cookie("JSESSIONID=abc; Path=/; Max-Age=0", "www.skillrack.com")
            .expect("cookie");
        assert!(expired.expires.is_some_and(|expires| expires <= now_unix()));
    }
}
