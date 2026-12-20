//! HTML parsers for SkillRack problem pages.

mod detail;
mod lists;

use crate::SiteResult;

pub use detail::parse_problem_detail;
pub use lists::{parse_categories, parse_levels, parse_problems, parse_sets, parse_tracks};

/// Returns the level path for a valid level number.
pub fn level_url(level: i32) -> SiteResult<String> {
    crate::problems::models::validate_level(level)?;
    if level == 1 {
        Ok("/faces/candidate/lev1.xhtml".to_owned())
    } else {
        Ok(format!(
            "{}?gt=CODETRACK&lev={level}",
            crate::ids::paths::GROUP
        ))
    }
}
