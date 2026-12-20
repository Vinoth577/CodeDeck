use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::{HttpError, HttpResponse};

/// Process-wide live HTTP limit: two initial requests, then one token per second.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RateLimitConfig {
    pub interval: Duration,
    pub burst: usize,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            interval: Duration::from_secs(1),
            burst: 2,
        }
    }
}

#[derive(Debug)]
struct TokenState {
    available: usize,
    last_refill: Instant,
}

struct InflightGet {
    result: watch::Sender<Option<Result<HttpResponse, HttpError>>>,
    cancellation: CancellationToken,
    waiters: AtomicUsize,
}

/// Shared request pacing and same-session GET coalescing.
pub struct RequestQueue {
    config: RateLimitConfig,
    tokens: tokio::sync::Mutex<TokenState>,
    inflight: Mutex<HashMap<String, Arc<InflightGet>>>,
}

impl RequestQueue {
    /// Creates a queue with the supplied token-bucket settings.
    pub fn new(config: RateLimitConfig) -> Result<Self, HttpError> {
        if config.interval.is_zero() || config.burst == 0 {
            return Err(HttpError::InvalidRateLimit);
        }
        Ok(Self {
            config,
            tokens: tokio::sync::Mutex::new(TokenState {
                available: config.burst,
                last_refill: Instant::now(),
            }),
            inflight: Mutex::new(HashMap::new()),
        })
    }

    /// Queue with no pacing (for local mock tests).
    #[must_use]
    pub fn immediate() -> Arc<Self> {
        Arc::new(Self {
            config: RateLimitConfig {
                interval: Duration::from_nanos(1),
                burst: usize::MAX / 2,
            },
            tokens: tokio::sync::Mutex::new(TokenState {
                available: usize::MAX / 2,
                last_refill: Instant::now(),
            }),
            inflight: Mutex::new(HashMap::new()),
        })
    }

    /// Returns the shared process-wide queue used by default clients.
    #[must_use]
    pub fn global() -> Arc<Self> {
        static GLOBAL: OnceLock<Arc<RequestQueue>> = OnceLock::new();
        GLOBAL
            .get_or_init(|| {
                let config = RateLimitConfig::default();
                Arc::new(Self {
                    config,
                    tokens: tokio::sync::Mutex::new(TokenState {
                        available: config.burst,
                        last_refill: Instant::now(),
                    }),
                    inflight: Mutex::new(HashMap::new()),
                })
            })
            .clone()
    }

    pub async fn acquire(&self, cancellation: &CancellationToken) -> Result<(), HttpError> {
        loop {
            let wait = {
                let mut state = self.tokens.lock().await;
                let now = Instant::now();
                let elapsed = now.duration_since(state.last_refill);
                let interval_nanos = self.config.interval.as_nanos();
                let refill = (elapsed.as_nanos() / interval_nanos).min(usize::MAX as u128) as usize;
                if refill > 0 {
                    state.available = state
                        .available
                        .saturating_add(refill)
                        .min(self.config.burst);
                    state.last_refill +=
                        self.config.interval * refill.min(u32::MAX as usize) as u32;
                }
                if state.available > 0 {
                    state.available -= 1;
                    return Ok(());
                }
                self.config
                    .interval
                    .saturating_sub(now.duration_since(state.last_refill))
            };
            tokio::select! {
                () = cancellation.cancelled() => return Err(HttpError::Cancelled),
                () = tokio::time::sleep(wait) => {}
            }
        }
    }

    pub(crate) async fn get_deduplicated<F>(
        self: &Arc<Self>,
        key: String,
        cancellation: &CancellationToken,
        execute: F,
    ) -> Result<HttpResponse, HttpError>
    where
        F: FnOnce(CancellationToken) -> tokio::task::JoinHandle<Result<HttpResponse, HttpError>>,
    {
        let (entry, is_new) = {
            let mut inflight = self
                .inflight
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            // A cancelled entry must not be joined: its shared token would
            // fail a caller whose own token is still live.
            if inflight
                .get(&key)
                .is_some_and(|entry| entry.cancellation.is_cancelled())
            {
                inflight.remove(&key);
            }
            if let Some(entry) = inflight.get(&key) {
                entry.waiters.fetch_add(1, Ordering::Relaxed);
                (Arc::clone(entry), false)
            } else {
                let (result, _) = watch::channel(None);
                let entry = Arc::new(InflightGet {
                    result,
                    cancellation: CancellationToken::new(),
                    waiters: AtomicUsize::new(1),
                });
                inflight.insert(key.clone(), Arc::clone(&entry));
                (entry, true)
            }
        };

        if is_new {
            let entry_for_task = Arc::clone(&entry);
            let queue = Arc::clone(self);
            let task_key = key.clone();
            let task = execute(entry.cancellation.clone());
            tokio::spawn(async move {
                let result = match task.await {
                    Ok(result) => result,
                    Err(error) => Err(HttpError::Task(error.to_string())),
                };
                let _ = entry_for_task.result.send(Some(result));
                let mut inflight = queue
                    .inflight
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                if inflight
                    .get(&task_key)
                    .is_some_and(|current| Arc::ptr_eq(current, &entry_for_task))
                {
                    inflight.remove(&task_key);
                }
            });
        }

        let mut receiver = entry.result.subscribe();
        let result = loop {
            if let Some(result) = receiver.borrow().clone() {
                break result;
            }
            tokio::select! {
                () = cancellation.cancelled() => break Err(HttpError::Cancelled),
                changed = receiver.changed() => {
                    if changed.is_err() {
                        break Err(HttpError::Task("request result channel closed".to_owned()));
                    }
                }
            }
        };
        if entry.waiters.fetch_sub(1, Ordering::AcqRel) == 1
            && matches!(&result, Err(HttpError::Cancelled))
        {
            entry.cancellation.cancel();
            // Drop the cancelled entry now so a fresh caller starts a new
            // request instead of joining this one.
            let mut inflight = self
                .inflight
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if inflight
                .get(&key)
                .is_some_and(|current| Arc::ptr_eq(current, &entry))
            {
                inflight.remove(&key);
            }
        }
        result
    }
}
