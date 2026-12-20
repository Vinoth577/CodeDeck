use super::lesson::char_window;
use super::{UNIT_SELECT_ID, UNIT_SELECT_SOURCE};

#[test]
fn unit_select_id_is_the_source_input() {
    assert_eq!(UNIT_SELECT_ID, format!("{UNIT_SELECT_SOURCE}_input"));
}

#[test]
fn char_window_snaps_to_utf8_boundaries() {
    let text = "aé日b";
    assert_eq!(char_window(text, 1, 4), "é");
    assert_eq!(char_window(text, 0, 2), "a");
    assert_eq!(char_window(text, 2, 7), "日b");
    assert_eq!(char_window(text, 0, 99), text);
    assert_eq!(char_window(text, 9, 99), "");
}
