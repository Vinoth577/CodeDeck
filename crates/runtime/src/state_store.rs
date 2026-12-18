use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use codedeck_core::{
    Attempt, Corpus, CorpusId, Draft, LocalDate, NewAttempt, Page, SearchRequest, SiteStatus,
    StateError, StateMutation, StateRepository, UserState,
};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

struct StoreInner {
    path: PathBuf,
    lock: Mutex<()>,
}

/// JSON-backed product state repository. Clones serialize their own mutations.
#[derive(Clone)]
pub struct JsonStateStore {
    inner: Arc<StoreInner>,
}

impl JsonStateStore {
    /// Opens a JSON state file or creates a logical empty store if it is absent.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, StateError> {
        let store = Self {
            inner: Arc::new(StoreInner {
                path: path.into(),
                lock: Mutex::new(()),
            }),
        };
        store.snapshot()?;
        Ok(store)
    }

    /// Records an attempt and returns the stored record with its generated ID/time.
    pub fn record_attempt(&self, attempt: NewAttempt) -> Result<Attempt, StateError> {
        let state = self.apply(StateMutation::RecordAttempt(attempt))?;
        state
            .attempts
            .last()
            .cloned()
            .ok_or_else(|| StateError::Invalid("recorded attempt was not returned".to_owned()))
    }

    /// Returns attempt history newest first, with ID as a stable tie-breaker.
    pub fn attempts_history(&self, problem_id: &CorpusId) -> Result<Vec<Attempt>, StateError> {
        let mut attempts: Vec<_> = self
            .snapshot()?
            .attempts
            .into_iter()
            .filter(|attempt| &attempt.problem_id == problem_id)
            .collect();
        attempts.sort_by(|left, right| {
            right
                .occurred_at_ms
                .cmp(&left.occurred_at_ms)
                .then_with(|| right.id.cmp(&left.id))
        });
        Ok(attempts)
    }

    pub fn add_bookmark(&self, problem_id: CorpusId) -> Result<(), StateError> {
        self.apply(StateMutation::AddBookmark(problem_id)).map(drop)
    }

    pub fn remove_bookmark(&self, problem_id: CorpusId) -> Result<(), StateError> {
        self.apply(StateMutation::RemoveBookmark(problem_id))
            .map(drop)
    }

    pub fn bookmarks(&self) -> Result<Vec<CorpusId>, StateError> {
        Ok(self.snapshot()?.bookmarks.into_iter().collect())
    }

    pub fn get_note(&self, problem_id: &CorpusId) -> Result<Option<String>, StateError> {
        Ok(self.snapshot()?.notes.get(problem_id).cloned())
    }

    pub fn set_note(&self, problem_id: CorpusId, text: String) -> Result<(), StateError> {
        self.apply(StateMutation::SetNote { problem_id, text })
            .map(drop)
    }

    pub fn get_draft(&self, problem_id: &CorpusId) -> Result<Option<Draft>, StateError> {
        Ok(self.snapshot()?.drafts.get(problem_id).cloned())
    }

    pub fn save_draft(
        &self,
        problem_id: CorpusId,
        language: String,
        code: String,
    ) -> Result<(), StateError> {
        self.apply(StateMutation::SaveDraft {
            problem_id,
            language,
            code,
        })
        .map(drop)
    }

    pub fn delete_draft(&self, problem_id: CorpusId) -> Result<(), StateError> {
        self.apply(StateMutation::DeleteDraft(problem_id)).map(drop)
    }

    pub fn site_status(&self, problem_id: &CorpusId) -> Result<SiteStatus, StateError> {
        Ok(self
            .snapshot()?
            .site_status
            .get(problem_id)
            .copied()
            .unwrap_or(SiteStatus::Unknown))
    }

    pub fn set_site_status(
        &self,
        problem_id: CorpusId,
        status: SiteStatus,
    ) -> Result<(), StateError> {
        self.apply(StateMutation::SetSiteStatus { problem_id, status })
            .map(drop)
    }

    pub fn set_settings(&self, settings: codedeck_core::Settings) -> Result<(), StateError> {
        self.apply(StateMutation::SetSettings(settings)).map(drop)
    }

    pub fn settings(&self) -> Result<codedeck_core::Settings, StateError> {
        Ok(self.snapshot()?.settings)
    }

    pub fn current_streak(&self, today: &LocalDate) -> Result<u32, StateError> {
        Ok(self.snapshot()?.current_streak(today))
    }

    pub fn streak_calendar(
        &self,
        start: &LocalDate,
        end: &LocalDate,
    ) -> Result<Vec<LocalDate>, StateError> {
        Ok(self.snapshot()?.calendar(start, end))
    }

    /// Searches content using the user-status table stored in this local repository.
    pub fn search(
        &self,
        corpus: &Corpus,
        request: &SearchRequest,
    ) -> Result<Page<codedeck_core::ProblemSummary>, StateError> {
        let state = self.snapshot()?;
        corpus
            .search_with_site_status(request, &state.site_status)
            .map_err(|error| StateError::Invalid(error.to_string()))
    }

    fn lock(&self) -> Result<MutexGuard<'_, ()>, StateError> {
        self.inner
            .lock
            .lock()
            .map_err(|_| StateError::Storage("state lock is poisoned".to_owned()))
    }

    fn load_unlocked(&self) -> Result<UserState, StateError> {
        match fs::read(&self.inner.path) {
            Ok(bytes) => {
                let state: UserState = serde_json::from_slice(&bytes)
                    .map_err(|error| StateError::Encoding(error.to_string()))?;
                state.validate()?;
                Ok(state)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(UserState::default()),
            Err(error) => Err(StateError::Storage(error.to_string())),
        }
    }

    fn persist_unlocked(&self, state: &UserState) -> Result<(), StateError> {
        state.validate()?;
        let bytes = serde_json::to_vec_pretty(state)
            .map_err(|error| StateError::Encoding(error.to_string()))?;
        let parent = self
            .inner
            .path
            .parent()
            .filter(|path| !path.as_os_str().is_empty());
        if let Some(parent) = parent {
            fs::create_dir_all(parent).map_err(|error| StateError::Storage(error.to_string()))?;
        }
        let file_name = self
            .inner
            .path
            .file_name()
            .ok_or_else(|| StateError::Storage("state path has no file name".to_owned()))?
            .to_string_lossy();
        let parent = parent.unwrap_or_else(|| Path::new("."));
        let temporary_path = parent.join(format!(
            ".{file_name}.{}.{}.tmp",
            std::process::id(),
            NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed)
        ));
        let write_result = write_new_file(&temporary_path, &bytes)
            .and_then(|()| fs::rename(&temporary_path, &self.inner.path));
        if write_result.is_err() {
            let _ = fs::remove_file(&temporary_path);
        }
        write_result.map_err(|error| StateError::Storage(error.to_string()))
    }
}

