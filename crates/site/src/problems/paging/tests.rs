use std::collections::HashSet;

use super::lists::keep_problem;
use super::paginator_info;
use crate::problems::models::Problem;

fn problem(program_id: Option<u64>) -> Problem {
    Problem {
        index: 0,
        title: "T".to_owned(),
        program_id,
        solved_by: None,
        button_id: String::new(),
    }
}

#[test]
fn paginator_info_parses_rows_and_count() {
    let html = "PrimeFaces.cw(\"DataTable\",{paginator:{rows:20,rowCount:55}})";
    assert_eq!(paginator_info(html), Some((20, 55)));
}

#[test]
fn unknown_ids_are_never_dropped_as_duplicates() {
    let mut seen = HashSet::new();
    assert!(keep_problem(&mut seen, &problem(None)));
    assert!(keep_problem(&mut seen, &problem(None)));
    assert!(keep_problem(&mut seen, &problem(Some(7))));
    assert!(!keep_problem(&mut seen, &problem(Some(7))));
    assert!(keep_problem(&mut seen, &problem(Some(8))));
}
