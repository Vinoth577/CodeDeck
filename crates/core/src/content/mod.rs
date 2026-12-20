use std::collections::{BTreeMap, HashMap};
use std::fmt::{Display, Formatter};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

use crate::ProgramId;

const BUNDLED_CORPUS: &str = include_str!("../../../../assets/corpus/bundle.json");
const MAX_FUZZY_DISTANCE_SCORE: f64 = 0.30;

/// Errors encountered while loading or searching the offline content corpus.
#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum ContentError {
    #[error("invalid corpus bundle: {0}")]
    Bundle(String),
    #[error("invalid statement {path:?}: {message}")]
    Statement { path: String, message: String },
    #[error("invalid content path: {0}")]
    InvalidPath(String),
    #[error("duplicate corpus item key: {0}")]
    DuplicateItem(String),
    #[error("solution file has no matching statement: {0}")]
    OrphanSolution(String),
    #[error("invalid page size: must be greater than zero")]
    InvalidPageSize,
}

/// Relative file and UTF-8 contents used to build a corpus snapshot.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ContentFile {
    pub path: String,
    pub contents: String,
}

#[derive(Clone, Debug, Deserialize)]
struct CorpusBundle {
    schema_version: u32,
    source_commit: String,
    statements: Vec<ContentFile>,
    solutions: Vec<ContentFile>,
}

/// Stable corpus key: numeric SkillRack ID or a Learn-unit statement slug.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CorpusId(String);

impl CorpusId {
    /// Parses a numeric editor ID or Learn-unit slug used by the content corpus.
    pub fn parse(value: impl Into<String>) -> Result<Self, ContentError> {
        Self::new(value.into())
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn new(value: String) -> Result<Self, ContentError> {
        if value.is_empty()
            || value.chars().any(char::is_whitespace)
            || value.contains('/')
            || value.contains('\\')
        {
            return Err(ContentError::InvalidPath(value));
        }
        Ok(Self(value))
    }
}

impl Display for CorpusId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Trust label for a corpus solution, separate from a user's live site state.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SolutionTrust {
    VerifiedRecorded,
    SolvedInspected,
    SiteViewed,
    UnsolvedAuthored,
}

impl SolutionTrust {
    const fn rank(self) -> u8 {
        match self {
            Self::VerifiedRecorded => 0,
            Self::SolvedInspected => 1,
            Self::SiteViewed => 2,
            Self::UnsolvedAuthored => 3,
        }
    }
}

/// User's live site state. M4 has no synced state yet, so corpus entries default to `Unknown`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SiteStatus {
    Solved,
    Attempted,
    Unknown,
}

/// Filter over user site state for the Product API's status facet.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SiteStateFilter {
    Solved,
    Attempted,
    NotSolved,
    Unknown,
}

/// Typed fields parsed from a statement's YAML frontmatter.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Frontmatter {
    pub program_id: Option<ProgramId>,
    pub level: Option<u8>,
    pub category_index: Option<u32>,
    pub track_index: Option<u32>,
    pub set_index: Option<u32>,
    pub unit_index: Option<u32>,
    pub unit_label: Option<String>,
    pub chapter_title: Option<String>,
    pub title: String,
    #[serde(default)]
    pub languages_available: Vec<String>,
    pub language_used: Option<String>,
    pub contract: Option<String>,
    pub shape: Option<String>,
    pub submit_as: Option<String>,
    pub status: SolutionTrust,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// A local solution and its corpus trust label.
#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct Solution {
    pub language: String,
    pub path: String,
    pub code: String,
    pub status: SolutionTrust,
}

/// Full statement data returned by `corpus.statement(id)`.
#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct StatementDoc {
    pub id: CorpusId,
    pub program_id: Option<ProgramId>,
    pub title: String,
    pub metadata: Frontmatter,
    pub markdown: String,
    pub body: String,
}

/// Search result summary, with user's site state kept distinct from solution trust.
#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProblemSummary {
    pub id: CorpusId,
    pub program_id: Option<ProgramId>,
    pub title: String,
    pub level: Option<u8>,
    pub category_index: Option<u32>,
    pub chapter_title: Option<String>,
    pub status: SiteStatus,
    pub solution_trust: Option<SolutionTrust>,
    pub solution_count: usize,
    pub tags: Vec<String>,
}

/// Facets supported by the offline corpus search.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchFacets {
    pub level: Option<u8>,
    pub category: Option<u32>,
    pub status: Option<SiteStateFilter>,
    pub tags: Vec<String>,
}

/// One local search request. Page numbering is zero-based.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SearchRequest {
    pub query: String,
    #[serde(default)]
    pub facets: SearchFacets,
    pub page: PageRequest,
}

/// Zero-based page request for corpus search.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PageRequest {
    pub page: usize,
    pub page_size: usize,
}

/// A page of local search results.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: usize,
    pub page_size: usize,
    pub total: usize,
}

#[derive(Clone)]
struct Problem {
    statement: StatementDoc,
    statement_stem: String,
    excerpt: String,
    solutions: Vec<Solution>,
    tags: Vec<String>,
}

/// Validated, immutable offline corpus index.
#[derive(Clone)]
pub struct Corpus {
    source_commit: String,
    problems: Vec<Problem>,
    by_id: HashMap<CorpusId, usize>,
    solution_count: usize,
}

mod corpus;
mod parse;
mod search;

#[cfg(test)]
mod tests;
