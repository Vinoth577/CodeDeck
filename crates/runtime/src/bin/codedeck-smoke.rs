use std::process::ExitCode;

use codedeck_core::{CorpusId, LocalDate, PageRequest, SearchFacets, SearchRequest};
use codedeck_runtime::{ProductApi, solve_captcha_at_path};
use serde_json::{Value, json};

const USAGE: &str = "\
CodeDeck Rust validation CLI (local only)

Required for Product API commands:
  --state-file PATH

Operations (choose exactly one):
  --search QUERY [--page N] [--page-size N]
  --statement CORPUS_ID
  --solutions CORPUS_ID
  --bookmarks
  --bookmark-add CORPUS_ID
  --bookmark-remove CORPUS_ID
  --note-get CORPUS_ID
  --note-set CORPUS_ID --text TEXT
  --streak-current YYYY-MM-DD
  --captcha PATH

Options:
  --content-root PATH   Local snapshot directory (default: .)
  --state-file PATH     Local JSON state file; never a credential file
  --help

This tool does not access SkillRack or accept credentials.
";

#[derive(Debug)]
enum Command {
    Captcha(String),
    Api(Operation),
}

#[derive(Debug)]
enum Operation {
    Search(String),
    Statement(String),
    Solutions(String),
    Bookmarks,
    BookmarkAdd(String),
    BookmarkRemove(String),
    NoteGet(String),
    NoteSet(String),
    StreakCurrent(String),
}

#[derive(Debug)]
struct Options {
    operation: Option<Command>,
    state_file: Option<String>,
    content_root: Option<String>,
    text: Option<String>,
    page: Option<u32>,
    page_size: Option<u32>,
}

#[derive(Debug)]
struct CliError {
    code: &'static str,
    message: String,
}

