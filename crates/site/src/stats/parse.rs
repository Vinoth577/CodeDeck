use std::sync::LazyLock;

use codedeck_parsers::{html_to_text, parse_html};
use regex::Regex;
use serde::Serialize;

static REFID_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"REFID:\s*(\d+)").expect("refid regex is valid"));
static Q_CELL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\(REF=(\d+)\)\s*:\s*(.*)").expect("question cell regex is valid")
});
static Q_LABEL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(Q\d+\))\s*(.*)$").expect("question label regex is valid"));
static SCORE_VIEW_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s+View$").expect("score view regex is valid"));
static SCHEDULE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\(ScheduleId-\s*(\d+)\)\(Id-\s*(\d+)\)").expect("schedule regex is valid")
});
static CODE_SUMMARY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"Total Challenges:\s*(\d+)\s+Solved:\s*(\d+)\s+Points:\s*([\d.]+)\s+Resume Count:\s*(\d+)",
    )
    .expect("code summary regex is valid")
});
static WINDOW_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(\d{1,2}-[A-Za-z]{3}-\d{4} \d{1,2}:\d{2})\s*to\s*(\d{1,2}-[A-Za-z]{3}-\d{4} \d{1,2}:\d{2})",
    )
    .expect("window regex is valid")
});
static CORRECT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Correct = (\d+)$").expect("correct regex is valid"));
static WRONG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Wrong = (\d+)$").expect("wrong regex is valid"));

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
}

#[derive(Clone, Debug, Serialize)]
pub struct CodeSummary {
    pub total: usize,
    pub solved: usize,
    pub points: String,
    pub resume_count: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct TopicCard {
    pub name: String,
    pub correct: usize,
    pub wrong: usize,
    pub verdict: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ScoreAnalysis {
    pub previous_at: Option<String>,
    pub topics: Vec<TopicCard>,
    pub subtopics: Vec<TopicCard>,
}

#[derive(Clone, Debug, Serialize)]
pub struct TimeRow {
    pub question: String,
    pub time_spent: String,
    pub topic: String,
    pub subtopic: String,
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
        });
    }
    rows
}

/// Parses the code-test summary line.
#[must_use]
pub fn parse_code_summary(html: &str) -> Option<CodeSummary> {
    let text = html_to_text(html);
    let captures = CODE_SUMMARY_RE.captures(&text)?;
    Some(CodeSummary {
        total: captures[1].parse().ok()?,
        solved: captures[2].parse().ok()?,
        points: captures[3].to_owned(),
        resume_count: captures[4].parse().ok()?,
    })
}

struct ScoreBuilder {
    previous_at: Option<String>,
    topics: Vec<TopicCard>,
    subtopics: Vec<TopicCard>,
    section: Option<&'static str>,
    current_name: Option<String>,
    pending_correct: Option<usize>,
    pending_wrong: Option<usize>,
}

impl ScoreBuilder {
    fn new() -> Self {
        Self {
            previous_at: None,
            topics: Vec::new(),
            subtopics: Vec::new(),
            section: None,
            current_name: None,
            pending_correct: None,
            pending_wrong: None,
        }
    }

    fn flush(&mut self, verdict: Option<String>) {
        if let (Some(name), Some(correct), Some(wrong)) = (
            self.current_name.take(),
            self.pending_correct.take(),
            self.pending_wrong.take(),
        ) {
            let card = TopicCard {
                name,
                correct,
                wrong,
                verdict,
            };
            if self.section == Some("subtopics") {
                self.subtopics.push(card);
            } else {
                self.topics.push(card);
            }
        }
        self.current_name = None;
        self.pending_correct = None;
        self.pending_wrong = None;
    }

    fn feed(&mut self, line: &str) {
        if let Some(rest) = line.strip_prefix("Previous Analysis at:") {
            self.previous_at = Some(rest.trim().to_owned());
        } else if line == "Topic Analysis" {
            self.flush(None);
            self.section = Some("topics");
        } else if line.starts_with("Sub-Topic Analysis") {
            self.flush(None);
            self.section = Some("subtopics");
        } else if let Some(captures) = CORRECT_RE.captures(line) {
            if self.current_name.is_some() {
                self.pending_correct = captures[1].parse().ok();
            }
        } else if let Some(captures) = WRONG_RE.captures(line) {
            if self.current_name.is_some() {
                self.pending_wrong = captures[1].parse().ok();
                if self.section != Some("subtopics") {
                    self.flush(None);
                }
            }
        } else if (line == "STRONG" || line == "WEAK") && self.current_name.is_some() {
            self.flush(Some(line.to_owned()));
        } else if matches!(self.section, Some("topics" | "subtopics"))
            && !line.starts_with("Correct")
            && !line.starts_with("Wrong")
        {
            self.flush(None);
            self.current_name = Some(line.to_owned());
        }
    }
}

/// Parses the score-analysis page into topic/subtopic cards.
#[must_use]
pub fn parse_score_analysis(html: &str) -> ScoreAnalysis {
    let mut builder = ScoreBuilder::new();
    for line in html_to_text(html).lines() {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            builder.feed(trimmed);
        }
    }
    builder.flush(None);
    ScoreAnalysis {
        previous_at: builder.previous_at,
        topics: builder.topics,
        subtopics: builder.subtopics,
    }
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
