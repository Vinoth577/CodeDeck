use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::{Value, json};

use crate::client::SiteClient;
use crate::problems::models::{Category, ProgramSet, Track};
use crate::problems::nav::{category_html, set_page_html, track_page_html};
use crate::problems::paging::list_all_problems;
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
    seen_problems: HashSet<Option<u64>>,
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

fn progress(_message: &str) {}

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
    progress(&format!("level {level}"));
    let categories = match category_html(client, level).await {
        Ok(html) => parse_categories(&html),
        Err(error) => {
            state
                .failures
                .push(format!("level {level}: {}", error.message));
            return;
        }
    };
    let mut category_rows = Vec::new();
    for category in &categories {
        if state.check_cap() {
            break;
        }
        crawl_category(client, state, level, category, &mut category_rows).await;
    }
    level_rows.push(json!({"level": level, "categories": category_rows}));
}

async fn crawl_category(
    client: &SiteClient,
    state: &mut CrawlState,
    level: i32,
    category: &Category,
    category_rows: &mut Vec<Value>,
) {
    progress(&format!("level {level} category {}", category.title));
    let tracks = match track_page_html(client, level, category.index).await {
        Ok(html) => parse_tracks(&html),
        Err(error) => {
            state.failures.push(format!(
                "level {level}/{}: {}",
                category.title, error.message
            ));
            return;
        }
    };
    let mut track_rows = Vec::new();
    for track in &tracks {
        if state.check_cap() {
            break;
        }
        crawl_track(client, state, level, category, track, &mut track_rows).await;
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
    level: i32,
    category: &Category,
    track: &Track,
    track_rows: &mut Vec<Value>,
) {
    progress(&format!("track {}", track.title));
    let sets = match set_page_html(client, level, category.index, track.index).await {
        Ok(html) => parse_sets(&html),
        Err(error) => {
            state
                .failures
                .push(format!("track {}: {}", track.title, error.message));
            return;
        }
    };
    let mut set_rows = Vec::new();
    for program_set in &sets {
        if state.check_cap() {
            break;
        }
        crawl_set(
            client,
            state,
            level,
            category,
            track,
            program_set,
            &mut set_rows,
        )
        .await;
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
    level: i32,
    category: &Category,
    track: &Track,
    program_set: &ProgramSet,
    set_rows: &mut Vec<Value>,
) {
    progress(&format!("set {}", program_set.title));
    let items = match list_all_problems(
        client,
        level,
        category.index,
        track.index,
        program_set.index,
    )
    .await
    {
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
        if !state.seen_problems.insert(problem.program_id) {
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

fn iso_utc_now() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs() as i64);
    let days = seconds.div_euclid(86_400);
    let secs = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}+00:00",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}
