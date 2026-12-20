use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use codedeck_captcha::solve_captcha_png;
use codedeck_core::{
    Attempt, Corpus, CorpusId, Draft, LocalDate, NewAttempt, Page, ProblemSummary, SearchRequest,
    Settings, SiteStatus, Solution, StateError, StatementDoc,
};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::{ContentStore, JobError, JobEvent, JobId, JobRegistry, JobSnapshot, JsonStateStore};

/// Stable error categories crossing the Product API/FFI boundary.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApiErrorCode {
    Content,
    State,
    Jobs,
    CaptchaInput,
    InvalidInput,
}

/// Non-secret error returned by the Product API.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, thiserror::Error)]
#[error("{message}")]
pub struct ApiError {
    pub code: ApiErrorCode,
    pub message: String,
}

impl ApiError {
    fn content() -> Self {
        Self {
            code: ApiErrorCode::Content,
            message: "the local corpus could not be loaded".to_owned(),
        }
    }

    fn captcha_input() -> Self {
        Self {
            code: ApiErrorCode::CaptchaInput,
            message: "the captcha image path could not be read".to_owned(),
        }
    }
}

impl From<StateError> for ApiError {
    fn from(error: StateError) -> Self {
        let message = match error {
            StateError::Storage(_) => "local state storage is unavailable",
            StateError::Encoding(_) => "local state data is invalid",
            StateError::UnsupportedVersion(_) => "local state version is unsupported",
            StateError::Invalid(_) | StateError::InvalidActivityDate(_) => {
                "the requested state operation is invalid"
            }
        };
        Self {
            code: ApiErrorCode::State,
            message: message.to_owned(),
        }
    }
}

impl From<JobError> for ApiError {
    fn from(error: JobError) -> Self {
        Self {
            code: ApiErrorCode::Jobs,
            message: error.to_string(),
        }
    }
}

struct ProductInner {
    corpus: Corpus,
    state: JsonStateStore,
    jobs: JobRegistry,
}

/// Opaque Rust-owned Product API handle for later `flutter_rust_bridge` generation.
#[derive(Clone)]
pub struct ProductApi {
    inner: Arc<ProductInner>,
}

impl ProductApi {
    /// Opens the active content snapshot and JSON user-state file.
    pub fn open(
        content_root: impl Into<PathBuf>,
        state_path: impl Into<PathBuf>,
    ) -> Result<Self, ApiError> {
        let corpus = ContentStore::new(content_root)
            .load()
            .map_err(|_| ApiError::content())?;
        let state = JsonStateStore::open(state_path)?;
        Ok(Self::from_parts(corpus, state, JobRegistry::new()))
    }

    /// Composes already-opened Rust services for hosts and offline integration tests.
    #[must_use]
    pub fn from_parts(corpus: Corpus, state: JsonStateStore, jobs: JobRegistry) -> Self {
        Self {
            inner: Arc::new(ProductInner {
                corpus,
                state,
                jobs,
            }),
        }
    }

    pub fn search(&self, request: &SearchRequest) -> Result<Page<ProblemSummary>, ApiError> {
        if request.page.page_size == 0 {
            return Err(ApiError {
                code: ApiErrorCode::InvalidInput,
                message: "page_size must be at least 1".to_owned(),
            });
        }
        self.inner
            .state
            .search(&self.inner.corpus, request)
            .map_err(Into::into)
    }

    #[must_use]
    pub fn statement(&self, id: &CorpusId) -> Option<StatementDoc> {
        self.inner.corpus.statement(id).cloned()
    }

    #[must_use]
    pub fn solutions(&self, id: &CorpusId) -> Vec<Solution> {
        self.inner.corpus.solutions(id).to_vec()
    }

    #[must_use]
    pub fn corpus_source_commit(&self) -> &str {
        self.inner.corpus.source_commit()
    }

    pub fn record_attempt(&self, attempt: NewAttempt) -> Result<Attempt, ApiError> {
        self.inner.state.record_attempt(attempt).map_err(Into::into)
    }

