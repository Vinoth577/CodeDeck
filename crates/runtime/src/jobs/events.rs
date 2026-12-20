//! Typed job, run, crawl and sync events.

use codedeck_core::{CorpusId, SiteStatus};

/// Stable process-local identifier for a running or recently completed job.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct JobId(pub(super) u64);

impl JobId {
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Product operation represented by a job.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JobKind {
    Run,
    Crawl,
    Sync,
}

/// Non-sensitive error categories suitable for job state and UI display.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JobFailure {
    AuthenticationRequired,
    Network,
    InvalidData,
    Storage,
    Internal,
}

/// Current in-memory job state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JobStatus {
    Queued,
    Running,
    Completed,
    Failed(JobFailure),
    Cancelled,
}

/// Run progress/output event. Full execution semantics are owned by M7.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RunEvent {
    Phase { name: RunPhase },
    CaseResult { index: u32, passed: bool },
    Stdout(String),
    Stderr(String),
    Done { verdict: String },
}

/// Stable high-level run phases exposed by the Product API.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RunPhase {
    Preparing,
    LoadingEditor,
    Submitting,
    Polling,
}

/// Catalogue crawl progress and locally applied site-state updates.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CrawlEvent {
    PageProgress {
        page: u32,
        pages: Option<u32>,
    },
    StatusUpdated {
        problem_id: CorpusId,
        status: SiteStatus,
    },
    Finished {
        updated: u32,
    },
}

/// Bundled corpus synchronization progress.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SyncEvent {
    DownloadProgress {
        received_bytes: u64,
        total_bytes: Option<u64>,
    },
    Installed {
        commit_sha: String,
    },
    Unchanged {
        commit_sha: String,
    },
}

/// Typed payloads emitted through the common jobs event channel.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JobEventKind {
    Queued,
    Started,
    Progress { completed: u64, total: Option<u64> },
    Run(RunEvent),
    Crawl(CrawlEvent),
    Sync(SyncEvent),
    Completed,
    Failed(JobFailure),
    Cancelled,
}

/// Ordered event envelope. Sequence numbers are monotonic within each job.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JobEvent {
    pub job_id: JobId,
    pub sequence: u64,
    pub kind: JobEventKind,
}

/// Current job state for the jobs rail/API.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct JobSnapshot {
    pub id: JobId,
    pub kind: JobKind,
    pub status: JobStatus,
}

/// Job registration, lookup, event subscription, and cancellation failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum JobError {
    #[error("a Tokio runtime is required to start a job")]
    NoRuntime,
    #[error("job ID space is exhausted")]
    IdExhausted,
    #[error("job registry lock is poisoned")]
    RegistryPoisoned,
    #[error("only completed jobs can be forgotten")]
    JobStillActive,
}
