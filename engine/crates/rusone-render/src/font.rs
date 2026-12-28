//! Built-in 5x7 bitmap font used for text layers.
//!
//! This is our own font data. TrueType / Google Fonts support (`font="googlefonts?..."`)
//! is NOT implemented yet and is reported by the renderer as an approximation.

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

#[cfg(test)]
mod tests {
    use super::*;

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
