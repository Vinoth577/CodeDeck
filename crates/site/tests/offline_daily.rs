mod fixtures;

use codedeck_site::*;

#[test]
fn parse_daily_challenge_detail() {
    let kind = DailyKind::parse("dc").expect("kind");
    let program = parse_daily(fixtures::DAILY_DETAIL_HTML, kind).expect("program");
    assert_eq!(program.kind, "DC");
    assert_eq!(program.label, "Daily Challenge");
    assert!(!program.completed);
    let detail = program.detail.expect("detail");
    assert_eq!(detail.program_id, Some(8400));
    assert_eq!(detail.title, "Leap Year from Y1 to Y2");
    assert_eq!(detail.time_limit_ms, Some(4000));
    assert!(detail.captcha_present);
    assert!(detail.statement.contains("Y1"));
}

#[test]
fn parse_daily_gate_reports_eligibility() {
    let kind = DailyKind::parse("DT").expect("kind");
    let error = parse_daily(fixtures::DAILY_GATE_HTML, kind).expect_err("gate");
    assert_eq!(error.code, ErrorCode::Daily);
    assert!(error.message.contains("512/600"));
    let details = error.details.expect("details");
    assert_eq!(details["required"], 600);
    assert_eq!(details["solved"], 512);
}

#[test]
fn parse_daily_agreement_reports_pending_state() {
    let kind = DailyKind::parse("DC").expect("kind");
    let error = parse_daily(fixtures::DAILY_AGREEMENT_HTML, kind).expect_err("agreement");
    assert_eq!(error.code, ErrorCode::Daily);
    let details = error.details.expect("details");
    assert_eq!(details["agreement"], true);
    assert_eq!(details["kind"], "DC");
}

#[test]
fn parse_daily_completed_card() {
    let kind = DailyKind::parse("DC").expect("kind");
    let program = parse_daily(fixtures::DAILY_COMPLETED_HTML, kind).expect("program");
    assert!(program.completed);
    assert!(program.detail.is_none());
}

#[test]
fn daily_kind_validation_and_path() {
    let test = DailyKind::parse("dt").expect("kind");
    assert_eq!(test.path(), "/faces/candidate/dailychallenge.xhtml?k=DT");
    assert_eq!(DailyKind::parse(" DC ").expect("kind").as_str(), "DC");
    let error = DailyKind::parse("XX").expect_err("invalid kind");
    assert_eq!(error.code, ErrorCode::Usage);
}
