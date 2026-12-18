use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use codedeck_captcha::solve_captcha_png;

fn main() -> Result<(), Box<dyn Error>> {
    let directory = std::env::args_os()
        .nth(1)
        .ok_or("usage: cargo run --example captcha_results -- IMAGE_DIRECTORY")?;
    let directory = Path::new(&directory);
    let mut paths = fs::read_dir(directory)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();

    let stdout = io::stdout();
    let mut output = stdout.lock();
    for path in paths.into_iter().filter(|path| path.is_file()) {
        let id = path
            .file_stem()
            .and_then(|value| value.to_str())
            .ok_or("fixture filename must be UTF-8")?;
        if !id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return Err("fixture ID must contain only ASCII letters, digits, '-' or '_'".into());
        }
        let bytes = fs::read(&path)?;
        let value = solve_captcha_png(&bytes)
            .map_or_else(|| "null".to_owned(), |answer| answer.to_string());
        writeln!(output, "{{\"id\":\"{id}\",\"value\":{value}}}")?;
    }
    Ok(())
}
