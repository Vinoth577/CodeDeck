//! Check functions and cached Level-1 path for the learn/solved batch.

use codedeck_site::{
    SiteClient, SolvedKind, fetch_solved, get_problem_detail, harvest_completed, list_categories,
    list_problems, list_sets, list_tracks,
};

use super::super::site_err;

#[derive(Clone, Copy)]
pub(super) struct ChapterInfo {
    pub(super) index: usize,
    pub(super) completed: bool,
}

#[derive(Clone)]
pub(super) struct Level1Path {
    pub(super) category: usize,
    pub(super) track: usize,
    pub(super) tracks: usize,
    pub(super) chapters: Vec<ChapterInfo>,
}

pub(super) async fn get_path(
    client: &SiteClient,
    cache: &mut Option<Level1Path>,
) -> Result<Level1Path, String> {
    if let Some(path) = cache {
        return Ok(Level1Path {
            category: path.category,
            track: path.track,
            tracks: path.tracks,
            chapters: path.chapters.clone(),
        });
    }
    let categories = list_categories(client, 1).await.map_err(site_err)?;
    let category = categories
        .first()
        .ok_or("no Level-1 categories found")?
        .index;
    let tracks = list_tracks(client, 1, category).await.map_err(site_err)?;
    let track = tracks.first().ok_or("no Level-1 tracks found")?.index;
    let sets = list_sets(client, 1, category, track)
        .await
        .map_err(site_err)?;
    let chapters: Vec<ChapterInfo> = sets
        .iter()
        .map(|item| ChapterInfo {
            index: item.index,
            completed: item.status.as_deref() == Some("completed"),
        })
        .collect();
    if chapters.is_empty() {
        return Err("no Level-1 chapters found".to_owned());
    }
    let path = Level1Path {
        category,
        track,
        tracks: tracks.len(),
        chapters,
    };
    *cache = Some(path.clone());
    Ok(path)
}

pub(super) async fn check_categories(client: &SiteClient) -> Result<String, String> {
    let categories = list_categories(client, 1).await.map_err(site_err)?;
    if categories.is_empty() {
        return Err("no Level-1 categories parsed".to_owned());
    }
    Ok(format!("{} Level-1 categories", categories.len()))
}

pub(super) async fn check_tracks(
    client: &SiteClient,
    cache: &mut Option<Level1Path>,
) -> Result<String, String> {
    let path = get_path(client, cache).await?;
    Ok(format!(
        "{} Level-1 tracks in category {}",
        path.tracks, path.category
    ))
}

pub(super) async fn check_sets(
    client: &SiteClient,
    cache: &mut Option<Level1Path>,
) -> Result<String, String> {
    let path = get_path(client, cache).await?;
    let completed = path
        .chapters
        .iter()
        .filter(|chapter| chapter.completed)
        .count();
    Ok(format!(
        "{} chapters ({} completed)",
        path.chapters.len(),
        completed
    ))
}

pub(super) async fn check_lesson_list(
    client: &SiteClient,
    cache: &mut Option<Level1Path>,
) -> Result<String, String> {
    let path = get_path(client, cache).await?;
    let problems = list_problems(client, 1, path.category, path.track, 0, Some(0))
        .await
        .map_err(site_err)?;
    let first = problems
        .first()
        .ok_or("Level-1 lesson list returned no rows")?;
    if first.title.is_empty() {
        return Err("Level-1 lesson has an empty title".to_owned());
    }
    Ok(format!(
        "lesson title present; ProgramID={}",
        first.program_id.is_some()
    ))
}

pub(super) async fn check_lesson_detail(
    client: &SiteClient,
    cache: &mut Option<Level1Path>,
) -> Result<String, String> {
    let path = get_path(client, cache).await?;
    let detail = get_problem_detail(client, 1, path.category, path.track, 0, Some(0), None)
        .await
        .map_err(site_err)?;
    if detail.title.is_empty() {
        return Err("Level-1 lesson detail has no title".to_owned());
    }
    Ok(format!(
        "lesson detail title present; statement={}",
        !detail.statement.is_empty()
    ))
}

pub(super) async fn check_units(
    client: &SiteClient,
    cache: &mut Option<Level1Path>,
) -> Result<String, String> {
    let path = get_path(client, cache).await?;
    let chapter = path
        .chapters
        .iter()
        .find(|chapter| chapter.completed)
        .or_else(|| path.chapters.first())
        .ok_or("no chapter available")?;
    match harvest_completed(client, path.category, path.track, chapter.index).await {
        Ok((opened, lessons)) => {
            if lessons.is_empty() {
                return Err("completed chapter returned no units".to_owned());
            }
            Ok(format!(
                "chapter {} harvested {} units",
                opened.index,
                lessons.len()
            ))
        }
        Err(error) if error.message.contains("in-progress gate") => {
            Ok("no completed chapter on this account; in-progress gate observed".to_owned())
        }
        Err(error) => Err(site_err(error)),
    }
}

pub(super) async fn check_solved(client: &SiteClient, kind: SolvedKind) -> Result<String, String> {
    let solved = fetch_solved(client, kind).await.map_err(site_err)?;
    Ok(format!(
        "solved {} total={} rows={}",
        solved.kind,
        solved.total.unwrap_or(0),
        solved.rows.len()
    ))
}
