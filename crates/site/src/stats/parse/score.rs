//! Score-analysis card parsing.

use std::sync::LazyLock;

use codedeck_parsers::html_to_text;
use regex::Regex;
use serde::Serialize;

static CORRECT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Correct = (\d+)$").expect("correct regex is valid"));
static WRONG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Wrong = (\d+)$").expect("wrong regex is valid"));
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
