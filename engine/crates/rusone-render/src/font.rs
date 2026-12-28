//! Text rendering: real TrueType glyph rasterisation via `ab_glyph` with two bundled OFL
//! fonts (Lato Regular for the default, Archivo Black when the font descriptor names it),
//! plus the original built-in 5x7 bitmap font (kept as a fallback and for its tests).
//!
//! `font` descriptors used by the reference app look like
//! `googlefonts?name=Archivo Black&weight=400`: the family name is matched against the
//! bundled fonts (Archivo Black -> ArchivoBlack-Regular.ttf, everything else -> Lato).
//! Fonts are bundled from the Google Fonts repository under the SIL Open Font License
//! (see `assets/fonts/*-OFL.txt`).

/// 5x7 glyph rows, top to bottom, bits left to right (MSB = leftmost pixel).
pub fn glyph(c: char) -> Option<[u8; 7]> {
    let up = c.to_ascii_uppercase();
    let g = match up {
        ' ' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
        ',' => [0x00, 0x00, 0x00, 0x00, 0x0C, 0x04, 0x08],
        '!' => [0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04],
        '?' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04],
        ':' => [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00],
        ';' => [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x04, 0x08],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '_' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F],
        '+' => [0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00],
        '=' => [0x00, 0x00, 0x1F, 0x00, 0x1F, 0x00, 0x00],
        '/' => [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10],
        '(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
        ')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
        '\'' => [0x04, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00],
        '"' => [0x0A, 0x0A, 0x14, 0x00, 0x00, 0x00, 0x00],
        '#' => [0x0A, 0x0A, 0x1F, 0x0A, 0x1F, 0x0A, 0x0A],
        '%' => [0x18, 0x19, 0x02, 0x04, 0x08, 0x13, 0x03],
        '&' => [0x0C, 0x12, 0x14, 0x08, 0x15, 0x12, 0x0D],
        '*' => [0x00, 0x04, 0x15, 0x0E, 0x15, 0x04, 0x00],
        '<' => [0x02, 0x04, 0x08, 0x10, 0x08, 0x04, 0x02],
        '>' => [0x08, 0x04, 0x02, 0x01, 0x02, 0x04, 0x08],
        '@' => [0x0E, 0x11, 0x17, 0x15, 0x17, 0x10, 0x0E],
        _ => return None,
    };
    Some(g)
}

/// Pixel grid for one text block: `(x, y)` of lit cells in a `width x height` grid.
/// `px_per_cell` is the cell size in output pixels.
pub fn layout(content: &str, size_px: f32, wrap_width: f32, align: &str) -> (Vec<(i32, i32)>, i32, i32) {
    // Cell scale: glyph is 5x7 cells plus 1 cell gap. Font size is the line height.
    let cell = (size_px / 9.0).max(1.0);
    let line_h = (9.0 * cell).round().max(1.0) as i32;
    let wrap_cells = if wrap_width > 0.0 { (wrap_width / cell).max(6.0) as usize } else { usize::MAX };

    let mut lines: Vec<String> = Vec::new();
    for raw_line in content.split('\n') {
        let mut cur = String::new();
        for word in raw_line.split(' ') {
            let cand = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if cand.chars().count() > wrap_cells && !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                cur.push_str(word);
            } else {
                cur = cand;
            }
        }
        lines.push(cur);
    }

    let max_cols = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let width_cells = max_cols * 6;
    let mut out = Vec::new();
    let mut y0 = 0;
    for line in &lines {
        let cols = line.chars().count() * 6;
        let x0 = match align {
            "center" => (width_cells as i32 - cols as i32) / 2,
            "right" => width_cells as i32 - cols as i32,
            _ => 0,
        };
        for (ci, ch) in line.chars().enumerate() {
            if let Some(g) = glyph(ch) {
                for (row, bits) in g.iter().enumerate() {
                    for bit in 0..5 {
                        if bits & (0x10 >> bit) != 0 {
                            let cx = (x0 / 6 + ci as i32) * 6 + bit + 1;
                            let cy = y0 + row as i32;
                            out.push((cx, cy));
                        }
                    }
                }
            }
        }
        y0 += line_h / cell.round().max(1.0) as i32 + 1;
    }
    (out, width_cells as i32, y0 + 1)
}

