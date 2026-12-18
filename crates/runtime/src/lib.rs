//! Tokio runtime glue, cancellation tokens, jobs and the path provider trait.

#![forbid(unsafe_code)]

mod api;
mod content_store;
mod credentials;
mod jobs;
mod state_store;

pub use api::{ApiError, ApiErrorCode, ProductApi, solve_captcha_at_path};
pub use content_store::{ContentStore, RefreshConfig, RefreshError, RefreshOutcome};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub use credentials::PrivateFileCredentialStore;
pub use credentials::{
    CredentialError, CredentialKey, CredentialPurpose, CredentialSecret, CredentialStore,
};
pub use jobs::{
    CrawlEvent, JobContext, JobError, JobEvent, JobEventKind, JobFailure, JobId, JobKind,
    JobRegistry, JobSnapshot, JobStatus, RunEvent, RunPhase, SyncEvent,
};
pub use state_store::JsonStateStore;
