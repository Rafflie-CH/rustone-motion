//! Media asset loading for the renderer (PNG images for `fillType="media"` layers).
//!
//! The renderer works without any file I/O by default (`render_frame` gets an empty asset
//! map). Callers that have a scene with media files load them with `load_assets` and call
//! `render_frame_with_assets`. Video / audio assets are not decoded here (see FITUR.md).

use crate::Layer;
use rusone_core::Scene;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Decoded media layers keyed by media URI (plus filename / title aliases).
pub type Assets = HashMap<String, Layer>;

/// Decode a PNG file into a straight-alpha RGBA float layer.
pub fn load_png(path: &Path) -> Result<Layer, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| format!("png header: {e}"))?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("png data: {e}"))?;
    let bytes = &buf[..info.buffer_size()];
    let (w, h) = (info.width, info.height);
    let n = (w as usize) * (h as usize);
    let mut px = Vec::with_capacity(n);
    match info.color_type {
        png::ColorType::Rgba => {
            for c in bytes.chunks_exact(4) {
                px.push([c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, c[3] as f32 / 255.0]);
            }
        }
        png::ColorType::Rgb => {
            for c in bytes.chunks_exact(3) {
                px.push([c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, 1.0]);
            }
        }
        png::ColorType::Grayscale => {
            for &g in bytes {
                let v = g as f32 / 255.0;
                px.push([v, v, v, 1.0]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for c in bytes.chunks_exact(2) {
                let v = c[0] as f32 / 255.0;
                px.push([v, v, v, c[1] as f32 / 255.0]);
            }
        }
        other => return Err(format!("unsupported PNG colour type {other:?}")),
    }
    if px.len() != n {
        return Err(format!("png size mismatch: {} pixels decoded, expected {n}", px.len()));
    }
    Ok(Layer { w, h, px })
}

fn candidate_paths(uri: &str, filename: Option<&str>, base_dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut push = |s: &str| {
        let s = s.trim();
        if s.is_empty() {
            return;
        }
        let stripped = s
            .strip_prefix("file://")
            .or_else(|| s.strip_prefix("am-internal:///"))
            .unwrap_or(s);
        let p = Path::new(stripped);
        if p.is_absolute() {
            out.push(p.to_path_buf());
        } else {
            out.push(base_dir.join(p));
        }
    };
    push(uri);
    if let Some(f) = filename {
        push(f);
    }
    out
}

/// Load every media entry of `scene` that can be found as a PNG file relative to `base_dir`.
/// Loaded layers are registered under the media URI and (when present) filename and title.
pub fn load_assets(scene: &Scene, base_dir: &Path) -> Assets {
    let mut out = Assets::new();
    for m in &scene.media {
        let mut loaded = None;
        for p in candidate_paths(&m.uri, m.filename.as_deref(), base_dir) {
            if p.is_file() {
                if let Ok(layer) = load_png(&p) {
                    loaded = Some(layer);
                    break;
                }
            }
        }
        if let Some(layer) = loaded {
            out.insert(m.uri.clone(), layer.clone());
            if let Some(f) = &m.filename {
                out.insert(f.clone(), layer.clone());
            }
            if let Some(t) = &m.title {
                out.insert(t.clone(), layer);
            }
        }
    }
    out
}
