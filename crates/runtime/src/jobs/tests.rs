use std::sync::Arc;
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
        if registry.status(id).unwrap().unwrap().status == JobStatus::Failed(JobFailure::Internal) {
            return;
        }
        tokio::task::yield_now().await;
    }
    panic!("panicking job did not finish");
}
