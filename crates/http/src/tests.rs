use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use url::Url;

use crate::{
    HttpClient, HttpError, JsfForm, PaginatorRequest, RateLimitConfig, RequestQueue, RetryPolicy,
    paginator_payload,
};

struct MockResponse {
    status: u16,
    headers: Vec<String>,
    body: String,
    delay: Duration,
    close_early: bool,
}

impl MockResponse {
    fn new(status: u16, body: &str) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: body.to_owned(),
            delay: Duration::ZERO,
            close_early: false,
        }
    }
}

async fn mock_server(responses: Vec<MockResponse>) -> (Url, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("local test listener binds");
    let address = listener.local_addr().expect("listener has local address");
    let task = tokio::spawn(async move {
        let mut requests = Vec::new();
        for response in responses {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            let mut request = Vec::new();
            let mut buffer = [0_u8; 2048];
            while let Ok(read) = stream.read(&mut buffer).await {
                if read == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..read]);
                if request_complete(&request) {
                    break;
                }
            }
            requests.push(String::from_utf8_lossy(&request).into_owned());
            if response.close_early {
                continue;
            }
            if !response.delay.is_zero() {
                tokio::time::sleep(response.delay).await;
            }
            let reason = match response.status {
                200 => "OK",
                429 => "Too Many Requests",
                503 => "Service Unavailable",
                _ => "Test Response",
            };
            let mut headers = format!(
                "HTTP/1.1 {} {}\r\nContent-Length: {}\r\nConnection: close\r\n",
                response.status,
                reason,
                response.body.len()
            );
            for header in response.headers {
                headers.push_str(&header);
                headers.push_str("\r\n");
            }
            headers.push_str("\r\n");
            let _ = stream.write_all(headers.as_bytes()).await;
            let _ = stream.write_all(response.body.as_bytes()).await;
        }
        requests
    });
    (
        Url::parse(&format!("http://{address}/page")).expect("mock URL is valid"),
        task,
    )
}

fn request_complete(request: &[u8]) -> bool {
    let Some(header_end) = request.windows(4).position(|window| window == b"\r\n\r\n") else {
        return false;
    };
    let headers = String::from_utf8_lossy(&request[..header_end]);
    let content_length = headers
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse::<usize>().ok())
                .flatten()
        })
        .unwrap_or(0);
    request.len() >= header_end + 4 + content_length
}

fn test_client(queue: Arc<RequestQueue>, max_retries: usize) -> HttpClient {
    let cookie_store = Arc::new(reqwest::cookie::Jar::default());
    HttpClient::with_components(
        cookie_store,
        queue,
        RetryPolicy {
            max_retries,
            initial_delay: Duration::from_millis(1),
            max_delay: Duration::from_millis(3),
        },
    )
    .expect("test client builds")
}

fn test_queue(burst: usize) -> Arc<RequestQueue> {
    Arc::new(
        RequestQueue::new(RateLimitConfig {
            interval: Duration::from_millis(2),
            burst,
        })
        .expect("test rate limit is valid"),
    )
}

#[test]
fn default_clients_share_one_process_wide_request_queue() {
    assert!(Arc::ptr_eq(
        &RequestQueue::global(),
        &RequestQueue::global()
    ));
    assert_eq!(RateLimitConfig::default().burst, 2);
    assert_eq!(RateLimitConfig::default().interval, Duration::from_secs(1));
}

#[test]
fn parses_forms_and_builds_viewstate_and_ajax_payloads() {
    let html = concat!(
        "<form id='code' action='/submit' method='post'>",
        "<input name='jakarta.faces.ViewState' value='VS1'>",
        "<input name='form_SUBMIT' value='1'>",
        "<input name='other' value='ignored'>",
        "<button name='submit' value='submit'>Save</button>",
        "<textarea name='txtCode'>print(1)</textarea>",
        "</form>"
    );
    let forms = JsfForm::parse_all(html);
    let form = JsfForm::find_with_field(&forms, "txtCode").expect("form found");
    assert_eq!(form.view_state(), Ok("VS1"));
    assert_eq!(form.action.as_deref(), Some("/submit"));
    assert_eq!(
        form.button_payload("submit").expect("button payload"),
        vec![
            ("jakarta.faces.ViewState".to_owned(), "VS1".to_owned()),
            ("form_SUBMIT".to_owned(), "1".to_owned()),
            ("submit".to_owned(), "submit".to_owned()),
        ]
    );
    let ajax = form
        .ajax_payload(
            "save",
            "txtCode, save",
            "srmsg",
            &[("txtCode".to_owned(), "print(1)".to_owned())],
        )
        .expect("ajax payload");
    assert!(ajax.contains(&("jakarta.faces.partial.ajax".to_owned(), "true".to_owned())));
    assert!(ajax.contains(&(
        "jakarta.faces.partial.execute".to_owned(),
        "txtCode save".to_owned()
    )));
    assert!(ajax.contains(&("txtCode".to_owned(), "print(1)".to_owned())));
}

