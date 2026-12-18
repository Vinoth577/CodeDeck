use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::{Display, Formatter};
use std::path::{Component, Path};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

use crate::ProgramId;

const BUNDLED_CORPUS: &str = include_str!("../../../assets/corpus/bundle.json");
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

impl Corpus {
    /// Loads the compile-time bundled snapshot and validates every statement and solution.
    pub fn bundled() -> Result<Self, ContentError> {
        Self::from_bundle_json(BUNDLED_CORPUS)
    }

    /// Loads a serialized bundle with schema version 1.
    pub fn from_bundle_json(json: &str) -> Result<Self, ContentError> {
        let bundle: CorpusBundle =
            serde_json::from_str(json).map_err(|error| ContentError::Bundle(error.to_string()))?;
        if bundle.schema_version != 1 {
            return Err(ContentError::Bundle(format!(
                "unsupported schema version {}",
                bundle.schema_version
            )));
        }
        if bundle.source_commit.trim().is_empty() {
            return Err(ContentError::Bundle("source_commit is empty".to_owned()));
        }
        Self::from_files(bundle.source_commit, bundle.statements, bundle.solutions)
    }

    /// Builds a validated corpus from relative Markdown and solution paths.
    pub fn from_files(
        source_commit: impl Into<String>,
        statements: Vec<ContentFile>,
        solution_files: Vec<ContentFile>,
    ) -> Result<Self, ContentError> {
        let mut parsed = Vec::with_capacity(statements.len());
        let mut by_id = HashMap::with_capacity(statements.len());
        for file in statements {
            validate_content_path(&file.path, "statements")?;
            let path = Path::new(&file.path);
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .ok_or_else(|| ContentError::InvalidPath(file.path.clone()))?;
            let (metadata, body) = parse_statement(&file.path, &file.contents)?;
            let id = CorpusId::new(metadata.program_id.map_or_else(
                || stem.to_owned(),
                |program_id| program_id.get().to_string(),
            ))?;
            if by_id.insert(id.clone(), parsed.len()).is_some() {
                return Err(ContentError::DuplicateItem(id.to_string()));
            }
            let excerpt = statement_excerpt(&body);
            let tags = tags_for(&metadata);
            parsed.push(Problem {
                statement: StatementDoc {
                    id,
                    program_id: metadata.program_id,
                    title: metadata.title.clone(),
                    metadata,
                    markdown: file.contents,
                    body,
                },
                statement_stem: stem.to_owned(),
                excerpt,
                solutions: Vec::new(),
                tags,
            });
        }

        let mut solution_count = 0;
        let mut seen_solution_paths = HashSet::new();
        for file in solution_files {
            validate_content_path(&file.path, "solutions")?;
            if !seen_solution_paths.insert(file.path.clone()) {
                return Err(ContentError::DuplicateItem(file.path));
            }
            let path = Path::new(&file.path);
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .ok_or_else(|| ContentError::InvalidPath(file.path.clone()))?;
            let extension = path
                .extension()
                .and_then(|extension| extension.to_str())
                .ok_or_else(|| ContentError::InvalidPath(file.path.clone()))?
                .to_ascii_lowercase();
            let target = parsed.iter_mut().find(|problem| {
                problem.statement_stem == stem
                    || problem.statement.id.as_str() == stem
                    || problem
                        .statement
                        .metadata
                        .program_id
                        .is_some_and(|program_id| program_id.get().to_string() == stem)
            });
            let Some(problem) = target else {
                return Err(ContentError::OrphanSolution(file.path));
            };
            problem.solutions.push(Solution {
                language: language_for_extension(&extension),
                path: file.path,
                code: file.contents,
                status: problem.statement.metadata.status,
            });
            solution_count += 1;
        }

        for problem in &mut parsed {
            problem.solutions.sort_by(|left, right| {
                left.status
                    .rank()
                    .cmp(&right.status.rank())
                    .then_with(|| {
                        solution_extension_rank(&left.path)
                            .cmp(&solution_extension_rank(&right.path))
                    })
                    .then_with(|| left.path.cmp(&right.path))
            });
        }
        parsed.sort_by(|left, right| compare_ids(&left.statement.id, &right.statement.id));
        by_id = parsed
            .iter()
            .enumerate()
            .map(|(index, problem)| (problem.statement.id.clone(), index))
            .collect();
        Ok(Self {
            source_commit: source_commit.into(),
            problems: parsed,
            by_id,
            solution_count,
        })
    }

