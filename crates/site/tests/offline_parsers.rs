mod fixtures;

use codedeck_site::*;

#[test]
fn parse_levels_fixture() {
    let levels = parse_levels(fixtures::LEVELS_HTML);
    assert_eq!(levels.len(), 2);
    assert_eq!(levels[0].label, "Level 1");
    assert_eq!(levels[0].lev, Some(1));
    assert_eq!(levels[1].label, "Level 2");
    assert_eq!(levels[1].lev, Some(2));
}

#[test]
fn parse_categories_fixture() {
    let categories = parse_categories(fixtures::CATEGORIES_HTML);
    assert_eq!(categories.len(), 2);
    assert_eq!(categories[0].title, "KICKSTART for ABSOLUTE Beginner");
    assert_eq!(categories[0].label.as_deref(), Some("Standard"));
    assert_eq!(categories[0].button_id, "pkglistform:cttbl:0:j_id_41");
    assert_eq!(categories[1].title, "Strings");
}

#[test]
fn parse_tracks_and_sets() {
    let tracks = parse_tracks(fixtures::TRACKS_HTML);
    assert_eq!(tracks.len(), 2);
    assert_eq!(tracks[0].title, "KICKSTART (Code Solution)");
    assert_eq!(tracks[1].title, "Recursion");

    let sets = parse_sets(fixtures::SETS_HTML);
    assert_eq!(sets.len(), 1);
    assert_eq!(sets[0].title, "KICKSTART PLUS RECURSION - 001");
    assert_eq!(sets[0].language.as_deref(), Some("C"));
    assert_eq!(sets[0].challenges_count, Some(5));
}

#[test]
fn parse_problems_and_detail() {
    let problems = parse_problems(fixtures::LIST_HTML);
    assert_eq!(problems.len(), 2);
    assert_eq!(problems[0].program_id, Some(9862));
    assert_eq!(problems[0].title, "Recursive Function - print1ToN");
    assert_eq!(problems[0].solved_by, Some(5560));

    let detail = parse_problem_detail(fixtures::DETAIL_HTML);
    assert_eq!(detail.program_id, Some(9866));
    assert_eq!(detail.title, "Recursive Function - getFactorial");
    assert_eq!(
        detail.set_title.as_deref(),
        Some("KICKSTART PLUS RECURSION - 001")
    );
    assert_eq!(detail.time_limit_ms, Some(500));
    assert!(detail.statement.contains("getFactorial"));
    assert!(detail.statement.contains("1 <= N <= 15"));
    assert!(detail.captcha_present);
    assert!(
        detail
            .captcha_png
            .as_ref()
            .is_some_and(|png| png.starts_with(&[0x89, b'P', b'N', b'G']))
    );
}

#[test]
fn parse_problem_detail_rejects_invalid_base64() {
    let html = r#"<form id="code" method="post" action="/faces/candidate/codeprogram.xhtml"><img id="j_id_75" src="data:image/png;base64,!!!!"></form>"#;
    let detail = parse_problem_detail(html);
    assert!(detail.captcha_present);
    assert!(detail.captcha_png.is_none());
}

#[test]
fn parse_mcq_list_and_detail() {
    let rows = parse_mcq_list(fixtures::MCQ_LIST_HTML);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].name, "FAKE TEST ONE");
    assert_eq!(rows[0].refid.as_deref(), Some("111"));
    assert_eq!(rows[1].score, "96 %");

    let detail = parse_mcq_detail(fixtures::MCQ_DETAIL_HTML);
    assert!(
        detail
            .summary_lines
            .iter()
            .any(|line| line.contains("Total TIme"))
    );
    assert_eq!(detail.questions.len(), 1);
    assert_eq!(detail.questions[0].refid.as_deref(), Some("999"));
    assert!(detail.questions[0].text.contains("What is 2+2?"));
}

#[test]
fn parse_code_rows_and_score_and_time() {
    let rows = parse_code_rows(fixtures::CODE_PAGE_HTML, 0);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].schedule_id, "123");
    assert_eq!(rows[0].test_id, "456");

    let summary = parse_code_summary(fixtures::CODE_SUMMARY_COMMA_HTML).expect("summary");
    assert_eq!(summary.challenges, "2,4");
    assert_eq!(summary.total, 6);
    assert_eq!(summary.solved, 1);

    let score = parse_score_analysis(fixtures::SCORE_HTML);
    assert_eq!(score.previous_at.as_deref(), Some("01-Jan-2026 10:00"));
    assert_eq!(score.topics[0].correct, 10);
    assert_eq!(score.topics[0].wrong, 2);
    assert_eq!(score.subtopics[0].verdict.as_deref(), Some("STRONG"));

    let time = parse_time_rows(fixtures::TIME_HTML);
    assert_eq!(time.len(), 1);
    assert_eq!(time[0].time_spent, "9 mins 44 secs");
    assert_eq!(time[0].topic, "Topic A");
    assert_eq!(time[0].subtopic, "Sub One");
}

