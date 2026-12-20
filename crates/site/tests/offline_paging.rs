mod fixtures;

use codedeck_site::{SiteClient, get_problem_detail};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

struct Mock {
    base: String,
    handle: tokio::task::JoinHandle<()>,
    requests: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

fn header_end(req: &[u8]) -> Option<usize> {
    req.windows(4).position(|w| w == b"\r\n\r\n").map(|p| p + 4)
}

fn content_length(req: &[u8]) -> Option<usize> {
    let text = String::from_utf8_lossy(req);
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        if let Some(value) = lower.strip_prefix("content-length:") {
            return value.trim().parse().ok();
        }
    }
    None
}

async fn mock(responses: Vec<(String, String, String)>) -> Mock {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let base = format!("http://{addr}");
    let requests: std::sync::Arc<std::sync::Mutex<Vec<String>>> = std::sync::Arc::default();
    let captured = std::sync::Arc::clone(&requests);
    let handle = tokio::spawn(async move {
        for (method, path, body) in responses {
            let (mut stream, _) = listener.accept().await.expect("accept");
            let mut req = Vec::new();
            let mut buf = [0_u8; 1024];
            loop {
                let n = stream.read(&mut buf).await.expect("read");
                if n == 0 {
                    break;
                }
                req.extend_from_slice(&buf[..n]);
                if req.windows(4).any(|w| w == b"\r\n\r\n") {
                    match content_length(&req) {
                        Some(len) => {
                            let body_start = header_end(&req).unwrap_or(req.len());
                            if req.len() >= body_start + len {
                                break;
                            }
                        }
                        None => break,
                    }
                }
            }
            let text = String::from_utf8_lossy(&req).into_owned();
            captured.lock().expect("requests").push(text.clone());
            let first = text.lines().next().unwrap_or("");
            assert!(
                first.starts_with(&format!("{method} {path} ")),
                "expected {method} {path}, got {first}"
            );
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(resp.as_bytes()).await.expect("write");
        }
    });
    Mock {
        base,
        handle,
        requests,
    }
}

fn partial_table_update(table_id: &str, rows_html: &str, view_state: &str) -> String {
    format!(
        "<partial-response><changes><update id=\"{table_id}\"><![CDATA[{rows_html}]]></update><update id=\"jakarta.faces.ViewState\"><![CDATA[{view_state}]]></update></changes></partial-response>"
    )
}

fn list_page() -> String {
    r#"<form id="pcform" method="post" action="/faces/candidate/codeprogram.xhtml">
<div id="pctbl:0:j_id_5p" class="ui-card ui-widget">
  <b>Problem A (Id-1001)</b><br>
  <button id="pctbl:0:j_id_5w" name="pctbl:0:j_id_5w" type="submit"><span>Solve</span></button>
</div>
<script>PrimeFaces.cw("DataGrid","wg",{id:"pctbl",paginator:{rows:1,rowCount:2}});</script>
<input type="hidden" name="pcform_SUBMIT" value="1">
<input type="hidden" name="jakarta.faces.ViewState" value="VS-LIST-1">
</form>"#
        .to_owned()
}

fn detail_page(program_id: u64, title: &str) -> String {
    format!(
        r#"<form id="code" method="post" action="/faces/candidate/codeprogram.xhtml">
<div id="j_id_6l" class="ui-card ui-widget">
  <div class="ui ribbon label violet">SET</div>
  <div class="ui label circular">ProgramID- {program_id}</div>
  <div class="ui label">{title}</div>
  <p>Statement for {title}.</p>
</div>
<img src="data:image/png;base64,iVBORw0KGgpmYWtlLWNhcHRjaGE=">
<input name="capval" type="text" value="">
<input type="hidden" name="code_SUBMIT" value="1">
<input type="hidden" name="jakarta.faces.ViewState" value="VS-DETAIL">
</form>"#
    )
}

fn nav_and_detail(detail: String, page_one: Option<String>) -> Vec<(String, String, String)> {
    let group = "/faces/candidate/codeprogramgroup.xhtml".to_owned();
    let code = "/faces/candidate/codeprogram.xhtml".to_owned();
    let mut responses = vec![
        (
            "GET".to_owned(),
            "/faces/candidate/codeprogramgroup.xhtml?gt=CODETRACK&lev=2".to_owned(),
            fixtures::CATEGORIES_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            group.clone(),
            fixtures::TRACKS_HTML.to_owned(),
        ),
        ("POST".to_owned(), group, fixtures::SETS_HTML.to_owned()),
        ("POST".to_owned(), code.clone(), list_page()),
    ];
    if let Some(page) = page_one {
        responses.push(("POST".to_owned(), code.clone(), page));
    }
    responses.push(("POST".to_owned(), code, detail));
    responses
}

#[tokio::test]
async fn detail_on_page_zero_posts_before_pagination() {
    let server = mock(nav_and_detail(detail_page(1001, "Problem A"), None)).await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let detail = get_problem_detail(&client, 2, 0, 0, 0, None, Some(1001))
        .await
        .expect("detail");
    assert_eq!(detail.program_id, Some(1001));
    assert_eq!(detail.title, "Problem A");
    assert!(detail.captcha_present);
    server.handle.await.expect("server");
    let requests = server.requests.lock().expect("requests");
    assert_eq!(requests.len(), 5);
    assert!(
        requests[4].contains("pctbl%3A0%3Aj_id_5w") || requests[4].contains("pctbl:0:j_id_5w"),
        "detail POST must click the row button: {}",
        requests[4]
    );
    assert!(requests[4].contains("VS-LIST-1"));
}

#[tokio::test]
async fn detail_on_page_one_uses_paginated_view_state() {
    let page_one_rows = r#"<div id="pctbl:0:j_id_5p" class="ui-card ui-widget">
  <b>Problem B (Id-1002)</b><br>
  <button id="pctbl:0:j_id_5w" name="pctbl:0:j_id_5w" type="submit"><span>Solve</span></button>
</div>"#;
    let update = partial_table_update("pctbl", page_one_rows, "VS-LIST-2");
    let server = mock(nav_and_detail(detail_page(1002, "Problem B"), Some(update))).await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let detail = get_problem_detail(&client, 2, 0, 0, 0, None, Some(1002))
        .await
        .expect("detail");
    assert_eq!(detail.program_id, Some(1002));
    assert_eq!(detail.title, "Problem B");
    assert!(detail.captcha_present);
    server.handle.await.expect("server");
    let requests = server.requests.lock().expect("requests");
    assert_eq!(requests.len(), 6);
    assert!(
        requests[5].contains("pctbl%3A0%3Aj_id_5w") || requests[5].contains("pctbl:0:j_id_5w"),
        "detail POST must click the row button: {}",
        requests[5]
    );
    assert!(requests[5].contains("VS-LIST-2"));
}