impl CliError {
    fn usage(message: impl Into<String>) -> Self {
        Self {
            code: "usage",
            message: message.into(),
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(value) => match serde_json::to_string_pretty(&value) {
            Ok(output) => {
                println!("{output}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{{\"code\":\"encoding_error\",\"message\":\"{error}\"}}");
                ExitCode::FAILURE
            }
        },
        Err(error) => {
            eprintln!("{}", json!({"code": error.code, "message": error.message}));
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<Value, CliError> {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_| CliError::usage("arguments must be valid UTF-8"))
        })
        .collect::<Result<Vec<String>, CliError>>()?;
    let options = parse_args(args.into_iter())?;
    let operation = options
        .operation
        .ok_or_else(|| CliError::usage("select exactly one operation; use --help"))?;

    let operation = match operation {
        Command::Captcha(path) => {
            let result = solve_captcha_at_path(path).map_err(api_error)?;
            return Ok(json!({"value": result}));
        }
        Command::Api(operation) => operation,
    };

    let state_file = options
        .state_file
        .ok_or_else(|| CliError::usage("--state-file is required for this operation"))?;
    let api = ProductApi::open(
        options.content_root.unwrap_or_else(|| ".".to_owned()),
        state_file,
    )
    .map_err(api_error)?;

    match operation {
        Operation::Search(query) => {
            let page = api
                .search(&SearchRequest {
                    query,
                    facets: SearchFacets::default(),
                    page: PageRequest {
                        page: options.page.unwrap_or(0) as usize,
                        page_size: options.page_size.unwrap_or(20) as usize,
                    },
                })
                .map_err(api_error)?;
            serde_json::to_value(page).map_err(json_error)
        }
        Operation::Statement(raw_id) => {
            let id = corpus_id(raw_id)?;
            Ok(json!({"value": api.statement(&id)}))
        }
        Operation::Solutions(raw_id) => {
            let id = corpus_id(raw_id)?;
            Ok(json!({"value": api.solutions(&id)}))
        }
        Operation::Bookmarks => api
            .bookmarks()
            .map(|items| json!({"value": items}))
            .map_err(api_error),
        Operation::BookmarkAdd(raw_id) => {
            api.bookmark_add(corpus_id(raw_id)?).map_err(api_error)?;
            Ok(json!({"ok": true}))
        }
        Operation::BookmarkRemove(raw_id) => {
            api.bookmark_remove(corpus_id(raw_id)?).map_err(api_error)?;
            Ok(json!({"ok": true}))
        }
        Operation::NoteGet(raw_id) => {
            let id = corpus_id(raw_id)?;
            api.note_get(&id)
                .map(|note| json!({"value": note}))
                .map_err(api_error)
        }
        Operation::NoteSet(raw_id) => {
            let id = corpus_id(raw_id)?;
            let text = options
                .text
                .ok_or_else(|| CliError::usage("--note-set requires --text"))?;
            api.note_set(id, text).map_err(api_error)?;
            Ok(json!({"ok": true}))
        }
        Operation::StreakCurrent(raw_date) => {
            let date = LocalDate::parse(raw_date)
                .map_err(|_| CliError::usage("date must be a valid YYYY-MM-DD value"))?;
            api.streak_current(&date)
                .map(|days| json!({"value": days}))
                .map_err(api_error)
        }
    }
}

fn parse_args(args: impl Iterator<Item = String>) -> Result<Options, CliError> {
    let mut options = Options {
        operation: None,
        state_file: None,
        content_root: None,
        text: None,
        page: None,
        page_size: None,
    };
    let mut args = args;

    while let Some(flag) = args.next() {
        if flag == "--help" || flag == "-h" {
            print!("{USAGE}");
            std::process::exit(0);
        }
        match flag.as_str() {
            "--content-root" => {
                set_once(&mut options.content_root, value(&mut args, &flag)?, &flag)?
            }
            "--state-file" => set_once(&mut options.state_file, value(&mut args, &flag)?, &flag)?,
            "--text" => set_once(&mut options.text, value(&mut args, &flag)?, &flag)?,
            "--page" => set_once(&mut options.page, number(&mut args, &flag)?, &flag)?,
            "--page-size" => set_once(&mut options.page_size, number(&mut args, &flag)?, &flag)?,
            "--search" => set_operation(
                &mut options,
                Command::Api(Operation::Search(value(&mut args, &flag)?)),
            )?,
            "--statement" => set_operation(
                &mut options,
                Command::Api(Operation::Statement(value(&mut args, &flag)?)),
            )?,
            "--solutions" => set_operation(
                &mut options,
                Command::Api(Operation::Solutions(value(&mut args, &flag)?)),
            )?,
            "--bookmarks" => set_operation(&mut options, Command::Api(Operation::Bookmarks))?,
            "--bookmark-add" => set_operation(
                &mut options,
                Command::Api(Operation::BookmarkAdd(value(&mut args, &flag)?)),
            )?,
            "--bookmark-remove" => set_operation(
                &mut options,
                Command::Api(Operation::BookmarkRemove(value(&mut args, &flag)?)),
            )?,
            "--note-get" => set_operation(
                &mut options,
                Command::Api(Operation::NoteGet(value(&mut args, &flag)?)),
            )?,
            "--note-set" => set_operation(
                &mut options,
                Command::Api(Operation::NoteSet(value(&mut args, &flag)?)),
            )?,
            "--streak-current" => set_operation(
                &mut options,
                Command::Api(Operation::StreakCurrent(value(&mut args, &flag)?)),
            )?,
            "--captcha" => set_operation(&mut options, Command::Captcha(value(&mut args, &flag)?))?,
            _ => return Err(CliError::usage(format!("unknown flag: {flag}"))),
        }
    }
    if options.page_size == Some(0) {
        return Err(CliError::usage("--page-size must be greater than zero"));
    }
    if options.text.is_some()
        && !matches!(options.operation, Some(Command::Api(Operation::NoteSet(_))))
    {
        return Err(CliError::usage(
            "--text is only valid together with --note-set",
        ));
    }
    if (options.page.is_some() || options.page_size.is_some())
        && !matches!(options.operation, Some(Command::Api(Operation::Search(_))))
    {
        return Err(CliError::usage(
            "--page and --page-size are only valid together with --search",
        ));
    }
    Ok(options)
}

fn set_once<T>(slot: &mut Option<T>, new_value: T, flag: &str) -> Result<(), CliError> {
    if slot.replace(new_value).is_some() {
        return Err(CliError::usage(format!("{flag} may be given only once")));
    }
    Ok(())
}

fn value(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, CliError> {
    match args.next() {
        Some(value) if !value.starts_with("--") => Ok(value),
        _ => Err(CliError::usage(format!("{flag} requires a value"))),
    }
}

fn number(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<u32, CliError> {
    value(args, flag)?
        .parse()
        .map_err(|_| CliError::usage(format!("{flag} requires a non-negative integer")))
}

fn set_operation(options: &mut Options, operation: Command) -> Result<(), CliError> {
    if options.operation.replace(operation).is_some() {
        return Err(CliError::usage("choose exactly one operation"));
    }
    Ok(())
}

fn corpus_id(raw_id: String) -> Result<CorpusId, CliError> {
    CorpusId::parse(raw_id).map_err(|_| CliError::usage("invalid corpus item identifier"))
}

fn api_error(error: codedeck_runtime::ApiError) -> CliError {
    let code = match error.code {
        codedeck_runtime::ApiErrorCode::Content => "content",
        codedeck_runtime::ApiErrorCode::State => "state",
        codedeck_runtime::ApiErrorCode::Jobs => "jobs",
        codedeck_runtime::ApiErrorCode::CaptchaInput => "captcha_input",
        codedeck_runtime::ApiErrorCode::InvalidInput => "invalid_input",
    };
    CliError {
        code,
        message: error.message,
    }
}

fn json_error(error: serde_json::Error) -> CliError {
    CliError {
        code: "encoding_error",
        message: error.to_string(),
    }
}
