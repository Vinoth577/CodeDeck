//! Domain models and error types for CodeDeck. No I/O lives here.

#![forbid(unsafe_code)]

pub mod content;
pub mod error;
pub mod model;
pub mod state;

pub use content::{
    ContentError, ContentFile, Corpus, CorpusId, Frontmatter, Page, PageRequest, ProblemSummary,
    SearchFacets, SearchRequest, SiteStateFilter, SiteStatus, Solution, SolutionTrust,
    StatementDoc,
};
pub use error::{Error, Result};
pub use model::ProgramId;
pub use state::{
    Appearance, Attempt, Draft, LocalDate, NewAttempt, Settings, StateError, StateMutation,
    StateRepository, UserState,
};
