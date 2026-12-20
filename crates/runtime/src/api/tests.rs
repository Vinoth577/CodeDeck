use std::sync::atomic::{AtomicU64, Ordering};

use codedeck_core::{
    CorpusId, LocalDate, NewAttempt, PageRequest, SearchFacets, SearchRequest, SiteStateFilter,
};

use super::*;
use std::path::PathBuf;

static NEXT_PATH: AtomicU64 = AtomicU64::new(1);

fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "codedeck-api-{name}-{}-{}.json",
        std::process::id(),
        NEXT_PATH.fetch_add(1, Ordering::Relaxed)
    ))
}

fn corpus_id(value: &str) -> CorpusId {
    CorpusId::parse(value).expect("corpus ID")
}

#[test]
fn local_product_api_composes_content_state_and_search() {
    let state_path = temp_path("state");
    let content_root = temp_path("content");
    let api = ProductApi::open(&content_root, &state_path).expect("open API");
    assert_eq!(
        api.corpus_source_commit(),
        "adaf6b6bc099a475ff07a6f95c912d3bbd5a9caf"
    );
    let id = corpus_id("10167");
    assert!(api.statement(&id).is_some());
    assert!(!api.solutions(&id).is_empty());
    api.bookmark_add(id.clone()).expect("bookmark");
    api.note_set(id.clone(), "Check edge cases".to_owned())
        .expect("note");
    api.record_attempt(NewAttempt {
        problem_id: id.clone(),
        verdict: "accepted".to_owned(),
        runtime_ms: Some(22),
        language: Some("Python3".to_owned()),
        mode: "practice".to_owned(),
        activity_date: LocalDate::parse("2025-08-20").expect("date"),
    })
    .expect("attempt");
    api.site_status_set(id.clone(), SiteStatus::Solved)
        .expect("site status");
    let page = api
        .search(&SearchRequest {
            query: "Intelligent Boy Marks".to_owned(),
            facets: SearchFacets {
                status: Some(SiteStateFilter::Solved),
                ..SearchFacets::default()
            },
            page: PageRequest {
                page: 0,
                page_size: 5,
            },
        })
        .expect("search");
    assert_eq!(page.items[0].status, SiteStatus::Solved);
    assert_eq!(api.bookmarks().unwrap(), vec![id.clone()]);
    assert_eq!(
        api.note_get(&id).unwrap().as_deref(),
        Some("Check edge cases")
    );
    assert_eq!(api.attempts_history(&id).unwrap().len(), 1);
    assert_eq!(
        api.streak_current(&LocalDate::parse("2025-08-20").unwrap())
            .unwrap(),
        1
    );
    fs::remove_file(state_path).expect("cleanup state");
    if content_root.exists() {
        fs::remove_dir_all(content_root).expect("cleanup content root");
    }
}

#[test]
fn captcha_api_takes_a_path_and_returns_safe_typed_file_errors() {
    let missing = temp_path("missing");
    let error = solve_captcha_at_path(missing.display().to_string()).unwrap_err();
    assert_eq!(error.code, ApiErrorCode::CaptchaInput);
    assert!(!error.message.contains(&missing.display().to_string()));
    let image_path = temp_path("image");
    fs::write(&image_path, b"not a png").expect("write invalid test image");
    assert_eq!(
        solve_captcha_at_path(image_path.display().to_string()).unwrap(),
        None
    );
    fs::remove_file(image_path).expect("cleanup image");
}

#[test]
fn state_errors_do_not_expose_paths_or_stored_data() {
    let state_path = temp_path("invalid-state");
    fs::write(&state_path, b"private-user-content").expect("write malformed state");
    let content_root = temp_path("invalid-state-content");
    let error = match ProductApi::open(&content_root, &state_path) {
        Ok(_) => panic!("malformed state should fail to open"),
        Err(error) => error,
    };
    assert_eq!(error.code, ApiErrorCode::State);
    assert!(!error.message.contains("private-user-content"));
    assert!(!error.message.contains(&state_path.display().to_string()));
    fs::remove_file(state_path).expect("cleanup invalid state");
}
