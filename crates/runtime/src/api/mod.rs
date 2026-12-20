use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use codedeck_captcha::solve_captcha_png;
use codedeck_core::{
    Attempt, Corpus, CorpusId, Draft, LocalDate, NewAttempt, Page, ProblemSummary, SearchRequest,
    Settings, SiteStatus, Solution, StatementDoc,
};
use tokio::sync::broadcast;

use crate::{ContentStore, JobError, JobEvent, JobId, JobRegistry, JobSnapshot, JsonStateStore};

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

mod errors;

pub use errors::{ApiError, ApiErrorCode};

#[cfg(test)]
mod tests;
