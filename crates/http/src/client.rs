use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use reqwest::header::{HeaderMap, RETRY_AFTER};
use reqwest::{StatusCode, Url};
use tokio_util::sync::CancellationToken;

use crate::HttpError;
use crate::queue::RequestQueue;

const RETRYABLE_STATUSES: [StatusCode; 4] = [
    StatusCode::TOO_MANY_REQUESTS,
    StatusCode::BAD_GATEWAY,
    StatusCode::SERVICE_UNAVAILABLE,
    StatusCode::GATEWAY_TIMEOUT,
];

/// Cookie storage hook accepted by reqwest clients. The default is in-memory.
pub use reqwest::cookie::CookieStore;

/// Retry settings for idempotent GET requests.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RetryPolicy {
    pub max_retries: usize,
    pub initial_delay: Duration,
    pub max_delay: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 2,
            initial_delay: Duration::from_millis(500),
            max_delay: Duration::from_secs(2),
        }
    }
}

/// HTTP response buffered for cancellation-safe GET coalescing.
#[derive(Clone)]
pub struct HttpResponse {
    status: StatusCode,
    headers: HeaderMap,
    body: Arc<[u8]>,
    url: Url,
}

impl HttpResponse {
    #[must_use]
    pub fn status(&self) -> StatusCode {
        self.status
    }

    #[must_use]
    pub fn headers(&self) -> &HeaderMap {
        &self.headers
    }

    #[must_use]
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    #[must_use]
    pub fn url(&self) -> &Url {
        &self.url
    }

    /// Decodes the body as UTF-8, returning a typed error for invalid bytes.
    pub fn text(&self) -> Result<&str, HttpError> {
        std::str::from_utf8(&self.body).map_err(|error| HttpError::Body(error.to_string()))
    }
}

/// Async HTTP client with shared pacing, cookies, safe GET retries, and cancellation.
#[derive(Clone)]
pub struct HttpClient {
    client: reqwest::Client,
    no_redirect: reqwest::Client,
    queue: Arc<RequestQueue>,
    retry: RetryPolicy,
    session_id: u64,
}

impl HttpClient {
    /// Builds a client with an isolated in-memory cookie jar and the global queue.
    pub fn new() -> Result<Self, HttpError> {
        Self::with_cookie_store(Arc::new(reqwest::cookie::Jar::default()))
    }

    /// Builds a client with a caller-owned cookie store and process-wide queue.
    pub fn with_cookie_store<C>(cookie_store: Arc<C>) -> Result<Self, HttpError>
    where
        C: CookieStore + 'static,
    {
        Self::with_components(cookie_store, RequestQueue::global(), RetryPolicy::default())
    }

    /// Builds a client with a caller-owned cookie store and queue.
    pub fn with_cookie_store_and_queue<C>(
        cookie_store: Arc<C>,
        queue: Arc<RequestQueue>,
    ) -> Result<Self, HttpError>
    where
        C: CookieStore + 'static,
    {
        Self::with_components(cookie_store, queue, RetryPolicy::default())
    }

