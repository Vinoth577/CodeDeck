use std::collections::BTreeMap;
use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use codedeck_core::{CorpusId, SiteStatus};
use tokio::runtime::Handle;
use tokio::sync::broadcast;
use tokio_util::sync::CancellationToken;

/// Stable process-local identifier for a running or recently completed job.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct JobId(u64);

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

struct JobEntry {
    kind: JobKind,
    status: JobStatus,
    cancellation: CancellationToken,
}

struct RegistryInner {
    next_id: AtomicU64,
    next_sequence: Mutex<BTreeMap<JobId, u64>>,
    jobs: Mutex<BTreeMap<JobId, JobEntry>>,
    events: broadcast::Sender<JobEvent>,
}

/// Finished jobs kept for status reads before the oldest are pruned.
const MAX_TERMINAL_JOBS: usize = 32;

fn is_terminal(status: &JobStatus) -> bool {
    matches!(
        status,
        JobStatus::Completed | JobStatus::Failed(_) | JobStatus::Cancelled
    )
}

fn prune_terminal(jobs: &mut BTreeMap<JobId, JobEntry>, sequences: &mut BTreeMap<JobId, u64>) {
    let terminal: Vec<JobId> = jobs
        .iter()
        .filter(|(_, entry)| is_terminal(&entry.status))
        .map(|(id, _)| *id)
        .collect();
    if terminal.len() <= MAX_TERMINAL_JOBS {
        return;
    }
    for id in &terminal[..terminal.len() - MAX_TERMINAL_JOBS] {
        jobs.remove(id);
        sequences.remove(id);
    }
}

/// Cloneable in-process job registry. It does not claim OS background execution.
#[derive(Clone)]
pub struct JobRegistry {
    inner: Arc<RegistryInner>,
}

const CANCELLATION_GRACE: Duration = Duration::from_millis(250);

/// Context passed to a task for cooperative cancellation and typed event output.
#[derive(Clone)]
pub struct JobContext {
    id: JobId,
    cancellation: CancellationToken,
    registry: JobRegistry,
}

impl JobContext {
    #[must_use]
    pub const fn id(&self) -> JobId {
        self.id
    }

    #[must_use]
    pub fn cancellation_token(&self) -> CancellationToken {
        self.cancellation.clone()
    }

    /// Emits an event when a subscriber is listening; status remains queryable otherwise.
    pub fn emit(&self, kind: JobEventKind) -> bool {
        self.registry.emit(self.id, kind)
    }
}

impl Default for JobRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl JobRegistry {
    const EVENT_CAPACITY: usize = 256;

    #[must_use]
    pub fn new() -> Self {
        let (events, _) = broadcast::channel(Self::EVENT_CAPACITY);
        Self {
            inner: Arc::new(RegistryInner {
                next_id: AtomicU64::new(1),
                next_sequence: Mutex::new(BTreeMap::new()),
                jobs: Mutex::new(BTreeMap::new()),
                events,
            }),
        }
    }