    /// Source commit or snapshot identifier used to build this corpus.
    #[must_use]
    pub fn source_commit(&self) -> &str {
        &self.source_commit
    }

    /// Number of indexed statements.
    #[must_use]
    pub fn problem_count(&self) -> usize {
        self.problems.len()
    }

    /// Number of bundled local solution files.
    #[must_use]
    pub fn solution_count(&self) -> usize {
        self.solution_count
    }

    /// Number of statements with a numeric editor program ID.
    #[must_use]
    pub fn program_id_count(&self) -> usize {
        self.problems
            .iter()
            .filter(|problem| problem.statement.program_id.is_some())
            .count()
    }

    /// Number of Level-1 Learn units that have no editor program ID.
    #[must_use]
    pub fn learn_unit_count(&self) -> usize {
        self.problems
            .iter()
            .filter(|problem| {
                problem.statement.program_id.is_none()
                    && problem.statement.metadata.level == Some(1)
                    && problem.statement.metadata.chapter_title.is_some()
            })
            .count()
    }

    /// Returns the statement document for either a numeric ID or Learn-unit slug.
    #[must_use]
    pub fn statement(&self, id: &CorpusId) -> Option<&StatementDoc> {
        self.by_id
            .get(id)
            .map(|index| &self.problems[*index].statement)
    }

    /// Returns solutions in trust order, then the reference extension order.
    #[must_use]
    pub fn solutions(&self, id: &CorpusId) -> &[Solution] {
        self.by_id
            .get(id)
            .map_or(&[], |index| self.problems[*index].solutions.as_slice())
    }

    /// Searches offline content and returns one zero-based page.
    pub fn search(&self, request: &SearchRequest) -> Result<Page<ProblemSummary>, ContentError> {
        self.search_with_site_status(request, &BTreeMap::new())
    }

    /// Searches using user site status stored separately from corpus solution trust.
    pub fn search_with_site_status(
        &self,
        request: &SearchRequest,
        site_status: &BTreeMap<CorpusId, SiteStatus>,
    ) -> Result<Page<ProblemSummary>, ContentError> {
        if request.page.page_size == 0 {
            return Err(ContentError::InvalidPageSize);
        }
        let query = normalize(&request.query);
        let mut ranked = self
            .problems
            .iter()
            .filter(|problem| {
                let status = site_status
                    .get(&problem.statement.id)
                    .copied()
                    .unwrap_or(SiteStatus::Unknown);
                matches_facets(problem, &request.facets, status)
            })
            .filter_map(|problem| score_problem(problem, &query).map(|score| (problem, score)))
            .collect::<Vec<_>>();
        ranked.sort_by(|(left, left_score), (right, right_score)| {
            left_score
                .tier
                .cmp(&right_score.tier)
                .then_with(|| right_score.similarity.total_cmp(&left_score.similarity))
                .then_with(|| compare_ids(&left.statement.id, &right.statement.id))
        });
        let total = ranked.len();
        let start = request
            .page
            .page
            .saturating_mul(request.page.page_size)
            .min(total);
        let items = ranked
            .into_iter()
            .skip(start)
            .take(request.page.page_size)
            .map(|(problem, _)| {
                let status = site_status
                    .get(&problem.statement.id)
                    .copied()
                    .unwrap_or(SiteStatus::Unknown);
                summarize(problem, status)
            })
            .collect();
        Ok(Page {
            items,
            page: request.page.page,
            page_size: request.page.page_size,
            total,
        })
    }
}

