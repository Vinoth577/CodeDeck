//! Collecting every page of a problem list.

use std::collections::HashSet;

use crate::SiteResult;
use crate::platform::client::SiteClient;
use crate::problems::models::Problem;

use super::ProblemPages;

pub async fn list_all_problems(
    client: &SiteClient,
    level: i32,
    category_index: usize,
    track_index: usize,
    set_index: usize,
) -> SiteResult<Vec<Problem>> {
    let mut walker =
        ProblemPages::open(client, level, category_index, track_index, set_index).await?;
    collect_all(&mut walker).await
}

/// All problems from an already-fetched problem-list page, across its pages.
pub async fn list_all_problems_from_list(
    client: &SiteClient,
    html: String,
) -> SiteResult<Vec<Problem>> {
    let mut walker = ProblemPages::from_list_html(client, html)?;
    collect_all(&mut walker).await
}

async fn collect_all(walker: &mut ProblemPages<'_>) -> SiteResult<Vec<Problem>> {
    let mut seen: HashSet<u64> = HashSet::new();
    let mut result = Vec::new();
    while let Some(page) = walker.next_page().await? {
        for problem in page.items {
            if keep_problem(&mut seen, &problem) {
                result.push(problem);
            }
        }
    }
    Ok(result)
}

/// Whether a row is new: duplicates only exist for known ProgramIDs.
pub(super) fn keep_problem(seen: &mut HashSet<u64>, problem: &Problem) -> bool {
    match problem.program_id {
        Some(id) => seen.insert(id),
        None => true,
    }
}
