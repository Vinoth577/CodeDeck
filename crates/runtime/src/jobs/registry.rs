//! Job registry: ids, statuses, worker lifecycle and cancellation.

use std::collections::BTreeMap;
use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use tokio::runtime::Handle;
use tokio::sync::broadcast;
use tokio_util::sync::CancellationToken;

use super::context::JobContext;
use super::events::*;
use super::prune::prune_terminal;
use super::worker::run_job;

pub(super) struct JobEntry {
    kind: JobKind,
    pub(super) status: JobStatus,
    cancellation: CancellationToken,
}

struct RegistryInner {
    next_id: AtomicU64,
    next_sequence: Mutex<BTreeMap<JobId, u64>>,
    jobs: Mutex<BTreeMap<JobId, JobEntry>>,
    events: broadcast::Sender<JobEvent>,
}

/// Finished jobs kept for status reads before the oldest are pruned.
/// Cloneable in-process job registry. It does not claim OS background execution.
#[derive(Clone)]
pub struct JobRegistry {
    inner: Arc<RegistryInner>,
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
        runtime.spawn(run_job(registry, id, cancellation, context, task));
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

    pub(super) fn emit(&self, id: JobId, kind: JobEventKind) -> bool {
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

    pub(super) fn mark_running(&self, id: JobId) {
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

    pub(super) fn finish(&self, id: JobId, status: JobStatus) {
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