fn parse_statement(path: &str, markdown: &str) -> Result<(Frontmatter, String), ContentError> {
    let invalid = |message: String| ContentError::Statement {
        path: path.to_owned(),
        message,
    };
    let remainder = markdown
        .strip_prefix("---\n")
        .ok_or_else(|| invalid("missing opening --- delimiter".to_owned()))?;
    let (frontmatter_text, body) = remainder
        .split_once("\n---\n")
        .or_else(|| remainder.split_once("\n---\r\n"))
        .ok_or_else(|| invalid("missing closing --- delimiter".to_owned()))?;
    let mut values = serde_json::Map::new();
    for (line_number, line) in frontmatter_text.lines().enumerate() {
        let (key, raw_value) = line
            .split_once(':')
            .ok_or_else(|| invalid(format!("frontmatter line {} has no colon", line_number + 1)))?;
        let key = key.trim();
        if key.is_empty() {
            return Err(invalid(format!(
                "frontmatter line {} has an empty key",
                line_number + 1
            )));
        }
        if values.contains_key(key) {
            return Err(invalid(format!("duplicate frontmatter key {key:?}")));
        }
        let value = parse_scalar(raw_value.trim())
            .map_err(|message| invalid(format!("frontmatter key {key:?}: {message}")))?;
        values.insert(key.to_owned(), value);
    }
    let metadata: Frontmatter = serde_json::from_value(Value::Object(values))
        .map_err(|error| invalid(error.to_string()))?;
    if metadata.title.trim().is_empty() {
        return Err(invalid("title must not be empty".to_owned()));
    }
    Ok((metadata, body.trim().to_owned()))
}

fn parse_scalar(raw: &str) -> Result<Value, String> {
    if raw.is_empty() || raw == "null" || raw == "~" {
        return Ok(Value::Null);
    }
    if raw.starts_with('[') {
        return parse_inline_array(raw);
    }
    if raw.starts_with('"') {
        return serde_json::from_str::<String>(raw)
            .map(Value::String)
            .map_err(|error| error.to_string());
    }
    if raw.starts_with('\'') && raw.ends_with('\'') && raw.len() >= 2 {
        return Ok(Value::String(raw[1..raw.len() - 1].replace("''", "'")));
    }
    if raw == "true" {
        return Ok(Value::Bool(true));
    }
    if raw == "false" {
        return Ok(Value::Bool(false));
    }
    if let Ok(value) = raw.parse::<i64>() {
        return Ok(Value::from(value));
    }
    if let Ok(value) = raw.parse::<u64>() {
        return Ok(Value::from(value));
    }
    if raw.starts_with('{') || raw.starts_with('|') || raw.starts_with('>') {
        return Err("unsupported YAML mapping or block scalar".to_owned());
    }
    Ok(Value::String(raw.to_owned()))
}

fn parse_inline_array(raw: &str) -> Result<Value, String> {
    if !raw.ends_with(']') {
        return Err("unterminated inline array".to_owned());
    }
    let inner = &raw[1..raw.len() - 1];
    if inner.trim().is_empty() {
        return Ok(Value::Array(Vec::new()));
    }
    let mut parts = Vec::new();
    let mut start = 0;
    let mut quote = None;
    let mut escaped = false;
    for (index, character) in inner.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if character == '\\' && quote == Some('"') {
            escaped = true;
            continue;
        }
        if matches!(character, '"' | '\'') {
            if quote == Some(character) {
                quote = None;
            } else if quote.is_none() {
                quote = Some(character);
            }
        } else if character == ',' && quote.is_none() {
            parts.push(inner[start..index].trim());
            start = index + 1;
        }
    }
    if quote.is_some() {
        return Err("unterminated quoted array value".to_owned());
    }
    parts.push(inner[start..].trim());
    parts
        .into_iter()
        .map(parse_scalar)
        .collect::<Result<Vec<_>, _>>()
        .map(Value::Array)
}

fn validate_content_path(path: &str, expected_root: &str) -> Result<(), ContentError> {
    let candidate = Path::new(path);
    if candidate
        .components()
        .any(|part| !matches!(part, Component::Normal(_)))
        || candidate
            .components()
            .next()
            .map(Component::as_os_str)
            .is_none_or(|root| root != expected_root)
    {
        return Err(ContentError::InvalidPath(path.to_owned()));
    }
    Ok(())
}

fn statement_excerpt(body: &str) -> String {
    let mut lines = Vec::new();
    let mut fenced = false;
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced || trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        lines.push(trimmed);
    }
    let mut excerpt = lines
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if excerpt.chars().count() > 140 {
        excerpt = excerpt
            .chars()
            .take(137)
            .collect::<String>()
            .trim_end()
            .to_owned()
            + "...";
    }
    excerpt
}

