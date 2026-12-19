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
pub use parse::{
    parse_categories, parse_levels, parse_problem_detail, parse_problems, parse_sets, parse_tracks,
};
pub use solved::fetch_solved;
pub use solved::parse_solved;
