use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::platform::config::{cache_dir, write_json_private};

pub const TTL_SECONDS: u64 = 15 * 60;
pub const MAX_BYTES: usize = 4_000_000;

fn cache_path(key: &str) -> std::path::PathBuf {
    let digest = Sha256::digest(key.as_bytes());
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    cache_dir().join(format!("{hex}.json"))
}

/// Loads a cached catalogue JSON value when fresh and matching the key.
#[must_use]
pub fn load_catalogue(key: &str) -> Option<Value> {
    let path = cache_path(key);
    let metadata = fs::metadata(&path).ok()?;
    if metadata.len() > MAX_BYTES as u64 {
        return None;
    }
    let text = fs::read_to_string(&path).ok()?;
    let payload: Value = serde_json::from_str(&text).ok()?;
    let saved_at = payload.get("saved_at")?.as_f64()?;
    if payload.get("url")?.as_str()? != key {
        return None;
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_secs_f64();
    let age = now - saved_at;
    if !(0.0..TTL_SECONDS as f64).contains(&age) {
        return None;
    }
    payload.get("data").cloned()
}

/// Saves a complete catalogue snapshot keyed by URL.
pub fn save_catalogue(key: &str, data: &Value) -> crate::SiteResult<()> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| crate::SiteError::io(format!("system clock error: {error}")))?
        .as_secs_f64();
    let payload = json!({"url": key, "saved_at": now, "data": data});
    // Check the pretty encoding that is actually written: `load_catalogue`
    // rejects by file length, so a compact-size check would write entries
    // that can never be read back.
    let encoded = serde_json::to_vec_pretty(&payload)
        .map_err(|error| crate::SiteError::io(format!("cannot encode cache: {error}")))?;
    if encoded.len() > MAX_BYTES {
        return Ok(());
    }
    write_json_private(&cache_path(key), &payload)
}