fn language_for_extension(extension: &str) -> String {
    extension.to_owned()
}

fn solution_extension_rank(path: &str) -> usize {
    match Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
    {
        Some("py") => 0,
        Some("java") => 1,
        Some("cpp") => 2,
        Some("c") => 3,
        Some("sql") => 4,
        Some("blanks") => 5,
        _ => usize::MAX,
    }
}

fn tags_for(metadata: &Frontmatter) -> Vec<String> {
    let mut tags = Vec::new();
    for value in [metadata.contract.as_deref(), metadata.shape.as_deref()]
        .into_iter()
        .flatten()
    {
        let normalized = normalize(value);
        if !normalized.is_empty() {
            tags.push(normalized);
        }
    }
    if let Some(language) = &metadata.language_used {
        tags.push(normalize(language));
    }
    for language in &metadata.languages_available {
        tags.push(normalize(language));
    }
    tags.sort();
    tags.dedup();
    tags
}

fn matches_facets(problem: &Problem, facets: &SearchFacets, status: SiteStatus) -> bool {
    if facets
        .level
        .is_some_and(|level| problem.statement.metadata.level != Some(level))
        || facets
            .category
            .is_some_and(|category| problem.statement.metadata.category_index != Some(category))
    {
        return false;
    }
    let status_matches = match facets.status {
        None => true,
        Some(SiteStateFilter::Solved) => status == SiteStatus::Solved,
        Some(SiteStateFilter::Attempted) => status == SiteStatus::Attempted,
        Some(SiteStateFilter::NotSolved) => status != SiteStatus::Solved,
        Some(SiteStateFilter::Unknown) => status == SiteStatus::Unknown,
    };
    status_matches
        && facets
            .tags
            .iter()
            .all(|tag| problem.tags.contains(&normalize(tag)))
}

#[derive(Clone, Copy)]
struct SearchScore {
    tier: u8,
    similarity: f64,
}

fn score_problem(problem: &Problem, query: &str) -> Option<SearchScore> {
    if query.is_empty() {
        return Some(SearchScore {
            tier: 5,
            similarity: 0.0,
        });
    }
    let title = normalize_title(&problem.statement.title);
    if title == query {
        return Some(SearchScore {
            tier: 0,
            similarity: 1.0,
        });
    }
    if title.starts_with(query) {
        return Some(SearchScore {
            tier: 1,
            similarity: title_similarity(query, &title),
        });
    }
    let query_tokens = tokens(query);
    let title_tokens = tokens(&problem.statement.title);
    if !query_tokens.is_empty()
        && query_tokens
            .iter()
            .all(|token| title_tokens.contains(token))
    {
        return Some(SearchScore {
            tier: 2,
            similarity: title_similarity(query, &title),
        });
    }
    if normalize(&problem.statement.body).contains(query) {
        return Some(SearchScore {
            tier: 3,
            similarity: 1.0,
        });
    }
    let similarity = fuzzy_similarity(query, &title)
        .max(fuzzy_similarity(query, &normalize(&problem.excerpt)) * 0.95);
    (similarity >= MAX_FUZZY_DISTANCE_SCORE).then_some(SearchScore {
        tier: 4,
        similarity,
    })
}