#[test]
fn paginator_payload_matches_primefaces_fields_and_rejects_partial_range() {
    let request = PaginatorRequest {
        table_id: "rptbl".to_owned(),
        view_state: "VS2".to_owned(),
        form_marker: "pcform_SUBMIT".to_owned(),
        first: Some(50),
        rows: Some(25),
        render: None,
        events: true,
        table_value: true,
        encode_feature: false,
        extra: vec![("filter".to_owned(), "abc".to_owned())],
    };
    let payload = paginator_payload(&request).expect("paginator payload");
    for expected in [
        ("rptbl_pagination", "true"),
        ("rptbl_skipChildren", "true"),
        ("rptbl_first", "50"),
        ("rptbl_rows", "25"),
        ("jakarta.faces.partial.event", "page"),
        ("jakarta.faces.ViewState", "VS2"),
    ] {
        assert!(
            payload
                .iter()
                .any(|(key, value)| key == expected.0 && value == expected.1)
        );
    }
    let mut invalid = request;
    invalid.rows = None;
    assert_eq!(
        paginator_payload(&invalid),
        Err(HttpError::InvalidPaginator)
    );
}

#[tokio::test]
async fn retries_transient_get_statuses_with_bounded_attempts() {
    let (url, server) = mock_server(vec![
        MockResponse::new(503, ""),
        MockResponse::new(429, ""),
        MockResponse::new(200, "ready"),
    ])
    .await;
    let client = test_client(test_queue(2), 2);
    let response = client
        .get(url, &CancellationToken::new())
        .await
        .expect("GET succeeds after transient responses");
    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(response.text(), Ok("ready"));
    assert_eq!(server.await.expect("mock task").len(), 3);
}

#[tokio::test]
async fn retries_get_transport_failures() {
    let mut disconnected = MockResponse::new(200, "unused");
    disconnected.close_early = true;
    let (url, server) = mock_server(vec![disconnected, MockResponse::new(200, "recovered")]).await;
    let client = test_client(test_queue(2), 1);
    let response = client
        .get(url, &CancellationToken::new())
        .await
        .expect("GET retries a dropped connection");
    assert_eq!(response.text(), Ok("recovered"));
    assert_eq!(server.await.expect("mock task").len(), 2);
}

#[tokio::test]
async fn post_is_sent_once_even_when_server_returns_retryable_status() {
    let (url, server) = mock_server(vec![MockResponse::new(503, "temporary")]).await;
    let client = test_client(test_queue(2), 4);
    let fields = vec![("jakarta.faces.ViewState".to_owned(), "VS".to_owned())];
    let response = client
        .post_form(url, &fields, &CancellationToken::new())
        .await
        .expect("POST response is returned without retry");
    assert_eq!(response.status().as_u16(), 503);
    let requests = server.await.expect("mock task");
    assert_eq!(requests.len(), 1);
    assert!(requests[0].contains("jakarta.faces.ViewState=VS"));
}

#[tokio::test]
async fn same_session_gets_coalesce_and_cookie_store_retains_response_cookie() {
    let mut first = MockResponse::new(200, "one");
    first
        .headers
        .push("Set-Cookie: sid=one; Path=/; HttpOnly".to_owned());
    first.delay = Duration::from_millis(40);
    let (url, server) = mock_server(vec![first, MockResponse::new(200, "two")]).await;
    let queue = test_queue(2);
    let cookie_store = Arc::new(reqwest::cookie::Jar::default());
    let client = HttpClient::with_components(cookie_store, queue, RetryPolicy::default())
        .expect("test client builds");
    let cancel = CancellationToken::new();
    let first_get = client.get(url.clone(), &cancel);
    let second_get = client.get(url.clone(), &cancel);
    let (first_result, second_result) = tokio::join!(first_get, second_get);
    assert_eq!(first_result.expect("first GET").text(), Ok("one"));
    assert_eq!(second_result.expect("coalesced GET").text(), Ok("one"));
    assert_eq!(
        client.get(url, &cancel).await.expect("next GET").text(),
        Ok("two")
    );
    let requests = server.await.expect("mock task");
    assert_eq!(requests.len(), 2);
    assert!(requests[1].to_ascii_lowercase().contains("cookie: sid=one"));
}

#[tokio::test]
async fn queued_request_can_be_cancelled_before_it_reaches_transport() {
    let (url, server) = mock_server(vec![MockResponse::new(200, "ok")]).await;
    let queue = Arc::new(
        RequestQueue::new(RateLimitConfig {
            interval: Duration::from_secs(10),
            burst: 1,
        })
        .expect("valid slow test queue"),
    );
    let client = test_client(queue, 0);
    client
        .get(url.clone(), &CancellationToken::new())
        .await
        .expect("first request uses burst token");
    let cancellation = CancellationToken::new();
    let request = client.get(url, &cancellation);
    tokio::pin!(request);
    tokio::select! {
        _result = &mut request => panic!("request unexpectedly passed the rate queue"),
        () = tokio::time::sleep(Duration::from_millis(5)) => cancellation.cancel(),
    }
    assert!(matches!(request.await, Err(HttpError::Cancelled)));
    assert_eq!(server.await.expect("mock task").len(), 1);
}

#[tokio::test]
async fn in_flight_get_can_be_cancelled() {
    let mut slow = MockResponse::new(200, "late");
    slow.delay = Duration::from_millis(100);
    let (url, server) = mock_server(vec![slow]).await;
    let client = test_client(test_queue(1), 0);
    let cancellation = CancellationToken::new();
    let request = client.get(url, &cancellation);
    tokio::pin!(request);
    tokio::select! {
        _result = &mut request => panic!("request unexpectedly completed before cancel"),
        () = tokio::time::sleep(Duration::from_millis(5)) => cancellation.cancel(),
    }
    assert!(matches!(request.await, Err(HttpError::Cancelled)));
    let _ = server.await.expect("mock task");
}
