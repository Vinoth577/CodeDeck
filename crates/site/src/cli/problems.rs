use std::path::PathBuf;

use serde_json::{Value, json};

use crate::cli::args::{Options, flag, opt, usage};
use crate::cli::{connect_client, persist, to_value};
use crate::{ErrorCode, SiteError, SiteResult};

struct PathArgs {
    level: i32,
    category: usize,
    track: usize,
    set_index: usize,
}

fn parse_path(opts: &Options) -> SiteResult<PathArgs> {
    Ok(PathArgs {
        level: opts.i32_req("--level")?,
        category: opts.usize_req("--category")?,
        track: opts.usize_req("--track")?,
        set_index: opts.usize_req("--set")?,
    })
}

fn parse_target(opts: &Options) -> SiteResult<(Option<usize>, Option<u64>)> {
    let problem = opts.usize_opt("--problem")?;
    let program_id = opts.u64_opt("--program-id")?;
    if problem.is_some() == program_id.is_some() {
        return Err(usage("give exactly one of --problem or --program-id"));
    }
    Ok((problem, program_id))
}

fn save_detail_captcha(
    detail: &crate::problems::ProblemDetail,
    opts: &Options,
) -> SiteResult<Option<PathBuf>> {
    let out = opts.value("--captcha-out");
    let dir = opts.value("--captcha-dir");
    if out.is_none() && dir.is_none() {
        return Ok(None);
    }
    let Some(png) = detail.captcha_png.as_deref() else {
        return Err(SiteError::new(
            ErrorCode::Problems,
            "no captcha image on the detail page",
        ));
    };
    let saved = if let Some(path) = out {
        crate::solver::entry::save_captcha_out(png, path)?
    } else {
        crate::solver::entry::save_captcha_image(png, dir, detail.program_id)?
    };
    Ok(Some(saved))
}

async fn levels(raw: &[String]) -> SiteResult<Value> {
    let _ = Options::parse(raw, &[])?;
    let client = connect_client().await?;
    let items = crate::problems::list_levels(&client).await?;
    persist(&client);
    Ok(json!({"levels": to_value(&items)?}))
}

async fn categories(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &[opt("--level")])?;
    let level = opts.i32_req("--level")?;
    let client = connect_client().await?;
    let items = crate::problems::list_categories(&client, level).await?;
    persist(&client);
    Ok(json!({"categories": to_value(&items)?}))
}

async fn tracks(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &[opt("--level"), opt("--category")])?;
    let level = opts.i32_req("--level")?;
    let category = opts.usize_req("--category")?;
    let client = connect_client().await?;
    let items = crate::problems::list_tracks(&client, level, category).await?;
    persist(&client);
    Ok(json!({"tracks": to_value(&items)?}))
}

async fn sets(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &[opt("--level"), opt("--category"), opt("--track")])?;
    let level = opts.i32_req("--level")?;
    let category = opts.usize_req("--category")?;
    let track = opts.usize_req("--track")?;
    let client = connect_client().await?;
    let items = crate::problems::list_sets(&client, level, category, track).await?;
    persist(&client);
    Ok(json!({"sets": to_value(&items)?}))
}

async fn list(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(
        raw,
        &[
            opt("--level"),
            opt("--category"),
            opt("--track"),
            opt("--set"),
            opt("--page"),
        ],
    )?;
    let path = parse_path(&opts)?;
    let page = opts.usize_opt("--page")?;
    let client = connect_client().await?;
    let items = crate::problems::list_problems(
        &client,
        path.level,
        path.category,
        path.track,
        path.set_index,
        page,
    )
    .await?;
    persist(&client);
    Ok(json!({"problems": to_value(&items)?}))
}

async fn show(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(
        raw,
        &[
            opt("--level"),
            opt("--category"),
            opt("--track"),
            opt("--set"),
            opt("--problem"),
            opt("--program-id"),
            opt("--captcha-out"),
            opt("--captcha-dir"),
        ],
    )?;
    let path = parse_path(&opts)?;
    let (problem, program_id) = parse_target(&opts)?;
    let client = connect_client().await?;
    let detail = crate::problems::get_problem_detail(
        &client,
        path.level,
        path.category,
        path.track,
        path.set_index,
        problem,
        program_id,
    )
    .await?;
    persist(&client);
    let saved = save_detail_captcha(&detail, &opts)?;
    let mut data = to_value(&detail)?;
    if let (Some(path), Value::Object(map)) = (saved, &mut data) {
        map.insert(
            "captcha_saved".to_owned(),
            json!(path.display().to_string()),
        );
    }
    Ok(data)
}

async fn solved(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &[opt("--type")])?;
    let kind = opts.value("--type").unwrap_or("tracks");
    if kind != "tracks" && kind != "tutorials" && kind != "tests" {
        return Err(usage(format!(
            "option --type must be tracks, tutorials or tests (got {kind:?})"
        )));
    }
    let client = connect_client().await?;
    let result = crate::problems::fetch_solved(&client, kind).await?;
    persist(&client);
    to_value(&result)
}

async fn units(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(
        raw,
        &[
            opt("--category"),
            opt("--track"),
            opt("--set"),
            flag("--statement"),
        ],
    )?;
    let category = opts.usize_req("--category")?;
    let track = opts.usize_req("--track")?;
    let set_index = opts.usize_req("--set")?;
    let include_statement = opts.has("--statement");
    let client = connect_client().await?;
    let (chapter, lessons) =
        crate::problems::harvest_completed(&client, category, track, set_index).await?;
    persist(&client);
    let rows: Vec<Value> = lessons
        .into_iter()
        .map(|lesson| {
            let mut row = json!({"label": lesson.label, "code": lesson.code});
            if include_statement {
                row["statement"] = json!(lesson.statement);
            }
            row
        })
        .collect();
    Ok(json!({"chapter": to_value(&chapter)?, "units": rows}))
}

/// Dispatches the `problems` command group.
pub async fn dispatch(raw: &[String]) -> SiteResult<Value> {
    let Some((sub, rest)) = raw.split_first() else {
        return Err(usage(
            "missing problems subcommand (levels, categories, tracks, sets, list, show, crawl, solved, units, editor, solve, solution)",
        ));
    };
    match sub.as_str() {
        "levels" => levels(rest).await,
        "categories" => categories(rest).await,
        "tracks" => tracks(rest).await,
        "sets" => sets(rest).await,
        "list" => list(rest).await,
        "show" => show(rest).await,
        "crawl" => crate::cli::crawl::run(rest).await,
        "solved" => solved(rest).await,
        "units" => units(rest).await,
        "editor" => crate::cli::solver::editor(rest).await,
        "solve" => crate::cli::solver::solve(rest).await,
        "solution" => crate::cli::solver::solution(rest).await,
        other => Err(usage(format!("unknown problems subcommand {other:?}"))),
    }
}