#[test]
fn parse_medals_summary_and_students() {
    let result = parse_summary(fixtures::MEDALS_PAGE_HTML);
    assert_eq!(result.own.gold, 1);
    assert_eq!(result.own.silver, 2);
    assert_eq!(result.own.bronze, 95);
    assert_eq!(result.branches.len(), 2);
    assert_eq!(result.branches[0].branch, "CSE");
    assert_eq!(result.branches[0].counts.bronze, 100);
    assert_eq!(result.teams.len(), 1);
    assert_eq!(result.teams[0].team, "CSE B");
    assert_eq!(result.teams[0].staff, ["A", "B"]);

    let rows = parse_student_rows(fixtures::MEDALS_PAGE_HTML);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].name, "NAME ONE");
    assert_eq!(rows[0].branch, "IT");
    assert_eq!(rows[0].registration, "111");
    assert_eq!(rows[0].school, 44);
    assert_eq!(rows[0].counts.bronze, 1375);
    assert_eq!(
        find_filter_field(fixtures::MEDALS_PAGE_HTML),
        "rptbl:j_id_44:filter"
    );
    assert_eq!(row_count_of(fixtures::MEDALS_PAGE_HTML), 962);
    assert_eq!(rows_per_page_of(fixtures::MEDALS_PAGE_HTML), 50);
}

#[test]
fn medals_config_reads_multiline_widget_script() {
    let html = "<script id=\"rptbl_s\">\nPrimeFaces.cw(\"DataTable\",\"widget_rptbl\",{id:\"rptbl\",paginator:{rows:30,rowCount:77}});\n</script>";
    assert_eq!(row_count_of(html), 77);
    assert_eq!(rows_per_page_of(html), 30);
}

#[test]
fn medals_paginator_config_is_scoped_to_rptbl() {
    // Another datatable on the page (rows:5, rowCount:0) must not leak in.
    assert_eq!(row_count_of(fixtures::MEDALS_PAGE_HTML), 962);
    assert_eq!(rows_per_page_of(fixtures::MEDALS_PAGE_HTML), 50);
}

#[test]
fn parse_leaderboard_rows() {
    let entries = parse_rows(fixtures::BOARD_PAGE_HTML, false);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].rank, 1);
    assert_eq!(entries[0].name, "USER ONE");
    assert_eq!(entries[0].score, 56);
    assert_eq!(entries[1].score, 38);
    assert!(
        note_from_html(fixtures::BOARD_PAGE_HTML)
            .unwrap()
            .contains("Last updated on:")
    );
}

#[test]
fn parse_daily_leaderboard_rows() {
    let entries = parse_rows(fixtures::DAILY_BOARD_PAGE_HTML, true);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].rank, 1);
    assert_eq!(entries[0].name, "DAILY ONE");
    assert_eq!(entries[0].score, 12);
    assert_eq!(entries[0].registration, "COLLEGE A");
    assert_eq!(entries[0].branch, "CSE");
    assert_eq!(entries[1].rank, 2);
}

#[test]
fn leaderboard_rank_is_global_across_pages() {
    // data-ri continues across Ajax pages; no page offset may be added.
    let page2 = "<table><tbody><tr data-ri=\"100\"><td>USER X</td><td>IT</td><td>7</td><td><span>5</span></td></tr></tbody></table>";
    let entries = parse_rows(page2, false);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].rank, 101);
}

#[test]
fn parse_profile_fixture() {
    let info = parse_profile(fixtures::PROFILE_HTML);
    assert_eq!(info.name.as_deref(), Some("TEST USER"));
    assert_eq!(info.login_id.as_deref(), Some("999888777@vec"));
    assert_eq!(info.user_id.as_deref(), Some("111"));
    assert_eq!(info.resume_id.as_deref(), Some("222"));
    assert_eq!(info.registration.as_deref(), Some("999888777"));
    assert_eq!(info.valid_till.as_deref(), Some("31-Dec-2030"));
    assert_eq!(
        info.profile_url.as_deref(),
        Some("https://example.invalid/profile/222/abc")
    );
    assert_eq!(info.recovery_email.as_deref(), Some("fake@example.com"));
    assert_eq!(info.plans.len(), 3);
    assert_eq!(info.plans[0].0, "STANDARD");
    assert_eq!(info.plans[0].1, "Yes");
    assert_eq!(info.college.as_deref(), Some("Example College, Somewhere"));
    assert_eq!(
        info.degree.as_deref(),
        Some("(Pre-Final Year) 2028 B.E Computer Science")
    );
    assert_eq!(info.mentor.as_deref(), Some("Dr Example"));
}

#[test]
fn parse_resume_fixture() {
    let resume = parse_resume(fixtures::RESUME_HTML);
    assert_eq!(resume.stats.len(), 3);
    assert!(
        resume
            .stats
            .iter()
            .any(|(label, value)| { label == "RANK" && value == "123" })
    );
    assert!(
        resume
            .stats
            .iter()
            .any(|(label, value)| { label == "PROGRAMS SOLVED" && value == "45" })
    );
    assert_eq!(resume.certificates.len(), 1);
    assert_eq!(resume.certificates[0].title, "Fake Course (Hands-On)");
    assert_eq!(
        resume.certificates[0].date.as_deref(),
        Some("01-02-2026 10:00")
    );
}

#[test]
fn parse_solved_fixture() {
    let (total, rows) = parse_solved(fixtures::SOLVED_TRACKS_HTML);
    assert_eq!(total, Some(121));
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].title, "Backtracking SET - 001");
    assert_eq!(rows[0].count, 1);
    assert_eq!(rows[1].title, "Cognizant CTS 35 PROGRAMS");
    assert_eq!(rows[1].count, 34);
}
