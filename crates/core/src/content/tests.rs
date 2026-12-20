use super::parse::*;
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
