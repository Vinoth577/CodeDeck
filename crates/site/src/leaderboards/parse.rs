//! Leaderboard row parsing (pure HTML helpers).

use std::sync::LazyLock;

use codedeck_parsers::{html_to_text, parse_html};
use regex::Regex;

use super::board::LeaderEntry;

static NOTE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(Last updated on:[^\n]+|Update Frequency:[^\n]+)")
        .expect("leaderboard note regex is valid")
});

/// Parses leaderboard rows from one page/fragment.
///
/// `data-ri` is the global row index (it continues across Ajax pages,
/// live-verified on the code, daily and medals datatables), so the rank is
/// `data-ri + 1` with no page offset. `daily` selects the daily board row
/// shape; the college text fills the registration slot of the shared entry.
#[must_use]
pub fn parse_rows(html: &str, daily: bool) -> Vec<LeaderEntry> {
    let document = parse_html(html);
    let mut entries = Vec::new();
    for id in document.iter_nodes(document.root()) {
        let Some(node) = document.node(id) else {
            continue;
        };
        if node.tag != "tr" {
            continue;
        }
        let Some(data_ri) = node.attrs.get("data-ri") else {
            continue;
        };
        let cells = document.cells_of(id);
        let (name, score_text, registration, branch) = if daily {
            if cells.len() < 5 {
                continue;
            }
            (
                cells[1].clone(),
                cells[2].clone(),
                cells[3].clone(),
                cells[4].clone(),
            )
        } else {
            if cells.len() < 4 {
                continue;
            }
            (
                cells[0].clone(),
                cells[3].clone(),
                cells[2].clone(),
                cells[1].clone(),
            )
        };
        let (Ok(ri), Ok(score)) = (
            data_ri.parse::<usize>(),
            score_text.replace(',', "").parse::<u64>(),
        ) else {
            continue;
        };
        entries.push(LeaderEntry {
            rank: (ri + 1) as u64,
            name,
            branch,
            registration,
            score,
        });
    }
    entries
}

/// Extracts the "Last updated on"/"Update Frequency" note.
#[must_use]
pub fn note_from_html(html: &str) -> Option<String> {
    let text = html_to_text(html);
    NOTE_RE
        .captures(&text)
        .map(|captures| captures[1].trim().to_owned())
}
