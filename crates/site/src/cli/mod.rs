//! Flag-only JSON command-line front end for the live SkillRack backend.

pub mod args;
mod auth;
mod crawl;
mod daily;
mod problems;
mod reports;
mod solver;
mod target;

use serde_json::{Map, Value, json};

use crate::{ErrorCode, SiteClient, SiteError, SiteResult};

pub const USAGE: &str = "codedeck-skillrack <command> [flags] (all output is JSON)\n\
     commands: login, logout, status, whoami, profile show, \
     daily <show|open|solve>, problems <levels|categories|tracks|sets|list|show|crawl|solved|units|editor|solve|solution>, \
     stats <mcq|code|score|time>, leaderboards, medals";

/// Runs the CLI with process arguments and returns the exit status.
pub async fn run() -> i32 {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    match dispatch(&raw).await {
        Ok(data) => match serde_json::to_string(&json!({"ok": true, "data": data})) {
            Ok(text) => {
                println!("{text}");
                0
            }
            Err(error) => {
                print_error(&SiteError::new(
                    ErrorCode::Io,
                    format!("cannot encode JSON output: {error}"),
                ));
                1
            }
        },
        Err(error) => {
            print_error(&error);
            if error.code == ErrorCode::Usage { 2 } else { 1 }
        }
    }
}

fn print_error(error: &SiteError) {
    let mut body = Map::new();
    body.insert("code".to_owned(), json!(error.code.as_str()));
    body.insert("message".to_owned(), json!(error.message));
    if let Some(details) = &error.details {
        body.insert("details".to_owned(), details.clone());
    }
    let envelope = json!({"ok": false, "error": Value::Object(body)});
    let text = serde_json::to_string(&envelope).unwrap_or_else(|_| {
        "{\"ok\":false,\"error\":{\"code\":\"io\",\"message\":\"encoding failed\"}}".to_owned()
    });
    eprintln!("{text}");
}

async fn dispatch(raw: &[String]) -> SiteResult<Value> {
    if raw.iter().any(|arg| arg == "--help" || arg == "-h") {
        return Ok(json!({"usage": USAGE}));
    }
    let Some(command) = raw.first() else {
        return Err(args::usage(format!("missing command\n{USAGE}")));
    };
    let rest = &raw[1..];
    match command.as_str() {
        "profile" => {
            if rest.is_empty() {
                return auth::profile(&["show".to_owned()]).await;
            }
            auth::profile(rest).await
        }
        "--version" | "version" => Ok(json!({"version": env!("CARGO_PKG_VERSION")})),
        "login" => auth::login(rest).await,
        "logout" => auth::logout(rest).await,
        "status" => auth::status(rest).await,
        "whoami" => auth::whoami(rest).await,
        "daily" => daily::dispatch(rest).await,
        "problems" => problems::dispatch(rest).await,
        "stats" => reports::stats(rest).await,
        "leaderboards" => reports::leaderboards(rest).await,
        "medals" => reports::medals(rest).await,
        other => Err(args::usage(format!("unknown command {other:?}\n{USAGE}"))),
    }
}

pub(crate) async fn connect_client() -> SiteResult<SiteClient> {
    let (client, _account) = crate::session::connect().await?;
    Ok(client)
}

pub(crate) fn persist(client: &SiteClient) {
    if let Err(error) = client.save_cookies() {
        eprintln!("warning: could not save cookies: {}", error.message);
    }
}

pub(crate) fn to_value<T: serde::Serialize>(value: &T) -> SiteResult<Value> {
    serde_json::to_value(value)
        .map_err(|error| SiteError::new(ErrorCode::Io, format!("cannot encode result: {error}")))
}
