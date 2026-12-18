use std::fs::{self, OpenOptions};
use std::io::{Cursor, Read, Write};
use std::path::{Component, Path, PathBuf};

use codedeck_core::{ContentFile, Corpus};
use codedeck_http::{HttpClient, HttpError};
use flate2::read::GzDecoder;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;
use url::Url;

const MANIFEST_SCHEMA: u32 = 1;
const MAX_ARCHIVE_BYTES: usize = 64 * 1024 * 1024;
const MAX_UNPACKED_BYTES: u64 = 128 * 1024 * 1024;

/// Remote endpoints for a commit-pinned corpus refresh.
#[derive(Clone, Debug)]
pub struct RefreshConfig {
    pub latest_commit_url: Url,
    /// Must contain `{sha}`; the SHA is percent-safe hexadecimal.
    pub manifest_url_template: String,
}

/// Result of checking or refreshing the active corpus.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RefreshOutcome {
    UpToDate { commit_sha: String },
    Installed { commit_sha: String },
}

/// Content refresh or local snapshot failure.
#[derive(Debug, thiserror::Error)]
pub enum RefreshError {
    #[error("content refresh was cancelled")]
    Cancelled,
    #[error("HTTP request failed: {0}")]
    Http(HttpError),
    #[error("remote content response rejected: {0}")]
    Remote(String),
    #[error("local content store failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid corpus snapshot: {0}")]
    Corpus(#[from] codedeck_core::ContentError),
}

impl From<HttpError> for RefreshError {
    fn from(error: HttpError) -> Self {
        if error == HttpError::Cancelled {
            Self::Cancelled
        } else {
            Self::Http(error)
        }
    }
}

/// Local immutable corpus snapshots with a uniquely named active pointer.
#[derive(Clone, Debug)]
pub struct ContentStore {
    root: PathBuf,
}

#[derive(Deserialize)]
struct SnapshotManifest {
    schema_version: u32,
    commit_sha: String,
    archive_url: String,
    archive_sha256: String,
}

#[derive(Deserialize, serde::Serialize)]
struct ActivePointer {
    generation: u64,
    commit_sha: String,
    bundle: String,
}

impl ContentStore {
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Loads the newest valid locally activated snapshot, or the bundled corpus.
    pub fn load(&self) -> Result<Corpus, RefreshError> {
        let mut pointers = self.read_pointers()?;
        pointers.sort_by_key(|pointer| std::cmp::Reverse(pointer.generation));
        for pointer in pointers {
            let bundle_path = self.root.join("snapshots").join(&pointer.bundle);
            let Ok(bundle) = fs::read_to_string(bundle_path) else {
                continue;
            };
            if let Ok(corpus) = Corpus::from_bundle_json(&bundle)
                && corpus.source_commit() == pointer.commit_sha
            {
                return Ok(corpus);
            }
        }
        Corpus::bundled().map_err(RefreshError::from)
    }

    /// Checks the latest commit and installs a verified complete snapshot when changed.
    pub async fn refresh(
        &self,
        client: &HttpClient,
        config: &RefreshConfig,
        cancellation: &CancellationToken,
    ) -> Result<RefreshOutcome, RefreshError> {
        ensure_https_or_loopback(&config.latest_commit_url)?;
        let latest_response = client
            .get(config.latest_commit_url.clone(), cancellation)
            .await?;
        if !latest_response.status().is_success() {
            return Err(RefreshError::Remote(format!(
                "latest commit endpoint returned {}",
                latest_response.status()
            )));
        }
        let latest: serde_json::Value = serde_json::from_slice(latest_response.body())
            .map_err(|error| RefreshError::Remote(format!("invalid commit response: {error}")))?;
        let latest_sha = latest
            .as_array()
            .and_then(|items| items.first())
            .or_else(|| latest.as_object().map(|_| &latest))
            .and_then(|commit| commit.get("sha"))
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| RefreshError::Remote("commit response has no SHA".to_owned()))?
            .to_owned();
        validate_sha(&latest_sha)?;
        if !config.manifest_url_template.contains("{sha}") {
            return Err(RefreshError::Remote(
                "manifest URL template must contain {sha}".to_owned(),
            ));
        }
        if self
            .load()
            .is_ok_and(|corpus| corpus.source_commit() == latest_sha)
        {
            return Ok(RefreshOutcome::UpToDate {
                commit_sha: latest_sha,
            });
        }

