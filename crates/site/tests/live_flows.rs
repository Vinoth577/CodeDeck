mod fixtures;

use codedeck_site::{
    BoardKind, CaptchaOptions, DailyKind, ErrorCode, RunSpec, SiteClient, SolvedKind, fetch_board,
    fetch_code_reports, fetch_mcq_detail, fetch_medals, fetch_score_analysis, fetch_solved,
    fetch_time_questions, get_daily, open_daily, parse_editor, run_solution, save_solution,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

struct Mock {
    base: String,
    handle: tokio::task::JoinHandle<()>,
    requests: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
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
                    if let Some(len) = content_length(&req) {
                        let body_start = header_end(&req).unwrap_or(req.len());
                        if req.len() >= body_start + len {
                            break;
                        }
                    } else {
                        break;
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

fn board(key: &str) -> BoardKind {
    BoardKind::parse(key).expect("board")
}

#[tokio::test]
async fn fetch_mcq_detail_posts_over_mock_http() {
    let server = mock(vec![
        (
            "GET".to_owned(),
            "/faces/candidate/reportcenter.xhtml".to_owned(),
            fixtures::MCQ_LIST_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/reportcenter.xhtml".to_owned(),
            fixtures::MCQ_DETAIL_HTML.to_owned(),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let detail = fetch_mcq_detail(&client, 0).await.expect("detail");
    assert!(
        detail
            .summary_lines
            .iter()
            .any(|line| line.contains("Percentage Score"))
    );
    assert!(!detail.questions.is_empty());
    server.handle.await.expect("server");
}

#[tokio::test]
async fn fetch_time_rows_posts_over_mock_http() {
    let server = mock(vec![
        (
            "GET".to_owned(),
            "/faces/candidate/timeanalysis.xhtml".to_owned(),
            fixtures::TIME_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/timeanalysis.xhtml".to_owned(),
            fixtures::TIME_HTML.to_owned(),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let rows = fetch_time_questions(&client, "0", "30", "0")
        .await
        .expect("time rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].topic, "Topic A");
    server.handle.await.expect("server");
}

#[tokio::test]
async fn get_text_rejects_expired_view_over_mock_http() {
    let server = mock(vec![(
        "GET".to_owned(),
        "/viewexpire.xhtml".to_owned(),
        "<html><body>view expired</body></html>".to_owned(),
    )])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let error = client
        .get_text("/viewexpire.xhtml", "problem page", ErrorCode::Problems)
        .await
        .expect_err("expired view must fail");
    assert_eq!(error.code, ErrorCode::Problems);
    assert!(error.message.contains("expired the view"));
    server.handle.await.expect("server");
}

#[tokio::test]
async fn get_text_rejects_expired_session_over_mock_http() {
    let server = mock(vec![(
        "GET".to_owned(),
        "/faces/candidate/codeprogram.xhtml".to_owned(),
        "<form><input type=\"password\" name=\"j_password\"></form>".to_owned(),
    )])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let error = client
        .get_text(
            "/faces/candidate/codeprogram.xhtml",
            "problem page",
            ErrorCode::Problems,
        )
        .await
        .expect_err("expired session must fail");
    assert_eq!(error.code, ErrorCode::Auth);
    assert!(error.message.contains("session expired"));
    server.handle.await.expect("server");
}

#[tokio::test]
async fn get_text_accepts_logged_in_page_over_mock_http() {
    let server = mock(vec![(
        "GET".to_owned(),
        "/faces/candidate/codeprogram.xhtml".to_owned(),
        "<html><body>Logout</body></html>".to_owned(),
    )])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let text = client
        .get_text(
            "/faces/candidate/codeprogram.xhtml",
            "problem page",
            ErrorCode::Problems,
        )
        .await
        .expect("logged-in page");
    assert!(text.contains("Logout"));
    server.handle.await.expect("server");
}

#[tokio::test]
async fn run_multifib_solution_reports_success_over_mock_http() {
    let server = mock(vec![(
        "POST".to_owned(),
        "/faces/candidate/codeprogram.xhtml".to_owned(),
        partial_table_update("progresspanel", "Test case 1 has passed", "VS-RUN-2"),
    )])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let mut editor = parse_editor(fixtures::MULTIFIB_EDITOR_HTML).expect("editor");
    let blanks = vec!["1".to_owned(); editor.blank_fields.len()];
    let spec = RunSpec {
        code: None,
        blanks: Some(&blanks),
        language: None,
        custom: None,
        timeout_s: 5.0,
        poll_interval_s: 0.0,
    };
    let result = run_solution(&client, &mut editor, &spec)
        .await
        .expect("run");
    assert_eq!(result.polls, 0);
    assert_eq!(result.success, Some(true));
    assert!(result.text.contains("has passed"));
    server.handle.await.expect("server");
}

#[tokio::test]
async fn run_solution_polls_until_terminal_over_mock_http() {
    let server = mock(vec![
        (
            "POST".to_owned(),
            "/faces/candidate/codeprogram.xhtml".to_owned(),
            partial_table_update("progresspanel", "Running test case 1", "VS-RUN-2"),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codeprogram.xhtml".to_owned(),
            partial_table_update("progresspanel", "Test case 2 did not pass", "VS-RUN-3"),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let mut editor = parse_editor(fixtures::MULTIFIB_EDITOR_HTML).expect("editor");
    let blanks = vec!["1".to_owned(); editor.blank_fields.len()];
    let spec = RunSpec {
        code: None,
        blanks: Some(&blanks),
        language: None,
        custom: None,
        timeout_s: 5.0,
        poll_interval_s: 0.0,
    };
    let result = run_solution(&client, &mut editor, &spec)
        .await
        .expect("run");
    assert_eq!(result.polls, 1);
    assert_eq!(result.success, Some(false));
    assert!(result.text.contains("did not pass"));
    server.handle.await.expect("server");
}

#[tokio::test]
async fn save_free_solution_over_mock_http() {
    let server = mock(vec![(
        "POST".to_owned(),
        "/faces/candidate/codeprogram.xhtml".to_owned(),
        partial_table_update("srmsg", "Code saved successfully", "VS-SAVE-2"),
    )])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let mut editor = parse_editor(fixtures::FREE_EDITOR_HTML).expect("editor");
    let message = save_solution(&client, &mut editor, "int main(){return 0;}", None)
        .await
        .expect("save");
    assert_eq!(message, "Code saved successfully");
    server.handle.await.expect("server");
}

#[tokio::test]
async fn fetch_code_reports_pages_over_mock_http() {
    let page2 = "<div>SECOND TEST</div><div>(ScheduleId- 789)(Id-012)</div>\
<div>2-Jan-2026 08:00</div><div>to</div><div>2-Jan-2026 16:00</div>";
    let server = mock(vec![
        (
            "GET".to_owned(),
            "/faces/candidate/codereportcenter.xhtml".to_owned(),
            fixtures::CODE_PAGE_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codereportcenter.xhtml".to_owned(),
            partial_table_update("tbl", page2, "VS-CODE-2"),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codereportcenter.xhtml".to_owned(),
            partial_table_update("tbl", "", "VS-CODE-3"),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let rows = fetch_code_reports(&client, false).await.expect("reports");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].name, "FAKE CODE TEST");
    assert_eq!(rows[1].name, "SECOND TEST");
    assert_eq!(rows[1].schedule_id, "789");
    assert_eq!(rows[1].test_id, "012");
    server.handle.await.expect("server");
}

#[tokio::test]
async fn fetch_code_reports_with_summaries_presses_each_row_button() {
    let page2 = "<div>FAKE CODE TEST TWO (ScheduleId- 789)(Id- 101)</div>\
<div>2-Jan-2026 08:00</div><div>to</div><div>2-Jan-2026 16:00</div>\
<button id=\"tbl:1:j_id_3y\" name=\"tbl:1:j_id_3y\" type=\"submit\">View</button>";
    let server = mock(vec![
        (
            "GET".to_owned(),
            "/faces/candidate/codereportcenter.xhtml".to_owned(),
            fixtures::CODE_PAGE_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codereportcenter.xhtml".to_owned(),
            fixtures::CODE_SUMMARY_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codereportcenter.xhtml".to_owned(),
            partial_table_update("tbl", page2, "VS-CODE-2"),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codereportcenter.xhtml".to_owned(),
            fixtures::CODE_SUMMARY_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codereportcenter.xhtml".to_owned(),
            partial_table_update("tbl", "", "VS-CODE-3"),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let rows = fetch_code_reports(&client, true).await.expect("reports");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].summary.as_ref().expect("summary").total, 5);
    assert_eq!(rows[1].summary.as_ref().expect("summary").total, 5);
    server.handle.await.expect("server");
    let requests = server.requests.lock().expect("requests");
    assert!(requests[1].contains("tbl%3A0%3Aj_id_3y"));
    assert!(requests[3].contains("tbl%3A1%3Aj_id_3y"));
}

#[tokio::test]
async fn fetch_score_analysis_over_mock_http() {
    let server = mock(vec![(
        "GET".to_owned(),
        "/faces/candidate/scoreanalysis.xhtml".to_owned(),
        fixtures::SCORE_HTML.to_owned(),
    )])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let score = fetch_score_analysis(&client).await.expect("score");
    assert!(!score.topics.is_empty());
    server.handle.await.expect("server");
}

#[tokio::test]
async fn fetch_board_single_page_over_mock_http() {
    let server = mock(vec![(
        "GET".to_owned(),
        "/faces/candidate/leaderboardtest.xhtml?RT=codetest".to_owned(),
        fixtures::BOARD_PAGE_HTML.to_owned(),
    )])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let board = fetch_board(&client, board("code"), Some(0), 100)
        .await
        .expect("board");
    assert_eq!(board.board, "code");
    assert_eq!(board.pages_fetched, 1);
    assert_eq!(board.entries.len(), 2);
    assert_eq!(board.entries[0].name, "USER ONE");
    server.handle.await.expect("server");
}

#[tokio::test]
async fn fetch_medals_summary_over_mock_http() {
    let server = mock(vec![(
        "GET".to_owned(),
        "/faces/ui/reputation.xhtml".to_owned(),
        fixtures::MEDALS_PAGE_HTML.to_owned(),
    )])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let medals = fetch_medals(&client, None, false, None, 50)
        .await
        .expect("medals");
    assert_eq!(medals.own.gold, 1);
    assert_eq!(medals.own.silver, 2);
    assert_eq!(medals.own.bronze, 95);
    assert!(medals.students.is_empty());
    server.handle.await.expect("server");
}

fn partial_table_update(table_id: &str, rows_html: &str, view_state: &str) -> String {
    format!(
        "<?xml version='1.0' encoding='UTF-8'?><partial-response><changes>\
<update id=\"{table_id}\"><![CDATA[{rows_html}]]></update>\
<update id=\"jakarta.faces.ViewState\"><![CDATA[{view_state}]]></update>\
</changes></partial-response>"
    )
}

fn board_rows(start: usize, count: usize) -> String {
    let rows: Vec<String> = (start..start + count)
        .map(|i| {
            format!(
                "<tr data-ri=\"{i}\"><td>USER {i}</td><td>CSE</td><td>{i}</td><td><span>{i}</span></td></tr>"
            )
        })
        .collect();
    format!("<table><tbody>{}</tbody></table>", rows.join(""))
}

fn board_page(rows: &str) -> String {
    format!(
        "<html><body><form id=\"status\" method=\"post\" action=\"/faces/candidate/leaderboardtest.xhtml?RT=codetest\">\
<input type=\"hidden\" name=\"status_SUBMIT\" value=\"1\">\
<input type=\"hidden\" name=\"jakarta.faces.ViewState\" value=\"VS-BOARD\">\
</form>{rows}</body></html>"
    )
}

#[tokio::test]
async fn fetch_board_all_pages_posts_over_mock_http() {
    let server = mock(vec![
        (
            "GET".to_owned(),
            "/faces/candidate/leaderboardtest.xhtml?RT=codetest".to_owned(),
            board_page(&board_rows(0, 100)),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/leaderboardtest.xhtml?RT=codetest".to_owned(),
            partial_table_update("statustbl", &board_rows(100, 100), "VS-BOARD-2"),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/leaderboardtest.xhtml?RT=codetest".to_owned(),
            partial_table_update("statustbl", "", "VS-BOARD-3"),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let board = fetch_board(&client, board("code"), None, 100)
        .await
        .expect("board");
    assert_eq!(board.pages_fetched, 2);
    assert_eq!(board.entries.len(), 200);
    assert_eq!(board.entries[100].rank, 101);
    server.handle.await.expect("server");
}

#[tokio::test]
async fn board_missing_table_update_fails() {
    let url = "/faces/candidate/leaderboardtest.xhtml?RT=codetest".to_owned();
    let server = mock(vec![
        (
            "GET".to_owned(),
            url.clone(),
            fixtures::BOARD_PAGE_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            url,
            partial_table_update("someOtherTable", "x", "VS-BOARD-2"),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let error = fetch_board(&client, board("code"), Some(1), 100)
        .await
        .expect_err("a missing table update must not look like an empty page");
    assert_eq!(error.code, ErrorCode::Partial);
    assert!(error.message.contains("statustbl"));
    server.handle.await.expect("server");
}

#[tokio::test]
async fn fetch_daily_board_over_mock_http() {
    let server = mock(vec![(
        "GET".to_owned(),
        "/faces/candidate/leaderboarddailychallenge.xhtml?RT=DAILYCHALLENGE".to_owned(),
        fixtures::DAILY_BOARD_PAGE_HTML.to_owned(),
    )])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let board = fetch_board(&client, board("dailychallenge"), Some(0), 100)
        .await
        .expect("board");
    assert_eq!(board.board, "dailychallenge");
    assert_eq!(board.entries.len(), 2);
    assert_eq!(board.entries[0].name, "DAILY ONE");
    assert_eq!(board.entries[0].registration, "COLLEGE A");
    server.handle.await.expect("server");
}

#[tokio::test]
async fn fetch_board_rejects_non_default_rows() {
    let client = SiteClient::new(Some("http://127.0.0.1:9")).expect("client");
    let error = fetch_board(&client, board("code"), Some(0), 50)
        .await
        .expect_err("rows must be 100");
    assert_eq!(error.code, ErrorCode::Leaderboard);
    assert!(error.message.contains("rows must be 100"));
}

#[tokio::test]
async fn board_redirect_partial_reports_expired_view() {
    let server = mock(vec![
        (
            "GET".to_owned(),
            "/faces/candidate/leaderboardtest.xhtml?RT=codetest".to_owned(),
            fixtures::BOARD_PAGE_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/leaderboardtest.xhtml?RT=codetest".to_owned(),
            "<partial-response><redirect url=\"/viewexpire.xhtml\"></partial-response>".to_owned(),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let error = fetch_board(&client, board("code"), Some(1), 100)
        .await
        .expect_err("redirect must fail");
    assert_eq!(error.code, ErrorCode::Partial);
    assert!(error.message.contains("expired the view (redirect)"));
    server.handle.await.expect("server");
}

#[tokio::test]
async fn list_problem_page_posts_pagination_over_mock_http() {
    let list_page1 = r#"
<form id="pcform" method="post" action="/faces/candidate/codeprogram.xhtml">
<div id="pctbl:0:j_id_5p" class="ui-card ui-widget">
  <b>Problem A (Id-1001)</b><br>
  Solved By <span class="ui label circular">10</span> Users<br>
  <button id="pctbl:0:j_id_5w" name="pctbl:0:j_id_5w" type="submit"><span>Solve</span></button>
</div>
<script>PrimeFaces.cw("DataGrid","wg",{id:"pctbl",paginator:{id:"pctbl_paginator",rows:1,rowCount:2}});</script>
<input type="hidden" name="pcform_SUBMIT" value="1">
<input type="hidden" name="jakarta.faces.ViewState" value="VS-LIST-1">
</form>
"#;
    let page2_rows = r#"<div id="pctbl:0:j_id_5p" class="ui-card ui-widget">
  <b>Problem B (Id-1002)</b><br>
  Solved By <span class="ui label circular">20</span> Users<br>
  <button id="pctbl:0:j_id_5w" name="pctbl:0:j_id_5w" type="submit"><span>Solve</span></button>
</div>"#;
    let server = mock(vec![
        (
            "GET".to_owned(),
            "/faces/candidate/codeprogramgroup.xhtml?gt=CODETRACK&lev=2".to_owned(),
            fixtures::CATEGORIES_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codeprogramgroup.xhtml".to_owned(),
            fixtures::TRACKS_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codeprogramgroup.xhtml".to_owned(),
            fixtures::SETS_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codeprogram.xhtml".to_owned(),
            list_page1.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codeprogram.xhtml".to_owned(),
            partial_table_update("pctbl", page2_rows, "VS-LIST-2"),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let problems = codedeck_site::list_problem_page(&client, 2, 0, 0, 0, 1)
        .await
        .expect("problems");
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].title, "Problem B");
    assert_eq!(problems[0].program_id, Some(1002));
    server.handle.await.expect("server");
}

#[tokio::test]
async fn list_problems_mock_http_walks_nav_chain() {
    // level 2: GET categories, POST category -> tracks, POST track -> sets, POST set -> list
    let server = mock(vec![
        (
            "GET".to_owned(),
            "/faces/candidate/codeprogramgroup.xhtml?gt=CODETRACK&lev=2".to_owned(),
            fixtures::CATEGORIES_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codeprogramgroup.xhtml".to_owned(),
            fixtures::TRACKS_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codeprogramgroup.xhtml".to_owned(),
            fixtures::SETS_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codeprogram.xhtml".to_owned(),
            fixtures::LIST_HTML.to_owned(),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let problems = codedeck_site::list_problems(&client, 2, 0, 0, 0, None)
        .await
        .expect("problems");
    assert_eq!(problems.len(), 2);
    assert_eq!(problems[0].title, "Recursive Function - print1ToN");
    assert_eq!(problems[0].program_id, Some(9862));
    server.handle.await.expect("server");
}

#[tokio::test]
async fn fetch_medals_rejects_expired_session_over_mock_http() {
    let server = mock(vec![(
        "GET".to_owned(),
        "/faces/ui/reputation.xhtml".to_owned(),
        "<form><input type=\"password\" name=\"j_password\"></form>".to_owned(),
    )])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let error = fetch_medals(&client, None, false, None, 50)
        .await
        .expect_err("expired session must fail, not print zero medals");
    assert_eq!(error.code, ErrorCode::Auth);
    server.handle.await.expect("server");
}

#[tokio::test]
async fn fetch_medals_students_page_posts_over_mock_http() {
    let rows = "<tr data-ri=\"0\"><td>PAGE USER\nCSE\n999</td><td><table class=\"ui-noborder\"><tbody><tr><td>1/10</td><td>2</td><td>3</td><td>4</td><td>5</td></tr></tbody></table></td></tr>";
    let server = mock(vec![
        (
            "GET".to_owned(),
            "/faces/ui/reputation.xhtml".to_owned(),
            fixtures::MEDALS_PAGE_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/ui/reputation.xhtml".to_owned(),
            partial_table_update("rptbl", rows, "VS-MEDALS-2"),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let medals = fetch_medals(&client, None, true, Some(0), 50)
        .await
        .expect("medals");
    assert_eq!(medals.students.len(), 1);
    assert_eq!(medals.students[0].name, "PAGE USER");
    assert_eq!(medals.students[0].registration, "999");
    server.handle.await.expect("server");
}

#[tokio::test]
async fn save_daily_solution_posts_generated_code_field() {
    let path = "/faces/candidate/dailychallenge.xhtml".to_owned();
    let server = mock(vec![
        (
            "POST".to_owned(),
            path.clone(),
            partial_table_update("srmsg", "", "VS-DAILY-2"),
        ),
        (
            "POST".to_owned(),
            path,
            partial_table_update("srmsg", "Code saved successfully", "VS-DAILY-3"),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let mut editor = parse_editor(fixtures::DAILY_EDITOR_HTML).expect("editor");
    let message = save_solution(
        &client,
        &mut editor,
        "#include<stdio.h>\nint main(){}",
        None,
    )
    .await
    .expect("save");
    assert_eq!(message, "Code saved successfully");
    server.handle.await.expect("server");
    let requests = server.requests.lock().expect("requests");
    assert_eq!(requests.len(), 2);
    for request in requests.iter() {
        assert!(
            request.contains("nzqydny1797758772869"),
            "generated code field must be posted: {request}"
        );
        assert!(!request.contains("txtCode"), "txtCode must not be posted");
    }
}

#[tokio::test]
async fn run_daily_solution_posts_generated_code_field() {
    let path = "/faces/candidate/dailychallenge.xhtml".to_owned();
    let server = mock(vec![
        (
            "POST".to_owned(),
            path.clone(),
            partial_table_update("progresspanel", "Please wait...", "VS-DAILY-2"),
        ),
        (
            "POST".to_owned(),
            path,
            partial_table_update(
                "progresspanel",
                "Great! Your code has passed. SUCCESS",
                "VS-DAILY-3",
            ),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let mut editor = parse_editor(fixtures::DAILY_EDITOR_HTML).expect("editor");
    let spec = RunSpec {
        code: Some("#include<stdio.h>\nint main(){}"),
        blanks: None,
        language: None,
        custom: None,
        timeout_s: 5.0,
        poll_interval_s: 0.0,
    };
    let result = run_solution(&client, &mut editor, &spec)
        .await
        .expect("run");
    assert_eq!(result.success, Some(true));
    server.handle.await.expect("server");
    let requests = server.requests.lock().expect("requests");
    for request in requests.iter() {
        assert!(
            request.contains("nzqydny1797758772869"),
            "generated code field must be posted: {request}"
        );
    }
}

#[tokio::test]
async fn open_daily_captcha_unlocks_over_mock_http() {
    let server = mock(vec![
        (
            "GET".to_owned(),
            "/faces/candidate/dailychallenge.xhtml?k=DC".to_owned(),
            fixtures::DAILY_DETAIL_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/dailychallenge.xhtml".to_owned(),
            fixtures::DAILY_EDITOR_HTML.to_owned(),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let options = CaptchaOptions {
        answer: Some(48),
        captcha_out: None,
        captcha_dir: None,
    };
    let editor = open_daily(&client, DailyKind::parse("DC").expect("kind"), &options)
        .await
        .expect("editor");
    assert_eq!(editor.kind, "free");
    assert_eq!(editor.code_field.as_deref(), Some("nzqydny1797758772869"));
    assert_eq!(editor.save_button.as_deref(), Some("j_id_98"));
    assert_eq!(editor.run_button.as_deref(), Some("j_id_99"));
    server.handle.await.expect("server");
}

#[tokio::test]
async fn open_daily_completed_refuses_over_mock_http() {
    let server = mock(vec![(
        "GET".to_owned(),
        "/faces/candidate/dailychallenge.xhtml?k=DT".to_owned(),
        fixtures::DAILY_COMPLETED_HTML.to_owned(),
    )])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let options = CaptchaOptions {
        answer: Some(1),
        captcha_out: None,
        captcha_dir: None,
    };
    let error = open_daily(&client, DailyKind::parse("DT").expect("kind"), &options)
        .await
        .expect_err("completed must refuse");
    assert_eq!(error.code, ErrorCode::Daily);
    assert!(error.message.contains("already completed"));
    assert_eq!(error.details.expect("details")["kind"], "DT");
    server.handle.await.expect("server");
}

#[tokio::test]
async fn daily_gate_propagates_over_mock_http() {
    let server = mock(vec![(
        "GET".to_owned(),
        "/faces/candidate/dailychallenge.xhtml?k=DC".to_owned(),
        fixtures::DAILY_GATE_HTML.to_owned(),
    )])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let error = get_daily(&client, DailyKind::parse("DC").expect("kind"))
        .await
        .expect_err("gate must fail");
    assert_eq!(error.code, ErrorCode::Daily);
    assert!(error.message.contains("solved 512/600"));
    server.handle.await.expect("server");
}

#[tokio::test]
async fn daily_solve_runs_through_generated_field_over_mock_http() {
    let path = "/faces/candidate/dailychallenge.xhtml".to_owned();
    let server = mock(vec![
        (
            "GET".to_owned(),
            format!("{path}?k=DC"),
            fixtures::DAILY_DETAIL_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            path.clone(),
            fixtures::DAILY_EDITOR_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            path.clone(),
            partial_table_update("progresspanel", "Please wait...", "VS-DAILY-2"),
        ),
        (
            "POST".to_owned(),
            path,
            partial_table_update(
                "progresspanel",
                "Great! Your code has passed. SUCCESS",
                "VS-DAILY-3",
            ),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let options = CaptchaOptions {
        answer: Some(48),
        captcha_out: None,
        captcha_dir: None,
    };
    let mut editor = open_daily(&client, DailyKind::parse("DC").expect("kind"), &options)
        .await
        .expect("editor");
    let spec = RunSpec {
        code: Some("int main(){}"),
        blanks: None,
        language: None,
        custom: None,
        timeout_s: 5.0,
        poll_interval_s: 0.0,
    };
    let result = run_solution(&client, &mut editor, &spec)
        .await
        .expect("run");
    assert_eq!(result.success, Some(true));
    server.handle.await.expect("server");
}

#[tokio::test]
async fn level1_list_reuses_the_course_page_over_mock_http() {
    let lesson = r#"
<form id="code" method="post" action="/faces/candidate/tutorprogramsummary.xhtml">
<div class="ui label circular">ProgramID- 1626</div>
<div class="ui label">Primitive Data Types - char</div>
<p>Declare a char variable.</p>
<input type="hidden" name="code_SUBMIT" value="1">
<input type="hidden" name="jakarta.faces.ViewState" value="VS-LESSON">
</form>
"#;
    let server = mock(vec![
        (
            "GET".to_owned(),
            "/faces/candidate/codeprogramgroup.xhtml?gt=CODETUTOR".to_owned(),
            fixtures::CATEGORIES_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codeprogramgroup.xhtml".to_owned(),
            fixtures::TRACKS_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/codeprogramgroup.xhtml".to_owned(),
            fixtures::COURSE_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/tutorprogram.xhtml".to_owned(),
            lesson.to_owned(),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let problems = codedeck_site::list_problems(&client, 1, 0, 0, 0, None)
        .await
        .expect("problems");
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].title, "J-H001 Primitive Data Types");
    server.handle.await.expect("server");
    // One course-page GET: the chapter open reuses it (4 requests, not 5).
    assert_eq!(server.requests.lock().expect("requests").len(), 4);
}

#[tokio::test]
async fn fetch_solved_posts_over_mock_http() {
    let server = mock(vec![
        (
            "GET".to_owned(),
            "/faces/candidate/viewsolved.xhtml".to_owned(),
            fixtures::SOLVED_PAGE_HTML.to_owned(),
        ),
        (
            "POST".to_owned(),
            "/faces/candidate/viewsolved.xhtml".to_owned(),
            fixtures::SOLVED_TRACKS_HTML.to_owned(),
        ),
    ])
    .await;
    let client = SiteClient::new(Some(&server.base)).expect("client");
    let solved = fetch_solved(&client, SolvedKind::Tracks)
        .await
        .expect("solved");
    assert_eq!(solved.kind, "tracks");
    assert_eq!(solved.total, Some(121));
    assert_eq!(solved.rows.len(), 2);
    assert_eq!(solved.rows[0].title, "Backtracking SET - 001");
    server.handle.await.expect("server");
}
