//! Worker lifecycle for one spawned job task.

use std::future::Future;

use tokio_util::sync::CancellationToken;

use super::context::{CANCELLATION_GRACE, JobContext};
use super::events::{JobEventKind, JobFailure, JobId, JobStatus};
use super::registry::JobRegistry;

/// Runs one job task with cooperative cancellation and a grace period.
pub(super) async fn run_job<Fut>(
    registry: JobRegistry,
    id: JobId,
    cancellation: CancellationToken,
    context: JobContext,
    task: impl FnOnce(JobContext) -> Fut + Send + 'static,
) where
    Fut: Future<Output = Result<(), JobFailure>> + Send + 'static,
{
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
}
