use std::fs;

use std::path::{Component, Path, PathBuf};

use codedeck_core::Corpus;
use codedeck_http::HttpClient;

use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;
use url::Url;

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
mod archive;
mod models;

use archive::{
    ensure_https_or_loopback, unpack_archive, validate_sha, validate_sha256, write_new_file,
};
use models::{MANIFEST_SCHEMA, MAX_ARCHIVE_BYTES};

pub use models::{RefreshConfig, RefreshError, RefreshOutcome};

#[cfg(test)]
mod tests;
