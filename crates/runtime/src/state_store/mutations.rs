use std::time::{SystemTime, UNIX_EPOCH};

use codedeck_core::{Attempt, Draft, NewAttempt, SiteStatus, StateError, StateMutation, UserState};

/// Applies one mutation in place.
pub(super) fn apply_mutation(
    state: &mut UserState,
    mutation: StateMutation,
) -> Result<(), StateError> {
    match mutation {
        StateMutation::RecordAttempt(input) => {
            record_attempt_in(state, input)?;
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
    Ok(())
}

/// Appends one attempt and returns the stored record.
pub(super) fn record_attempt_in(
    state: &mut UserState,
    input: NewAttempt,
) -> Result<Attempt, StateError> {
    let id = state.next_attempt_id;
    state.next_attempt_id = id
        .checked_add(1)
        .ok_or_else(|| StateError::Invalid("attempt ID space is exhausted".to_owned()))?;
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
    state.attempts.push(attempt.clone());
    Ok(attempt)
}

fn now_ms() -> Result<u64, StateError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| StateError::Storage(error.to_string()))?
        .as_millis()
        .try_into()
        .map_err(|_| StateError::Storage("system timestamp exceeds u64 milliseconds".to_owned()))
}
