//! Time-analysis row parsing.

use codedeck_parsers::parse_html;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct TimeRow {
    pub question: String,
    pub time_spent: String,
    pub topic: String,
    pub subtopic: String,
}
/// Parses time-analysis rows from the results table.
#[must_use]
pub fn parse_time_rows(html: &str) -> Vec<TimeRow> {
    let document = parse_html(html);
    let target = document.first_where(document.root(), |node| {
        node.tag == "tbody"
            && node
                .attrs
                .get("id")
                .is_some_and(|id| id.contains("timeconsumingqnstbl"))
    });
    let rows = target.map_or_else(
        || {
            document.rows_where(|node| {
                node.attrs
                    .get("id")
                    .is_some_and(|id| id.ends_with("tbl_data"))
            })
        },
        |tbody| document.rows_of(tbody),
    );
    rows.into_iter()
        .filter_map(|row| {
            let cells = document.cells_of(row);
            (cells.len() >= 4).then(|| TimeRow {
                question: cells[0].clone(),
                time_spent: cells[1].clone(),
                topic: cells[2].clone(),
                subtopic: cells[3].clone(),
            })
        })
        .collect()
}
