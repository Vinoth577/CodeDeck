use serde_json::{Value, json};

use crate::SiteResult;
use crate::cli::args::{Options, flag, opt, usage};
use crate::cli::{connect_client, persist, to_value};

async fn stats_mcq(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &[opt("--view")])?;
    let view = opts.usize_opt("--view")?;
    let client = connect_client().await?;
    let result = match view {
        Some(index) => {
            let detail = crate::stats::fetch_mcq_detail(&client, index).await?;
            json!({"report": to_value(&detail)?})
        }
        None => {
            let rows = crate::stats::fetch_mcq_list(&client).await?;
            json!({"reports": to_value(&rows)?})
        }
    };
    persist(&client);
    Ok(result)
}

async fn stats_code(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &[opt("--view")])?;
    let view = opts.usize_opt("--view")?;
    let client = connect_client().await?;
    let result = match view {
        Some(index) => {
            let summary = crate::stats::fetch_code_summary(&client, index).await?;
            json!({"summary": to_value(&summary)?})
        }
        None => {
            let rows = crate::stats::fetch_code_reports(&client, true).await?;
            json!({"reports": to_value(&rows)?})
        }
    };
    persist(&client);
    Ok(result)
}

async fn stats_score(raw: &[String]) -> SiteResult<Value> {
    Options::parse(raw, &[])?;
    let client = connect_client().await?;
    let analysis = crate::stats::fetch_score_analysis(&client).await?;
    persist(&client);
    to_value(&analysis)
}

async fn stats_time(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(raw, &[opt("--mins"), opt("--secs"), opt("--recent")])?;
    let mins = opts.value("--mins").unwrap_or("1");
    let secs = opts.value("--secs").unwrap_or("30");
    let recent = opts.value("--recent").unwrap_or("25");
    let client = connect_client().await?;
    let rows = crate::stats::fetch_time_questions(&client, mins, secs, recent).await?;
    persist(&client);
    Ok(json!({"rows": to_value(&rows)?}))
}

/// Dispatches the `stats` command group.
pub async fn stats(raw: &[String]) -> SiteResult<Value> {
    let Some((sub, rest)) = raw.split_first() else {
        return Err(usage("missing stats subcommand (mcq, code, score or time)"));
    };
    match sub.as_str() {
        "mcq" => stats_mcq(rest).await,
        "code" => stats_code(rest).await,
        "score" => stats_score(rest).await,
        "time" => stats_time(rest).await,
        other => Err(usage(format!(
            "unknown stats subcommand {other:?} (expected mcq, code, score or time)"
        ))),
    }
}

/// Fetches a code/MCQ leaderboard (one page or every page with `--all`).
pub async fn leaderboards(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(
        raw,
        &[opt("--type"), opt("--page"), flag("--all"), opt("--rows")],
    )?;
    let board = crate::leaderboards::BoardKind::parse(opts.value("--type").unwrap_or("code"))?;
    let page = if opts.has("--all") {
        None
    } else {
        Some(opts.usize_opt("--page")?.unwrap_or(0))
    };
    let rows = opts.usize_opt("--rows")?.unwrap_or(100);
    let client = connect_client().await?;
    let result = crate::leaderboards::fetch_board(&client, board, page, rows).await?;
    persist(&client);
    to_value(&result)
}

/// Fetches Team Medals summary and optional student table/filter.
pub async fn medals(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(
        raw,
        &[
            flag("--students"),
            opt("--page"),
            flag("--all"),
            opt("--rows"),
            opt("--filter"),
        ],
    )?;
    let rows = opts.usize_opt("--rows")?.unwrap_or(50);
    let page = opts.usize_opt("--page")?;
    if page.is_some() && opts.has("--all") {
        return Err(usage("give only one of --page or --all"));
    }
    let students = opts.has("--students") || opts.has("--all");
    if (page.is_some() || opts.has("--all")) && !students {
        return Err(usage("give only one of --page or --all with --students"));
    }
    let filter = opts.value("--filter").map(str::to_owned);
    if filter.is_some() && (students || page.is_some() || opts.has("--all")) {
        return Err(usage(
            "give only one of --filter or --students/--page/--all",
        ));
    }
    let page_arg = if opts.has("--all") { None } else { page };
    let client = connect_client().await?;
    let result = if filter.is_some() {
        crate::medals::fetch_medals(&client, filter.as_deref(), false, None, rows).await?
    } else {
        crate::medals::fetch_medals(&client, None, students, page_arg, rows).await?
    };
    persist(&client);
    to_value(&result)
}