        let manifest_url = config.manifest_url_template.replace("{sha}", &latest_sha);
        let manifest_url = Url::parse(&manifest_url)
            .map_err(|error| RefreshError::Remote(format!("invalid manifest URL: {error}")))?;
        ensure_https_or_loopback(&manifest_url)?;
        let manifest_response = client.get(manifest_url, cancellation).await?;
        if !manifest_response.status().is_success() {
            return Err(RefreshError::Remote(format!(
                "snapshot manifest returned {}",
                manifest_response.status()
            )));
        }
        let manifest: SnapshotManifest = serde_json::from_slice(manifest_response.body())
            .map_err(|error| RefreshError::Remote(format!("invalid snapshot manifest: {error}")))?;
        validate_sha(&manifest.commit_sha)?;
        if manifest.schema_version != MANIFEST_SCHEMA || manifest.commit_sha != latest_sha {
            return Err(RefreshError::Remote(
                "snapshot manifest schema or commit pin does not match".to_owned(),
            ));
        }
        validate_sha256(&manifest.archive_sha256)?;
        let archive_url = Url::parse(&manifest.archive_url)
            .map_err(|error| RefreshError::Remote(format!("invalid archive URL: {error}")))?;
        ensure_https_or_loopback(&archive_url)?;
        let archive_response = client.get(archive_url, cancellation).await?;
        if !archive_response.status().is_success() {
            return Err(RefreshError::Remote(format!(
                "snapshot archive returned {}",
                archive_response.status()
            )));
        }
        if archive_response.body().len() > MAX_ARCHIVE_BYTES {
            return Err(RefreshError::Remote(
                "snapshot archive exceeds 64 MiB".to_owned(),
            ));
        }
        let digest = format!("{:x}", Sha256::digest(archive_response.body()));
        if digest != manifest.archive_sha256.to_ascii_lowercase() {
            return Err(RefreshError::Remote(
                "snapshot archive SHA-256 mismatch".to_owned(),
            ));
        }

        let (statements, solutions) = unpack_archive(archive_response.body())?;
        let bundle = serde_json::json!({
            "schema_version": 1,
            "source_commit": latest_sha,
            "statements": statements,
            "solutions": solutions,
        });
        let bundle_json = serde_json::to_string(&bundle)
            .map_err(|error| RefreshError::Remote(format!("cannot encode corpus: {error}")))?;
        Corpus::from_bundle_json(&bundle_json)?;
        self.install(latest_sha.clone(), bundle_json)?;
        Ok(RefreshOutcome::Installed {
            commit_sha: latest_sha,
        })
    }

    fn install(&self, commit_sha: String, bundle: String) -> Result<(), RefreshError> {
        let snapshots = self.root.join("snapshots");
        let pointers = self.root.join("pointers");
        fs::create_dir_all(&snapshots)?;
        fs::create_dir_all(&pointers)?;
        let bundle_name = format!("{commit_sha}.json");
        let bundle_path = snapshots.join(&bundle_name);
        if bundle_path.exists() {
            if fs::read_to_string(&bundle_path)? != bundle {
                return Err(RefreshError::Remote(
                    "snapshot commit already exists with different contents".to_owned(),
                ));
            }
        } else {
            write_new_file(&bundle_path, bundle.as_bytes())?;
        }
        let generation = self
            .read_pointers()?
            .iter()
            .map(|pointer| pointer.generation)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        let pointer = ActivePointer {
            generation,
            commit_sha: commit_sha.clone(),
            bundle: bundle_name,
        };
        let pointer_name = format!("active-{generation:020}-{commit_sha}.json");
        let temp_path = pointers.join(format!(".{pointer_name}.{}.tmp", std::process::id()));
        if temp_path.exists() {
            fs::remove_file(&temp_path)?;
        }
        let pointer_json = serde_json::to_string(&pointer).map_err(|error| {
            RefreshError::Remote(format!("cannot encode active pointer: {error}"))
        })?;
        write_new_file(&temp_path, pointer_json.as_bytes())?;
        fs::rename(temp_path, pointers.join(pointer_name))?;
        Ok(())
    }