fn title_similarity(query: &str, candidate: &str) -> f64 {
    let query = query.as_bytes();
    let candidate = candidate.as_bytes();
    if query.is_empty() || candidate.is_empty() {
        return 0.0;
    }
    let width = candidate.len() + 1;
    let mut previous = (0..width).collect::<Vec<_>>();
    let mut current = vec![0; width];
    for (query_index, query_character) in query.iter().enumerate() {
        current[0] = query_index + 1;
        for (candidate_index, candidate_character) in candidate.iter().enumerate() {
            let substitution =
                previous[candidate_index] + usize::from(query_character != candidate_character);
            current[candidate_index + 1] = (previous[candidate_index + 1] + 1)
                .min(current[candidate_index] + 1)
                .min(substitution);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    let distance = previous[candidate.len()];
    1.0 - distance as f64 / query.len().max(candidate.len()) as f64
}

fn fuzzy_similarity(query: &str, candidate: &str) -> f64 {
    title_similarity(query, candidate)
}

fn normalize(text: &str) -> String {
    text.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalize_title(title: &str) -> String {
    let mut separated = String::with_capacity(title.len());
    let mut previous_lowercase = false;
    for character in title.chars() {
        if character.is_uppercase() && previous_lowercase {
            separated.push(' ');
        }
        separated.push(character);
        previous_lowercase = character.is_lowercase();
    }
    normalize(&separated)
}

fn tokens(text: &str) -> Vec<String> {
    let mut output = Vec::new();
    let mut token = String::new();
    let mut previous_lowercase = false;
    for character in text.chars() {
        if character.is_uppercase() && previous_lowercase && !token.is_empty() {
            output.push(std::mem::take(&mut token).to_lowercase());
        }
        if character.is_alphanumeric() {
            token.push(character);
            previous_lowercase = character.is_lowercase();
        } else if !token.is_empty() {
            output.push(std::mem::take(&mut token).to_lowercase());
            previous_lowercase = false;
        }
    }
    if !token.is_empty() {
        output.push(token.to_lowercase());
    }
    output
}

fn compare_ids(left: &CorpusId, right: &CorpusId) -> Ordering {
    match (left.0.parse::<u64>(), right.0.parse::<u64>()) {
        (Ok(left), Ok(right)) => left.cmp(&right),
        (Ok(_), Err(_)) => Ordering::Less,
        (Err(_), Ok(_)) => Ordering::Greater,
        (Err(_), Err(_)) => left.0.cmp(&right.0),
    }
}

fn summarize(problem: &Problem, status: SiteStatus) -> ProblemSummary {
    ProblemSummary {
        id: problem.statement.id.clone(),
        program_id: problem.statement.program_id,
        title: problem.statement.title.clone(),
        level: problem.statement.metadata.level,
        category_index: problem.statement.metadata.category_index,
        chapter_title: problem.statement.metadata.chapter_title.clone(),
        status,
        solution_trust: problem
            .solutions
            .iter()
            .map(|solution| solution.status)
            .min_by_key(|status| status.rank()),
        solution_count: problem.solutions.len(),
        tags: problem.tags.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn statement(path: &str, id: &str, title: &str, body: &str) -> ContentFile {
        ContentFile {
            path: format!("statements/{path}.md"),
            contents: format!(
                "---\nprogram_id: {id}\nlevel: 2\ncategory_index: 1\ntrack_index: 0\nset_index: 0\ntitle: \"{title}\"\nlanguages_available: [\"C\", \"Python3\"]\nlanguage_used: \"C\"\ncontract: \"C1\"\nshape: \"free\"\nsubmit_as: \"full\"\nstatus: \"solved-inspected\"\n---\n## Statement\n\n{body}\n"
            ),
        }
    }

    fn corpus(statements: Vec<ContentFile>) -> Corpus {
        Corpus::from_files("test-commit", statements, Vec::new()).expect("fixture corpus")
    }

    #[test]
    fn parses_frontmatter_types_and_preserves_markdown_body() {
        let source = statement("17", "17", "Title: with colon", "A statement body.");
        let (metadata, body) = parse_statement(&source.path, &source.contents).expect("parse");
        assert_eq!(metadata.program_id.map(ProgramId::get), Some(17));
        assert_eq!(metadata.languages_available, ["C", "Python3"]);
        assert_eq!(metadata.status, SolutionTrust::SolvedInspected);
        assert_eq!(body, "## Statement\n\nA statement body.");
    }

    #[test]
    fn preserves_learn_units_without_editor_program_ids() {
        let source = ContentFile {
            path: "statements/l1-python-unit.md".to_owned(),
            contents: concat!(
                "---\nprogram_id: null\nlevel: 1\nchapter_title: \"Python Basics\"\n",
                "title: \"Printing\"\nlanguages_available: [\"Python3\"]\n",
                "status: \"site-viewed\"\n---\nStatement body."
            )
            .to_owned(),
        };
        let corpus = corpus(vec![source]);
        let id = CorpusId::new("l1-python-unit".to_owned()).expect("slug ID");
        let doc = corpus.statement(&id).expect("learn unit");
        assert_eq!(doc.program_id, None);
        assert_eq!(doc.metadata.chapter_title.as_deref(), Some("Python Basics"));
        assert_eq!(corpus.learn_unit_count(), 1);
    }

    #[test]
    fn corpus_id_rejects_whitespace_and_path_separators() {
        for value in ["", " ", "10 167", " 10167 ", "a/b", "a\\b", "a\tb"] {
            assert!(
                CorpusId::parse(value.to_owned()).is_err(),
                "must reject {value:?}"
            );
        }
        assert!(CorpusId::parse("10167".to_owned()).is_ok());
        assert!(CorpusId::parse("l1-c-unit".to_owned()).is_ok());
    }

    #[test]
    fn rejects_unsupported_or_malformed_frontmatter() {
        for text in [
            "no frontmatter",
            "---\ntitle: \"broken\n---\nbody",
            "---\ntitle: x\ntitle: y\n---\nbody",
        ] {
            assert!(parse_statement("statements/bad.md", text).is_err());
        }
        assert!(parse_scalar("|").is_err());
    }

    #[test]
    fn search_uses_tiers_facets_paging_and_deterministic_ties() {
        let corpus = corpus(vec![
            statement("20", "20", "Binary Search Tree", "A tree data structure."),
            statement("10", "10", "Binary Search", "Search an array."),
        ]);
        let request = SearchRequest {
            query: "binary search".to_owned(),
            facets: SearchFacets::default(),
            page: PageRequest {
                page: 0,
                page_size: 1,
            },
        };
        let page = corpus.search(&request).expect("search");
        assert_eq!(page.total, 2);
        assert_eq!(page.items[0].id.as_str(), "10");
        assert_eq!(page.items[0].status, SiteStatus::Unknown);
        assert_eq!(page.items[0].solution_trust, None);

        let filtered = SearchRequest {
            facets: SearchFacets {
                status: Some(SiteStateFilter::Solved),
                ..SearchFacets::default()
            },
            ..request
        };
        assert_eq!(corpus.search(&filtered).expect("filtered").total, 0);
    }

    #[test]
    fn solution_trust_remains_distinct_from_user_site_status() {
        let statement = statement("11", "11", "Problem", "Body");
        let solution = ContentFile {
            path: "solutions/11.py".to_owned(),
            contents: "print(1)".to_owned(),
        };
        let corpus = Corpus::from_files("test", vec![statement], vec![solution]).expect("corpus");
        let id = CorpusId::new("11".to_owned()).expect("ID");
        let solutions = corpus.solutions(&id);
        assert_eq!(solutions.len(), 1);
        assert_eq!(solutions[0].status, SolutionTrust::SolvedInspected);
        assert_eq!(
            corpus
                .search(&SearchRequest {
                    query: "problem".to_owned(),
                    facets: SearchFacets::default(),
                    page: PageRequest {
                        page: 0,
                        page_size: 5
                    },
                })
                .expect("search")
                .items[0]
                .status,
            SiteStatus::Unknown
        );
    }

    #[test]
    fn rejects_unsafe_paths_and_orphan_solutions() {
        let mut file = statement("../escape", "1", "Bad", "Body");
        file.path = "statements/../escape.md".to_owned();
        assert!(matches!(
            Corpus::from_files("test", vec![file], Vec::new()),
            Err(ContentError::InvalidPath(_))
        ));
        let orphan = ContentFile {
            path: "solutions/88.py".to_owned(),
            contents: String::new(),
        };
        assert!(matches!(
            Corpus::from_files(
                "test",
                vec![statement("1", "1", "One", "Body")],
                vec![orphan]
            ),
            Err(ContentError::OrphanSolution(_))
        ));
    }

    #[test]
    fn bundled_corpus_matches_decided_source_counts() {
        let corpus = Corpus::bundled().expect("bundled corpus validates");
        assert_eq!(corpus.problem_count(), 938);
        assert_eq!(corpus.program_id_count(), 582);
        assert_eq!(corpus.learn_unit_count(), 356);
        assert_eq!(corpus.solution_count(), 1238);
    }
}