    /// Starts an in-process task. Dropping its future on cancellation is cooperative at this boundary.
    pub fn spawn<F, Fut>(&self, kind: JobKind, task: F) -> Result<JobId, JobError>
    where
        F: FnOnce(JobContext) -> Fut + Send + 'static,
        Fut: Future<Output = Result<(), JobFailure>> + Send + 'static,
    {
        let runtime = Handle::try_current().map_err(|_| JobError::NoRuntime)?;
        let current = loop {
            let current = self.inner.next_id.load(Ordering::Relaxed);
            let next = current.checked_add(1).ok_or(JobError::IdExhausted)?;
            if self
                .inner
                .next_id
                .compare_exchange_weak(current, next, Ordering::Relaxed, Ordering::Relaxed)
                .is_ok()
            {
                break current;
            }
        };
        let id = JobId(current);
        let cancellation = CancellationToken::new();
        {
            let mut jobs = self
                .inner
                .jobs
                .lock()
                .map_err(|_| JobError::RegistryPoisoned)?;
            jobs.insert(
                id,
                JobEntry {
                    kind,
                    status: JobStatus::Queued,
                    cancellation: cancellation.clone(),
                },
            );
            // A long-lived session must not accumulate finished jobs forever.
            if let Ok(mut sequences) = self.inner.next_sequence.lock() {
                prune_terminal(&mut jobs, &mut sequences);
            }
        }
        self.emit(id, JobEventKind::Queued);
        let context = JobContext {
            id,
            cancellation: cancellation.clone(),
            registry: self.clone(),
        };
        let registry = self.clone();
        runtime.spawn(async move {
            if cancellation.is_cancelled() {
                registry.finish(id, JobStatus::Cancelled);
                return;
            }
            registry.mark_running(id);
            registry.emit(id, JobEventKind::Started);
            let mut operation = tokio::spawn(async move { task(context).await });
            let result = tokio::select! {
                () = cancellation.cancelled() => {
                    tokio::select! {
                        result = &mut operation => Some(result),
                        () = tokio::time::sleep(CANCELLATION_GRACE) => {
                            operation.abort();
                            let _ = operation.await;
                            None
                        },
                    }
                },
                result = &mut operation => Some(result),
            };
            let status = if cancellation.is_cancelled() {
                JobStatus::Cancelled
            } else {
                match result {
                    Some(Ok(Ok(()))) => JobStatus::Completed,
                    Some(Ok(Err(failure))) => JobStatus::Failed(failure),
                    Some(Err(error)) if error.is_cancelled() => JobStatus::Cancelled,
                    Some(Err(_)) => JobStatus::Failed(JobFailure::Internal),
                    None => JobStatus::Cancelled,
                }
            };
            registry.finish(id, status);
        });
        Ok(id)
    }

    /// Receives future job events. Call `list` to obtain the current status snapshot.
    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<JobEvent> {
        self.inner.events.subscribe()
    }

    pub fn list(&self) -> Result<Vec<JobSnapshot>, JobError> {
        let jobs = self
            .inner
            .jobs
            .lock()
            .map_err(|_| JobError::RegistryPoisoned)?;
        Ok(jobs
            .iter()
            .map(|(id, entry)| JobSnapshot {
                id: *id,
                kind: entry.kind,
                status: entry.status,
            })
            .collect())
    }

    pub fn status(&self, id: JobId) -> Result<Option<JobSnapshot>, JobError> {
        let jobs = self
            .inner
            .jobs
            .lock()
            .map_err(|_| JobError::RegistryPoisoned)?;
        Ok(jobs.get(&id).map(|entry| JobSnapshot {
            id,
            kind: entry.kind,
            status: entry.status,
        }))
    }

    /// Requests cancellation. The task first receives its token, then gets a bounded cleanup window.
    pub fn cancel(&self, id: JobId) -> Result<bool, JobError> {
        let jobs = self
            .inner
            .jobs
            .lock()
            .map_err(|_| JobError::RegistryPoisoned)?;
        let Some(entry) = jobs.get(&id) else {
            return Ok(false);
        };
        if !matches!(entry.status, JobStatus::Queued | JobStatus::Running) {
            return Ok(false);
        }
        entry.cancellation.cancel();
        Ok(true)
    }

    /// Removes a terminal job snapshot; active jobs cannot be forgotten.
    pub fn forget(&self, id: JobId) -> Result<bool, JobError> {
        let mut jobs = self
            .inner
            .jobs
            .lock()
            .map_err(|_| JobError::RegistryPoisoned)?;
        let Some(entry) = jobs.get(&id) else {
            return Ok(false);
        };
        if matches!(entry.status, JobStatus::Queued | JobStatus::Running) {
            return Err(JobError::JobStillActive);
        }
        jobs.remove(&id);
        if let Ok(mut sequences) = self.inner.next_sequence.lock() {
            sequences.remove(&id);
        }
        Ok(true)
    }

    fn emit(&self, id: JobId, kind: JobEventKind) -> bool {
        let mut sequences = self
            .inner
            .next_sequence
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let sequence = sequences.entry(id).or_insert(0);
        let Some(next_sequence) = sequence.checked_add(1) else {
            return false;
        };
        *sequence = next_sequence;
        let event = JobEvent {
            job_id: id,
            sequence: *sequence,
            kind,
        };
        self.inner.events.send(event).is_ok()
    }

    fn mark_running(&self, id: JobId) {
        let mut jobs = self
            .inner
            .jobs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(entry) = jobs.get_mut(&id)
            && entry.status == JobStatus::Queued
        {
            entry.status = JobStatus::Running;
        }
    }

