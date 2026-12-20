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
        return expand_home(&base.to_string_lossy());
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

/// Reads a JSON object file without hiding corruption.
///
/// `Ok(None)` means the file does not exist; an existing but unreadable,
/// oversized, malformed or non-object file is an error so callers never
/// overwrite data they could not read.
pub fn read_json_object_checked(path: &Path) -> SiteResult<Option<Map<String, Value>>> {
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(SiteError::io(format!(
                "cannot stat {}: {error}",
                path.display()
            )));
        }
    };
    if metadata.len() > MAX_JSON_BYTES {
        return Err(SiteError::new(
            crate::ErrorCode::Config,
            format!("{} is larger than {MAX_JSON_BYTES} bytes", path.display()),
        ));
    }
    let text = fs::read_to_string(path)
        .map_err(|error| SiteError::io(format!("cannot read {}: {error}", path.display())))?;
    let value: Value = serde_json::from_str(&text).map_err(|error| {
        SiteError::new(
            crate::ErrorCode::Config,
            format!("{} is not valid JSON: {error}", path.display()),
        )
    })?;
    match value {
        Value::Object(map) => Ok(Some(map)),
        _ => Err(SiteError::new(
            crate::ErrorCode::Config,
            format!("{} must contain a JSON object", path.display()),
        )),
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
pub fn forget_file(path: &Path) -> std::io::Result<bool> {
    match fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

pub(crate) fn expand_home(path: &str) -> PathBuf {
    if path == "~" {
        return home_dir();
    }
    if let Some(rest) = path.strip_prefix("~/") {
        return home_dir().join(rest);
    }
    PathBuf::from(path)
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "codedeck-config-{}-{name}.json",
            std::process::id()
        ))
    }

    #[test]
    fn checked_read_distinguishes_missing_from_corrupt() {
        let missing = temp_path("missing");
        let _ = fs::remove_file(&missing);
        assert!(
            read_json_object_checked(&missing)
                .expect("missing is not an error")
                .is_none()
        );

        let corrupt = temp_path("corrupt");
        fs::write(&corrupt, b"{not json").expect("write");
        let error = read_json_object_checked(&corrupt).expect_err("corrupt must fail");
        assert_eq!(error.code, crate::ErrorCode::Config);
        let _ = fs::remove_file(&corrupt);

        let foreign = temp_path("foreign");
        fs::write(&foreign, b"[1,2]").expect("write");
        assert!(read_json_object_checked(&foreign).is_err());
        let _ = fs::remove_file(&foreign);

        let valid = temp_path("valid");
        fs::write(&valid, br#"{"accounts": {"a": "b"}}"#).expect("write");
        let map = read_json_object_checked(&valid)
            .expect("valid")
            .expect("present");
        assert_eq!(map["accounts"]["a"], "b");
        let _ = fs::remove_file(&valid);
    }
}
