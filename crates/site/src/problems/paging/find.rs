//! Locating one problem and fetching a single list page.

use crate::platform::client::SiteClient;
use crate::problems::models::Problem;
use crate::{SiteError, SiteResult};

use super::ProblemPages;

/// Locates a problem by global 0-based index or ProgramID, returning its page ViewState.
pub async fn find_problem(
    client: &SiteClient,
    level: i32,
    category_index: usize,
    track_index: usize,
    set_index: usize,
    problem_index: Option<usize>,
    program_id: Option<u64>,
) -> SiteResult<(Problem, String)> {
    crate::problems::models::exactly_one_selector(problem_index, program_id)?;
    let mut walker =
        ProblemPages::open(client, level, category_index, track_index, set_index).await?;
    let mut position = 0usize;
    while let Some(page) = walker.next_page().await? {
        for problem in &page.items {
            if program_id.is_some() && problem.program_id == program_id {
                return Ok((problem.clone(), page.view_state.clone()));
            }
            if problem_index.is_some() && Some(position) == problem_index {
                return Ok((problem.clone(), page.view_state.clone()));
            }
            position += 1;
        }
    }
    if let Some(id) = program_id {
        Err(SiteError::problems(format!(
            "ProgramID {id} not in this set's list"
        )))
    } else {
        Err(SiteError::problems(format!(
            "problem index {} out of range",
            problem_index.unwrap_or_default()
        )))
    }
}

/// Fetches one 0-based page of a set's problem list.
pub async fn list_problem_page(
    client: &SiteClient,
    level: i32,
    category_index: usize,
    track_index: usize,
    set_index: usize,
    page_index: usize,
) -> SiteResult<Vec<Problem>> {
    let mut walker =
        ProblemPages::open(client, level, category_index, track_index, set_index).await?;
    let mut index = 0usize;
    while let Some(page) = walker.next_page().await? {
        if index == page_index {
            return Ok(page.items);
        }
        index += 1;
    }
    Err(SiteError::problems(format!(
        "page {page_index} out of range"
    )))
}
