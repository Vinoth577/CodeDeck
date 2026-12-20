//! Refresh configuration, outcomes and the on-disk snapshot types.

use codedeck_http::HttpError;
use url::Url;

pub(super) const MANIFEST_SCHEMA: u32 = 1;
pub(super) const MAX_ARCHIVE_BYTES: usize = 64 * 1024 * 1024;
pub(super) const MAX_UNPACKED_BYTES: u64 = 128 * 1024 * 1024;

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
