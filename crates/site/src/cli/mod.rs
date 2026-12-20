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

/// One top-level command; help text and dispatch share this table.
pub struct CommandSpec {
    pub name: &'static str,
    pub summary: &'static str,
}

pub const COMMANDS: [CommandSpec; 10] = [
    CommandSpec {
        name: "login",
        summary: "authenticate and store credentials",
    },
    CommandSpec {
        name: "logout",
        summary: "delete the stored password and cached session",
    },
    CommandSpec {
        name: "status",
        summary: "show credential/session storage state",
    },
    CommandSpec {
        name: "whoami",
        summary: "show the account behind the current session",
    },
    CommandSpec {
        name: "profile",
        summary: "profile commands (default: show)",
    },
    CommandSpec {
        name: "daily",
        summary: "Daily Challenge/Test: show, open, solve",
    },
    CommandSpec {
        name: "problems",
        summary: "browse, crawl and solve problems",
    },
    CommandSpec {
        name: "stats",
        summary: "MCQ/code reports, score snapshot, time analysis",
    },
    CommandSpec {
        name: "leaderboards",
        summary: "code/MCQ/daily leaderboard lists",
    },
    CommandSpec {
        name: "medals",
        summary: "Team Medals summary, students and filter",
    },
];

#[must_use]
pub fn usage_text() -> String {
    let names: Vec<&str> = COMMANDS.iter().map(|spec| spec.name).collect();
    format!(
        "codedeck-skillrack <command> [flags] (all output is JSON)\ncommands: {}",
        names.join(", ")
    )
}

/// Dispatch target for one command name; the enum match is exhaustive.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Command {
    Login,
    Logout,
    Status,
    Whoami,
    Profile,
    Daily,
    Problems,
    Stats,
    Leaderboards,
    Medals,
}

fn command_for(name: &str) -> Option<Command> {
    match name {
        "login" => Some(Command::Login),
        "logout" => Some(Command::Logout),
        "status" => Some(Command::Status),
        "whoami" => Some(Command::Whoami),
        "profile" => Some(Command::Profile),
        "daily" => Some(Command::Daily),
        "problems" => Some(Command::Problems),
        "stats" => Some(Command::Stats),
        "leaderboards" => Some(Command::Leaderboards),
        "medals" => Some(Command::Medals),
        _ => None,
    }
}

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
        return Ok(json!({"usage": usage_text()}));
    }
    let Some(name) = raw.first() else {
        return Err(args::usage(format!("missing command\n{}", usage_text())));
    };
    let rest = &raw[1..];
    if name == "--version" || name == "version" {
        return Ok(json!({"version": env!("CARGO_PKG_VERSION")}));
    }
    let Some(command) = command_for(name) else {
        return Err(args::usage(format!(
            "unknown command {name:?}\n{}",
            usage_text()
        )));
    };
    match command {
        Command::Login => auth::login(rest).await,
        Command::Logout => auth::logout(rest).await,
        Command::Status => auth::status(rest).await,
        Command::Whoami => auth::whoami(rest).await,
        Command::Profile => {
            if rest.is_empty() {
                auth::profile(&["show".to_owned()]).await
            } else {
                auth::profile(rest).await
            }
        }
        Command::Daily => daily::dispatch(rest).await,
        Command::Problems => problems::dispatch(rest).await,
        Command::Stats => reports::stats(rest).await,
        Command::Leaderboards => reports::leaderboards(rest).await,
        Command::Medals => reports::medals(rest).await,
    }
}

pub(crate) async fn connect_client() -> SiteResult<SiteClient> {
    let (client, _account) = crate::platform::session::connect().await?;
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

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{COMMANDS, command_for};

    #[test]
    fn every_documented_command_dispatches() {
        let mut names = HashSet::new();
        for spec in &COMMANDS {
            assert!(names.insert(spec.name), "duplicate command {}", spec.name);
            assert!(
                command_for(spec.name).is_some(),
                "{} is documented but not dispatched",
                spec.name
            );
        }
    }
}
