use std::path::PathBuf;

use serde_json::{Value, json};

use crate::args::{Options, flag, opt, usage};
use crate::target::{parse_path, parse_problem_selector};
use crate::{connect_client, persist, to_value};
use codedeck_site::SiteResult;

fn save_detail_captcha(
    detail: &codedeck_site::ProblemDetail,
    opts: &Options,
) -> SiteResult<Option<PathBuf>> {
    codedeck_site::save_captcha_choice(
        detail,
        opts.value("--captcha-out"),
        opts.value("--captcha-dir"),
    )
}

async fn levels(raw: &[String]) -> SiteResult<Value> {
    Options::parse(raw, &[])?;
    let client = connect_client().await?;
    let items = codedeck_site::list_levels(&client).await?;
    persist(&client);
    Ok(json!({"levels": to_value(&items)?}))
}

async fn categories(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &[opt("--level")])?;
    let level = opts.i32_req("--level")?;
    let client = connect_client().await?;
    let items = codedeck_site::list_categories(&client, level).await?;
    persist(&client);
    Ok(json!({"categories": to_value(&items)?}))
}

async fn tracks(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &[opt("--level"), opt("--category")])?;
    let level = opts.i32_req("--level")?;
    let category = opts.usize_req("--category")?;
    let client = connect_client().await?;
    let items = codedeck_site::list_tracks(&client, level, category).await?;
    persist(&client);
    Ok(json!({"tracks": to_value(&items)?}))
}

async fn sets(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &[opt("--level"), opt("--category"), opt("--track")])?;
    let level = opts.i32_req("--level")?;
    let category = opts.usize_req("--category")?;
    let track = opts.usize_req("--track")?;
    let client = connect_client().await?;
    let items = codedeck_site::list_sets(&client, level, category, track).await?;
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
    let items = codedeck_site::list_problems(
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
    let (problem, program_id) = parse_problem_selector(&opts)?;
    let client = connect_client().await?;
    let detail = codedeck_site::get_problem_detail(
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
    let kind = codedeck_site::SolvedKind::parse(opts.value("--type").unwrap_or("tracks"))?;
    let client = connect_client().await?;
    let result = codedeck_site::fetch_solved(&client, kind).await?;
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
        codedeck_site::harvest_completed(&client, category, track, set_index).await?;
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
        "crawl" => crate::crawl::run(rest).await,
        "solved" => solved(rest).await,
        "units" => units(rest).await,
        "editor" => crate::solver::editor(rest).await,
        "solve" => crate::solver::solve(rest).await,
        "solution" => crate::solver::solution(rest).await,
        other => Err(usage(format!("unknown problems subcommand {other:?}"))),
    }
}
