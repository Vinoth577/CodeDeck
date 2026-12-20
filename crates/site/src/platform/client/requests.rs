//! Request methods of the live client (GET/POST, pacing, cookie capture).

use std::time::Duration;

use reqwest::{RequestBuilder, Response, StatusCode, Url};
use tokio_util::sync::CancellationToken;

use super::SiteClient;
use super::check_http_response;
use super::cookies::{CookieRecord, parse_set_cookie, upsert_cookie};
use crate::{ErrorCode, SiteError, SiteResult, map_http_error};

const RETRYABLE: [StatusCode; 4] = [
    StatusCode::TOO_MANY_REQUESTS,
    StatusCode::BAD_GATEWAY,
    StatusCode::SERVICE_UNAVAILABLE,
    StatusCode::GATEWAY_TIMEOUT,
];

async fn sleep_backoff(attempt: usize) {
    let millis = 500u64.saturating_mul(1u64 << attempt.min(4));
    tokio::time::sleep(Duration::from_millis(millis)).await;
}

impl SiteClient {
    async fn pace(&self) -> SiteResult<()> {
        self.queue
            .acquire(&CancellationToken::new())
            .await
            .map_err(|_| SiteError::network("request cancelled"))
    }

    /// GET with retry on transport failures and transient statuses, recording cookies.
    pub async fn get(&self, path_or_url: &str) -> SiteResult<Response> {
        self.pace().await?;
        let url = self.resolve(path_or_url)?;
        self.send_get_url(url).await
    }

    async fn send_get_url(&self, url: Url) -> SiteResult<Response> {
        let mut attempt = 0usize;
        loop {
            let result = self.http.get(url.clone()).send().await;
            match result {
                Ok(response) => {
                    self.capture_cookies(&response);
                    if RETRYABLE.contains(&response.status()) && attempt < 2 {
                        drop(response);
                        sleep_backoff(attempt).await;
                        attempt += 1;
                        continue;
                    }
                    return Ok(response);
                }
                Err(error) => {
                    if attempt >= 2 || error.is_builder() {
                        return Err(map_http_error(error, "GET request failed"));
                    }
                    sleep_backoff(attempt).await;
                    attempt += 1;
                }
            }
        }
    }

    /// POST form fields once (never retried because JSF actions mutate state).
    pub async fn post_form(
        &self,
        path_or_url: &str,
        fields: &[(String, String)],
    ) -> SiteResult<Response> {
        self.pace().await?;
        let url = self.resolve(path_or_url)?;
        let response = self
            .http
            .post(url)
            .form(fields)
            .send()
            .await
            .map_err(|error| map_http_error(error, "POST request failed"))?;
        self.capture_cookies(&response);
        Ok(response)
    }

    /// POST form fields without following redirects, with extra headers.
    pub(crate) async fn post_form_no_redirect(
        &self,
        path_or_url: &str,
        fields: &[(String, String)],
        headers: &[(&str, String)],
    ) -> SiteResult<Response> {
        self.pace().await?;
        let url = self.resolve(path_or_url)?;
        let mut builder: RequestBuilder = self.no_redirect.post(url).form(fields);
        for (name, value) in headers {
            builder = builder.header(*name, value);
        }
        let response = builder
            .send()
            .await
            .map_err(|error| map_http_error(error, "POST request failed"))?;
        self.capture_cookies(&response);
        Ok(response)
    }

    /// GET and validate a domain response, returning its body text.
    pub async fn get_text(
        &self,
        path_or_url: &str,
        what: &str,
        code: ErrorCode,
    ) -> SiteResult<String> {
        let url = self.resolve(path_or_url)?;
        let response = self
            .api
            .get(url, &CancellationToken::new())
            .await
            .map_err(|error| map_http_error(error, "GET request failed"))?;
        self.capture_cookie_headers(response.url(), response.headers());
        check_http_response(response, what, code)
    }

    /// POST form fields and validate a domain response, returning its body text.
    pub async fn post_text(
        &self,
        path_or_url: &str,
        fields: &[(String, String)],
        what: &str,
        code: ErrorCode,
    ) -> SiteResult<String> {
        let url = self.resolve(path_or_url)?;
        let response = self
            .api
            .post_form(url, fields, &CancellationToken::new())
            .await
            .map_err(|error| map_http_error(error, "POST request failed"))?;
        self.capture_cookie_headers(response.url(), response.headers());
        check_http_response(response, what, code)
    }

    fn capture_cookie_headers(&self, url: &Url, headers: &reqwest::header::HeaderMap) {
        let host = url.host_str().unwrap_or("").to_owned();
        let mut records = self
            .cookies
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for value in headers.get_all(reqwest::header::SET_COOKIE).iter() {
            let Ok(text) = value.to_str() else {
                continue;
            };
            let Some(record) = parse_set_cookie(text, &host) else {
                continue;
            };
            upsert_cookie(&mut records, record);
        }
    }

    fn capture_cookies(&self, response: &Response) {
        let host = response.url().host_str().unwrap_or("").to_owned();
        let mut records = self
            .cookies
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for cookie in response.cookies() {
            let domain = cookie
                .domain()
                .map(|value| value.trim_start_matches('.').to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| host.clone());
            let path = cookie.path().unwrap_or("/").to_owned();
            let record = CookieRecord {
                name: cookie.name().to_owned(),
                value: cookie.value().to_owned(),
                domain,
                path,
                secure: cookie.secure(),
                expires: None,
            };
            upsert_cookie(&mut records, record);
        }
    }
}
