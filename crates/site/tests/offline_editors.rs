mod fixtures;

use codedeck_site::*;

#[test]
fn parse_free_editor_fixture() {
    let editor = parse_editor(fixtures::FREE_EDITOR_HTML).unwrap();
    assert_eq!(editor.kind, "free");
    assert_eq!(editor.code_field.as_deref(), Some("txtCode"));
    assert!(editor.initial_code.contains("#include <stdio.h>"));
    assert_eq!(editor.selected_language.as_deref(), Some("2"));
    assert_eq!(editor.languages[0].value, "2");
    assert_eq!(editor.languages[0].label, "C ( gcc 8.x)");
    assert_eq!(editor.save_button.as_deref(), Some("j_id_bf"));
    assert_eq!(editor.run_button.as_deref(), Some("j_id_bg"));
    assert_eq!(
        editor.run_execute.as_deref(),
        Some("txtCode langs customtcpanel j_id_bg")
    );
    assert_eq!(editor.run_render.as_deref(), Some("progresspanel srmsg"));
    assert_eq!(editor.view_state, "VS-FREE");
    assert_eq!(editor.custom_toggle.as_deref(), Some("customtc"));
    assert_eq!(
        editor.solutions.keys().collect::<Vec<_>>(),
        ["C", "Python3"]
    );
    assert!(editor.solutions["C"].contains("printf(\"x\")"));
}

#[test]
fn parse_multifib_editor_fixture() {
    let editor = parse_editor(fixtures::MULTIFIB_EDITOR_HTML).unwrap();
    assert_eq!(editor.kind, "multifib");
    assert_eq!(editor.blank_fields.len(), 5);
    assert!(
        editor
            .initial_code
            .replace(" ", "")
            .contains("{0}print1ToN({1})")
    );
    assert_eq!(editor.save_button, None);
    assert_eq!(editor.run_button.as_deref(), Some("j_id_bj"));
    assert_eq!(
        editor.run_execute.as_deref(),
        Some("codeeditorpanel,j_id_bj")
    );
    assert_eq!(editor.selected_language.as_deref(), Some("2"));
}

#[test]
fn parse_daily_editor_discovers_generated_code_field() {
    let editor = parse_editor(fixtures::DAILY_EDITOR_HTML).unwrap();
    assert_eq!(editor.kind, "free");
    assert_eq!(editor.code_field.as_deref(), Some("nzqydny1797758772869"));
    assert!(editor.initial_code.contains("#include<stdio.h>"));
    assert_eq!(editor.save_button.as_deref(), Some("j_id_98"));
    assert_eq!(editor.run_button.as_deref(), Some("j_id_99"));
    assert_eq!(editor.snapshot_poll.as_deref(), Some("snappoll"));
    assert_eq!(
        editor.snapshot_execute.as_deref(),
        Some("nzqydny1797758772869,snappoll")
    );
    assert_eq!(
        editor.snapshot_render.as_deref(),
        Some("nzqydny1797758772869,srmsg")
    );
}

#[test]
fn parse_editor_rejects_detail_page() {
    assert!(parse_editor(fixtures::DETAIL_HTML).is_err());
}
