//! Check functions for the Programming browse batch.

use codedeck_site::{
    SiteClient, crawl_catalogue, get_problem_detail, list_categories, list_levels, list_problems,
    list_sets, list_tracks,
};

use super::super::{ProblemPath, discover_problem, site_err};

pub(super) async fn get_path(
    client: &SiteClient,
    cache: &mut Option<ProblemPath>,
) -> Result<ProblemPath, String> {
    if let Some(path) = cache {
        return Ok(path.clone());
    }
    let path = discover_problem(client).await?;
    *cache = Some(path.clone());
    Ok(path)
}

pub(super) async fn check_levels(client: &SiteClient) -> Result<String, String> {
    let levels = list_levels(client).await.map_err(site_err)?;
    if levels.is_empty() {
        return Err("no programming levels parsed".to_owned());
    }
    for level in 1..=6 {
        if !levels.iter().any(|item| item.lev == Some(level)) {
            return Err(format!("Level {level} missing from levels list"));
        }
    }
    Ok(format!(
        "{} levels parsed; Levels 1-6 present",
        levels.len()
    ))
}

pub(super) async fn check_categories(client: &SiteClient, level: i32) -> Result<String, String> {
    let categories = list_categories(client, level).await.map_err(site_err)?;
    if categories.is_empty() {
        return Err(format!("no categories parsed for Level {level}"));
    }
    if categories.iter().any(|item| item.title.is_empty()) {
        return Err(format!("Level {level} category has an empty title"));
    }
    Ok(format!("{} categories parsed", categories.len()))
}

pub(super) async fn check_tracks_sets(
    client: &SiteClient,
    cache: &mut Option<ProblemPath>,
) -> Result<String, String> {
    let path = get_path(client, cache).await?;
    let tracks = list_tracks(client, path.level, path.category)
        .await
        .map_err(site_err)?;
    if tracks.is_empty() {
        return Err(format!("no tracks parsed for Level {}", path.level));
    }
    let sets = list_sets(client, path.level, path.category, path.track)
        .await
        .map_err(site_err)?;
    if !sets.iter().any(|item| item.index == path.set_index) {
        return Err("discovered set missing from sets listing".to_owned());
    }
    Ok(format!(
        "level {} category {} -> {} tracks; track {} -> {} sets",
        path.level,
        path.category,
        tracks.len(),
        path.track,
        sets.len()
    ))
}

pub(super) async fn check_list_page(
    client: &SiteClient,
    cache: &mut Option<ProblemPath>,
) -> Result<String, String> {
    let path = get_path(client, cache).await?;
    let problems = list_problems(
        client,
        path.level,
        path.category,
        path.track,
        path.set_index,
        Some(0),
    )
    .await
    .map_err(site_err)?;
    let first = problems.first().ok_or("problem page 0 returned no rows")?;
    if first.title.is_empty() {
        return Err("first problem has an empty title".to_owned());
    }
    Ok(format!(
        "{} rows on page 0; first has ProgramID={}",
        problems.len(),
        first.program_id.is_some()
    ))
}

pub(super) async fn check_all_pages(
    client: &SiteClient,
    cache: &mut Option<ProblemPath>,
) -> Result<String, String> {
    let path = get_path(client, cache).await?;
    let problems = list_problems(
        client,
        path.level,
        path.category,
        path.track,
        path.set_index,
        None,
    )
    .await
    .map_err(site_err)?;
    if problems.is_empty() {
        return Err("full problem walk returned no rows".to_owned());
    }
    let mut ids = std::collections::HashSet::new();
    for problem in &problems {
        if let Some(id) = problem.program_id
            && !ids.insert(id)
        {
            return Err(format!("duplicate ProgramID {id} across list pages"));
        }
    }
    Ok(format!("{} deduped rows across all pages", problems.len()))
}

pub(super) async fn check_detail(
    client: &SiteClient,
    cache: &mut Option<ProblemPath>,
) -> Result<String, String> {
    let path = get_path(client, cache).await?;
    let detail = get_problem_detail(
        client,
        path.level,
        path.category,
        path.track,
        path.set_index,
        path.program_id
            .map(|_| None)
            .unwrap_or(Some(path.problem_index)),
        path.program_id,
    )
    .await
    .map_err(site_err)?;
    if detail.title.is_empty() || detail.statement.is_empty() {
        return Err("detail parsed without title/statement".to_owned());
    }
    if !detail.captcha_present {
        return Err("detail page has no captcha image".to_owned());
    }
    Ok(format!(
        "detail title/statement/captcha present; ProgramID={}",
        detail.program_id.is_some()
    ))
}

pub(super) async fn check_crawl(
    client: &SiteClient,
    cache: &mut Option<ProblemPath>,
) -> Result<String, String> {
    let path = get_path(client, cache).await?;
    let result = crawl_catalogue(client, &[path.level], Some(1), Some(3)).await;
    if !result.failures.is_empty() {
        return Err(format!("crawl failures: {}", result.failures.join("; ")));
    }
    let levels = result.data["levels"].as_array().map_or(0, Vec::len);
    if levels == 0 {
        return Err("crawl produced no level rows".to_owned());
    }
    Ok(format!(
        "crawl levels={levels}, complete={}, duplicates={}",
        result.complete, result.duplicates_skipped
    ))
}
