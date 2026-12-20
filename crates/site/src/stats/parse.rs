use std::sync::LazyLock;

use codedeck_parsers::{html_to_text, parse_html};
use regex::Regex;
use serde::Serialize;

mod score;
mod time;

pub use score::{ScoreAnalysis, parse_score_analysis};
pub use time::{TimeRow, parse_time_rows};

static SCORE_VIEW_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s+View$").expect("score view regex is valid"));
static REFID_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"REFID:\s*(\d+)").expect("refid regex is valid"));
static Q_CELL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\(REF=(\d+)\)\s*:\s*(.*)").expect("question cell regex is valid")
});
static Q_LABEL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(Q\d+\))\s*(.*)$").expect("question label regex is valid"));
static SCHEDULE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\(ScheduleId-\s*(\d+)\)\(Id-\s*(\d+)\)").expect("schedule regex is valid")
});
static CODE_SUMMARY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"Total Challenges:\s*([\d,]+)\s+Solved:\s*(\d+)\s+Points:\s*([\d.]+)\s+Resume Count:\s*(\d+)",
    )
    .expect("code summary regex is valid")
});
static WINDOW_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(\d{1,2}-[A-Za-z]{3}-\d{4} \d{1,2}:\d{2})\s*to\s*(\d{1,2}-[A-Za-z]{3}-\d{4} \d{1,2}:\d{2})",
    )
    .expect("window regex is valid")
});

#[derive(Clone, Debug, Serialize)]
pub struct McqReportRow {
    pub index: usize,
    pub name: String,
    pub refid: Option<String>,
    pub score: String,
    pub date: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct McqQuestion {
    pub label: String,
    pub secs: String,
    pub score: String,
    pub refid: Option<String>,
    pub text: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct McqDetail {
    pub name: String,
    pub summary_lines: Vec<String>,
    pub questions: Vec<McqQuestion>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CodeReportRow {
    pub index: usize,
    pub name: String,
    pub schedule_id: String,
    pub test_id: String,
    pub window: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<CodeSummary>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CodeSummary {
    /// Raw site value: a per-set comma list such as "2,4".
    pub challenges: String,
    /// Challenge count: the sum of the comma-separated parts.
    pub total: usize,
    pub solved: usize,
    pub points: String,
    pub resume_count: usize,
}

/// Parses MCQ report list rows from `reportcenter.xhtml`.
#[must_use]
pub fn parse_mcq_list(html: &str) -> Vec<McqReportRow> {
    let document = parse_html(html);
    let rows = document.rows_where(|node| {
        node.attrs
            .get("id")
            .is_some_and(|id| id.ends_with("tbl_data"))
    });
    let mut output = Vec::new();
    for (index, row) in rows.into_iter().enumerate() {
        let cells = document.cells_of(row);
        if cells.len() < 3 {
            continue;
        }
        let refid = REFID_RE
            .captures(&cells[0])
            .map(|captures| captures[1].to_owned());
        let without_ref = REFID_RE.replace_all(&cells[0], "");
        let parts: Vec<String> = without_ref
            .split('|')
            .map(|part| part.trim().to_owned())
            .filter(|part| !part.is_empty() && part != "View")
            .collect();
        let name = parts
            .first()
            .map(|part| part.split_whitespace().collect::<Vec<_>>().join(" "))
            .unwrap_or_default();
        let score = SCORE_VIEW_RE.replace(&cells[1], "").trim().to_owned();
        output.push(McqReportRow {
            index,
            name,
            refid,
            score,
            date: cells[2].clone(),
        });
    }
    output
}

/// Parses an MCQ exam detail page.
#[must_use]
pub fn parse_mcq_detail(html: &str) -> McqDetail {
    let lines: Vec<String> = html_to_text(html)
        .lines()
        .map(|line| line.trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect();
    let summary: Vec<String> = lines
        .iter()
        .filter(|line| {
            line.starts_with("Total TIme")
                || line.starts_with("Total Time")
                || line.starts_with("Scored Date/Time")
                || line.starts_with("Time Consumed")
                || line.starts_with("Percentage Score")
                || line.starts_with("EXCELLENT")
                || line.contains("Keep it Up")
        })
        .cloned()
        .collect();
    let mut name = lines
        .iter()
        .find(|line| line.contains(" - ") && line.len() < 80 && !line.contains("Score Report"))
        .cloned()
        .unwrap_or_default();
    if let Some(rest) = name.strip_prefix("Exam Name:") {
        name = rest.trim().to_owned();
    }
    let document = parse_html(html);
    let rows = document.rows_where(|node| {
        node.attrs
            .get("id")
            .is_some_and(|id| id.ends_with("qlist_tbl_data"))
    });
    let mut questions = Vec::new();
    for row in rows {
        let cells = document.cells_of(row);
        if cells.len() < 3 {
            continue;
        }
        let Some(label_caps) = Q_LABEL_RE.captures(&cells[0]) else {
            continue;
        };
        let ref_caps = Q_CELL_RE.captures(&cells[2]);
        questions.push(McqQuestion {
            label: label_caps[1].to_owned(),
            secs: label_caps[2].trim().to_owned(),
            score: cells[1].clone(),
            refid: ref_caps.as_ref().map(|caps| caps[1].to_owned()),
            text: ref_caps
                .as_ref()
                .map_or_else(|| cells[2].clone(), |caps| caps[2].to_owned()),
        });
    }
    McqDetail {
        name,
        summary_lines: summary,
        questions,
    }
}

/// Parses code-report list rows from a full page or fragment.
#[must_use]
pub fn parse_code_rows(html: &str, start_index: usize) -> Vec<CodeReportRow> {
    let text = html_to_text(html);
    let mut rows = Vec::new();
    for captures in SCHEDULE_RE.captures_iter(&text) {
        let Some(overall) = captures.get(0) else {
            continue;
        };
        let before = &text[..overall.start()];
        let name = before
            .lines()
            .map(str::trim)
            .rfind(|line| !line.is_empty())
            .unwrap_or("")
            .to_owned();
        let after: String = text[overall.end()..].chars().take(200).collect();
        let window = WINDOW_RE
            .captures(&after)
            .map_or_else(String::new, |caps| format!("{} to {}", &caps[1], &caps[2]));
        rows.push(CodeReportRow {
            index: start_index + rows.len(),
            name,
            schedule_id: captures[1].to_owned(),
            test_id: captures[2].to_owned(),
            window,
            summary: None,
        });
    }
    rows
}

/// Parses the code-test summary line.
#[must_use]
pub fn parse_code_summary(html: &str) -> Option<CodeSummary> {
    let text = html_to_text(html);
    let captures = CODE_SUMMARY_RE.captures(&text)?;
    let challenges = captures[1].to_owned();
    let total = challenges
        .split(',')
        .filter_map(|part| part.trim().parse::<usize>().ok())
        .sum();
    Some(CodeSummary {
        challenges,
        total,
        solved: captures[2].parse().ok()?,
        points: captures[3].to_owned(),
        resume_count: captures[4].parse().ok()?,
    })
}
