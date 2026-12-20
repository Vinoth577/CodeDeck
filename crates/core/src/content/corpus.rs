use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use super::parse::{
    language_for_extension, parse_statement, solution_extension_rank, statement_excerpt, tags_for,
    validate_content_path,
};
use super::search::{matches_facets, normalize, score_problem, summarize};
use super::*;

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

fn compare_ids(left: &CorpusId, right: &CorpusId) -> Ordering {
    match (left.0.parse::<u64>(), right.0.parse::<u64>()) {
        (Ok(left), Ok(right)) => left.cmp(&right),
        (Ok(_), Err(_)) => Ordering::Less,
        (Err(_), Ok(_)) => Ordering::Greater,
        (Err(_), Err(_)) => left.0.cmp(&right.0),
    }
}
