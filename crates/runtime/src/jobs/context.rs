//! Cancellation-aware context handed to a job task.

use std::time::Duration;

use tokio_util::sync::CancellationToken;

use super::events::{JobEventKind, JobId};
use super::registry::JobRegistry;

pub(super) const CANCELLATION_GRACE: Duration = Duration::from_millis(250);

/// Context passed to a task for cooperative cancellation and typed event output.
#[derive(Clone)]
pub struct JobContext {
    pub(super) id: JobId,
    pub(super) cancellation: CancellationToken,
    pub(super) registry: JobRegistry,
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