/// Convenience for the renderer: rasterise text into a list of filled rectangles
/// `(x0, y0, x1, y1)` in local units, relative to the text anchor.
pub fn text_rects(content: &str, size_px: f32, wrap_width: f32, align: &str) -> Vec<[f32; 4]> {
    let cell = (size_px / 9.0).max(1.0);
    let advance = 6.0 * cell;
    let line_h = 9.0 * cell;
    let wrap_cols = if wrap_width > 0.0 { (wrap_width / cell).max(6.0) as usize } else { usize::MAX };

    let mut lines: Vec<String> = Vec::new();
    for raw_line in content.split('\n') {
        let mut cur = String::new();
        for word in raw_line.split(' ') {
            let cand = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if cand.chars().count() > wrap_cols && !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                cur.push_str(word);
            } else {
                cur = cand;
            }
        }
        lines.push(cur);
    }
    let max_cols = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f32;
    let block_w = max_cols * advance;
    let total_h = lines.len() as f32 * line_h;
    // Text block is centred on the layer location.
    let left = -block_w / 2.0;
    let top = -total_h / 2.0;
    let mut rects = Vec::new();
    for (li, line) in lines.iter().enumerate() {
        let len = line.chars().count() as f32;
        let lw = len * advance;
        let x_off = match align {
            "center" => left + (block_w - lw) / 2.0,
            "right" => left + (block_w - lw),
            _ => left,
        };
        let y = top + li as f32 * line_h;
        for (ci, ch) in line.chars().enumerate() {
            if let Some(g) = glyph(ch) {
                let gx = x_off + ci as f32 * advance;
                for (row, bits) in g.iter().enumerate() {
                    for bit in 0..5u8 {
                        if bits & (0x10 >> bit) != 0 {
                            let px = gx + bit as f32 * cell;
                            let py = y + row as f32 * cell;
                            rects.push([px, py, px + cell, py + cell]);
                        }
                    }
                }
            } else if ch != ' ' {
                // Missing glyph: draw an empty box so the problem is visible.
                let gx = x_off + ci as f32 * advance;
                rects.push([gx, y, gx + 4.0 * cell, y + cell]);
                rects.push([gx, y + 6.0 * cell, gx + 4.0 * cell, y + 7.0 * cell]);
            }
        }
    }
    rects
}

use ab_glyph::{Font, FontRef, PxScale, ScaleFont};

const LATO_TTF: &[u8] = include_bytes!("../assets/fonts/Lato-Regular.ttf");
const ARCHIVO_TTF: &[u8] = include_bytes!("../assets/fonts/ArchivoBlack-Regular.ttf");

