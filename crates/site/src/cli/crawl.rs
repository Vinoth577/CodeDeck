use serde_json::{Value, json};

use crate::cli::args::{Options, flag, multi, opt, usage};
use crate::cli::{connect_client, persist};
use crate::{ErrorCode, SiteError, SiteResult};

const ALL_LEVELS: [i32; 5] = [2, 3, 4, 5, 6];

fn parse_level(raw: &str) -> SiteResult<i32> {
    raw.parse::<i32>()
        .map_err(|_| usage(format!("option --level expects an integer (got {raw:?})")))
}

fn opt_key(value: Option<usize>) -> String {
    value.map_or_else(|| "None".to_owned(), |number| number.to_string())
}

fn cache_key(levels: &[i32], max_sets: Option<usize>, max_problems: Option<usize>) -> String {
    let joined = levels
        .iter()
        .map(i32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    // Cached rows carry account-specific solved counts.
    format!(
        "catalogue:host={}:user={}:levels={joined}:sets={}:problems={}",
        crate::platform::client::saved_base_url(),
        crate::platform::credentials::saved_username().unwrap_or_default(),
        opt_key(max_sets),
        opt_key(max_problems)
    )
}

async fn fetch_catalogue(
    levels: &[i32],
    max_sets: Option<usize>,
    max_problems: Option<usize>,
    key: &str,
) -> SiteResult<(Value, bool, Vec<String>, usize)> {
    let client = connect_client().await?;
    let result = crate::problems::crawl_catalogue(&client, levels, max_sets, max_problems).await;
    persist(&client);
    if result.complete
        && let Err(error) = crate::problems::cache::save_catalogue(key, &result.data)
    {
        eprintln!("warning: could not save catalogue cache: {}", error.message);
    }
    Ok((
        result.data,
        result.complete,
        result.failures,
        result.duplicates_skipped,
    ))
}

fn write_out(path: &str, data: &Value) -> SiteResult<()> {
    let target = std::path::Path::new(path);
    if let Some(parent) = target
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|error| {
            SiteError::new(
                ErrorCode::Io,
                format!("cannot create {}: {error}", parent.display()),
            )
        })?;
    }
    let mut bytes = serde_json::to_vec_pretty(data)
        .map_err(|error| SiteError::new(ErrorCode::Io, format!("cannot encode JSON: {error}")))?;
    bytes.push(b'\n');
    std::fs::write(target, bytes).map_err(|error| {
        SiteError::new(
            ErrorCode::Io,
            format!("cannot write {}: {error}", target.display()),
        )
    })
}

fn parse_levels(opts: &Options) -> SiteResult<Vec<i32>> {
    let raw = opts.values("--level");
    if raw.is_empty() {
        return Ok(ALL_LEVELS.to_vec());
    }
    raw.iter().map(String::as_str).map(parse_level).collect()
}

/// Crawls all levels/categories/tracks/sets/problems to a JSON document.
pub async fn run(raw: &[String]) -> SiteResult<Value> {
    let opts = Options::parse(
        raw,
        &[
            multi("--level"),
            opt("--out"),
            opt("--max-sets"),
            opt("--max-problems"),
            flag("--force"),
        ],
    )?;
    let levels = parse_levels(&opts)?;
    let max_sets = opts.usize_opt("--max-sets")?;
    let max_problems = opts.usize_opt("--max-problems")?;
    let out = opts
        .value("--out")
        .ok_or_else(|| usage("--out is required"))?;
    let key = cache_key(&levels, max_sets, max_problems);
    let cached = if opts.has("--force") {
        None
    } else {
        crate::problems::cache::load_catalogue(&key)
    };
    let (data, complete, failures, duplicates, from_cache) = match cached {
        Some(data) => (data, true, Vec::new(), 0usize, true),
        None => {
            let (data, complete, failures, duplicates) =
                fetch_catalogue(&levels, max_sets, max_problems, &key).await?;
            (data, complete, failures, duplicates, false)
        }
    };
    write_out(out, &data)?;
    let mut result = json!({
        "data": data,
        "complete": complete,
        "failures": failures,
        "duplicates_skipped": duplicates,
        "from_cache": from_cache,
    });
    result["out"] = json!(out);
    Ok(result)
}
