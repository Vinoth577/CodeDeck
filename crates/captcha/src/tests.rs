use super::decode::{decode_expression, solve_captcha_png, templates};

const EMBEDDED_A: &[u8] = include_bytes!("../../../tests/golden/captcha/images/sample-120.png");
const EMBEDDED_B: &[u8] = include_bytes!("../../../tests/golden/captcha/images/sample-121.png");
const ALL_GLYPHS: &[u8] =
    include_bytes!("../../../tests/golden/captcha/images/synthetic-all-glyphs.png");
const BLANK: &[u8] = include_bytes!("../../../tests/golden/captcha/images/synthetic-blank.png");
const TRUNCATED: &[u8] =
    include_bytes!("../../../tests/golden/captcha/images/synthetic-truncated.bin");

#[test]
fn template_table_contains_all_symbols() {
    let mut symbols: Vec<char> = templates().values().copied().collect();
    symbols.sort_unstable();
    let mut expected: Vec<char> = "0123456789+=".chars().collect();
    expected.sort_unstable();
    assert_eq!(symbols, expected);
}

#[test]
fn decodes_sanitized_embedded_samples() {
    assert_eq!(solve_captcha_png(EMBEDDED_A), Some(15));
    assert_eq!(decode_expression(EMBEDDED_A).as_deref(), Some("10+5="));
    assert_eq!(solve_captcha_png(EMBEDDED_B), Some(80));
    assert_eq!(decode_expression(EMBEDDED_B).as_deref(), Some("79+1="));
}

#[test]
fn decodes_synthetic_full_glyph_range() {
    assert_eq!(
        decode_expression(ALL_GLYPHS).as_deref(),
        Some("10234+56789=")
    );
    assert_eq!(solve_captcha_png(ALL_GLYPHS), Some(67_023));
}

#[test]
fn abstains_on_blank_truncated_and_invalid_images() {
    assert_eq!(solve_captcha_png(BLANK), None);
    assert_eq!(solve_captcha_png(TRUNCATED), None);
    assert_eq!(solve_captcha_png(b"not a PNG"), None);
}
