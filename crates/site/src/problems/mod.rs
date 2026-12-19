//! Read-only problem browsing over plain HTTP/JSF form flows.

pub mod api;
pub mod cache;
pub mod crawl;
pub mod learn;
pub mod models;
pub mod nav;
pub mod paging;
pub mod parse;
pub mod solved;

pub use api::{
    get_problem_detail, list_categories, list_levels, list_problems, list_sets, list_tracks,
};
pub use crawl::crawl_catalogue;
pub use learn::harvest_completed;
pub use models::ProblemDetail;
pub use paging::list_problem_page;
pub use solved::{SolvedKind, fetch_solved};
