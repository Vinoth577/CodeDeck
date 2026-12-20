use super::*;
use codedeck_core::ContentFile;
use flate2::Compression;
use flate2::write::GzEncoder;
use tar::Builder;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

fn test_bundle(commit: &str, title: &str) -> String {
    let statement = ContentFile {
        path: "statements/1.md".to_owned(),
        contents: format!(
            "---\nprogram_id: 1\nlevel: 2\ntitle: \"{title}\"\nstatus: \"unsolved-authored\"\n---\nBody."
        ),
    };
    serde_json::json!({
        "schema_version": 1,
        "source_commit": commit,
        "statements": [statement],
        "solutions": [],
    })
    .to_string()
}

fn temp_root() -> PathBuf {
    std::env::temp_dir().join(format!(
        "codedeck-content-store-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock after epoch")
            .as_nanos()
    ))
}

fn test_archive() -> Vec<u8> {
    let mut gzip = GzEncoder::new(Vec::new(), Compression::default());
    {
        let mut archive = Builder::new(&mut gzip);
        let contents = b"---\nprogram_id: 1\nlevel: 2\ntitle: \"Refreshed\"\nstatus: \"unsolved-authored\"\n---\nBody.";
        let mut header = tar::Header::new_gnu();
        header
            .set_path("repository/statements/1.md")
            .expect("archive path");
        header.set_size(contents.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        archive
            .append(&header, &contents[..])
            .expect("append statement");
        archive.finish().expect("finish tar");
    }
    gzip.finish().expect("finish gzip")
}

async fn mock_responses(responses: Vec<(String, Vec<u8>)>) -> Url {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind loopback");
    let address = listener.local_addr().expect("listener address");
    let base_url = format!("http://{address}");
    let response_base_url = base_url.clone();
    tokio::spawn(async move {
        for (expected_path, mut body) in responses {
            let (mut stream, _) = listener.accept().await.expect("accept request");
            let mut request = Vec::new();
            let mut buffer = [0; 1024];
            loop {
                let count = stream.read(&mut buffer).await.expect("read request");
                request.extend_from_slice(&buffer[..count]);
                if request.windows(4).any(|window| window == b"\r\n\r\n") {
                    break;
                }
            }
            let request = String::from_utf8(request).expect("request headers");
            assert!(request.starts_with(&format!("GET {expected_path} ")));
            if let Ok(text) = std::str::from_utf8(&body) {
                body = text.replace("__BASE__", &response_base_url).into_bytes();
            }
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream
                .write_all(header.as_bytes())
                .await
                .expect("write headers");
            stream.write_all(&body).await.expect("write body");
        }
    });
    Url::parse(&base_url).expect("mock base URL")
}

#[test]
fn rejects_non_https_remote_urls_and_accepts_loopback_tests() {
    let remote = Url::parse("http://example.com/archive").expect("url");
    let local = Url::parse("http://127.0.0.1:1234/archive").expect("url");
    assert!(ensure_https_or_loopback(&remote).is_err());
    assert!(ensure_https_or_loopback(&local).is_ok());
}

#[test]
fn validates_commit_and_archive_digests() {
    assert!(validate_sha(&"a".repeat(40)).is_ok());
    assert!(validate_sha("abc").is_err());
    assert!(validate_sha256(&"b".repeat(64)).is_ok());
    assert!(validate_sha256("bad").is_err());
}

#[test]
fn loads_latest_valid_snapshot_and_falls_back_after_corruption() {
    let root = temp_root();
    let store = ContentStore::new(&root);
    let first_sha = "a".repeat(40);
    let second_sha = "b".repeat(40);
    store
        .install(first_sha.clone(), test_bundle(&first_sha, "First"))
        .expect("install first");
    store
        .install(second_sha.clone(), test_bundle(&second_sha, "Second"))
        .expect("install second");
    assert_eq!(store.load().expect("latest").source_commit(), second_sha);
    fs::write(
        root.join("snapshots").join(format!("{second_sha}.json")),
        "invalid",
    )
    .expect("corrupt latest snapshot");
    assert_eq!(store.load().expect("fallback").source_commit(), first_sha);
    fs::remove_dir_all(root).expect("cleanup");
}

#[tokio::test]
async fn refresh_verifies_archive_and_activates_a_complete_snapshot() {
    let sha = "b".repeat(40);
    let archive = test_archive();
    let digest = format!("{:x}", Sha256::digest(&archive));
    let base = mock_responses(vec![
        ("/commit".to_owned(), format!(r#"{{"sha":"{sha}"}}"#).into_bytes()),
        (
            format!("/manifest/{sha}"),
            format!(
                r#"{{"schema_version":1,"commit_sha":"{sha}","archive_url":"__BASE__/archive","archive_sha256":"{digest}"}}"#
            )
            .into_bytes(),
        ),
        ("/archive".to_owned(), archive),
    ])
    .await;
    let store_root = temp_root();
    let store = ContentStore::new(&store_root);
    let client = HttpClient::new().expect("HTTP client");
    let config = RefreshConfig {
        latest_commit_url: base.join("commit").expect("commit URL"),
        manifest_url_template: format!("{base}manifest/{{sha}}"),
    };
    let outcome = store
        .refresh(&client, &config, &CancellationToken::new())
        .await
        .expect("refresh snapshot");
    assert_eq!(
        outcome,
        RefreshOutcome::Installed {
            commit_sha: sha.clone()
        }
    );
    let loaded = store.load().expect("load activated corpus");
    assert_eq!(loaded.source_commit(), sha);
    assert_eq!(loaded.problem_count(), 1);
    assert_eq!(loaded.program_id_count(), 1);
    fs::remove_dir_all(store_root).expect("cleanup");
}

#[tokio::test]
async fn archive_hash_mismatch_keeps_the_previous_snapshot_active() {
    let old_sha = "a".repeat(40);
    let latest_sha = "b".repeat(40);
    let archive = test_archive();
    let base = mock_responses(vec![
        (
            "/commit".to_owned(),
            format!(r#"{{"sha":"{latest_sha}"}}"#).into_bytes(),
        ),
        (
            format!("/manifest/{latest_sha}"),
            format!(
                r#"{{"schema_version":1,"commit_sha":"{latest_sha}","archive_url":"__BASE__/archive","archive_sha256":"{}"}}"#,
                "0".repeat(64)
            )
            .into_bytes(),
        ),
        ("/archive".to_owned(), archive),
    ])
    .await;
    let store_root = temp_root();
    let store = ContentStore::new(&store_root);
    store
        .install(old_sha.clone(), test_bundle(&old_sha, "Previous"))
        .expect("install previous snapshot");
    let config = RefreshConfig {
        latest_commit_url: base.join("commit").expect("commit URL"),
        manifest_url_template: format!("{base}manifest/{{sha}}"),
    };
    let result = store
        .refresh(
            &HttpClient::new().expect("HTTP client"),
            &config,
            &CancellationToken::new(),
        )
        .await;
    assert!(
        matches!(result, Err(RefreshError::Remote(reason)) if reason.contains("SHA-256 mismatch"))
    );
    assert_eq!(
        store.load().expect("previous snapshot").source_commit(),
        old_sha
    );
    fs::remove_dir_all(store_root).expect("cleanup");
}
