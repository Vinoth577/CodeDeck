use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::{SiteError, SiteResult};

pub const APP_DIR_NAME: &str = "skillrack";
const MAX_JSON_BYTES: u64 = 8 * 1024 * 1024;

/// Platform-specific SkillRack config root, honoring `SKILLRACK_CONFIG_DIR`.
#[must_use]
pub fn config_dir() -> PathBuf {
    if let Some(base) = std::env::var_os("SKILLRACK_CONFIG_DIR") {
        return expand_home(PathBuf::from(base));
    }
    let root = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir().join("AppData").join("Roaming"))
    } else if cfg!(target_os = "macos") {
        home_dir().join("Library").join("Application Support")
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir().join(".config"))
    };
    root.join(APP_DIR_NAME)
}

/// Path of the saved login id file.
#[must_use]
pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

/// Path of the persisted cookie jar.
#[must_use]
pub fn cookies_path() -> PathBuf {
    config_dir().join("cookies.json")
}

/// Path of the private 0600 credential fallback file.
#[must_use]
pub fn credentials_path() -> PathBuf {
    config_dir().join("credentials.json")
}

/// Path of the catalogue crawl cache directory.
#[must_use]
pub fn cache_dir() -> PathBuf {
    config_dir().join("cache")
}

/// Reads a JSON object file; missing, malformed, or non-object files become `{}`.
#[must_use]
pub fn read_json_object(path: &Path) -> Map<String, Value> {
    let Ok(metadata) = fs::metadata(path) else {
        return Map::new();
    };
    if metadata.len() > MAX_JSON_BYTES {
        return Map::new();
    }
    let Ok(text) = fs::read_to_string(path) else {
        return Map::new();
    };
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(map)) => map,
        _ => Map::new(),
    }
}

/// Atomically writes a JSON value with owner-only permissions on Unix.
pub fn write_json_private(path: &Path, value: &Value) -> SiteResult<()> {
    let text = serde_json::to_vec_pretty(value)
        .map_err(|error| SiteError::io(format!("cannot encode JSON: {error}")))?;
    codedeck_fs::write_private_atomic(path, &text)
        .map_err(|error| SiteError::io(format!("cannot write {}: {error}", path.display())))
}

/// Removes a file if present; returns whether it existed.
pub fn forget_file(path: &Path) -> bool {
    match fs::remove_file(path) {
        Ok(()) => true,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(_) => false,
    }
}

fn expand_home(path: PathBuf) -> PathBuf {
    let Some(text) = path.to_str() else {
        return path;
    };
    if text == "~" {
        return home_dir();
    }
    if let Some(rest) = text.strip_prefix("~/") {
        return home_dir().join(rest);
    }
    path
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}