impl StateRepository for JsonStateStore {
    fn snapshot(&self) -> Result<UserState, StateError> {
        let _guard = self.lock()?;
        self.load_unlocked()
    }

    fn apply(&self, mutation: StateMutation) -> Result<UserState, StateError> {
        let _guard = self.lock()?;
        let mut state = self.load_unlocked()?;
        match mutation {
            StateMutation::RecordAttempt(input) => {
                let id = state.next_attempt_id;
                state.next_attempt_id = id.checked_add(1).ok_or_else(|| {
                    StateError::Invalid("attempt ID space is exhausted".to_owned())
                })?;
                let attempt = Attempt {
                    id,
                    problem_id: input.problem_id,
                    verdict: input.verdict,
                    runtime_ms: input.runtime_ms,
                    language: input.language,
                    mode: input.mode,
                    occurred_at_ms: now_ms()?,
                    activity_date: input.activity_date.clone(),
                };
                state.active_days.insert(input.activity_date);
                state.attempts.push(attempt);
            }
            StateMutation::AddBookmark(problem_id) => {
                state.bookmarks.insert(problem_id);
            }
            StateMutation::RemoveBookmark(problem_id) => {
                state.bookmarks.remove(&problem_id);
            }
            StateMutation::SetNote { problem_id, text } => {
                if text.is_empty() {
                    state.notes.remove(&problem_id);
                } else {
                    state.notes.insert(problem_id, text);
                }
            }
            StateMutation::SaveDraft {
                problem_id,
                language,
                code,
            } => {
                state.drafts.insert(
                    problem_id,
                    Draft {
                        language,
                        code,
                        updated_at_ms: now_ms()?,
                    },
                );
            }
            StateMutation::DeleteDraft(problem_id) => {
                state.drafts.remove(&problem_id);
            }
            StateMutation::SetSiteStatus { problem_id, status } => {
                if status == SiteStatus::Unknown {
                    state.site_status.remove(&problem_id);
                } else {
                    state.site_status.insert(problem_id, status);
                }
            }
            StateMutation::SetSettings(settings) => state.settings = settings,
        }
        self.persist_unlocked(&state)?;
        Ok(state)
    }
}

fn now_ms() -> Result<u64, StateError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| StateError::Storage(error.to_string()))?
        .as_millis()
        .try_into()
        .map_err(|_| StateError::Storage("system timestamp exceeds u64 milliseconds".to_owned()))
}

fn write_new_file(path: &Path, bytes: &[u8]) -> Result<(), std::io::Error> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use codedeck_core::{Appearance, SearchFacets, SiteStateFilter};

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
}
