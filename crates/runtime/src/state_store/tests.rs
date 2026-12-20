use super::*;
use codedeck_core::{Appearance, SearchFacets, SiteStateFilter};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

fn temporary_file() -> PathBuf {
    std::env::temp_dir().join(format!(
        "codedeck-user-state-{}-{}.json",
        std::process::id(),
        NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed)
    ))
}

fn id(value: &str) -> CorpusId {
    CorpusId::parse(value).expect("corpus ID")
}

#[test]
fn persists_crud_and_reopens_json_state() {
    let path = temporary_file();
    let store = JsonStateStore::open(&path).expect("open empty state");
    let today = LocalDate::parse("2025-06-01").expect("date");
    let attempt = store
        .record_attempt(NewAttempt {
            problem_id: id("123"),
            verdict: "accepted".to_owned(),
            runtime_ms: Some(17),
            language: Some("Python3".to_owned()),
            mode: "practice".to_owned(),
            activity_date: today.clone(),
        })
        .expect("record attempt");
    assert_eq!(attempt.id, 1);
    assert!(attempt.occurred_at_ms > 0);
    store.add_bookmark(id("123")).expect("bookmark");
    store
        .set_note(id("123"), "Remember bounds\ncarefully".to_owned())
        .expect("note");
    store
        .save_draft(id("123"), "Python3".to_owned(), String::new())
        .expect("empty draft");
    store
        .set_site_status(id("123"), SiteStatus::Solved)
        .expect("site state");
    store
        .set_settings(codedeck_core::Settings {
            appearance: Appearance::Dark,
            default_language: Some("Python3".to_owned()),
            daily_reminder_time: Some("08:30".to_owned()),
        })
        .expect("settings");

    let reopened = JsonStateStore::open(&path).expect("reopen state");
    assert_eq!(reopened.attempts_history(&id("123")).unwrap().len(), 1);
    assert_eq!(reopened.bookmarks().unwrap(), vec![id("123")]);
    assert_eq!(
        reopened.get_note(&id("123")).unwrap().as_deref(),
        Some("Remember bounds\ncarefully")
    );
    assert_eq!(reopened.get_draft(&id("123")).unwrap().unwrap().code, "");
    assert_eq!(
        reopened.site_status(&id("123")).unwrap(),
        SiteStatus::Solved
    );
    assert_eq!(reopened.settings().unwrap().appearance, Appearance::Dark);
    assert_eq!(reopened.current_streak(&today).unwrap(), 1);
    fs::remove_file(path).expect("cleanup");
}

#[test]
fn failed_mutation_preserves_previous_state_and_unknown_removes_status() {
    let path = temporary_file();
    let store = JsonStateStore::open(&path).expect("open empty state");
    store
        .set_site_status(id("123"), SiteStatus::Attempted)
        .expect("set attempted");
    let previous = fs::read(&path).expect("read previous state");
    assert!(store.set_note(id("123"), String::new()).is_ok());
    let invalid = store.set_settings(codedeck_core::Settings {
        daily_reminder_time: Some("25:00".to_owned()),
        ..codedeck_core::Settings::default()
    });
    assert!(invalid.is_err());
    assert_eq!(fs::read(&path).expect("read state"), previous);
    store
        .set_site_status(id("123"), SiteStatus::Unknown)
        .expect("clear status");
    assert_eq!(store.site_status(&id("123")).unwrap(), SiteStatus::Unknown);
    fs::remove_file(path).expect("cleanup");
}

#[test]
fn rejects_corrupt_or_unknown_schema_without_overwriting() {
    let path = temporary_file();
    fs::write(&path, "not json").expect("write corrupt state");
    assert!(JsonStateStore::open(&path).is_err());
    assert_eq!(fs::read(&path).expect("preserved bytes"), b"not json");
    let newer = UserState {
        schema_version: 99,
        ..UserState::default()
    };
    fs::write(
        &path,
        serde_json::to_vec(&newer).expect("serialize newer schema"),
    )
    .expect("write newer schema");
    assert!(matches!(
        JsonStateStore::open(&path),
        Err(StateError::UnsupportedVersion(99))
    ));
    fs::remove_file(path).expect("cleanup");
}

#[test]
fn clones_serialize_mutations_without_losing_attempts() {
    let path = temporary_file();
    let store = JsonStateStore::open(&path).expect("open state");
    let mut threads = Vec::new();
    for _ in 0..8 {
        let worker = store.clone();
        threads.push(std::thread::spawn(move || {
            worker
                .record_attempt(NewAttempt {
                    problem_id: id("321"),
                    verdict: "accepted".to_owned(),
                    runtime_ms: None,
                    language: None,
                    mode: "practice".to_owned(),
                    activity_date: LocalDate::parse("2025-06-02").expect("date"),
                })
                .expect("record concurrent attempt")
                .id
        }));
    }
    let mut ids: Vec<_> = threads
        .into_iter()
        .map(|thread| thread.join().expect("worker thread"))
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, (1..=8).collect::<Vec<_>>());
    assert_eq!(store.attempts_history(&id("321")).unwrap().len(), 8);
    fs::remove_file(path).expect("cleanup");
}

#[test]
fn search_uses_saved_site_status_and_unknown_is_not_solved() {
    let path = temporary_file();
    let store = JsonStateStore::open(&path).expect("open state");
    store
        .set_site_status(id("10167"), SiteStatus::Solved)
        .expect("set solved");
    let corpus = Corpus::bundled().expect("bundled corpus");
    let solved = store
        .search(
            &corpus,
            &SearchRequest {
                query: "Intelligent Boy Marks".to_owned(),
                facets: SearchFacets {
                    status: Some(SiteStateFilter::Solved),
                    ..SearchFacets::default()
                },
                page: codedeck_core::PageRequest {
                    page: 0,
                    page_size: 5,
                },
            },
        )
        .expect("search solved");
    assert_eq!(solved.items[0].status, SiteStatus::Solved);
    let not_solved = store
        .search(
            &corpus,
            &SearchRequest {
                query: "Intelligent Boy Marks".to_owned(),
                facets: SearchFacets {
                    status: Some(SiteStateFilter::NotSolved),
                    ..SearchFacets::default()
                },
                page: codedeck_core::PageRequest {
                    page: 0,
                    page_size: 5,
                },
            },
        )
        .expect("search not solved");
    assert!(
        not_solved
            .items
            .iter()
            .all(|item| item.status != SiteStatus::Solved)
    );
    fs::remove_file(path).expect("cleanup");
}
