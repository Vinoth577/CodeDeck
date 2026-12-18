use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use codedeck_core::{Corpus, SearchRequest};
use serde_json::{Value, json};

fn main() -> Result<(), Box<dyn Error>> {
    let manifest_path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("usage: cargo run --example search_results -- MANIFEST.json")?;
    let manifest: Value = serde_json::from_slice(&fs::read(&manifest_path)?)?;
    let fixtures = manifest
        .get("fixtures")
        .and_then(Value::as_array)
        .ok_or("manifest must contain a fixtures array")?;
    let base = manifest_path
        .parent()
        .ok_or("manifest path must have a parent directory")?;
    let corpus = Corpus::bundled()?;
    let stdout = io::stdout();
    let mut output = stdout.lock();
    for fixture in fixtures {
        let id = fixture
            .get("id")
            .and_then(Value::as_str)
            .ok_or("fixture id must be a string")?;
        let input = fixture
            .get("input")
            .and_then(Value::as_str)
            .ok_or("fixture input must be a relative path")?;
        let request: SearchRequest = serde_json::from_slice(&fs::read(base.join(input))?)?;
        let page = corpus.search(&request)?;
        let value = page
            .items
            .into_iter()
            .map(|problem| problem.id.to_string())
            .collect::<Vec<_>>();
        writeln!(
            output,
            "{}",
            serde_json::to_string(&json!({"id": id, "value": value}))?
        )?;
    }
    Ok(())
}
