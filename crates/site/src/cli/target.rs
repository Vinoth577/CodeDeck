//! Shared CLI parsing for problem/editor targets.

use crate::SiteResult;
use crate::cli::args::{Options, usage};
use crate::solver::EditorTarget;

#[derive(Clone, Copy, Debug)]
pub struct PathArgs {
    pub level: i32,
    pub category: usize,
    pub track: usize,
    pub set_index: usize,
}

pub fn parse_path(opts: &Options) -> SiteResult<PathArgs> {
    Ok(PathArgs {
        level: opts.i32_req("--level")?,
        category: opts.usize_req("--category")?,
        track: opts.usize_req("--track")?,
        set_index: opts.usize_req("--set")?,
    })
}

pub fn parse_problem_selector(opts: &Options) -> SiteResult<(Option<usize>, Option<u64>)> {
    let problem = opts.usize_opt("--problem")?;
    let program_id = opts.u64_opt("--program-id")?;
    if problem.is_some() == program_id.is_some() {
        return Err(usage("give exactly one of --problem or --program-id"));
    }
    Ok((problem, program_id))
}

pub fn parse_editor_target(opts: &Options) -> SiteResult<EditorTarget> {
    let path = parse_path(opts)?;
    let (problem, program_id) = parse_problem_selector(opts)?;
    Ok(EditorTarget {
        level: path.level,
        category: path.category,
        track: path.track,
        set_index: path.set_index,
        problem,
        program_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::args::Options;

    #[test]
    fn selector_requires_exactly_one() {
        let opts = Options::parse(&[], &[]).unwrap();
        assert!(parse_problem_selector(&opts).is_err());
        let opts = Options::parse(
            &[
                "--problem".to_owned(),
                "1".to_owned(),
                "--program-id".to_owned(),
                "2".to_owned(),
            ],
            &[
                crate::cli::args::opt("--problem"),
                crate::cli::args::opt("--program-id"),
            ],
        )
        .unwrap();
        assert!(parse_problem_selector(&opts).is_err());
    }
}