    fn finish(&self, id: JobId, status: JobStatus) {
        let mut jobs = self
            .inner
            .jobs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(entry) = jobs.get_mut(&id) {
            entry.status = status;
        } else {
            return;
        }
        drop(jobs);
        let event = match status {
            JobStatus::Completed => JobEventKind::Completed,
            JobStatus::Failed(failure) => JobEventKind::Failed(failure),
            JobStatus::Cancelled => JobEventKind::Cancelled,
            JobStatus::Queued | JobStatus::Running => return,
        };
        self.emit(id, event);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use super::*;

    #[tokio::test]
    async fn emits_ordered_progress_and_completion_and_supports_forget() {
        let registry = JobRegistry::new();
        let mut events = registry.subscribe();
        let id = registry
            .spawn(JobKind::Sync, |context| async move {
                context.emit(JobEventKind::Progress {
                    completed: 1,
                    total: Some(1),
                });
                Ok(())
            })
            .expect("spawn job");
        let mut seen = Vec::new();
        while let Ok(event) = tokio::time::timeout(Duration::from_secs(1), events.recv())
            .await
            .expect("job event timeout")
        {
            if event.job_id == id {
                seen.push(event);
                if seen
                    .last()
                    .is_some_and(|event| event.kind == JobEventKind::Completed)
                {
                    break;
                }
            }
        }
        assert_eq!(seen.len(), 4);
        assert!(
            seen.windows(2)
                .all(|pair| pair[0].sequence < pair[1].sequence)
        );
        assert_eq!(
            registry.status(id).unwrap().unwrap().status,
            JobStatus::Completed
        );
        assert!(registry.forget(id).unwrap());
        assert!(registry.status(id).unwrap().is_none());
    }

    #[tokio::test]
    async fn cancellation_drops_the_task_and_reports_terminal_status() {
        let registry = JobRegistry::new();
        let mut events = registry.subscribe();
        let cleaned_up = Arc::new(AtomicBool::new(false));
        let worker_cleanup = cleaned_up.clone();
        let worker_started = Arc::new(AtomicBool::new(false));
        let started_flag = worker_started.clone();
        let id = registry
            .spawn(JobKind::Run, move |context| async move {
                started_flag.store(true, Ordering::Relaxed);
                let cancellation = context.cancellation_token();
                tokio::select! {
                    () = cancellation.cancelled() => {
                        worker_cleanup.store(true, Ordering::Relaxed);
                        Ok(())
                    },
                    () = tokio::time::sleep(Duration::from_secs(30)) => Ok(()),
                }
            })
            .expect("spawn job");
        while !worker_started.load(Ordering::Relaxed) {
            tokio::task::yield_now().await;
        }
        assert!(registry.cancel(id).unwrap());
        loop {
            let event = tokio::time::timeout(Duration::from_secs(1), events.recv())
                .await
                .expect("job event timeout")
                .expect("event channel");
            if event.job_id == id && event.kind == JobEventKind::Cancelled {
                break;
            }
        }
        assert_eq!(
            registry.status(id).unwrap().unwrap().status,
            JobStatus::Cancelled
        );
        assert!(cleaned_up.load(Ordering::Relaxed));
        assert!(!registry.cancel(id).unwrap());
    }

    #[tokio::test]
    async fn task_failure_is_a_typed_code_without_error_text() {
        let registry = JobRegistry::new();
        let id = registry
            .spawn(JobKind::Crawl, |_| async {
                Err(JobFailure::AuthenticationRequired)
            })
            .expect("spawn job");
        for _ in 0..20 {
            if registry.status(id).unwrap().unwrap().status
                == JobStatus::Failed(JobFailure::AuthenticationRequired)
            {
                return;
            }
            tokio::task::yield_now().await;
        }
        panic!("job did not finish");
    }

    #[tokio::test]
    async fn panicking_worker_finishes_as_internal_failure() {
        let registry = JobRegistry::new();
        let id = registry
            .spawn(JobKind::Crawl, |_| async {
                panic!("worker failure must not escape the registry");
                #[allow(unreachable_code)]
                Ok(())
            })
            .expect("spawn job");
        for _ in 0..20 {
            if registry.status(id).unwrap().unwrap().status
                == JobStatus::Failed(JobFailure::Internal)
            {
                return;
            }
            tokio::task::yield_now().await;
        }
        panic!("panicking job did not finish");
    }
}
