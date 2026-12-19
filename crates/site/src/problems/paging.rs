use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::client::SiteClient;
use crate::forms::{find_form_with_field, form_view_state};
use crate::problems::models::{CODE_PROGRAM_PATH, Problem};
use crate::problems::nav::{DataGridPage, post_datagrid_page, problem_list_html};
use crate::problems::parse::parse_problems;
use crate::{ErrorCode, SiteError, SiteResult};

static PAGINATOR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"rows:(\d+),rowCount:(\d+)").expect("paginator regex is valid"));

/// `(rows_per_page, total_rows)` from the paginator script config.
#[must_use]
pub fn paginator_info(html: &str) -> Option<(usize, usize)> {
    let captures = PAGINATOR_RE.captures(html)?;
    Some((captures[1].parse().ok()?, captures[2].parse().ok()?))
}

#[derive(Clone, Debug)]
pub struct ProblemPage {
    pub items: Vec<Problem>,
    pub view_state: String,
}

fn datagrid_id(items: &[Problem]) -> SiteResult<String> {
    let first = items
        .first()
        .ok_or_else(|| SiteError::problems("cannot paginate an empty problem list"))?;
    first
        .button_id
        .split(':')
        .next()
        .map(str::to_owned)
        .filter(|id| !id.is_empty())
        .ok_or_else(|| SiteError::problems("problem button has no datagrid id"))
}

fn page_view_state(html: &str, items: &[Problem]) -> SiteResult<String> {
    let Some(item) = items.first() else {
        return Err(SiteError::problems("problem list form not found"));
    };
    let Some(form) = find_form_with_field(html, &item.button_id) else {
        return Err(SiteError::problems("problem list form not found"));
    };
    form_view_state(&form, ErrorCode::Problems)
}

/// Fetches problem pages in order with ProgramID dedupe and repeat guards.
pub async fn problem_pages(
    client: &SiteClient,
    level: i32,
    category_index: usize,
    track_index: usize,
    set_index: usize,
    stop_after_page: Option<usize>,
) -> SiteResult<Vec<ProblemPage>> {
    let html = problem_list_html(client, level, category_index, track_index, set_index).await?;
    let items = parse_problems(&html);
    if items.is_empty() {
        return Ok(Vec::new());
    }
    let mut view_state = page_view_state(&html, &items)?;
    let info = paginator_info(&html);
    let (rows, total) = info.unwrap_or((items.len(), items.len()));
    if rows == 0 {
        return Err(SiteError::problems(format!(
            "invalid paginator page size: {rows}"
        )));
    }
    let grid_id = datagrid_id(&items)?;
    let mut first = 0usize;
    let mut seen_ids: HashSet<Option<u64>> = HashSet::new();
    let mut pages = Vec::new();
    let mut current_items = items;
    let mut page_number = 0usize;
    loop {
        let new_ids: Vec<Option<u64>> = current_items
            .iter()
            .map(|problem| problem.program_id)
            .filter(|id| !seen_ids.contains(id))
            .collect();
        if first > 0 && new_ids.is_empty() {
            break;
        }
        seen_ids.extend(new_ids);
        pages.push(ProblemPage {
            items: current_items.clone(),
            view_state: view_state.clone(),
        });
        if let Some(limit) = stop_after_page {
            if page_number >= limit {
                break;
            }
        }
        page_number += 1;
        first += rows;
        if first >= total {
            break;
        }
        let what = format!("problem page first={first}");
        let page = DataGridPage {
            url: CODE_PROGRAM_PATH,
            table_id: &grid_id,
            view_state: &view_state,
            form_marker: "pcform_SUBMIT",
            first,
            rows,
            render: None,
            events: false,
            table_value: false,
            encode_feature: false,
            extra: &[],
            code: ErrorCode::Problems,
            what: &what,
        };
        let (fragment, next_view_state) = post_datagrid_page(client, &page).await?;
        view_state = next_view_state;
        current_items = parse_problems(&fragment);
        if current_items.is_empty() {
            break;
        }
    }
    Ok(pages)
}

/// All problems in a set across every page, deduped in order.
pub async fn list_all_problems(
    client: &SiteClient,
    level: i32,
    category_index: usize,
    track_index: usize,
    set_index: usize,
) -> SiteResult<Vec<Problem>> {
    let pages = problem_pages(client, level, category_index, track_index, set_index, None).await?;
    let mut seen: HashSet<Option<u64>> = HashSet::new();
    let mut result = Vec::new();
    for page in pages {
        for problem in page.items {
            if seen.insert(problem.program_id) {
                result.push(problem);
            }
        }
    }
    Ok(result)
}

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
    if problem_index.is_some() == program_id.is_some() {
        return Err(SiteError::problems(
            "give exactly one of problem_index / program_id",
        ));
    }
    let pages = problem_pages(client, level, category_index, track_index, set_index, None).await?;
    let mut position = 0usize;
    for page in pages {
        for problem in &page.items {
            if program_id.is_some() && problem.program_id == program_id {
                return Ok((problem.clone(), page.view_state));
            }
            if problem_index.is_some() && Some(position) == problem_index {
                return Ok((problem.clone(), page.view_state));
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
    page: usize,
) -> SiteResult<Vec<Problem>> {
    let pages = problem_pages(
        client,
        level,
        category_index,
        track_index,
        set_index,
        Some(page),
    )
    .await?;
    pages
        .get(page)
        .map(|item| item.items.clone())
        .ok_or_else(|| SiteError::problems(format!("page {page} out of range")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paginator_info_parses_rows_and_count() {
        let html = "PrimeFaces.cw(\"DataTable\",{paginator:{rows:20,rowCount:55}})";
        assert_eq!(paginator_info(html), Some((20, 55)));
    }
}
