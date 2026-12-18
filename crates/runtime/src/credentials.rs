#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::collections::BTreeSet;
use std::fmt::{Debug, Formatter};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::fs::{self, OpenOptions};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::io::Write;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::path::{Path, PathBuf};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);
const CREDENTIAL_SCHEMA_VERSION: u32 = 1;
const MAX_SECRET_BYTES: usize = 512 * 1024;

/// Which secret is stored for an account. Cookie data is an opaque host format.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialPurpose {
    Password,
    SessionCookieJar,
}

/// Non-secret account key for credential and session entries.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct CredentialKey {
    account_id: String,
    purpose: CredentialPurpose,
}

impl CredentialKey {
    pub fn new(
        account_id: impl Into<String>,
        purpose: CredentialPurpose,
    ) -> Result<Self, CredentialError> {
        let account_id = account_id.into();
        if account_id.trim().is_empty()
            || account_id.chars().count() > 256
            || account_id.chars().any(char::is_control)
        {
            return Err(CredentialError::InvalidKey);
        }
        Ok(Self {
            account_id,
            purpose,
        })
    }

    pub fn password(account_id: impl Into<String>) -> Result<Self, CredentialError> {
        Self::new(account_id, CredentialPurpose::Password)
    }

    pub fn session_cookie_jar(account_id: impl Into<String>) -> Result<Self, CredentialError> {
        Self::new(account_id, CredentialPurpose::SessionCookieJar)
    }

    #[must_use]
    pub fn account_id(&self) -> &str {
        &self.account_id
    }

    #[must_use]
    pub const fn purpose(&self) -> CredentialPurpose {
        self.purpose
    }
}

impl Debug for CredentialKey {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CredentialKey")
            .field("account_id", &"[REDACTED]")
            .field("purpose", &self.purpose)
            .finish()
    }
}

/// Secret text that is zeroized on drop and redacted from debug output.
#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CredentialSecret(Zeroizing<String>);

impl CredentialSecret {
    pub fn new(value: impl Into<String>) -> Result<Self, CredentialError> {
        let value = value.into();
        if value.is_empty() || value.len() > MAX_SECRET_BYTES {
            return Err(CredentialError::InvalidSecret);
        }
        Ok(Self(Zeroizing::new(value)))
    }

    #[must_use]
    pub fn expose_secret(&self) -> &str {
        &self.0
    }
}

impl Debug for CredentialSecret {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("CredentialSecret([REDACTED])")
    }
}

/// Credential persistence or validation failure. Variants never contain secret values.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum CredentialError {
    #[error("credential storage failed")]
    Storage,
    #[error("credential file is malformed")]
    Encoding,
    #[error("credential file schema is unsupported")]
    UnsupportedVersion,
    #[error("credential file permissions are not private")]
    InsecurePermissions,
    #[error("credential key is invalid")]
    InvalidKey,
    #[error("credential secret is empty or too large")]
    InvalidSecret,
    #[error("credential store lock is poisoned")]
    LockPoisoned,
}

