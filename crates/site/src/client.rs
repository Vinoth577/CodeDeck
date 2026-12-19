use std::sync::{Arc, Mutex};
use std::time::Duration;

use reqwest::cookie::Jar;
use reqwest::redirect::Policy;
use reqwest::{Client, RequestBuilder, Response, StatusCode, Url};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use crate::config::{cookies_path, read_json_object, write_json_private};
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

/// Persisted cookie entry matching `skillrack-cli`'s `cookies.json` shape.
#[derive(Clone, Deserialize, Serialize)]
pub struct CookieRecord {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    #[serde(default)]
    pub secure: bool,
    #[serde(default)]
    pub expires: Option<i64>,
}

/// Cookie file document.
#[derive(Default, Deserialize, Serialize)]
struct CookiesFile {
    #[serde(default)]
    base_url: Option<String>,
    #[serde(default)]
    cookies: Vec<CookieRecord>,
}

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
        let payload = json!({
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
    validate_response_text(&text, response.url(), what, code)?;
    Ok(text)
}

fn validate_response_text(text: &str, _url: &Url, _what: &str, _code: ErrorCode) -> SiteResult<()> {
    if text.contains("name=\"j_password\"") && !text.contains("Logout") {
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

/// Base URL from `cookies.json` when valid, else the default www host.
#[must_use]
pub fn saved_base_url() -> String {
    let value = read_json_object(&cookies_path()).get("base_url").cloned();
    match value.as_ref().and_then(Value::as_str) {
        Some(text) if BASE_URLS.contains(&text) => text.to_owned(),
        _ => BASE_URL.to_owned(),
    }
}

/// Whether `cookies.json` contains at least one cookie entry.
#[must_use]
pub fn has_saved_cookies() -> bool {
    file_cookies()
        .map(|file| !file.cookies.is_empty())
        .unwrap_or(false)
}

fn file_cookies() -> Option<CookiesFile> {
    let data = read_json_object(&cookies_path());
    let cookies = data.get("cookies")?;
    let base_url = data
        .get("base_url")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let cookies: Vec<CookieRecord> = serde_json::from_value(cookies.clone()).ok()?;
    Some(CookiesFile { base_url, cookies })
}

fn load_cookies_from_file(jar: &Jar, base_url: &Url) -> SiteResult<Vec<CookieRecord>> {
    let Some(file) = file_cookies() else {
        return Ok(Vec::new());
    };
    let mut loaded = Vec::new();
    for record in file.cookies {
        if record.name.is_empty() {
            continue;
        }
        let mut cookie = format!("{}={}", record.name, record.value);
        if !record.domain.is_empty() {
            cookie.push_str(&format!("; Domain={}", record.domain));
        }
        cookie.push_str(&format!("; Path={}", default_path(&record.path)));
        if record.secure {
            cookie.push_str("; Secure");
        }
        jar.add_cookie_str(&cookie, base_url);
        loaded.push(record);
    }
    Ok(loaded)
}

fn default_path(path: &str) -> &str {
    if path.is_empty() { "/" } else { path }
}

fn upsert_cookie(records: &mut Vec<CookieRecord>, record: CookieRecord) {
    if let Some(existing) = records.iter_mut().find(|item| {
        item.name == record.name && item.domain == record.domain && item.path == record.path
    }) {
        *existing = record;
    } else {
        records.push(record);
    }
}

fn parse_set_cookie(header: &str, default_host: &str) -> Option<CookieRecord> {
    let mut parts = header.split(';');
    let pair = parts.next()?.trim();
    let (name, value) = pair.split_once('=')?;
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    let mut domain = default_host.to_owned();
    let mut path = "/".to_owned();
    let mut secure = false;
    for part in parts {
        let part = part.trim();
        if part.eq_ignore_ascii_case("secure") {
            secure = true;
            continue;
        }
        let Some((key, raw)) = part.split_once('=') else {
            continue;
        };
        match key.trim().to_ascii_lowercase().as_str() {
            "domain" => {
                let cleaned = raw.trim().trim_start_matches('.').to_owned();
                if !cleaned.is_empty() {
                    domain = cleaned;
                }
            }
            "path" if !raw.trim().is_empty() => path = raw.trim().to_owned(),
            _ => {}
        }
    }
    Some(CookieRecord {
        name: name.to_owned(),
        value: value.to_owned(),
        domain,
        path,
        secure,
        expires: None,
    })
}

/// Clears the cached cookie file; returns whether it existed.
pub fn clear_cookies() -> SiteResult<bool> {
    crate::config::forget_file(&cookies_path())
        .map_err(|error| SiteError::io(format!("cannot remove cookies: {error}")))
}