    pub fn attempts_history(&self, problem_id: &CorpusId) -> Result<Vec<Attempt>, ApiError> {
        self.inner
            .state
            .attempts_history(problem_id)
            .map_err(Into::into)
    }

    pub fn bookmark_add(&self, problem_id: CorpusId) -> Result<(), ApiError> {
        self.inner
            .state
            .add_bookmark(problem_id)
            .map_err(Into::into)
    }

    pub fn bookmark_remove(&self, problem_id: CorpusId) -> Result<(), ApiError> {
        self.inner
            .state
            .remove_bookmark(problem_id)
            .map_err(Into::into)
    }

    pub fn bookmarks(&self) -> Result<Vec<CorpusId>, ApiError> {
        self.inner.state.bookmarks().map_err(Into::into)
    }

    pub fn note_get(&self, problem_id: &CorpusId) -> Result<Option<String>, ApiError> {
        self.inner.state.get_note(problem_id).map_err(Into::into)
    }

    pub fn note_set(&self, problem_id: CorpusId, text: String) -> Result<(), ApiError> {
        self.inner
            .state
            .set_note(problem_id, text)
            .map_err(Into::into)
    }

    pub fn draft_get(&self, problem_id: &CorpusId) -> Result<Option<Draft>, ApiError> {
        self.inner.state.get_draft(problem_id).map_err(Into::into)
    }

    pub fn draft_save(
        &self,
        problem_id: CorpusId,
        language: String,
        code: String,
    ) -> Result<(), ApiError> {
        self.inner
            .state
            .save_draft(problem_id, language, code)
            .map_err(Into::into)
    }

    pub fn draft_delete(&self, problem_id: CorpusId) -> Result<(), ApiError> {
        self.inner
            .state
            .delete_draft(problem_id)
            .map_err(Into::into)
    }

    pub fn site_status(&self, problem_id: &CorpusId) -> Result<SiteStatus, ApiError> {
        self.inner.state.site_status(problem_id).map_err(Into::into)
    }

    pub fn site_status_set(
        &self,
        problem_id: CorpusId,
        status: SiteStatus,
    ) -> Result<(), ApiError> {
        self.inner
            .state
            .set_site_status(problem_id, status)
            .map_err(Into::into)
    }

    pub fn settings(&self) -> Result<Settings, ApiError> {
        self.inner.state.settings().map_err(Into::into)
    }

    pub fn settings_set(&self, settings: Settings) -> Result<(), ApiError> {
        self.inner.state.set_settings(settings).map_err(Into::into)
    }

    pub fn streak_current(&self, today: &LocalDate) -> Result<u32, ApiError> {
        self.inner.state.current_streak(today).map_err(Into::into)
    }

    pub fn streak_calendar(
        &self,
        start: &LocalDate,
        end: &LocalDate,
    ) -> Result<Vec<LocalDate>, ApiError> {
        self.inner
            .state
            .streak_calendar(start, end)
            .map_err(Into::into)
    }

    pub fn jobs_list(&self) -> Result<Vec<JobSnapshot>, ApiError> {
        self.inner.jobs.list().map_err(Into::into)
    }

    pub fn job_status(&self, id: JobId) -> Result<Option<JobSnapshot>, ApiError> {
        self.inner.jobs.status(id).map_err(Into::into)
    }

    pub fn job_cancel(&self, id: JobId) -> Result<bool, ApiError> {
        self.inner.jobs.cancel(id).map_err(Into::into)
    }

    #[must_use]
    pub fn jobs_subscribe(&self) -> broadcast::Receiver<JobEvent> {
        self.inner.jobs.subscribe()
    }
}

/// Solves a PNG captcha from a path. Image bytes do not cross the Product API boundary.
pub fn solve_captcha_at_path(path: String) -> Result<Option<u32>, ApiError> {
    let bytes = fs::read(path).map_err(|_| ApiError::captcha_input())?;
    Ok(solve_captcha_png(&bytes))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use codedeck_core::{
        CorpusId, LocalDate, NewAttempt, PageRequest, SearchFacets, SearchRequest, SiteStateFilter,
    };

    use super::*;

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
}