/// Host-provided secure storage contract. Mobile hosts implement it through
/// Dart `flutter_secure_storage`; the Rust runtime does not access mobile files.
pub trait CredentialStore: Send + Sync {
    fn load(&self, key: &CredentialKey) -> Result<Option<CredentialSecret>, CredentialError>;
    fn store(&self, key: CredentialKey, secret: CredentialSecret) -> Result<(), CredentialError>;
    fn delete(&self, key: &CredentialKey) -> Result<bool, CredentialError>;
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CredentialRecord {
    key: CredentialKey,
    secret: CredentialSecret,
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CredentialDocument {
    schema_version: u32,
    entries: Vec<CredentialRecord>,
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
impl Default for CredentialDocument {
    fn default() -> Self {
        Self {
            schema_version: CREDENTIAL_SCHEMA_VERSION,
            entries: Vec::new(),
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
struct FileStoreInner {
    path: PathBuf,
    lock: Mutex<()>,
}

/// Desktop private-file backend. Put the file under the host's app-private
/// config directory; Unix files are created with owner-only `0600` permissions.
#[derive(Clone)]
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub struct PrivateFileCredentialStore {
    inner: Arc<FileStoreInner>,
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
impl Debug for PrivateFileCredentialStore {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("PrivateFileCredentialStore([REDACTED])")
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
impl PrivateFileCredentialStore {
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, CredentialError> {
        let store = Self {
            inner: Arc::new(FileStoreInner {
                path: path.into(),
                lock: Mutex::new(()),
            }),
        };
        store.with_document(|_| Ok(((), false)))?;
        Ok(store)
    }

    fn with_document<T>(
        &self,
        operation: impl FnOnce(&mut CredentialDocument) -> Result<(T, bool), CredentialError>,
    ) -> Result<T, CredentialError> {
        let _guard = self
            .inner
            .lock
            .lock()
            .map_err(|_| CredentialError::LockPoisoned)?;
        let mut document = read_document(&self.inner.path)?;
        let (result, changed) = operation(&mut document)?;
        validate_document(&document)?;
        if changed {
            let next = Zeroizing::new(
                serde_json::to_vec_pretty(&document).map_err(|_| CredentialError::Encoding)?,
            );
            write_document(&self.inner.path, &next)?;
        }
        Ok(result)
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
impl CredentialStore for PrivateFileCredentialStore {
    fn load(&self, key: &CredentialKey) -> Result<Option<CredentialSecret>, CredentialError> {
        self.with_document(|document| {
            Ok((
                document
                    .entries
                    .iter()
                    .find(|record| &record.key == key)
                    .map(|record| record.secret.clone()),
                false,
            ))
        })
    }

    fn store(&self, key: CredentialKey, secret: CredentialSecret) -> Result<(), CredentialError> {
        self.with_document(|document| {
            if let Some(record) = document.entries.iter_mut().find(|record| record.key == key) {
                let changed = record.secret != secret;
                if !changed {
                    return Ok(((), false));
                }
                record.secret = secret;
            } else {
                document.entries.push(CredentialRecord { key, secret });
            }
            Ok(((), true))
        })
    }

    fn delete(&self, key: &CredentialKey) -> Result<bool, CredentialError> {
        self.with_document(|document| {
            let old_len = document.entries.len();
            document.entries.retain(|record| &record.key != key);
            let removed = document.entries.len() != old_len;
            Ok((removed, removed))
        })
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn read_document(path: &Path) -> Result<CredentialDocument, CredentialError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(CredentialDocument::default());
        }
        Err(_) => return Err(CredentialError::Storage),
    };
    if !metadata.file_type().is_file() {
        return Err(CredentialError::Storage);
    }
    ensure_private_permissions(&metadata)?;
    let bytes = Zeroizing::new(fs::read(path).map_err(|_| CredentialError::Storage)?);
    let document: CredentialDocument =
        serde_json::from_slice(&bytes).map_err(|_| CredentialError::Encoding)?;
    validate_document(&document)?;
    Ok(document)
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn validate_document(document: &CredentialDocument) -> Result<(), CredentialError> {
    if document.schema_version != CREDENTIAL_SCHEMA_VERSION {
        return Err(CredentialError::UnsupportedVersion);
    }
    let mut seen = BTreeSet::new();
    for record in &document.entries {
        CredentialKey::new(record.key.account_id.clone(), record.key.purpose)?;
        if !seen.insert(record.key.clone()) {
            return Err(CredentialError::Encoding);
        }
        if record.secret.0.is_empty() || record.secret.0.len() > MAX_SECRET_BYTES {
            return Err(CredentialError::Encoding);
        }
    }
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn write_document(path: &Path, bytes: &[u8]) -> Result<(), CredentialError> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(|_| CredentialError::Storage)?;
    }
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let file_name = path
        .file_name()
        .ok_or(CredentialError::Storage)?
        .to_string_lossy();
    let temp_path = parent.join(format!(
        ".{file_name}.{}.{}.tmp",
        std::process::id(),
        NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed)
    ));
    let write_result =
        write_private_file(&temp_path, bytes).and_then(|()| fs::rename(&temp_path, path));
    if write_result.is_err() {
        let _ = fs::remove_file(temp_path);
    }
    write_result.map_err(|_| CredentialError::Storage)
}

#[cfg(all(unix, any(target_os = "linux", target_os = "macos")))]
fn ensure_private_permissions(metadata: &std::fs::Metadata) -> Result<(), CredentialError> {
    use std::os::unix::fs::PermissionsExt;
    if metadata.permissions().mode() & 0o077 != 0 {
        return Err(CredentialError::InsecurePermissions);
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn ensure_private_permissions(_: &std::fs::Metadata) -> Result<(), CredentialError> {
    // Windows hosts must place this file in an app-private, current-user config directory.
    Ok(())
}

#[cfg(all(unix, any(target_os = "linux", target_os = "macos")))]
fn write_private_file(path: &Path, bytes: &[u8]) -> Result<(), std::io::Error> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(target_os = "windows")]
fn write_private_file(path: &Path, bytes: &[u8]) -> Result<(), std::io::Error> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(all(
    test,
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
mod tests {
    use super::*;

    fn temp_path() -> PathBuf {
        std::env::temp_dir().join(format!(
            "codedeck-credential-test-{}-{}.json",
            std::process::id(),
            NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed)
        ))
    }

    #[test]
    fn stores_password_and_cookie_snapshot_separately_without_debug_leaks() {
        let path = temp_path();
        let store = PrivateFileCredentialStore::open(&path).expect("open store");
        let password_key =
            CredentialKey::new("user@example", CredentialPurpose::Password).expect("password key");
        let cookie_key = CredentialKey::new("user@example", CredentialPurpose::SessionCookieJar)
            .expect("cookie key");
        let secret = CredentialSecret::new("test-password-value").expect("secret");
        assert!(!format!("{secret:?}").contains("test-password-value"));
        assert!(!format!("{password_key:?}").contains("user@example"));
        store
            .store(password_key.clone(), secret)
            .expect("store password");
        store
            .store(
                cookie_key.clone(),
                CredentialSecret::new("opaque-test-cookie-snapshot").expect("cookie secret"),
            )
            .expect("store cookies");

        let reopened = PrivateFileCredentialStore::open(&path).expect("reopen store");
        assert_eq!(
            reopened
                .load(&password_key)
                .unwrap()
                .unwrap()
                .expose_secret(),
            "test-password-value"
        );
        assert_eq!(
            reopened.load(&cookie_key).unwrap().unwrap().expose_secret(),
            "opaque-test-cookie-snapshot"
        );
        assert!(reopened.delete(&password_key).unwrap());
        assert!(reopened.load(&password_key).unwrap().is_none());
        fs::remove_file(path).expect("cleanup");
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn creates_owner_only_file_and_rejects_broader_existing_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let path = temp_path();
        let store = PrivateFileCredentialStore::open(&path).expect("open store");
        store
            .store(
                CredentialKey::new("account", CredentialPurpose::Password).unwrap(),
                CredentialSecret::new("dummy").unwrap(),
            )
            .expect("store dummy value");
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(
            PrivateFileCredentialStore::open(&path).unwrap_err(),
            CredentialError::InsecurePermissions
        );
        fs::remove_file(path).expect("cleanup");
    }

    #[test]
    fn malformed_or_newer_credential_files_fail_closed() {
        let path = temp_path();
        fs::write(&path, "not json").expect("write malformed document");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        }
        assert_eq!(
            PrivateFileCredentialStore::open(&path).unwrap_err(),
            CredentialError::Encoding
        );
        fs::write(&path, r#"{"schema_version":99,"entries":[]}"#).expect("write newer schema");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        }
        assert_eq!(
            PrivateFileCredentialStore::open(&path).unwrap_err(),
            CredentialError::UnsupportedVersion
        );
        fs::remove_file(path).expect("cleanup");
    }
}
