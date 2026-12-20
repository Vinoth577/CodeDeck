use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

use codedeck_core::{
    Attempt, Corpus, CorpusId, Draft, LocalDate, NewAttempt, Page, SearchRequest, SiteStatus,
    StateError, StateMutation, StateRepository, UserState,
};

use mutations::{apply_mutation, record_attempt_in};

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
        self.mutate(|state| record_attempt_in(state, attempt))
    }

    /// Loads, mutates and persists while holding both locks.
    fn mutate<T>(
        &self,
        change: impl FnOnce(&mut UserState) -> Result<T, StateError>,
    ) -> Result<T, StateError> {
        let _guard = self.lock()?;
        // Hold the cross-process lock across load -> mutate -> persist so two
        // processes cannot lose each other's updates.
        let _file_lock = self.file_lock()?;
        let mut state = self.load_unlocked()?;
        let outcome = change(&mut state)?;
        self.persist_unlocked(&state)?;
        Ok(outcome)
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
        self.apply(StateMutation::AddBookmark(problem_id))
    }

    pub fn remove_bookmark(&self, problem_id: CorpusId) -> Result<(), StateError> {
        self.apply(StateMutation::RemoveBookmark(problem_id))
    }

    pub fn bookmarks(&self) -> Result<Vec<CorpusId>, StateError> {
        Ok(self.snapshot()?.bookmarks.into_iter().collect())
    }

    pub fn get_note(&self, problem_id: &CorpusId) -> Result<Option<String>, StateError> {
        Ok(self.snapshot()?.notes.get(problem_id).cloned())
    }

    pub fn set_note(&self, problem_id: CorpusId, text: String) -> Result<(), StateError> {
        self.apply(StateMutation::SetNote { problem_id, text })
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
        self.apply(StateMutation::DeleteDraft(problem_id))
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
    }

    pub fn set_settings(&self, settings: codedeck_core::Settings) -> Result<(), StateError> {
        self.apply(StateMutation::SetSettings(settings))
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

    /// Cross-process advisory lock beside the state file.
    fn file_lock(&self) -> Result<codedeck_fs::FileLock, StateError> {
        let mut name = self
            .inner
            .path
            .file_name()
            .unwrap_or_default()
            .to_os_string();
        name.push(".lock");
        let lock_path = self.inner.path.with_file_name(name);
        codedeck_fs::lock_file(&lock_path)
            .map_err(|error| StateError::Storage(format!("cannot lock state file: {error}")))
    }
}

impl StateRepository for JsonStateStore {
    fn snapshot(&self) -> Result<UserState, StateError> {
        let _guard = self.lock()?;
        self.load_unlocked()
    }

    fn apply(&self, mutation: StateMutation) -> Result<(), StateError> {
        self.mutate(|state| apply_mutation(state, mutation))
    }
}

mod file;
mod mutations;

#[cfg(test)]
mod tests;
