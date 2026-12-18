//! Deterministic bitmap captcha decoding with no OCR or network access.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::OnceLock;

const THRESHOLD: u8 = 128;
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
struct GlyphKey {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

fn templates() -> &'static HashMap<GlyphKey, char> {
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

fn luma(red: u8, green: u8, blue: u8) -> u8 {
    ((299 * u32::from(red) + 587 * u32::from(green) + 114 * u32::from(blue) + 500) / 1000) as u8
}

fn decode_band(bytes: &[u8]) -> Option<(Vec<u8>, usize, usize)> {
    if bytes.is_empty() {
        return None;
    }

    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let buffer_size = reader.output_buffer_size()?;
    let mut buffer = Vec::new();
    buffer.try_reserve_exact(buffer_size).ok()?;
    buffer.resize(buffer_size, 0);
    let frame = reader.next_frame(&mut buffer).ok()?;

    let width = usize::try_from(frame.width).ok()?;
    let height = usize::try_from(frame.height).ok()?;
    if width == 0 || height == 0 {
        return None;
    }
    let channels = match frame.color_type {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Indexed => return None,
    };
    if frame.bit_depth != png::BitDepth::Eight {
        return None;
    }

    let top = height.checked_mul(45)?.checked_div(100)?;
    let cropped_height = height.checked_sub(top)?;
    let capacity = width.checked_mul(cropped_height)?;
    let mut binary = Vec::new();
    binary.try_reserve_exact(capacity).ok()?;
    for y in top..height {
        let row_start = y.checked_mul(frame.line_size)?;
        for x in 0..width {
            let pixel_start = row_start.checked_add(x.checked_mul(channels)?)?;
            let pixel_end = pixel_start.checked_add(channels)?;
            let pixel = buffer.get(pixel_start..pixel_end)?;
            let gray = match frame.color_type {
                png::ColorType::Grayscale | png::ColorType::GrayscaleAlpha => pixel[0],
                png::ColorType::Rgb | png::ColorType::Rgba => luma(pixel[0], pixel[1], pixel[2]),
                png::ColorType::Indexed => return None,
            };
            binary.push(if gray >= THRESHOLD { 255 } else { 0 });
        }
    }

    let band_height = cropped_height;
    let mut min_x = width;
    let mut min_y = band_height;
    let mut max_x = 0;
    let mut max_y = 0;
    let mut found_ink = false;
    for y in 0..band_height {
        for x in 0..width {
            if binary[y * width + x] != 0 {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
                found_ink = true;
            }
        }
    }
    if !found_ink {
        return None;
    }

    let crop_width = max_x.checked_sub(min_x)?.checked_add(1)?;
    let crop_height = max_y.checked_sub(min_y)?.checked_add(1)?;
    let crop_size = crop_width.checked_mul(crop_height)?;
    let mut cropped = Vec::new();
    cropped.try_reserve_exact(crop_size).ok()?;
    for y in min_y..=max_y {
        let start = y.checked_mul(width)?.checked_add(min_x)?;
        let end = start.checked_add(crop_width)?;
        cropped.extend_from_slice(binary.get(start..end)?);
    }
    Some((cropped, crop_width, crop_height))
}

fn column_runs(data: &[u8], width: usize, height: usize) -> Option<Vec<(usize, usize)>> {
    let mut runs = Vec::new();
    let mut run_start = None;
    for x in 0..width {
        let mut has_ink = false;
        for y in 0..height {
            let index = y.checked_mul(width)?.checked_add(x)?;
            if data.get(index)? != &0 {
                has_ink = true;
                break;
            }
        }
        match (run_start, has_ink) {
            (None, true) => run_start = Some(x),
            (Some(start), false) => {
                runs.push((start, x.checked_sub(1)?));
                run_start = None;
            }
            _ => {}
        }
    }
    if let Some(start) = run_start {
        runs.push((start, width.checked_sub(1)?));
    }
    Some(runs)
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

#[cfg(test)]
mod tests {
    use super::{decode_expression, solve_captcha_png, templates};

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
}
