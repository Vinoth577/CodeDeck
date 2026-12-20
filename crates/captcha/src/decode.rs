//! Captcha bitmap decoding: bands, glyph segmentation and arithmetic.

use std::collections::HashMap;
use std::sync::OnceLock;

use super::bands::{column_runs, decode_band};

pub(super) const THRESHOLD: u8 = 128;
const GLYPHS: [(&str, &str); 12] = [
    (
        "0",
        ".####./.#..#./#....#/#....#/#....#/#....#/#....#/.#..#./.####.",
    ),
    ("1", "###../..#../..#../..#../..#../..#../..#../..#../#####"),
    (
        "2",
        ".####./#...##/.....#/.....#/....#./...#../..#.../.#..../######",
    ),
    (
        "3",
        ".####./#....#/.....#/.....#/..###./.....#/.....#/#....#/.####.",
    ),
    (
        "4",
        "...##./...##./..#.#./.#..#./.#..#./#...#./######/....#./....#.",
    ),
    (
        "5",
        "#####./#...../#...../#####./....##/.....#/.....#/#...##/.####.",
    ),
    (
        "6",
        "..###./.#...#/#...../#.###./##..##/#....#/#....#/.#..##/.####.",
    ),
    (
        "7",
        "######/.....#/....#./....#./...#../...#../..#.../..#.../.#....",
    ),
    (
        "8",
        ".####./#....#/#....#/#....#/.####./#....#/#....#/#....#/.####.",
    ),
    (
        "9",
        ".####./##..#./#....#/#....#/##..##/.###.#/.....#/#...#./.###..",
    ),
    (
        "+",
        "...#.../...#.../...#.../#######/...#.../...#.../...#...",
    ),
    ("=", "########/......../########"),
];

#[derive(Debug, Eq, Hash, PartialEq)]
pub(super) struct GlyphKey {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

pub(super) fn templates() -> &'static HashMap<GlyphKey, char> {
    static TEMPLATES: OnceLock<HashMap<GlyphKey, char>> = OnceLock::new();
    TEMPLATES.get_or_init(|| {
        let mut output = HashMap::new();
        for (character, specification) in GLYPHS {
            let rows: Vec<&str> = specification.split('/').collect();
            let Some(width) = rows.first().map(|row| row.len()) else {
                continue;
            };
            let Some(symbol) = character.chars().next() else {
                continue;
            };
            let pixels = rows
                .iter()
                .flat_map(|row| row.bytes().map(|cell| if cell == b'#' { 255 } else { 0 }))
                .collect();
            output.insert(
                GlyphKey {
                    width,
                    height: rows.len(),
                    pixels,
                },
                symbol,
            );
        }
        output
    })
}

pub(super) fn luma(red: u8, green: u8, blue: u8) -> u8 {
    ((299 * u32::from(red) + 587 * u32::from(green) + 114 * u32::from(blue) + 500) / 1000) as u8
}

fn glyph_key(
    data: &[u8],
    width: usize,
    height: usize,
    x_start: usize,
    x_end: usize,
) -> Option<GlyphKey> {
    let mut min_y = height;
    let mut max_y = 0;
    let mut found_ink = false;
    for y in 0..height {
        let row_start = y.checked_mul(width)?.checked_add(x_start)?;
        let row_end = y.checked_mul(width)?.checked_add(x_end)?.checked_add(1)?;
        if data
            .get(row_start..row_end)?
            .iter()
            .any(|pixel| *pixel != 0)
        {
            min_y = min_y.min(y);
            max_y = max_y.max(y);
            found_ink = true;
        }
    }
    if !found_ink {
        return None;
    }

    let glyph_width = x_end.checked_sub(x_start)?.checked_add(1)?;
    let glyph_height = max_y.checked_sub(min_y)?.checked_add(1)?;
    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(glyph_width.checked_mul(glyph_height)?)
        .ok()?;
    for y in min_y..=max_y {
        let row_start = y.checked_mul(width)?.checked_add(x_start)?;
        let row_end = row_start.checked_add(glyph_width)?;
        pixels.extend_from_slice(data.get(row_start..row_end)?);
    }
    Some(GlyphKey {
        width: glyph_width,
        height: glyph_height,
        pixels,
    })
}

fn segmented_glyphs(bytes: &[u8]) -> Option<Vec<GlyphKey>> {
    let (data, width, height) = decode_band(bytes)?;
    column_runs(&data, width, height)?
        .into_iter()
        .map(|(start, end)| glyph_key(&data, width, height, start, end))
        .collect()
}

/// Returns the bottom-line expression (for example, `79+1=`), or `None` when
/// the image is invalid or contains an unknown glyph or expression.
#[must_use]
pub fn decode_expression(png_bytes: &[u8]) -> Option<String> {
    let glyphs = segmented_glyphs(png_bytes)?;
    let mut expression = String::new();
    for key in glyphs {
        let character = *templates().get(&key)?;
        expression.push(character);
        if character == '=' {
            break;
        }
    }
    if !expression.ends_with('=') {
        return None;
    }
    let body = expression.strip_suffix('=')?;
    let (left, right) = body.split_once('+')?;
    if left.is_empty()
        || right.is_empty()
        || body.matches('+').count() != 1
        || !left.bytes().all(|byte| byte.is_ascii_digit())
        || !right.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    Some(expression)
}

/// Returns the arithmetic answer, or `None` when the captcha cannot be decoded
/// safely or its result exceeds `u32`.
#[must_use]
pub fn solve_captcha_png(png_bytes: &[u8]) -> Option<u32> {
    let expression = decode_expression(png_bytes)?;
    let body = expression.strip_suffix('=')?;
    let (left, right) = body.split_once('+')?;
    let left = left.parse::<u32>().ok()?;
    let right = right.parse::<u32>().ok()?;
    left.checked_add(right)
}
