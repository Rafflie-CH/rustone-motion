//! Pure-Rust animated GIF89a encoder (no external crates).
//!
//! Palette: 216-colour 6x6x6 RGB cube (web-safe) + transparent index 255.
//! Each frame is a full-canvas image with disposal method 2 ("restore to background"),
//! so transparent pixels never show the previous frame. LZW uses a dynamic dictionary
//! with code sizes 9..12 bits, as required by the GIF89a specification.

use crate::Frame;

const TRANSPARENT: u8 = 255;

fn quantize_channel(v: u8) -> u8 {
    // 0..255 -> 0..5 with rounding
    ((v as u32 * 5 + 127) / 255) as u8
}

fn palette_index(r: u8, g: u8, b: u8) -> u8 {
    quantize_channel(r) * 36 + quantize_channel(g) * 6 + quantize_channel(b)
}

fn cube_palette() -> [u8; 768] {
    let mut pal = [0u8; 768];
    for i in 0..216usize {
        let r = (i / 36) as u8;
        let g = ((i / 6) % 6) as u8;
        let b = (i % 6) as u8;
        pal[i * 3] = (r as u32 * 255 / 5) as u8;
        pal[i * 3 + 1] = (g as u32 * 255 / 5) as u8;
        pal[i * 3 + 2] = (b as u32 * 255 / 5) as u8;
    }
    pal
}

/// Pack the RGBA frame into palette indices (transparent index when alpha < 50%).
pub fn quantize_frame(frame: &Frame) -> Vec<u8> {
    let mut out = Vec::with_capacity((frame.width * frame.height) as usize);
    for p in frame.rgba.chunks_exact(4) {
        if p[3] < 128 {
            out.push(TRANSPARENT);
        } else {
            out.push(palette_index(p[0], p[1], p[2]));
        }
    }
    out
}

struct BitWriter {
    out: Vec<u8>,
    block: Vec<u8>,
    cur: u32,
    bits: u32,
}

impl BitWriter {
    fn new(out: Vec<u8>) -> Self {
        BitWriter { out, block: Vec::with_capacity(255), cur: 0, bits: 0 }
    }

    fn write(&mut self, code: u16, size: u32) {
        self.cur |= (code as u32) << self.bits;
        self.bits += size;
        while self.bits >= 8 {
            self.block.push((self.cur & 0xFF) as u8);
            self.cur >>= 8;
            self.bits -= 8;
            if self.block.len() == 255 {
                self.flush_block();
            }
        }
    }

    fn flush_block(&mut self) {
        if self.block.is_empty() {
            return;
        }
        self.out.push(self.block.len() as u8);
        self.out.extend_from_slice(&self.block);
        self.block.clear();
    }

    fn finish(mut self) -> Vec<u8> {
        if self.bits > 0 {
            self.block.push((self.cur & 0xFF) as u8);
            self.cur = 0;
            self.bits = 0;
        }
        self.flush_block();
        self.out.push(0); // block terminator
        self.out
    }
}

/// GIF LZW encoder for 8-bit palette indices.
pub fn lzw_encode(indices: &[u8], out: &mut Vec<u8>) {
    const MIN_CODE_SIZE: u32 = 8;
    let clear_code: u16 = 1 << MIN_CODE_SIZE; // 256
    let eoi_code: u16 = clear_code + 1; // 257
    out.push(MIN_CODE_SIZE as u8);

    let mut w = BitWriter::new(Vec::new());
    let mut code_size: u32 = MIN_CODE_SIZE + 1;
    let mut next_code: u16 = eoi_code + 1;
    // Dictionary keyed by (prefix << 8) | byte.
    let mut dict: std::collections::HashMap<u32, u16> = std::collections::HashMap::new();

    w.write(clear_code, code_size);
    if let Some(&first) = indices.first() {
        let mut prefix: u16 = first as u16;
        for &b in &indices[1..] {
            let key = ((prefix as u32) << 8) | b as u32;
            if let Some(&code) = dict.get(&key) {
                prefix = code;
                continue;
            }
            w.write(prefix, code_size);
            if next_code < 4096 {
                dict.insert(key, next_code);
                next_code += 1;
                // The decoder adds its entries after reading a code, so the size grows one
                // code later than the encoder's counter: grow when next_code > (1<<size).
                if next_code > (1 << code_size) && code_size < 12 {
                    code_size += 1;
                }
            } else {
                w.write(clear_code, code_size);
                dict.clear();
                code_size = MIN_CODE_SIZE + 1;
                next_code = eoi_code + 1;
            }
            prefix = b as u16;
        }
        w.write(prefix, code_size);
    }
    w.write(eoi_code, code_size);
    let data = w.finish();
    out.extend_from_slice(&data);
}

