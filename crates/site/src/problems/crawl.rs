use std::collections::HashSet;

use serde::Serialize;
use serde_json::{Value, json};

use crate::platform::client::SiteClient;
use crate::platform::time::iso_utc_now;
use crate::problems::models::{Category, ProgramSet, Track};
use crate::problems::nav::{
    category_html, problems_from_set_html, sets_from_html, tracks_from_html,
};
use crate::problems::paging::list_all_problems_from_list;
use crate::problems::parse::{parse_categories, parse_sets, parse_tracks};

#[derive(Clone, Debug, Serialize)]
pub struct CrawlResult {
    pub data: Value,
    pub failures: Vec<String>,
    pub complete: bool,
    pub duplicates_skipped: usize,
}

struct CrawlState {
    failures: Vec<String>,
    seen_problems: HashSet<u64>,
    duplicates: usize,
    sets_done: usize,
    problems_done: usize,
    truncated: bool,
    max_sets: Option<usize>,
    max_problems: Option<usize>,
}

impl CrawlState {
    fn check_cap(&mut self) -> bool {
        let capped = self.max_sets.is_some_and(|limit| self.sets_done >= limit)
            || self
                .max_problems
                .is_some_and(|limit| self.problems_done >= limit);
        if capped {
            self.truncated = true;
        }
        capped
    }
}

/// Crawls levels, categories, tracks, and sets in order, tolerating branch failures.
pub async fn crawl_catalogue(
    client: &SiteClient,
    levels: &[i32],
    max_sets: Option<usize>,
    max_problems: Option<usize>,
) -> CrawlResult {
    let mut state = CrawlState {
        failures: Vec::new(),
        seen_problems: HashSet::new(),
        duplicates: 0,
        sets_done: 0,
        problems_done: 0,
        truncated: false,
        max_sets,
        max_problems,
    };
    let mut level_rows = Vec::new();
    for level in levels {
        if state.check_cap() {
            break;
        }
        crawl_level(client, &mut state, *level, &mut level_rows).await;
    }
    let data = json!({
        "generated_at": iso_utc_now(),
        "levels": level_rows,
    });
    let complete = state.failures.is_empty() && !state.truncated;
    CrawlResult {
        data,
        failures: state.failures,
        complete,
        duplicates_skipped: state.duplicates,
    }
}

async fn crawl_level(
    client: &SiteClient,
    state: &mut CrawlState,
    level: i32,
    level_rows: &mut Vec<Value>,
) {
    let categories_page = match category_html(client, level).await {
        Ok(html) => html,
        Err(error) => {
            state
                .failures
                .push(format!("level {level}: {}", error.message));
            return;
        }
    };
    let categories = parse_categories(&categories_page);
    let mut category_rows = Vec::new();
    for category in &categories {
        if state.check_cap() {
            break;
        }
        crawl_category(
            client,
            state,
            category,
            &categories_page,
            &mut category_rows,
        )
        .await;
    }
    level_rows.push(json!({"level": level, "categories": category_rows}));
}

async fn crawl_category(
    client: &SiteClient,
    state: &mut CrawlState,
    category: &Category,
    categories_page: &str,
    category_rows: &mut Vec<Value>,
) {
    let tracks_page = match tracks_from_html(client, categories_page, category.index).await {
        Ok(html) => html,
        Err(error) => {
            state
                .failures
                .push(format!("category {}: {}", category.title, error.message));
            return;
        }
    };
    let tracks = parse_tracks(&tracks_page);
    let mut track_rows = Vec::new();
    for track in &tracks {
        if state.check_cap() {
            break;
        }
        crawl_track(client, state, track, &tracks_page, &mut track_rows).await;
    }
    category_rows.push(json!({
        "index": category.index,
        "title": category.title,
        "label": category.label,
        "tracks": track_rows,
    }));
}

async fn crawl_track(
    client: &SiteClient,
    state: &mut CrawlState,
    track: &Track,
    tracks_page: &str,
    track_rows: &mut Vec<Value>,
) {
    let sets_page = match sets_from_html(client, tracks_page, track.index).await {
        Ok(html) => html,
        Err(error) => {
            state
                .failures
                .push(format!("track {}: {}", track.title, error.message));
            return;
        }
    };
    let sets = parse_sets(&sets_page);
    let mut set_rows = Vec::new();
    for program_set in &sets {
        if state.check_cap() {
            break;
        }
        crawl_set(client, state, program_set, &sets_page, &mut set_rows).await;
    }
    track_rows.push(json!({
        "index": track.index,
        "title": track.title,
        "sets": set_rows,
    }));
}

async fn crawl_set(
    client: &SiteClient,
    state: &mut CrawlState,
    program_set: &ProgramSet,
    sets_page: &str,
    set_rows: &mut Vec<Value>,
) {
    let list_html = match problems_from_set_html(client, sets_page, program_set.index).await {
        Ok(html) => html,
        Err(error) => {
            state
                .failures
                .push(format!("set {}: {}", program_set.title, error.message));
            return;
        }
    };
    let items = match list_all_problems_from_list(client, list_html).await {
        Ok(items) => items,
        Err(error) => {
            state
                .failures
                .push(format!("set {}: {}", program_set.title, error.message));
            return;
        }
    };
    let mut rows = Vec::new();
    for problem in items {
        if let Some(id) = problem.program_id
            && !state.seen_problems.insert(id)
        {
            state.duplicates += 1;
            continue;
        }
        rows.push(json!({
            "program_id": problem.program_id,
            "title": problem.title,
            "solved_by": problem.solved_by,
        }));
    }
    state.problems_done += rows.len();
    state.sets_done += 1;
    set_rows.push(json!({
        "title": program_set.title,
        "language": program_set.language,
        "challenges_count": program_set.challenges_count,
        "problems": rows,
    }));
}
