//! Column-band segmentation of a captcha bitmap.

use std::io::Cursor;

use super::decode::{THRESHOLD, luma};

pub(super) fn decode_band(bytes: &[u8]) -> Option<(Vec<u8>, usize, usize)> {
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

pub(super) fn column_runs(data: &[u8], width: usize, height: usize) -> Option<Vec<(usize, usize)>> {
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
