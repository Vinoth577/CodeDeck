use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::ids::forms;
use crate::ids::paths;
use crate::platform::client::SiteClient;
use crate::platform::forms::{find_form_with_field, form_view_state};
use crate::problems::models::Problem;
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

/// Stateful problem-list walker; fetches each page at most once.
pub struct ProblemPages<'a> {
    client: &'a SiteClient,
    view_state: String,
    grid_id: String,
    rows: usize,
    total: usize,
    first: usize,
    current_items: Option<Vec<Problem>>,
    seen_ids: HashSet<u64>,
    done: bool,
}

impl<'a> ProblemPages<'a> {
    pub async fn open(
        client: &'a SiteClient,
        level: i32,
        category_index: usize,
        track_index: usize,
        set_index: usize,
    ) -> SiteResult<Self> {
        let html = problem_list_html(client, level, category_index, track_index, set_index).await?;
        Self::from_list_html(client, html)
    }

    /// Opens the pager on an already-fetched problem-list page.
    pub fn from_list_html(client: &'a SiteClient, html: String) -> SiteResult<Self> {
        let items = parse_problems(&html);
        if items.is_empty() {
            return Ok(Self {
                client,
                view_state: String::new(),
                grid_id: String::new(),
                rows: 0,
                total: 0,
                first: 0,
                current_items: None,
                seen_ids: HashSet::new(),
                done: true,
            });
        }
        let view_state = page_view_state(&html, &items)?;
        let (rows, total) = match paginator_info(&html) {
            Some(info) => info,
            None if html.contains("paginator") => {
                return Err(SiteError::problems(
                    "problem list paginator config could not be parsed",
                ));
            }
            // No paginator widget: a single page of items.
            None => (items.len(), items.len()),
        };
        if rows == 0 {
            return Err(SiteError::problems(format!(
                "invalid paginator page size: {rows}"
            )));
        }
        let grid_id = datagrid_id(&items)?;
        Ok(Self {
            client,
            view_state,
            grid_id,
            rows,
            total,
            first: 0,
            current_items: Some(items),
            seen_ids: HashSet::new(),
            done: false,
        })
    }

    pub async fn next_page(&mut self) -> SiteResult<Option<ProblemPage>> {
        if self.done {
            return Ok(None);
        }
        let (new_ids, has_unknown) = {
            let Some(current_items) = self.current_items.as_ref() else {
                self.done = true;
                return Ok(None);
            };
            let new_ids: Vec<u64> = current_items
                .iter()
                .filter_map(|problem| problem.program_id)
                .filter(|id| !self.seen_ids.contains(id))
                .collect();
            // Rows without a ProgramID cannot be recognized as repeats, so
            // they must not trigger the repeated-page guard.
            let has_unknown = current_items
                .iter()
                .any(|problem| problem.program_id.is_none());
            (new_ids, has_unknown)
        };
        if self.first > 0 && !has_unknown && new_ids.is_empty() {
            self.done = true;
            return Ok(None);
        }
        self.seen_ids.extend(new_ids);
        let page_view_state = self.view_state.clone();
        self.first += self.rows;
        let mut next_items = None;
        if self.first < self.total {
            let what = format!("problem page first={}", self.first);
            let request = DataGridPage {
                url: paths::CODE_PROGRAM,
                table_id: &self.grid_id,
                view_state: &self.view_state,
                form_marker: forms::PC_FORM,
                first: self.first,
                rows: self.rows,
                render: None,
                events: false,
                table_value: false,
                encode_feature: false,
                extra: &[],
                code: ErrorCode::Problems,
                what: &what,
            };
            let (fragment, next_view_state) = post_datagrid_page(self.client, &request).await?;
            self.view_state = next_view_state;
            let parsed = parse_problems(&fragment);
            if parsed.is_empty() {
                self.done = true;
            } else {
                next_items = Some(parsed);
            }
        } else {
            self.done = true;
        }
        // Only consume the current page after the next fetch succeeded, so a
        // failed request can be retried instead of ending the walk.
        let items = self.current_items.take().unwrap_or_default();
        self.current_items = next_items;
        Ok(Some(ProblemPage {
            items,
            view_state: page_view_state,
        }))
    }
}

/// All problems in a set across every page, deduped in order.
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
fn keep_problem(seen: &mut HashSet<u64>, problem: &Problem) -> bool {
    match problem.program_id {
        Some(id) => seen.insert(id),
        None => true,
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paginator_info_parses_rows_and_count() {
        let html = "PrimeFaces.cw(\"DataTable\",{paginator:{rows:20,rowCount:55}})";
        assert_eq!(paginator_info(html), Some((20, 55)));
    }
}

#[cfg(test)]
mod dedupe_tests {
    use super::keep_problem;
    use crate::problems::models::Problem;
    use std::collections::HashSet;

    fn problem(program_id: Option<u64>) -> Problem {
        Problem {
            index: 0,
            title: "T".to_owned(),
            program_id,
            solved_by: None,
            button_id: String::new(),
        }
    }

    #[test]
    fn unknown_ids_are_never_dropped_as_duplicates() {
        let mut seen = HashSet::new();
        assert!(keep_problem(&mut seen, &problem(None)));
        assert!(keep_problem(&mut seen, &problem(None)));
        assert!(keep_problem(&mut seen, &problem(Some(7))));
        assert!(!keep_problem(&mut seen, &problem(Some(7))));
        assert!(keep_problem(&mut seen, &problem(Some(8))));
    }
}
