//! Archive validation and unpacking for corpus snapshots.

use std::fs::OpenOptions;
use std::io::{Cursor, Read, Write};
use std::path::{Component, Path, PathBuf};

use codedeck_core::ContentFile;
use flate2::read::GzDecoder;
use url::Url;

use super::models::{MAX_UNPACKED_BYTES, RefreshError};

pub(super) fn validate_sha(sha: &str) -> Result<(), RefreshError> {
    if sha.len() != 40 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(RefreshError::Remote(
            "commit SHA must be 40 hexadecimal characters".to_owned(),
        ));
    }
    Ok(())
}

pub(super) fn validate_sha256(sha: &str) -> Result<(), RefreshError> {
    if sha.len() != 64 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(RefreshError::Remote(
            "archive SHA-256 must be 64 hexadecimal characters".to_owned(),
        ));
    }
    Ok(())
}

pub(super) fn ensure_https_or_loopback(url: &Url) -> Result<(), RefreshError> {
    let local = matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "::1"));
    if url.scheme() != "https" && !(url.scheme() == "http" && local) {
        return Err(RefreshError::Remote(
            "content refresh URLs must use HTTPS".to_owned(),
        ));
    }
    Ok(())
}

pub(super) fn unpack_archive(
    bytes: &[u8],
) -> Result<(Vec<ContentFile>, Vec<ContentFile>), RefreshError> {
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

pub(super) fn write_new_file(path: &Path, bytes: &[u8]) -> Result<(), std::io::Error> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}