/// Rasterise text with a bundled TrueType font. Returns an alpha-coverage mask layer
/// (white with alpha = coverage), the local-space rectangle it covers (`origin`, `size`)
/// and the number of glyph pixels. `px_scale` = output pixels per local unit.
pub fn ttf_text_mask(
    content: &str,
    size_px: f32,
    wrap_width: f32,
    align: &str,
    font_attr: Option<&str>,
    px_scale: f32,
) -> Option<(crate::Layer, [f32; 2], [f32; 2])> {
    let px_scale = if px_scale.is_finite() && px_scale > 1e-6 { px_scale } else { 1.0 };
    let attr = font_attr.unwrap_or("").to_ascii_lowercase();
    let bytes: &[u8] = if attr.contains("archivo") { ARCHIVO_TTF } else { LATO_TTF };
    let font = FontRef::try_from_slice(bytes).ok()?;
    let size = size_px.max(1.0);
    let scale = PxScale::from(size * px_scale);
    let scaled = font.as_scaled(scale);
    let line_h = (scaled.ascent() - scaled.descent()).max(1.0);
    let space_adv = scaled.h_advance(font.glyph_id(' '));

    // Word wrap in pixels of the rasterisation scale.
    let wrap_px = if wrap_width > 0.0 { wrap_width * px_scale } else { f32::INFINITY };
    let mut lines: Vec<String> = Vec::new();
    for raw_line in content.split('\n') {
        let mut cur = String::new();
        let mut cur_w = 0.0f32;
        for word in raw_line.split(' ') {
            let ww: f32 = word.chars().map(|c| scaled.h_advance(font.glyph_id(c))).sum();
            let cand_w = if cur.is_empty() { ww } else { cur_w + space_adv + ww };
            if cand_w > wrap_px && !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                cur.push_str(word);
                cur_w = ww;
            } else {
                if !cur.is_empty() {
                    cur.push(' ');
                }
                cur.push_str(word);
                cur_w = cand_w;
            }
        }
        lines.push(cur);
    }
    let line_widths: Vec<f32> = lines
        .iter()
        .map(|l| l.chars().map(|c| scaled.h_advance(font.glyph_id(c))).sum())
        .collect();
    let block_w = line_widths.iter().cloned().fold(0.0f32, f32::max);
    let total_h = lines.len() as f32 * line_h;
    let pad = size * 0.25 + 2.0;
    let origin = [-block_w / 2.0 - pad, -total_h / 2.0 - pad];
    let size_local = [block_w + 2.0 * pad, total_h + 2.0 * pad];
    let mw = (size_local[0] * px_scale).ceil().max(1.0) as u32;
    let mh = (size_local[1] * px_scale).ceil().max(1.0) as u32;
    let mut mask = crate::Layer::new(mw, mh);
    let ascent = scaled.ascent();
    for (li, line) in lines.iter().enumerate() {
        let lw = line_widths[li];
        let x_off = match align {
            "center" => (block_w - lw) / 2.0,
            "right" => block_w - lw,
            _ => 0.0,
        };
        let mut pen_x = -block_w / 2.0 + x_off;
        let baseline = -total_h / 2.0 + li as f32 * line_h + ascent;
        for ch in line.chars() {
            let gid = font.glyph_id(ch);
            let adv = scaled.h_advance(gid) / px_scale;
            if ch != ' ' {
                let gx_px = (pen_x - origin[0]) * px_scale;
                let gy_px = (baseline - origin[1]) * px_scale;
                let glyph = gid.with_scale_and_position(scale, ab_glyph::point(gx_px, gy_px));
                if let Some(outlined) = font.outline_glyph(glyph) {
                    let b = outlined.px_bounds();
                    let bx = b.min.x.floor() as i32;
                    let by = b.min.y.floor() as i32;
                    outlined.draw(|dx, dy, cov| {
                        let mx = bx + dx as i32;
                        let my = by + dy as i32;
                        if mx >= 0 && my >= 0 && (mx as u32) < mw && (my as u32) < mh {
                            let i = my as usize * mw as usize + mx as usize;
                            let a = mask.px[i][3].max(cov.clamp(0.0, 1.0));
                            mask.px[i] = [1.0, 1.0, 1.0, a];
                        }
                    });
                }
            }
            pen_x += adv;
        }
    }
    Some((mask, origin, size_local))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ttf_text_renders_real_glyphs() {
        let (mask, origin, size) = ttf_text_mask("RustOne", 48.0, 512.0, "left", None, 1.0).unwrap();
        assert!(mask.w > 50 && mask.h > 20, "mask {}x{}", mask.w, mask.h);
        assert!(origin[0] < 0.0 && origin[1] < 0.0);
        assert!(size[0] > 0.0 && size[1] > 0.0);
        let lit = mask.px.iter().filter(|p| p[3] > 0.5).count();
        assert!(lit > 300, "glyph coverage pixels: {lit}");
        // Anti-aliased edges exist, not only 0/1 coverage.
        assert!(mask.px.iter().any(|p| p[3] > 0.05 && p[3] < 0.95), "anti-aliased edge pixels");
        // Different text gives a different mask; Archivo Black differs from Lato.
        let (other, _, _) = ttf_text_mask("RustOne", 48.0, 512.0, "left", Some("googlefonts?name=Archivo Black&weight=400"), 1.0).unwrap();
        let (lato2, _, _) = ttf_text_mask("RustOne", 48.0, 512.0, "left", Some("googlefonts?name=Lato"), 1.0).unwrap();
        let diff = mask.px.iter().zip(other.px.iter()).filter(|(a, b)| (a[3] - b[3]).abs() > 0.05).count();
        assert!(diff > 50, "Archivo Black differs from Lato: {diff}");
        let (short, _, _) = ttf_text_mask("Run", 48.0, 512.0, "left", None, 1.0).unwrap();
        assert_ne!(short.w, lato2.w);
        // Wrapping adds lines (taller mask).
        let (wrapped, _, _) = ttf_text_mask("AAAAAA BBBBBB C", 32.0, 90.0, "left", None, 1.0).unwrap();
        let (single, _, _) = ttf_text_mask("AAAAAA BBBBBB C", 32.0, 5000.0, "left", None, 1.0).unwrap();
        assert!(wrapped.h > single.h, "wrap adds lines: {} vs {}", wrapped.h, single.h);
        // Lowercase is distinct from uppercase (real font, not the bitmap fallback).
        let (lc, _, _) = ttf_text_mask("abc", 48.0, 512.0, "left", None, 1.0).unwrap();
        let (uc, _, _) = ttf_text_mask("ABC", 48.0, 512.0, "left", None, 1.0).unwrap();
        assert_ne!(lc.px, uc.px);
    }

    #[test]
    fn glyphs_exist_for_basic_text() {
        for c in "RUSTONE MOTION 2026!?.,:-".chars() {
            assert!(glyph(c).is_some(), "missing glyph for {c}");
        }
        assert_eq!(glyph('a'), glyph('A'), "lowercase maps to uppercase");
    }

    #[test]
    fn text_layout_produces_pixels_and_wraps() {
        let rects = text_rects("HI", 18.0, 512.0, "left");
        assert!(!rects.is_empty());
        let one_line = text_rects("A B", 18.0, 512.0, "left").len();
        let wrapped = text_rects("AAAAAA BBBBBB", 18.0, 108.0, "left");
        assert!(wrapped.len() > one_line, "wrap adds lines");
        assert!(wrapped.iter().all(|r| r[2] > r[0] && r[3] > r[1]));
    }
}
