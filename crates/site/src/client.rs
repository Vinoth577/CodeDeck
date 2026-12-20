use std::sync::{Arc, Mutex};
use std::time::Duration;

use reqwest::cookie::Jar;
use reqwest::redirect::Policy;
use reqwest::{Client, RequestBuilder, Response, StatusCode, Url};
use tokio_util::sync::CancellationToken;

mod cookies;

pub use cookies::{CookieRecord, clear_cookies, has_saved_cookies, saved_base_url};
use cookies::{load_cookies_from_file, parse_set_cookie, upsert_cookie};

use crate::config::{cookies_path, write_json_private};
use crate::{ErrorCode, SiteError, SiteResult, map_http_error};

pub const BASE_URL: &str = "https://www.skillrack.com";
pub const BASE_URLS: [&str; 2] = ["https://www.skillrack.com", "https://skillrack.com"];
pub const LOGIN_PATH: &str = "/j_security_check";
pub const LOGIN_PAGE_PATH: &str = "/faces/ui/login.xhtml";
pub const HOME_PATH: &str = "/faces/ui/profile.xhtml";
pub const PROFILE_PATH: &str = "/faces/candidate/manageprofile.xhtml";
pub const GATE_PASSWORD_PLACEHOLDER: &str = "Your Current Password";
pub const VIEW_EXPIRE_PATH: &str = "/viewexpire.xhtml";
pub const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36";

const RETRYABLE: [StatusCode; 4] = [
    StatusCode::TOO_MANY_REQUESTS,
    StatusCode::BAD_GATEWAY,
    StatusCode::SERVICE_UNAVAILABLE,
    StatusCode::GATEWAY_TIMEOUT,
];

/// Live SkillRack HTTP client with a persistent-compatible cookie jar.
pub struct SiteClient {
    http: Client,
    no_redirect: Client,
    api: codedeck_http::HttpClient,
    jar: Arc<Jar>,
    base_url: Url,
    cookies: Mutex<Vec<CookieRecord>>,
    queue: Arc<codedeck_http::RequestQueue>,
}

impl SiteClient {
    /// Builds a fresh client pointed at `base_url` (or the default www host).
    pub fn new(base_url_override: Option<&str>) -> SiteResult<Self> {
        let base = base_url_override.unwrap_or(BASE_URL);
        let base_url = Url::parse(base).map_err(|error| {
            SiteError::new(ErrorCode::Config, format!("invalid base URL: {error}"))
        })?;
        let jar = Arc::new(Jar::default());
        let http = build_http(jar.clone(), Policy::limited(10))?;
        let no_redirect = build_http(jar.clone(), Policy::none())?;
        let queue = if base_url_override.is_some() {
            codedeck_http::RequestQueue::immediate()
        } else {
            codedeck_http::RequestQueue::global()
        };
        let api =
            codedeck_http::HttpClient::with_cookie_store_and_queue(jar.clone(), queue.clone())
                .map_err(|error| map_http_error(error, "HTTP client setup failed"))?;
        Ok(Self {
            http,
            no_redirect,
            api,
            jar,
            base_url,
            cookies: Mutex::new(Vec::new()),
            queue,
        })
    }

    /// Builds a client using the host stored in `cookies.json`.
    pub fn from_saved() -> SiteResult<Self> {
        Self::new(Some(&saved_base_url()))
    }

    #[must_use]
    pub fn base_url(&self) -> String {
        self.base_url.as_str().trim_end_matches('/').to_owned()
    }

    fn resolve(&self, path_or_url: &str) -> SiteResult<Url> {
        if path_or_url.starts_with("http://") || path_or_url.starts_with("https://") {
            Url::parse(path_or_url)
                .map_err(|error| SiteError::network(format!("invalid URL: {error}")))
        } else {
            self.base_url
                .join(path_or_url)
                .map_err(|error| SiteError::network(format!("invalid URL: {error}")))
        }
    }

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
            if let Some(existing) = records.iter_mut().find(|item| {
                item.name == record.name && item.domain == record.domain && item.path == record.path
            }) {
                *existing = record;
            } else {
                records.push(record);
            }
        }
    }

    /// Persists the current cookie jar to `cookies.json` (0600).
    pub fn save_cookies(&self) -> SiteResult<()> {
        let cookies = self
            .cookies
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        let payload = serde_json::json!({
            "base_url": self.base_url(),
            "cookies": serde_json::to_value(cookies)
                .map_err(|error| SiteError::io(format!("cannot encode cookies: {error}")))?,
        });
        write_json_private(&cookies_path(), &payload)
    }

    /// Clears local state and loads cookies persisted for the saved base host.
    pub fn adopt_saved_session(&mut self) -> SiteResult<usize> {
        let base = saved_base_url();
        let base_url = Url::parse(&base).map_err(|error| {
            SiteError::new(
                ErrorCode::Config,
                format!("invalid saved base URL: {error}"),
            )
        })?;
        self.base_url = base_url.clone();
        self.jar = Arc::new(Jar::default());
        self.http = build_http(self.jar.clone(), Policy::limited(10))?;
        self.no_redirect = build_http(self.jar.clone(), Policy::none())?;
        self.queue = codedeck_http::RequestQueue::global();
        self.api = codedeck_http::HttpClient::with_cookie_store_and_queue(
            self.jar.clone(),
            self.queue.clone(),
        )
        .map_err(|error| map_http_error(error, "HTTP client setup failed"))?;
        let loaded = load_cookies_from_file(&self.jar, &self.base_url)?;
        *self
            .cookies
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = loaded.clone();
        Ok(loaded.len())
    }
}

fn build_http(jar: Arc<Jar>, policy: Policy) -> SiteResult<Client> {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::ACCEPT_LANGUAGE,
        reqwest::header::HeaderValue::from_static("en-US,en;q=0.9"),
    );
    Client::builder()
        .cookie_provider(jar)
        .redirect(policy)
        .user_agent(USER_AGENT)
        .default_headers(headers)
        .timeout(Duration::from_secs(45))
        .connect_timeout(Duration::from_secs(15))
        .build()
        .map_err(|error| map_http_error(error, "HTTP client setup failed"))
}

fn check_http_response(
    response: codedeck_http::HttpResponse,
    what: &str,
    code: ErrorCode,
) -> SiteResult<String> {
    let expired_view = response.url().path().contains(VIEW_EXPIRE_PATH);
    if expired_view {
        return Err(SiteError::new(
            code,
            format!("{what}: the site expired the view (stale ViewState) -- retry"),
        ));
    }
    if response.status() != StatusCode::OK {
        return Err(SiteError::new(
            code,
            format!("{what}: HTTP {}", response.status().as_u16()),
        ));
    }
    let text = response
        .text()
        .map_err(|error| SiteError::network(format!("reading response failed: {error}")))?
        .to_owned();
    validate_response_text(&text)?;
    Ok(text)
}

/// Whether a page is the login form (an expired or missing session).
pub(crate) fn is_session_expired(text: &str) -> bool {
    text.contains("name=\"j_password\"") && !text.contains("Logout")
}

fn validate_response_text(text: &str) -> SiteResult<()> {
    if is_session_expired(text) {
        return Err(SiteError::auth(
            "session expired -- run 'codedeck-skillrack login'",
        ));
    }
    Ok(())
}

async fn sleep_backoff(attempt: usize) {
    let millis = 500u64.saturating_mul(1u64 << attempt.min(4));
    tokio::time::sleep(Duration::from_millis(millis)).await;
}