    /// Builds a client with injected queue and retry policy for tests and hosts.
    pub(crate) fn with_components<C>(
        cookie_store: Arc<C>,
        queue: Arc<RequestQueue>,
        retry: RetryPolicy,
    ) -> Result<Self, HttpError>
    where
        C: CookieStore + 'static,
    {
        let client = reqwest::Client::builder()
            .cookie_provider(cookie_store.clone())
            .build()
            .map_err(|error| HttpError::Build(error.to_string()))?;
        let no_redirect = reqwest::Client::builder()
            .cookie_provider(cookie_store)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|error| HttpError::Build(error.to_string()))?;
        static NEXT_SESSION_ID: AtomicU64 = AtomicU64::new(1);
        Ok(Self {
            client,
            no_redirect,
            queue,
            retry,
            session_id: NEXT_SESSION_ID.fetch_add(1, Ordering::Relaxed),
        })
    }

    /// Sends an idempotent GET, retrying transient failures and coalescing same-session duplicates.
    pub async fn get(
        &self,
        url: Url,
        cancellation: &CancellationToken,
    ) -> Result<HttpResponse, HttpError> {
        let key = format!("{}:{url}", self.session_id);
        let client = self.clone();
        self.queue
            .get_deduplicated(key, cancellation, move |request_cancel| {
                tokio::spawn(async move { client.get_with_retry(url, request_cancel).await })
            })
            .await
    }

    /// Sends a form POST once. POST is never retried because it may mutate site state.
    pub async fn post_form(
        &self,
        url: Url,
        fields: &[(String, String)],
        cancellation: &CancellationToken,
    ) -> Result<HttpResponse, HttpError> {
        let request = self.client.post(url).form(fields);
        self.send_once(request, cancellation).await
    }

    /// Sends a form POST without following redirects.
    pub async fn post_form_no_redirect(
        &self,
        url: Url,
        fields: &[(String, String)],
        headers: &[(&str, String)],
        cancellation: &CancellationToken,
    ) -> Result<HttpResponse, HttpError> {
        let mut request = self.no_redirect.post(url).form(fields);
        for (name, value) in headers {
            request = request.header(*name, value);
        }
        self.send_once(request, cancellation).await
    }

    /// One rate-limited request with cancellation; shared by the POST paths.
    async fn send_once(
        &self,
        request: reqwest::RequestBuilder,
        cancellation: &CancellationToken,
    ) -> Result<HttpResponse, HttpError> {
        self.queue.acquire(cancellation).await?;
        let response = tokio::select! {
            () = cancellation.cancelled() => return Err(HttpError::Cancelled),
            response = request.send() => response.map_err(|error| HttpError::Transport(error.to_string()))?,
        };
        read_response(response, cancellation).await
    }

    async fn get_with_retry(
        &self,
        url: Url,
        cancellation: CancellationToken,
    ) -> Result<HttpResponse, HttpError> {
        let mut attempt = 0;
        loop {
            self.queue.acquire(&cancellation).await?;
            let request = self.client.get(url.clone()).send();
            let response = tokio::select! {
                () = cancellation.cancelled() => return Err(HttpError::Cancelled),
                response = request => response,
            };
            match response {
                Ok(response) if RETRYABLE_STATUSES.contains(&response.status()) => {
                    if attempt >= self.retry.max_retries {
                        return read_response(response, &cancellation).await;
                    }
                    let delay = retry_delay(attempt, self.retry, response.headers());
                    attempt += 1;
                    cancellable_delay(delay, &cancellation).await?;
                }
                Ok(response) => match read_response(response, &cancellation).await {
                    Err(HttpError::Transport(_)) if attempt < self.retry.max_retries => {
                        let delay = retry_delay(attempt, self.retry, &HeaderMap::new());
                        attempt += 1;
                        cancellable_delay(delay, &cancellation).await?;
                    }
                    result => return result,
                },
                Err(error) => {
                    if attempt >= self.retry.max_retries || error.is_builder() {
                        return Err(HttpError::Transport(error.to_string()));
                    }
                    let delay = retry_delay(attempt, self.retry, &HeaderMap::new());
                    attempt += 1;
                    cancellable_delay(delay, &cancellation).await?;
                }
            }
        }
    }
}

/// Upper bound for any buffered response body.
const MAX_RESPONSE_BYTES: usize = 64 * 1024 * 1024;

async fn read_response(
    mut response: reqwest::Response,
    cancellation: &CancellationToken,
) -> Result<HttpResponse, HttpError> {
    let status = response.status();
    let headers = response.headers().clone();
    let url = response.url().clone();
    // Stream with a cap so an oversized or hostile body is rejected while
    // reading instead of after it has been fully buffered.
    let mut collected: Vec<u8> = Vec::new();
    loop {
        let chunk = tokio::select! {
            () = cancellation.cancelled() => return Err(HttpError::Cancelled),
            chunk = response.chunk() => {
                chunk.map_err(|error| HttpError::Transport(error.to_string()))?
            }
        };
        let Some(bytes) = chunk else {
            break;
        };
        if collected.len() + bytes.len() > MAX_RESPONSE_BYTES {
            return Err(HttpError::Transport(format!(
                "response exceeds the {MAX_RESPONSE_BYTES}-byte limit"
            )));
        }
        collected.extend_from_slice(&bytes);
    }
    Ok(HttpResponse {
        status,
        headers,
        body: Arc::from(collected),
        url,
    })
}

async fn cancellable_delay(
    duration: Duration,
    cancellation: &CancellationToken,
) -> Result<(), HttpError> {
    tokio::select! {
        () = cancellation.cancelled() => Err(HttpError::Cancelled),
        () = tokio::time::sleep(duration) => Ok(()),
    }
}

fn retry_delay(attempt: usize, policy: RetryPolicy, headers: &HeaderMap) -> Duration {
    if let Some(value) = headers
        .get(RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        && let Ok(seconds) = value.parse::<u64>()
    {
        return Duration::from_secs(seconds).min(policy.max_delay);
    }
    policy
        .initial_delay
        .saturating_mul(
            1_u32
                .checked_shl(attempt.min(31) as u32)
                .unwrap_or(u32::MAX),
        )
        .min(policy.max_delay)
}
