//! In-process job registry with typed event streams.

mod context;
mod events;
mod prune;
mod registry;
mod worker;

pub use context::JobContext;
pub use events::{
    CrawlEvent, JobError, JobEvent, JobEventKind, JobFailure, JobId, JobKind, JobSnapshot,
    JobStatus, RunEvent, RunPhase, SyncEvent,
};
pub use registry::JobRegistry;

#[cfg(test)]
mod tests;
