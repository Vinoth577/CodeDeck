//! Stable, Flutter-friendly facade over `ProductApi`.

use codedeck_core::{
    CorpusId, Page, PageRequest, SearchFacets, SearchRequest, SiteStateFilter, SiteStatus,
    SolutionTrust, StatementDoc,
};
use flutter_rust_bridge::frb;

use crate::{ApiError, ApiErrorCode, ProductApi, solve_captcha_at_path};

#[frb(opaque)]
pub struct ApiHandle {
    api: ProductApi,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BridgeSiteStatus {
    Solved,
    Attempted,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BridgeStatusFilter {
    Solved,
    Attempted,
    NotSolved,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BridgeSolutionTrust {
    VerifiedRecorded,
    SolvedInspected,
    SiteViewed,
    UnsolvedAuthored,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BridgeProblem {
    pub id: String,
    pub program_id: Option<u32>,
    pub title: String,
    pub level: Option<u8>,
    pub category_index: Option<u32>,
    pub chapter_title: Option<String>,
    pub site_status: BridgeSiteStatus,
    pub solution_trust: Option<BridgeSolutionTrust>,
    pub solution_count: u32,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BridgeSearchRequest {
    pub query: String,
    pub page: u32,
    pub page_size: u32,
    pub level: Option<u8>,
    pub category: Option<u32>,
    pub status: Option<BridgeStatusFilter>,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BridgeSearchPage {
    pub items: Vec<BridgeProblem>,
    pub page: u32,
    pub page_size: u32,
    pub total: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BridgeStatement {
    pub id: String,
    pub program_id: Option<u32>,
    pub title: String,
    pub level: Option<u8>,
    pub markdown: String,
    pub body: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BridgeSolution {
    pub language: String,
    pub code: String,
    pub trust: BridgeSolutionTrust,
}

fn corpus_id(value: String) -> Result<CorpusId, ApiError> {
    CorpusId::parse(value).map_err(|_| ApiError {
        code: ApiErrorCode::InvalidInput,
        message: "the corpus item identifier is invalid".to_owned(),
    })
}

fn map_statement(statement: StatementDoc) -> BridgeStatement {
    BridgeStatement {
        id: statement.id.to_string(),
        program_id: statement.program_id.map(codedeck_core::ProgramId::get),
        title: statement.title,
        level: statement.metadata.level,
        markdown: statement.markdown,
        body: statement.body,
    }
}

fn map_solution_trust(value: SolutionTrust) -> BridgeSolutionTrust {
    match value {
        SolutionTrust::VerifiedRecorded => BridgeSolutionTrust::VerifiedRecorded,
        SolutionTrust::SolvedInspected => BridgeSolutionTrust::SolvedInspected,
        SolutionTrust::SiteViewed => BridgeSolutionTrust::SiteViewed,
        SolutionTrust::UnsolvedAuthored => BridgeSolutionTrust::UnsolvedAuthored,
    }
}

impl From<SiteStatus> for BridgeSiteStatus {
    fn from(value: SiteStatus) -> Self {
        match value {
            SiteStatus::Solved => Self::Solved,
            SiteStatus::Attempted => Self::Attempted,
            SiteStatus::Unknown => Self::Unknown,
        }
    }
}

impl From<BridgeStatusFilter> for SiteStateFilter {
    fn from(value: BridgeStatusFilter) -> Self {
        match value {
            BridgeStatusFilter::Solved => Self::Solved,
            BridgeStatusFilter::Attempted => Self::Attempted,
            BridgeStatusFilter::NotSolved => Self::NotSolved,
            BridgeStatusFilter::Unknown => Self::Unknown,
        }
    }
}

impl ApiHandle {
    pub fn open(content_root: String, state_path: String) -> Result<Self, ApiError> {
        Ok(Self {
            api: ProductApi::open(content_root, state_path)?,
        })
    }

    pub fn corpus_source_commit(&self) -> String {
        self.api.corpus_source_commit().to_owned()
    }

    pub fn search(&self, request: BridgeSearchRequest) -> Result<BridgeSearchPage, ApiError> {
        let page = self.api.search(&SearchRequest {
            query: request.query,
            facets: SearchFacets {
                level: request.level,
                category: request.category,
                status: request.status.map(Into::into),
                tags: request.tags,
            },
            page: PageRequest {
                page: request.page as usize,
                page_size: request.page_size as usize,
            },
        })?;
        Ok(map_page(page))
    }

    pub fn statement(&self, id: String) -> Result<Option<BridgeStatement>, ApiError> {
        let id = corpus_id(id)?;
        Ok(self
            .api
            .statement(&id)
            .map(|doc| map_statement(doc.clone())))
    }

    pub fn solutions(&self, id: String) -> Result<Vec<BridgeSolution>, ApiError> {
        let id = corpus_id(id)?;
        Ok(self
            .api
            .solutions(&id)
            .into_iter()
            .map(|solution| BridgeSolution {
                language: solution.language,
                code: solution.code,
                trust: map_solution_trust(solution.status),
            })
            .collect())
    }

    pub fn bookmarks(&self) -> Result<Vec<String>, ApiError> {
        Ok(self
            .api
            .bookmarks()?
            .into_iter()
            .map(|id| id.to_string())
            .collect())
    }

    pub fn bookmark_add(&self, id: String) -> Result<(), ApiError> {
        self.api.bookmark_add(corpus_id(id)?)
    }

    pub fn bookmark_remove(&self, id: String) -> Result<(), ApiError> {
        self.api.bookmark_remove(corpus_id(id)?)
    }

    pub fn note_get(&self, id: String) -> Result<Option<String>, ApiError> {
        self.api.note_get(&corpus_id(id)?)
    }

    pub fn note_set(&self, id: String, text: String) -> Result<(), ApiError> {
        self.api.note_set(corpus_id(id)?, text)
    }
}

fn map_page(page: Page<codedeck_core::ProblemSummary>) -> BridgeSearchPage {
    BridgeSearchPage {
        items: page
            .items
            .into_iter()
            .map(|item| BridgeProblem {
                id: item.id.to_string(),
                program_id: item.program_id.map(codedeck_core::ProgramId::get),
                title: item.title,
                level: item.level,
                category_index: item.category_index,
                chapter_title: item.chapter_title,
                site_status: item.status.into(),
                solution_trust: item.solution_trust.map(map_solution_trust),
                solution_count: u32::try_from(item.solution_count).unwrap_or(u32::MAX),
                tags: item.tags,
            })
            .collect(),
        page: u32::try_from(page.page).unwrap_or(u32::MAX),
        page_size: u32::try_from(page.page_size).unwrap_or(u32::MAX),
        total: u32::try_from(page.total).unwrap_or(u32::MAX),
    }
}

pub fn captcha_solve_path(path: String) -> Result<Option<u32>, ApiError> {
    solve_captcha_at_path(path)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;

    static NEXT_PATH: AtomicU64 = AtomicU64::new(1);

    fn temp_path(kind: &str) -> String {
        std::env::temp_dir()
            .join(format!(
                "codedeck-frb-{kind}-{}-{}.json",
                std::process::id(),
                NEXT_PATH.fetch_add(1, Ordering::Relaxed)
            ))
            .display()
            .to_string()
    }

    #[test]
    fn bridge_handle_covers_offline_content_and_local_state() {
        let state_path = temp_path("state");
        let content_root = temp_path("content");
        let api = ApiHandle::open(content_root.clone(), state_path.clone()).expect("open API");
        assert_eq!(
            api.corpus_source_commit(),
            "adaf6b6bc099a475ff07a6f95c912d3bbd5a9caf"
        );
        let page = api
            .search(BridgeSearchRequest {
                query: "Intelligent Boy Marks".to_owned(),
                page: 0,
                page_size: 5,
                level: None,
                category: None,
                status: None,
                tags: Vec::new(),
            })
            .expect("search corpus");
        assert_eq!(page.items[0].id, "10167");
        assert!(api.statement("10167".to_owned()).unwrap().is_some());
        assert!(!api.solutions("10167".to_owned()).unwrap().is_empty());
        api.bookmark_add("10167".to_owned()).expect("bookmark");
        api.note_set("10167".to_owned(), "bridge note".to_owned())
            .expect("save note");
        assert_eq!(api.bookmarks().unwrap(), vec!["10167"]);
        assert_eq!(
            api.note_get("10167".to_owned()).unwrap().as_deref(),
            Some("bridge note")
        );
        std::fs::remove_file(state_path).expect("cleanup state");
    }

    #[test]
    fn bridge_rejects_invalid_ids_with_a_safe_error() {
        let api = ApiHandle::open(temp_path("content"), temp_path("state")).expect("open API");
        let error = api.bookmark_add("../private".to_owned()).unwrap_err();
        assert_eq!(error.code, ApiErrorCode::InvalidInput);
        assert_eq!(error.message, "the corpus item identifier is invalid");
    }
}
