use super::*;

pub(super) fn matches_facets(problem: &Problem, facets: &SearchFacets, status: SiteStatus) -> bool {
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
pub(super) struct SearchScore {
    pub(super) tier: u8,
    pub(super) similarity: f64,
}

pub(super) fn score_problem(problem: &Problem, query: &str) -> Option<SearchScore> {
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

pub(super) fn normalize(text: &str) -> String {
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

pub(super) fn summarize(problem: &Problem, status: SiteStatus) -> ProblemSummary {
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