/// Encode frames into an animated GIF89a byte stream.
pub fn encode_gif(frames: &[Frame], fps: f32) -> Result<Vec<u8>, String> {
    let first = frames.first().ok_or_else(|| "gif: no frames to encode".to_string())?;
    if frames.iter().any(|f| f.width != first.width || f.height != first.height) {
        return Err("gif: all frames must have the same size".to_string());
    }
    if first.width > u16::MAX as u32 || first.height > u16::MAX as u32 {
        return Err("gif: frame size exceeds 65535 pixels".to_string());
    }
    let fps = if fps.is_finite() && fps > 0.0 { fps } else { 30.0 };
    // GIF delay is in 1/100 s; keep at least 1 for very high frame rates.
    let delay = ((100.0 / fps).round() as u32).clamp(1, u16::MAX as u32) as u16;

    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(b"GIF89a");
    // Logical screen descriptor: GCT present (0x80) | colour resolution 7 (0x70) | GCT size 7 (256).
    out.extend_from_slice(&(first.width as u16).to_le_bytes());
    out.extend_from_slice(&(first.height as u16).to_le_bytes());
    out.push(0xF7);
    out.push(0); // background colour index
    out.push(0); // pixel aspect ratio
    out.extend_from_slice(&cube_palette());

    // NETSCAPE2.0 application extension: loop forever.
    out.extend_from_slice(&[0x21, 0xFF, 0x0B]);
    out.extend_from_slice(b"NETSCAPE2.0");
    out.extend_from_slice(&[0x03, 0x01, 0x00, 0x00, 0x00]);

    for frame in frames {
        let indices = quantize_frame(frame);
        // Graphic control extension: disposal 2 (restore to background), transparency on.
        out.extend_from_slice(&[0x21, 0xF9, 0x04, 0x09]);
        out.extend_from_slice(&delay.to_le_bytes());
        out.push(TRANSPARENT);
        out.push(0);
        // Image descriptor: full frame, no local colour table, not interlaced.
        out.push(0x2C);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&(frame.width as u16).to_le_bytes());
        out.extend_from_slice(&(frame.height as u16).to_le_bytes());
        out.push(0);
        lzw_encode(&indices, &mut out);
    }
    out.push(0x3B);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RenderReport;

    fn frame(w: u32, h: u32, c: [u8; 4]) -> Frame {
        Frame {
            width: w,
            height: h,
            rgba: c.iter().copied().cycle().take((w * h * 4) as usize).collect(),
            report: RenderReport::default(),
        }
    }

    #[test]
    fn gif_has_valid_header_screen_descriptor_and_trailer() {
        let frames = vec![frame(8, 6, [255, 0, 0, 255]), frame(8, 6, [0, 0, 255, 255])];
        let gif = encode_gif(&frames, 10.0).unwrap();
        assert_eq!(&gif[..6], b"GIF89a");
        assert_eq!(u16::from_le_bytes([gif[6], gif[7]]), 8);
        assert_eq!(u16::from_le_bytes([gif[8], gif[9]]), 6);
        assert_eq!(gif[10], 0xF7, "global colour table 256 entries");
        assert_eq!(*gif.last().unwrap(), 0x3B, "trailer");
        let body = &gif[13 + 768..];
        assert!(body.starts_with(&[0x21, 0xFF, 0x0B]), "NETSCAPE loop block");
        let text = String::from_utf8_lossy(body);
        assert!(text.contains("NETSCAPE2.0"));
        // delay 10 fps -> 10/100 s
        let gce = gif.windows(5).position(|w| w == [0x21, 0xF9, 0x04, 0x09, 10]).expect("GCE with delay 10");
        assert_eq!(gif[gce + 5], 0, "delay high byte");
        assert_eq!(gif[gce + 6], TRANSPARENT, "transparent colour index");
        assert_eq!(gif[gce + 7], 0, "GCE terminator");
    }

    #[test]
    fn gif_frame_count_matches_and_transparent_pixels_are_indexed() {
        let frames = vec![
            frame(4, 4, [0, 255, 0, 255]),
            frame(4, 4, [0, 0, 0, 0]),
            frame(4, 4, [10, 20, 30, 255]),
        ];
        let gif = encode_gif(&frames, 30.0).unwrap();
        // Count image separators after the global colour table (0x2C bytes appear inside
        // LZW data too, so parse block structure instead).
        let mut i = 13 + 768;
        let mut images = 0;
        while i < gif.len() {
            match gif[i] {
                0x21 => {
                    // extension: label + sub-blocks
                    i += 2;
                    loop {
                        let n = gif[i] as usize;
                        i += 1 + n;
                        if n == 0 {
                            break;
                        }
                    }
                }
                0x2C => {
                    images += 1;
                    i += 10;
                    // LZW min code size then sub-blocks
                    i += 1;
                    loop {
                        let n = gif[i] as usize;
                        i += 1 + n;
                        if n == 0 {
                            break;
                        }
                    }
                }
                0x3B => break,
                other => panic!("unexpected block 0x{other:02X} at {i}"),
            }
        }
        assert_eq!(images, 3);
        let q = quantize_frame(&frames[1]);
        assert!(q.iter().all(|&v| v == TRANSPARENT));
        let q0 = quantize_frame(&frames[0]);
        assert!(q0.iter().all(|&v| v == palette_index(0, 255, 0)));
    }

    #[test]
    fn gif_rejects_empty_and_mismatched_frames() {
        assert!(encode_gif(&[], 30.0).is_err());
        let a = frame(4, 4, [0, 0, 0, 255]);
        let b = frame(5, 4, [0, 0, 0, 255]);
        assert!(encode_gif(&[a, b], 30.0).is_err());
    }
}
