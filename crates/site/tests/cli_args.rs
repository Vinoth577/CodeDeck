use codedeck_site::cli::args::{Options, Spec, flag, multi, opt, usage};

fn specs() -> Vec<Spec> {
    vec![
        opt("--user"),
        opt("--level"),
        flag("--raw"),
        opt("--name"),
        multi("--names"),
    ]
}

#[test]
fn parse_separates_flags_from_values() {
    let options = Options::parse(
        &[
            "--user".to_string(),
            "alice".to_string(),
            "--level=3".to_string(),
            "--raw".to_string(),
            "--name".to_string(),
            "x".to_string(),
            "--names".to_string(),
            "a".to_string(),
            "--names".to_string(),
            "b".to_string(),
        ],
        &specs(),
    )
    .unwrap();
    assert!(options.has("--raw"));
    assert_eq!(options.value("--user").unwrap(), "alice");
    assert_eq!(options.value("--level").unwrap(), "3");
    assert_eq!(options.value("--name").unwrap(), "x");
    assert_eq!(options.values("--names"), ["a".to_owned(), "b".to_owned()]);
}

#[test]
fn parse_rejects_unknown_option() {
    let result = Options::parse(&["--bogus".to_string()], &specs());
    assert!(result.is_err());
}

#[test]
fn parse_rejects_missing_value() {
    let result = Options::parse(&["--user".to_string()], &specs());
    assert!(result.is_err());
}

#[test]
fn required_option_error() {
    let options = Options::parse(&[], &specs()).unwrap();
    let error = options.required("--user").unwrap_err();
    assert_eq!(error.code, codedeck_site::ErrorCode::Usage);
    assert!(error.message.contains("--user"));
}

#[test]
fn usage_error_is_usage_code() {
    let error = usage("bad");
    assert_eq!(error.code, codedeck_site::ErrorCode::Usage);
}