    fn read_pointers(&self) -> Result<Vec<ActivePointer>, RefreshError> {
        let directory = self.root.join("pointers");
        let entries = match fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(RefreshError::Io(error)),
        };
        let mut pointers = Vec::new();
        for entry in entries {
            let entry = entry?;
            if !entry.file_name().to_string_lossy().starts_with("active-") {
                continue;
            }
            if let Ok(bytes) = fs::read(entry.path())
                && let Ok(pointer) = serde_json::from_slice::<ActivePointer>(&bytes)
                && Path::new(&pointer.bundle)
                    .components()
                    .all(|part| matches!(part, Component::Normal(_)))
                && pointer.bundle == format!("{}.json", pointer.commit_sha)
                && pointer.generation > 0
                && validate_sha(&pointer.commit_sha).is_ok()
            {
                pointers.push(pointer);
            }
        }
        Ok(pointers)
    }
}

fn validate_sha(sha: &str) -> Result<(), RefreshError> {
    if sha.len() != 40 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(RefreshError::Remote(
            "commit SHA must be 40 hexadecimal characters".to_owned(),
        ));
    }
    Ok(())
}

fn validate_sha256(sha: &str) -> Result<(), RefreshError> {
    if sha.len() != 64 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(RefreshError::Remote(
            "archive SHA-256 must be 64 hexadecimal characters".to_owned(),
        ));
    }
    Ok(())
}

fn ensure_https_or_loopback(url: &Url) -> Result<(), RefreshError> {
    let local = matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "::1"));
    if url.scheme() != "https" && !(url.scheme() == "http" && local) {
        return Err(RefreshError::Remote(
            "content refresh URLs must use HTTPS".to_owned(),
        ));
    }
    Ok(())
}

fn unpack_archive(bytes: &[u8]) -> Result<(Vec<ContentFile>, Vec<ContentFile>), RefreshError> {
    let decoder = GzDecoder::new(Cursor::new(bytes));
    let mut archive = tar::Archive::new(decoder);
    let entries = archive
        .entries()
        .map_err(|error| RefreshError::Remote(format!("invalid gzip tar archive: {error}")))?;
    let mut statements = Vec::new();
    let mut solutions = Vec::new();
    let mut unpacked_bytes = 0_u64;
    for entry in entries {
        let mut entry = entry
            .map_err(|error| RefreshError::Remote(format!("invalid archive entry: {error}")))?;
        if entry.header().entry_type().is_dir() {
            continue;
        }
        if !entry.header().entry_type().is_file() {
            return Err(RefreshError::Remote(
                "archive contains a non-regular file".to_owned(),
            ));
        }
        let path = entry
            .path()
            .map_err(|error| RefreshError::Remote(format!("invalid archive path: {error}")))?;
        let parts: Vec<_> = path.components().collect();
        if parts
            .iter()
            .any(|part| !matches!(part, Component::Normal(_)))
        {
            return Err(RefreshError::Remote(
                "archive path traversal rejected".to_owned(),
            ));
        }
        let Some((index, folder)) = parts.iter().enumerate().find_map(|(index, part)| {
            let name = part.as_os_str();
            if name == "statements" || name == "solutions" {
                Some((index, name.to_string_lossy().to_string()))
            } else {
                None
            }
        }) else {
            continue;
        };
        if index + 1 >= parts.len() {
            return Err(RefreshError::Remote(
                "archive content path is incomplete".to_owned(),
            ));
        }
        let size = entry
            .header()
            .size()
            .map_err(|error| RefreshError::Remote(format!("invalid content file size: {error}")))?;
        if size > MAX_UNPACKED_BYTES {
            return Err(RefreshError::Remote(
                "unpacked content exceeds 128 MiB".to_owned(),
            ));
        }
        unpacked_bytes = unpacked_bytes.saturating_add(size);
        if unpacked_bytes > MAX_UNPACKED_BYTES {
            return Err(RefreshError::Remote(
                "unpacked content exceeds 128 MiB".to_owned(),
            ));
        }
        let relative_path = parts[index + 1..].iter().collect::<PathBuf>();
        let relative_path = relative_path
            .to_str()
            .ok_or_else(|| RefreshError::Remote("archive path is not UTF-8".to_owned()))?
            .replace('\\', "/");
        let relative = format!("{folder}/{relative_path}");
        let mut content = String::new();
        entry
            .read_to_string(&mut content)
            .map_err(|error| RefreshError::Remote(format!("content file is not UTF-8: {error}")))?;
        let file = ContentFile {
            path: relative,
            contents: content,
        };
        if folder == "statements" {
            statements.push(file);
        } else {
            solutions.push(file);
        }
    }
    if statements.is_empty() {
        return Err(RefreshError::Remote(
            "archive has no statements directory".to_owned(),
        ));
    }
    Ok((statements, solutions))
}

