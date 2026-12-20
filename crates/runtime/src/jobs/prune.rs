//! Bounds on retained finished jobs.

use std::collections::BTreeMap;

use super::events::{JobId, JobStatus};
use super::registry::JobEntry;

const MAX_TERMINAL_JOBS: usize = 32;

fn is_terminal(status: &JobStatus) -> bool {
    matches!(
        status,
        JobStatus::Completed | JobStatus::Failed(_) | JobStatus::Cancelled
    )
}

pub(super) fn prune_terminal(
    jobs: &mut BTreeMap<JobId, JobEntry>,
    sequences: &mut BTreeMap<JobId, u64>,
) {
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