fn write_new_file(path: &Path, bytes: &[u8]) -> Result<(), std::io::Error> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::Compression;
    use flate2::write::GzEncoder;
    use tar::Builder;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio_util::sync::CancellationToken;

    fn test_bundle(commit: &str, title: &str) -> String {
        let statement = ContentFile {
            path: "statements/1.md".to_owned(),
            contents: format!(
                "---\nprogram_id: 1\nlevel: 2\ntitle: \"{title}\"\nstatus: \"unsolved-authored\"\n---\nBody."
            ),
        };
        serde_json::json!({
            "schema_version": 1,
            "source_commit": commit,
            "statements": [statement],
            "solutions": [],
        })
        .to_string()
    }

    fn temp_root() -> PathBuf {
        std::env::temp_dir().join(format!(
            "codedeck-content-store-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system clock after epoch")
                .as_nanos()
        ))
    }

    fn test_archive() -> Vec<u8> {
        let mut gzip = GzEncoder::new(Vec::new(), Compression::default());
        {
            let mut archive = Builder::new(&mut gzip);
            let contents = b"---\nprogram_id: 1\nlevel: 2\ntitle: \"Refreshed\"\nstatus: \"unsolved-authored\"\n---\nBody.";
            let mut header = tar::Header::new_gnu();
            header
                .set_path("repository/statements/1.md")
                .expect("archive path");
            header.set_size(contents.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            archive
                .append(&header, &contents[..])
                .expect("append statement");
            archive.finish().expect("finish tar");
        }
        gzip.finish().expect("finish gzip")
    }

    async fn mock_responses(responses: Vec<(String, Vec<u8>)>) -> Url {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind loopback");
        let address = listener.local_addr().expect("listener address");
        let base_url = format!("http://{address}");
        let response_base_url = base_url.clone();
        tokio::spawn(async move {
            for (expected_path, mut body) in responses {
                let (mut stream, _) = listener.accept().await.expect("accept request");
                let mut request = Vec::new();
                let mut buffer = [0; 1024];
                loop {
                    let count = stream.read(&mut buffer).await.expect("read request");
                    request.extend_from_slice(&buffer[..count]);
                    if request.windows(4).any(|window| window == b"\r\n\r\n") {
                        break;
                    }
                }
                let request = String::from_utf8(request).expect("request headers");
                assert!(request.starts_with(&format!("GET {expected_path} ")));
                if let Ok(text) = std::str::from_utf8(&body) {
                    body = text.replace("__BASE__", &response_base_url).into_bytes();
                }
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                stream
                    .write_all(header.as_bytes())
                    .await
                    .expect("write headers");
                stream.write_all(&body).await.expect("write body");
            }
        });
        Url::parse(&base_url).expect("mock base URL")
    }

    #[test]
    fn rejects_non_https_remote_urls_and_accepts_loopback_tests() {
        let remote = Url::parse("http://example.com/archive").expect("url");
        let local = Url::parse("http://127.0.0.1:1234/archive").expect("url");
        assert!(ensure_https_or_loopback(&remote).is_err());
        assert!(ensure_https_or_loopback(&local).is_ok());
    }

    #[test]
    fn validates_commit_and_archive_digests() {
        assert!(validate_sha(&"a".repeat(40)).is_ok());
        assert!(validate_sha("abc").is_err());
        assert!(validate_sha256(&"b".repeat(64)).is_ok());
        assert!(validate_sha256("bad").is_err());
    }

    #[test]
    fn loads_latest_valid_snapshot_and_falls_back_after_corruption() {
        let root = temp_root();
        let store = ContentStore::new(&root);
        let first_sha = "a".repeat(40);
        let second_sha = "b".repeat(40);
        store
            .install(first_sha.clone(), test_bundle(&first_sha, "First"))
            .expect("install first");
        store
            .install(second_sha.clone(), test_bundle(&second_sha, "Second"))
            .expect("install second");
        assert_eq!(store.load().expect("latest").source_commit(), second_sha);
        fs::write(
            root.join("snapshots").join(format!("{second_sha}.json")),
            "invalid",
        )
        .expect("corrupt latest snapshot");
        assert_eq!(store.load().expect("fallback").source_commit(), first_sha);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[tokio::test]
    async fn refresh_verifies_archive_and_activates_a_complete_snapshot() {
        let sha = "b".repeat(40);
        let archive = test_archive();
        let digest = format!("{:x}", Sha256::digest(&archive));
        let base = mock_responses(vec![
            ("/commit".to_owned(), format!(r#"{{"sha":"{sha}"}}"#).into_bytes()),
            (
                format!("/manifest/{sha}"),
                format!(
                    r#"{{"schema_version":1,"commit_sha":"{sha}","archive_url":"__BASE__/archive","archive_sha256":"{digest}"}}"#
                )
                .into_bytes(),
            ),
            ("/archive".to_owned(), archive),
        ])
        .await;
        let store_root = temp_root();
        let store = ContentStore::new(&store_root);
        let client = HttpClient::new().expect("HTTP client");
        let config = RefreshConfig {
            latest_commit_url: base.join("commit").expect("commit URL"),
            manifest_url_template: format!("{base}manifest/{{sha}}"),
        };
        let outcome = store
            .refresh(&client, &config, &CancellationToken::new())
            .await
            .expect("refresh snapshot");
        assert_eq!(
            outcome,
            RefreshOutcome::Installed {
                commit_sha: sha.clone()
            }
        );
        let loaded = store.load().expect("load activated corpus");
        assert_eq!(loaded.source_commit(), sha);
        assert_eq!(loaded.problem_count(), 1);
        assert_eq!(loaded.program_id_count(), 1);
        fs::remove_dir_all(store_root).expect("cleanup");
    }

    #[tokio::test]
    async fn archive_hash_mismatch_keeps_the_previous_snapshot_active() {
        let old_sha = "a".repeat(40);
        let latest_sha = "b".repeat(40);
        let archive = test_archive();
        let base = mock_responses(vec![
            (
                "/commit".to_owned(),
                format!(r#"{{"sha":"{latest_sha}"}}"#).into_bytes(),
            ),
            (
                format!("/manifest/{latest_sha}"),
                format!(
                    r#"{{"schema_version":1,"commit_sha":"{latest_sha}","archive_url":"__BASE__/archive","archive_sha256":"{}"}}"#,
                    "0".repeat(64)
                )
                .into_bytes(),
            ),
            ("/archive".to_owned(), archive),
        ])
        .await;
        let store_root = temp_root();
        let store = ContentStore::new(&store_root);
        store
            .install(old_sha.clone(), test_bundle(&old_sha, "Previous"))
            .expect("install previous snapshot");
        let config = RefreshConfig {
            latest_commit_url: base.join("commit").expect("commit URL"),
            manifest_url_template: format!("{base}manifest/{{sha}}"),
        };
        let result = store
            .refresh(
                &HttpClient::new().expect("HTTP client"),
                &config,
                &CancellationToken::new(),
            )
            .await;
        assert!(
            matches!(result, Err(RefreshError::Remote(reason)) if reason.contains("SHA-256 mismatch"))
        );
        assert_eq!(
            store.load().expect("previous snapshot").source_commit(),
            old_sha
        );
        fs::remove_dir_all(store_root).expect("cleanup");
    }
}
