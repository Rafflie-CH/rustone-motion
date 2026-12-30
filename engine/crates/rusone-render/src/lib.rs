//! CPU software renderer for RustOne Motion scenes.
//!
//! Pipeline: evaluate the scene at a time → resolve transforms and parenting → rasterise
//! shape / text layers with anti-aliasing (4x4 supersampling) → run CPU effects → composite
//! layers in z-order with opacity and blend mode. Output is an RGBA8 frame (straight alpha)
//! that can be encoded as PNG.
//!
//! The GPU path (wgpu shaders) is not implemented yet; this renderer is the reference
//! implementation of the pixel behaviour and runs the automated tests.

pub mod assets;
pub mod effects;
pub mod font;
pub mod gif;
pub mod shapes;

use effects::Outcome;
use rusone_core::blend::{composite as blend_composite, BlendMode};
use rusone_core::eval::visible_elements;
use rusone_core::transform::{mat_invert, mat_mul, TransformValue};
use rusone_core::{
    catalog, Element, ElementKind, Gradient, Scene, ShapeData, Value,
};
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Layer {
    pub w: u32,
    pub h: u32,
    /// Straight-alpha RGBA, row-major.
    pub px: Vec<[f32; 4]>,
}

impl Layer {
    pub fn new(w: u32, h: u32) -> Self {
        Layer { w, h, px: vec![[0.0, 0.0, 0.0, 0.0]; (w as usize) * (h as usize)] }
    }

    pub fn filled(w: u32, h: u32, c: [f32; 4]) -> Self {
        Layer { w, h, px: vec![c; (w as usize) * (h as usize)] }
    }

    #[inline]
    pub fn idx(&self, x: u32, y: u32) -> usize {
        (y as usize) * (self.w as usize) + x as usize
    }

    /// Composite `src` over `self` with an overall opacity and blend mode.
    pub fn composite_over(&mut self, src: &Layer, opacity: f32, mode: BlendMode) {
        debug_assert_eq!(self.px.len(), src.px.len());
        let opacity = opacity.clamp(0.0, 1.0);
        for (dst, s) in self.px.iter_mut().zip(src.px.iter()) {
            let a = s[3] * opacity;
            if a <= 1e-6 {
                continue;
            }
            let out = blend_composite(mode, *dst, [s[0], s[1], s[2], a]);
            *dst = out;
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct RenderReport {
    pub rendered_elements: usize,
    pub unimplemented_effects: Vec<String>,
    pub approximate_effects: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    /// Straight-alpha RGBA8.
    pub rgba: Vec<u8>,
    pub report: RenderReport,
}

impl Frame {
    /// Encode the frame as PNG.
    pub fn to_png(&self) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, self.width, self.height);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut writer = enc.write_header().map_err(|e| format!("png header: {e}"))?;
            writer.write_image_data(&self.rgba).map_err(|e| format!("png data: {e}"))?;
        }
        Ok(out)
    }
}

fn to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

fn layer_to_rgba8(layer: &Layer) -> Vec<u8> {
    let mut out = Vec::with_capacity(layer.px.len() * 4);
    for p in &layer.px {
        out.push(to_u8(p[0]));
        out.push(to_u8(p[1]));
        out.push(to_u8(p[2]));
        out.push(to_u8(p[3]));
    }
    out
}

/// Build the evaluated parameter map of a shape (explicit `<property>` values override the
/// template defaults from the catalog).
fn shape_params(sh: &ShapeData, local_t: f32) -> shapes::Params {
    let mut map = shapes::Params::new();
    if let Some(slug) = sh.template.as_deref().map(|s| s.trim_start_matches('.')) {
        if let Some(def) = catalog::shape(slug) {
            for p in &def.params {
                if let Some(d) = &p.default {
                    let ty = match p.tag.as_str() {
                        "point" => rusone_core::PropType::Vec2,
                        "switch" => rusone_core::PropType::Bool,
                        "slider" if p.param_type.as_deref() == Some("integer") => rusone_core::PropType::Float,
                        _ => rusone_core::PropType::Float,
                    };
                    if let Ok(v) = Value::parse(ty, d) {
                        map.insert(p.id.clone(), v);
                    }
                }
            }
        }
    }
    for p in &sh.params {
        map.insert(p.name.clone(), p.track.evaluate(local_t));
    }
    map
}

struct GradientEval<'a> {
    g: &'a Gradient,
    min: [f32; 2],
    size: [f32; 2],
}

impl<'a> GradientEval<'a> {
    fn color_at(&self, local: [f32; 2]) -> [f32; 4] {
        let sx = self.size[0].max(1e-6);
        let sy = self.size[1].max(1e-6);
        let u = (local[0] - self.min[0]) / sx;
        let v = (local[1] - self.min[1]) / sy;
        let p0 = self.g.start;
        let p1 = self.g.end;
        let t = match self.g.kind.as_str() {
            "radial" => {
                let dx = u - p0[0];
                let dy = v - p0[1];
                let r = ((p1[0] - p0[0]).powi(2) + (p1[1] - p0[1]).powi(2)).sqrt().max(1e-6);
                ((dx * dx + dy * dy).sqrt() / r).clamp(0.0, 1.0)
            }
            "sweep" => {
                let dx = u - p0[0];
                let dy = v - p0[1];
                let a = dy.atan2(dx);
                ((a + std::f32::consts::PI) / std::f32::consts::TAU).clamp(0.0, 1.0)
            }
            _ => {
                let dx = p1[0] - p0[0];
                let dy = p1[1] - p0[1];
                let len2 = dx * dx + dy * dy;
                if len2 < 1e-9 {
                    0.0
                } else {
                    (((u - p0[0]) * dx + (v - p0[1]) * dy) / len2).clamp(0.0, 1.0)
                }
            }
        };
        let mut stops: Vec<(f32, rusone_core::Color)> = self.g.stops.clone();
        stops.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let c = if stops.is_empty() {
            self.g.start_color.lerp(self.g.end_color, t)
        } else {
            // Piecewise over explicit stops, with the two endpoint colours as bounds.
            let mut list = vec![(0.0, self.g.start_color)];
            list.extend(stops);
            list.push((1.0, self.g.end_color));
            list.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            let mut col = list[0].1;
            for w in list.windows(2) {
                let (t0, c0) = w[0];
                let (t1, c1) = w[1];
                if t >= t0 && t <= t1 {
                    let k = if (t1 - t0).abs() < 1e-6 { 0.0 } else { (t - t0) / (t1 - t0) };
                    col = c0.lerp(c1, k);
                    break;
                }
            }
            col
        };
        [c.r, c.g, c.b, c.a]
    }
}

/// Rasterise polygons (local coordinates) transformed by `m` into `layer`.
/// `color_at` receives the local-space coordinate of the pixel centre.
fn raster_paths<F: Fn([f32; 2]) -> [f32; 4]>(
    layer: &mut Layer,
    paths: &[Vec<[f32; 2]>],
    m: &[f32; 6],
    color_at: F,
) {
    let inv = match mat_invert(m) {
        Some(i) => i,
        None => return,
    };
    // Bounding box of the transformed paths, clipped to the layer.
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    for poly in paths {
        for q in poly {
            let t = rusone_core::transform::mat_apply(m, *q);
            min[0] = min[0].min(t[0]);
            min[1] = min[1].min(t[1]);
            max[0] = max[0].max(t[0]);
            max[1] = max[1].max(t[1]);
        }
    }
    if !min[0].is_finite() {
        return;
    }
    let x0 = (min[0].floor() as i64).max(0) as u32;
    let y0 = (min[1].floor() as i64).max(0) as u32;
    let x1 = ((max[0].ceil() as i64) + 1).min(layer.w as i64).max(0) as u32;
    let y1 = ((max[1].ceil() as i64) + 1).min(layer.h as i64).max(0) as u32;
    const SS: u32 = 4;
    for y in y0..y1 {
        for x in x0..x1 {
            let mut hits = 0u32;
            for sy in 0..SS {
                for sx in 0..SS {
                    let cx = x as f32 + (sx as f32 + 0.5) / SS as f32;
                    let cy = y as f32 + (sy as f32 + 0.5) / SS as f32;
                    let lp = rusone_core::transform::mat_apply(&inv, [cx, cy]);
                    if shapes::point_in_paths(paths, lp) {
                        hits += 1;
                    }
                }
            }
            if hits == 0 {
                continue;
            }
            let cov = hits as f32 / (SS * SS) as f32;
            let center = rusone_core::transform::mat_apply(&inv, [x as f32 + 0.5, y as f32 + 0.5]);
            let col = color_at(center);
            let a = col[3] * cov;
            if a <= 1e-6 {
                continue;
            }
            let i = layer.idx(x, y);
            let dst = layer.px[i];
            let out = blend_composite(BlendMode::Normal, dst, [col[0], col[1], col[2], a]);
            layer.px[i] = out;
        }
    }
}

fn evaluate_matrix(
    scene: &Scene,
    el: &Element,
    t_ms: f32,
    memo: &mut HashMap<i64, [f32; 6]>,
    visiting: &mut Vec<i64>,
) -> [f32; 6] {
    if let Some(m) = memo.get(&el.id) {
        return *m;
    }
    let own = el.transform.evaluate(el.local_time(t_ms)).matrix();
    let m = match el.parent.and_then(|pid| scene.element(pid)) {
        Some(parent) if !visiting.contains(&el.id) && parent.id != el.id => {
            visiting.push(el.id);
            let pm = evaluate_matrix(scene, parent, t_ms, memo, visiting);
            visiting.pop();
            mat_mul(&pm, &own)
        }
        _ => own,
    };
    memo.insert(el.id, m);
    m
}

fn scale_matrix(m: &[f32; 6], sx: f32, sy: f32) -> [f32; 6] {
    [m[0] * sx, m[1] * sy, m[2] * sx, m[3] * sy, m[4] * sx, m[5] * sy]
}

fn sample_image_bilinear(img: &Layer, u: f32, v: f32) -> [f32; 4] {
    let (w, h) = (img.w as i32, img.h as i32);
    if w <= 0 || h <= 0 {
        return [0.0; 4];
    }
    let fx = u - 0.5;
    let fy = v - 0.5;
    let x0 = fx.floor() as i32;
    let y0 = fy.floor() as i32;
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let mut out = [0.0f32; 4];
    let mut wsum = 0.0f32;
    for (dx, dy, wt) in [
        (0, 0, (1.0 - tx) * (1.0 - ty)),
        (1, 0, tx * (1.0 - ty)),
        (0, 1, (1.0 - tx) * ty),
        (1, 1, tx * ty),
    ] {
        if wt <= 0.0 {
            continue;
        }
        // Clamp at the image border so the edge pixels keep their full weight.
        let x = (x0 + dx).clamp(0, w - 1);
        let y = (y0 + dy).clamp(0, h - 1);
        let p = img.px[(y as u32 * img.w + x as u32) as usize];
        out[0] += p[0] * p[3] * wt;
        out[1] += p[1] * p[3] * wt;
        out[2] += p[2] * p[3] * wt;
        out[3] += p[3] * wt;
        wsum += wt;
    }
    if wsum <= 1e-6 || out[3] <= 1e-6 {
        return [0.0; 4];
    }
    [out[0] / out[3], out[1] / out[3], out[2] / out[3], out[3]]
}

/// Blit an image (nested scene render or media fill) through a layer matrix. The image is
/// centred on the layer origin: image pixel `(w/2, h/2)` maps to local `(0, 0)`.
fn composite_image(layer: &mut Layer, img: &Layer, m: &[f32; 6], opacity: f32, mode: BlendMode) {
    let inv = match mat_invert(m) {
        Some(i) => i,
        None => return,
    };
    let (hw, hh) = (img.w as f32 / 2.0, img.h as f32 / 2.0);
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    for c in [[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]] {
        let t = rusone_core::transform::mat_apply(m, c);
        min[0] = min[0].min(t[0]);
        min[1] = min[1].min(t[1]);
        max[0] = max[0].max(t[0]);
        max[1] = max[1].max(t[1]);
    }
    let x0 = (min[0].floor() as i64).max(0) as u32;
    let y0 = (min[1].floor() as i64).max(0) as u32;
    let x1 = ((max[0].ceil() as i64) + 1).min(layer.w as i64).max(0) as u32;
    let y1 = ((max[1].ceil() as i64) + 1).min(layer.h as i64).max(0) as u32;
    for y in y0..y1 {
        for x in x0..x1 {
            let lp = rusone_core::transform::mat_apply(&inv, [x as f32 + 0.5, y as f32 + 0.5]);
            let u = lp[0] + hw;
            let v = lp[1] + hh;
            if u < 0.0 || v < 0.0 || u >= img.w as f32 || v >= img.h as f32 {
                continue;
            }
            let s = sample_image_bilinear(img, u, v);
            let a = s[3] * opacity;
            if a <= 1e-6 {
                continue;
            }
            let i = layer.idx(x, y);
            layer.px[i] = blend_composite(mode, layer.px[i], [s[0], s[1], s[2], a]);
        }
    }
}

/// Composite an alpha-coverage mask (TrueType text) defined on a local-space rectangle
/// `[origin, origin + size_local]` through a layer matrix, coloured by `color_at`.
fn composite_mask(
    layer: &mut Layer,
    mask: &Layer,
    origin: [f32; 2],
    size_local: [f32; 2],
    m: &[f32; 6],
    color_at: &dyn Fn([f32; 2]) -> [f32; 4],
) {
    let inv = match mat_invert(m) {
        Some(i) => i,
        None => return,
    };
    let sx = size_local[0].max(1e-6);
    let sy = size_local[1].max(1e-6);
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    for c in [
        origin,
        [origin[0] + sx, origin[1]],
        [origin[0] + sx, origin[1] + sy],
        [origin[0], origin[1] + sy],
    ] {
        let t = rusone_core::transform::mat_apply(m, c);
        min[0] = min[0].min(t[0]);
        min[1] = min[1].min(t[1]);
        max[0] = max[0].max(t[0]);
        max[1] = max[1].max(t[1]);
    }
    let x0 = (min[0].floor() as i64).max(0) as u32;
    let y0 = (min[1].floor() as i64).max(0) as u32;
    let x1 = ((max[0].ceil() as i64) + 1).min(layer.w as i64).max(0) as u32;
    let y1 = ((max[1].ceil() as i64) + 1).min(layer.h as i64).max(0) as u32;
    for y in y0..y1 {
        for x in x0..x1 {
            let lp = rusone_core::transform::mat_apply(&inv, [x as f32 + 0.5, y as f32 + 0.5]);
            let u = (lp[0] - origin[0]) / sx;
            let v = (lp[1] - origin[1]) / sy;
            if u < 0.0 || v < 0.0 || u > 1.0 || v > 1.0 {
                continue;
            }
            let cov = sample_image_bilinear(mask, u * mask.w as f32, v * mask.h as f32)[3];
            if cov <= 1e-6 {
                continue;
            }
            let col = color_at(lp);
            let a = col[3] * cov;
            if a <= 1e-6 {
                continue;
            }
            let i = layer.idx(x, y);
            layer.px[i] = blend_composite(BlendMode::Normal, layer.px[i], [col[0], col[1], col[2], a]);
        }
    }
}

fn point_seg_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l2 = d[0] * d[0] + d[1] * d[1];
    let t = if l2 < 1e-12 {
        0.0
    } else {
        (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0)
    };
    let q = [a[0] + d[0] * t, a[1] + d[1] * t];
    ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt()
}

fn dist_to_edges(edges: &[([f32; 2], [f32; 2])], p: [f32; 2]) -> f32 {
    let mut d = f32::INFINITY;
    for (a, b) in edges {
        d = d.min(point_seg_dist(p, *a, *b));
    }
    d
}

fn transformed_edges(paths: &[Vec<[f32; 2]>], m: &[f32; 6]) -> Vec<([f32; 2], [f32; 2])> {
    let mut out = Vec::new();
    for poly in paths {
        if poly.len() < 2 {
            continue;
        }
        let n = poly.len();
        for i in 0..n {
            let a = rusone_core::transform::mat_apply(m, poly[i]);
            let b = rusone_core::transform::mat_apply(m, poly[(i + 1) % n]);
            out.push((a, b));
        }
    }
    out
}

fn parse_pair(s: &str) -> Option<[f32; 2]> {
    let mut it = s.split(',').map(|v| v.trim().parse::<f32>().ok());
    let x = it.next()??;
    let y = it.next().unwrap_or(Some(0.0))?;
    Some([x, y])
}

fn deco_attr_f32(d: &rusone_core::Decoration, name: &str, default: f32) -> f32 {
    d.attr(name).and_then(|v| v.parse::<f32>().ok()).unwrap_or(default)
}

fn deco_color(d: &rusone_core::Decoration) -> [f32; 4] {
    let c = d
        .attr("color")
        .and_then(|v| rusone_core::Color::parse(v).ok())
        .unwrap_or(rusone_core::Color::rgba(0.0, 0.0, 0.0, 1.0));
    let op = deco_attr_f32(d, "opacity", 1.0).clamp(0.0, 1.0);
    [c.r, c.g, c.b, c.a * op]
}

/// Draw border / shadow / glow / path-stroke edge decorations of a layer. Shadow and glow
/// are composited behind the layer content, border and path-stroke on top of it.
/// Exact reference formulas for hardness / size are UNVERIFIED (community docs list the
/// attributes only); geometry and colour are real pixel operations.
fn apply_decorations(
    layer: &mut Layer,
    paths: &[Vec<[f32; 2]>],
    m: &[f32; 6],
    el: &Element,
) {
    if el.decorations.is_empty() {
        return;
    }
    let inv = match mat_invert(m) {
        Some(i) => i,
        None => return,
    };
    let edges = transformed_edges(paths, m);
    if edges.is_empty() {
        return;
    }
    let px_scale = ((m[0] * m[0] + m[1] * m[1]).sqrt() + (m[2] * m[2] + m[3] * m[3]).sqrt()) * 0.5;
    let px_scale = if px_scale.is_finite() && px_scale > 1e-6 { px_scale } else { 1.0 };

    // Back decorations: shadow and glow.
    for d in el
        .decorations
        .iter()
        .filter(|d| d.enabled() && (d.tag == "shadow" || d.tag == "glow"))
    {
        let size = deco_attr_f32(d, "size", 12.0).max(0.0);
        let hardness = deco_attr_f32(d, "hardness", 0.5).clamp(0.0, 1.0);
        let col = deco_color(d);
        let (ox, oy) = if d.tag == "shadow" {
            let off = d.attr("offset").and_then(parse_pair).unwrap_or([0.0, 0.0]);
            (off[0] * px_scale, off[1] * px_scale)
        } else {
            (0.0, 0.0)
        };
        let (w, h) = (layer.w as i32, layer.h as i32);
        let mut mask = Layer::new(layer.w, layer.h);
        let dxi = ox.round() as i32;
        let dyi = oy.round() as i32;
        for y in 0..h {
            for x in 0..w {
                let sx_i = x - dxi;
                let sy_i = y - dyi;
                if sx_i >= 0 && sy_i >= 0 && sx_i < w && sy_i < h {
                    let a = layer.px[(sy_i * w + sx_i) as usize][3];
                    if a > 1e-6 {
                        mask.px[(y * w + x) as usize] = [1.0, 1.0, 1.0, a];
                    }
                }
            }
        }
        let radius = (size * px_scale * 0.5).max(1.0).round() as i32;
        effects::box_blur(&mut mask, radius);
        let mut under = Layer::new(layer.w, layer.h);
        for i in 0..under.px.len() {
            let a = mask.px[i][3].clamp(0.0, 1.0);
            let shaped = a.powf(1.0 + hardness * 3.0) * col[3];
            under.px[i] = [col[0], col[1], col[2], shaped.clamp(0.0, 1.0)];
        }
        under.composite_over(layer, 1.0, BlendMode::Normal);
        *layer = under;
    }

    // Front decorations: border and path-stroke.
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    for (a, b) in &edges {
        for q in [a, b] {
            min[0] = min[0].min(q[0]);
            min[1] = min[1].min(q[1]);
            max[0] = max[0].max(q[0]);
            max[1] = max[1].max(q[1]);
        }
    }
    for d in el
        .decorations
        .iter()
        .filter(|d| d.enabled() && (d.tag == "border" || d.tag == "path-stroke"))
    {
        let size = deco_attr_f32(d, "size", 4.0).max(0.0);
        let thick = size * px_scale;
        if thick <= 0.0 {
            continue;
        }
        let dir = d.attr("direction").unwrap_or("inside");
        let col = deco_color(d);
        let margin = thick + 2.0;
        let x0 = ((min[0] - margin).floor() as i64).max(0) as u32;
        let y0 = ((min[1] - margin).floor() as i64).max(0) as u32;
        let x1 = ((max[0] + margin).ceil() as i64 + 1).min(layer.w as i64).max(0) as u32;
        let y1 = ((max[1] + margin).ceil() as i64 + 1).min(layer.h as i64).max(0) as u32;
        const SS: u32 = 2;
        for y in y0..y1 {
            for x in x0..x1 {
                let mut hits = 0u32;
                for sy in 0..SS {
                    for sx in 0..SS {
                        let px = [x as f32 + (sx as f32 + 0.5) / SS as f32, y as f32 + (sy as f32 + 0.5) / SS as f32];
                        let lp = rusone_core::transform::mat_apply(&inv, px);
                        let inside = shapes::point_in_paths(paths, lp);
                        let dist = dist_to_edges(&edges, px);
                        let hit = match dir {
                            "outside" => !inside && dist <= thick,
                            "centered" | "center" => dist <= thick * 0.5,
                            _ => inside && dist <= thick,
                        };
                        if hit {
                            hits += 1;
                        }
                    }
                }
                if hits == 0 {
                    continue;
                }
                let cov = hits as f32 / (SS * SS) as f32;
                let a = col[3] * cov;
                if a <= 1e-6 {
                    continue;
                }
                let i = layer.idx(x, y);
                layer.px[i] = blend_composite(BlendMode::Normal, layer.px[i], [col[0], col[1], col[2], a]);
            }
        }
    }
}

/// Render one frame of the scene at `time_ms` into an RGBA8 image of `out_w x out_h`.
pub fn render_frame(scene: &Scene, time_ms: f32, out_w: u32, out_h: u32) -> Frame {
    render_frame_with_assets(scene, time_ms, out_w, out_h, &HashMap::new())
}

/// Render one frame with decoded media assets (keyed by media URI) available for
/// `fillType="media"` layers and the CLI.
pub fn render_frame_with_assets(
    scene: &Scene,
    time_ms: f32,
    out_w: u32,
    out_h: u32,
    assets: &HashMap<String, Layer>,
) -> Frame {
    render_frame_impl(scene, time_ms, out_w, out_h, assets, 0)
}

fn render_frame_impl(
    scene: &Scene,
    time_ms: f32,
    out_w: u32,
    out_h: u32,
    assets: &HashMap<String, Layer>,
    depth: u32,
) -> Frame {
    let out_w = out_w.max(1);
    let out_h = out_h.max(1);
    let mut report = RenderReport::default();
    if let Err(e) = scene.validate() {
        report.warnings.push(format!("scene validation: {e}"));
    }
    let bg = scene.bgcolor;
    let mut canvas = Layer::filled(out_w, out_h, [bg.r, bg.g, bg.b, bg.a]);
    let sx = out_w as f32 / scene.width.max(1) as f32;
    let sy = out_h as f32 / scene.height.max(1) as f32;

    let mut memo: HashMap<i64, [f32; 6]> = HashMap::new();
    let mut visiting: Vec<i64> = Vec::new();
    // Active camera layer: its inverse transform is applied to the view matrix of every
    // layer. 2D approximation: perspective FOV, focus blur and fog are not applied
    // (reference camera semantics are UNVERIFIED — only the parsed fields are documented).
    let cam_inv = scene
        .elements
        .iter()
        .find(|e| matches!(e.kind, ElementKind::Camera(_)) && e.visible_at(time_ms))
        .and_then(|cam| {
            let cm = evaluate_matrix(scene, cam, time_ms, &mut memo, &mut visiting);
            let cm_scaled = scale_matrix(&cm, sx, sy);
            let identity = (cm_scaled[0] - 1.0).abs() < 1e-6
                && cm_scaled[1].abs() < 1e-6
                && cm_scaled[2].abs() < 1e-6
                && (cm_scaled[3] - 1.0).abs() < 1e-6
                && cm_scaled[4].abs() < 1e-6
                && cm_scaled[5].abs() < 1e-6;
            if identity {
                None
            } else {
                mat_invert(&cm_scaled)
            }
        });

    for (el, lt) in visible_elements(scene, time_ms) {
        if matches!(el.kind, ElementKind::Camera(_)) {
            continue;
        }
        let tf = el.transform.evaluate(lt);
        let opacity = tf.opacity.clamp(0.0, 1.0);
        if opacity <= 1e-6 {
            continue;
        }
        let m_canvas = evaluate_matrix(scene, el, time_ms, &mut memo, &mut visiting);
        let m = match &cam_inv {
            Some(inv) => scale_matrix(&mat_mul(inv, &m_canvas), sx, sy),
            None => scale_matrix(&m_canvas, sx, sy),
        };

        let px_scale = ((m[0] * m[0] + m[1] * m[1]).sqrt() + (m[2] * m[2] + m[3] * m[3]).sqrt()) * 0.5;

        // Collect shape paths / fill description.
        enum Content {
            Paths(Vec<Vec<[f32; 2]>>),
            Image(Layer),
            Mask(Layer, [f32; 2], [f32; 2]),
            Nothing,
        }

        let (content, color_at): (Content, Box<dyn Fn([f32; 2]) -> [f32; 4]>) = match &el.kind {
            ElementKind::Shape(sh) => {
                let slug = sh.template.as_deref().unwrap_or(".rect").trim_start_matches('.');
                let params = shape_params(sh, lt);
                let paths = shapes::paths(slug, &params);
                if sh.template.is_some() && catalog::shape(slug).is_none() {
                    report.warnings.push(format!("element {}: unknown shape template '{slug}' drawn as rectangle", el.id));
                }
                let fill_val = el.fill_color.as_ref().map(|t| t.evaluate(lt));
                let color = fill_val.as_ref().map(|v| v.as_color()).unwrap_or(rusone_core::Color::rgba(1.0, 1.0, 1.0, 1.0));
                let mut media_fill: Option<Box<dyn Fn([f32; 2]) -> [f32; 4]>> = None;
                if el.fill_type.as_deref() == Some("media") {
                    let uri = el.fill_media.as_deref().unwrap_or("");
                    match assets.get(uri) {
                        Some(img) => {
                            if let Some((min, max)) = shapes::bbox(&paths) {
                                let size = [(max[0] - min[0]).max(1e-6), (max[1] - min[1]).max(1e-6)];
                                let img_ref = img;
                                // mediaFillMode="stretch" (default): the image fills the shape bbox.
                                media_fill = Some(Box::new(move |lp| {
                                    let u = ((lp[0] - min[0]) / size[0]).clamp(0.0, 0.9999) * img_ref.w as f32;
                                    let v = ((lp[1] - min[1]) / size[1]).clamp(0.0, 0.9999) * img_ref.h as f32;
                                    sample_image_bilinear(img_ref, u, v)
                                }));
                            }
                        }
                        None => report.warnings.push(format!(
                            "element {}: fill media '{}' is not loaded; using fill colour",
                            el.id, uri
                        )),
                    }
                }
                let color_at: Box<dyn Fn([f32; 2]) -> [f32; 4]> = if let Some(mf) = media_fill {
                    mf
                } else if let Some(g) = &el.gradient {
                    if let Some((min, max)) = shapes::bbox(&paths) {
                        let ge = GradientEval { g, min, size: [max[0] - min[0], max[1] - min[1]] };
                        Box::new(move |lp| ge.color_at(lp))
                    } else {
                        let c = [color.r, color.g, color.b, color.a];
                        Box::new(move |_| c)
                    }
                } else {
                    // Multiply the layer opacity into the fill alpha so shapes with alpha
                    // keep their colour in the copy-background path as well.
                    let c = [color.r, color.g, color.b, color.a];
                    Box::new(move |_| c)
                };
                (Content::Paths(paths), color_at)
            }
            ElementKind::Text(tx) => {
                let fill_val = el.fill_color.as_ref().map(|t| t.evaluate(lt));
                let color = fill_val.as_ref().map(|v| v.as_color()).unwrap_or(rusone_core::Color::rgba(1.0, 1.0, 1.0, 1.0));
                let c = [color.r, color.g, color.b, color.a];
                match font::ttf_text_mask(&tx.content, tx.size, tx.wrap_width, &tx.align, tx.font.as_deref(), px_scale) {
                    Some((mask, origin, size_local)) => {
                        (Content::Mask(mask, origin, size_local), Box::new(move |_| c))
                    }
                    None => {
                        report.warnings.push(format!("element {}: TrueType font could not be loaded", el.id));
                        (Content::Nothing, Box::new(|_| [0.0; 4]))
                    }
                }
            }
            ElementKind::EmbedScene(emb) => {
                if depth >= 6 {
                    report.warnings.push(format!("element {}: embedScene recursion limit reached", el.id));
                    (Content::Nothing, Box::new(|_| [0.0; 4]))
                } else {
                    let nw = emb.scene.width.max(1) as u32;
                    let nh = emb.scene.height.max(1) as u32;
                    let sub = render_frame_impl(&emb.scene, time_ms, nw, nh, assets, depth + 1);
                    for e in &sub.report.unimplemented_effects {
                        if !report.unimplemented_effects.contains(e) {
                            report.unimplemented_effects.push(e.clone());
                        }
                    }
                    for e in &sub.report.approximate_effects {
                        if !report.approximate_effects.contains(e) {
                            report.approximate_effects.push(e.clone());
                        }
                    }
                    for w in &sub.report.warnings {
                        report.warnings.push(format!("nested {}: {}", el.id, w));
                    }
                    let mut px = Vec::with_capacity((nw as usize) * (nh as usize));
                    for c in sub.rgba.chunks_exact(4) {
                        px.push([
                            c[0] as f32 / 255.0,
                            c[1] as f32 / 255.0,
                            c[2] as f32 / 255.0,
                            c[3] as f32 / 255.0,
                        ]);
                    }
                    (Content::Image(Layer { w: nw, h: nh, px }), Box::new(|_| [0.0; 4]))
                }
            }
            ElementKind::Audio => {
                report.warnings.push(format!("element {}: audio playback is not implemented in the software renderer", el.id));
                (Content::Nothing, Box::new(|_| [0.0; 4]))
            }
            ElementKind::Camera(_) | ElementKind::NullObj => (Content::Nothing, Box::new(|_| [0.0; 4])),
            ElementKind::Drawing(d) => {
                let mut paths = Vec::new();
                for st in &d.strokes {
                    let pts: Vec<[f32; 2]> = st.points.iter().map(|p| [p[0], p[1]]).collect();
                    for w in pts.windows(2) {
                        let a = w[0];
                        let b = w[1];
                        let dx = b[0] - a[0];
                        let dy = b[1] - a[1];
                        let len = (dx * dx + dy * dy).sqrt().max(1e-3);
                        let nx = -dy / len * st.width * 0.5;
                        let ny = dx / len * st.width * 0.5;
                        paths.push(vec![
                            [a[0] + nx, a[1] + ny],
                            [b[0] + nx, b[1] + ny],
                            [b[0] - nx, b[1] - ny],
                            [a[0] - nx, a[1] - ny],
                        ]);
                    }
                }
                let c = [1.0, 1.0, 1.0, 1.0];
                (Content::Paths(paths), Box::new(move |_| c))
            }
        };

        if matches!(content, Content::Nothing) {
            continue;
        }
        let (paths, image_layer, mask_layer) = match content {
            Content::Paths(p) => (p, None, None),
            Content::Image(img) => (Vec::new(), Some(img), None),
            Content::Mask(mk, o, s) => (Vec::new(), None, Some((mk, o, s))),
            Content::Nothing => continue,
        };
        if paths.is_empty() && image_layer.is_none() && mask_layer.is_none() {
            continue;
        }

        if el.clipping_mask {
            // Clipping mask layer: the layer is not drawn itself. Its coverage clips the
            // composite below it (everything already painted in z-order).
            // Stacking rule of the reference app for `clippingMask="true"` is UNVERIFIED;
            // community docs only name the attribute.
            let mut cover = Layer::new(out_w, out_h);
            if let Some(img) = &image_layer {
                composite_image(&mut cover, img, &m, 1.0, BlendMode::Normal);
            } else if let Some((mask_img, origin, size_local)) = &mask_layer {
                composite_mask(&mut cover, mask_img, *origin, *size_local, &m, color_at.as_ref());
            } else {
                raster_paths(&mut cover, &paths, &m, color_at.as_ref());
            }
            for (dst, c) in canvas.px.iter_mut().zip(cover.px.iter()) {
                dst[3] *= c[3];
                if dst[3] <= 1e-6 {
                    *dst = [0.0, 0.0, 0.0, 0.0];
                }
            }
            report.rendered_elements += 1;
            continue;
        }
        report.rendered_elements += 1;

        // Visible (enabled) effects in stack order.
        let visible_effects: Vec<&rusone_core::EffectInstance> = el.effects.iter().filter(|fx| !fx.hidden).collect();
        let first_is_lift = visible_effects
            .first()
            .map(|fx| fx.id == "com.alightcreative.effects.lift")
            .unwrap_or(false);

        let mut layer;
        let mut fx_iter_start = 0;

        if first_is_lift {
            // Copy Background: sample the composite below, masked by this layer's coverage.
            let fill = visible_effects[0]
                .param("fill")
                .map(|p| p.track.evaluate(lt).as_f32())
                .unwrap_or(0.0);
            let mut mask = Layer::new(out_w, out_h);
            raster_paths(&mut mask, &paths, &m, color_at.as_ref());
            layer = Layer::new(out_w, out_h);
            for i in 0..layer.px.len() {
                let below = canvas.px[i];
                let cov = mask.px[i][3];
                if fill <= 0.0 {
                    // mix(comp * texAlpha, texColor, fill) with fill=0
                    layer.px[i] = [below[0], below[1], below[2], below[3] * cov];
                } else {
                    let tex = mask.px[i];
                    layer.px[i] = [
                        tex[0] * fill + below[0] * cov * (1.0 - fill),
                        tex[1] * fill + below[1] * cov * (1.0 - fill),
                        tex[2] * fill + below[2] * cov * (1.0 - fill),
                        tex[3] * fill + below[3] * cov * (1.0 - fill),
                    ];
                }
            }
            fx_iter_start = 1;
        } else if let Some(img) = &image_layer {
            layer = Layer::new(out_w, out_h);
            composite_image(&mut layer, img, &m, 1.0, BlendMode::Normal);
        } else if let Some((mask_img, origin, size_local)) = &mask_layer {
            layer = Layer::new(out_w, out_h);
            composite_mask(&mut layer, mask_img, *origin, *size_local, &m, color_at.as_ref());
        } else {
            layer = Layer::new(out_w, out_h);
            raster_paths(&mut layer, &paths, &m, color_at.as_ref());
        }
        if !first_is_lift && !paths.is_empty() {
            apply_decorations(&mut layer, &paths, &m, el);
        }

        for fx in visible_effects.iter().skip(fx_iter_start) {
            let params = rusone_core::eval::eval_effect_params(fx, lt);
            match effects::apply_with_comp(&fx.id, &params, &mut layer, Some(&canvas), out_w, time_ms, lt, (el.end_time - el.start_time).max(1.0)) {
                Outcome::Applied => {}
                Outcome::Approximate => {
                    if !report.approximate_effects.contains(&fx.id) {
                        report.approximate_effects.push(fx.id.clone());
                    }
                }
                Outcome::Unimplemented => {
                    if !report.unimplemented_effects.contains(&fx.id) {
                        report.unimplemented_effects.push(fx.id.clone());
                    }
                }
            }
        }

        let mode = el.blending.unwrap_or(BlendMode::Normal);
        canvas.composite_over(&layer, opacity, mode);
    }

    Frame { width: out_w, height: out_h, rgba: layer_to_rgba8(&canvas), report }
}

/// Render a single frame and encode it as PNG.
pub fn render_png(scene: &Scene, time_ms: f32, out_w: u32, out_h: u32) -> Result<(Vec<u8>, RenderReport), String> {
    let frame = render_frame(scene, time_ms, out_w, out_h);
    let png = frame.to_png()?;
    Ok((png, frame.report))
}

/// Render one frame with decoded media assets (keyed by media URI) and encode it as PNG.
pub fn render_png_with_assets(
    scene: &Scene,
    time_ms: f32,
    out_w: u32,
    out_h: u32,
    assets: &HashMap<String, Layer>,
) -> Result<(Vec<u8>, RenderReport), String> {
    let frame = render_frame_with_assets(scene, time_ms, out_w, out_h, assets);
    let png = frame.to_png()?;
    Ok((png, frame.report))
}

/// Render only one element (by id) of the scene as PNG — used for timeline thumbnails.
/// Children parented to the element are kept; all other elements and the background are
/// dropped (transparent background) so the thumbnail shows just that layer.
pub fn render_layer_png(
    scene: &Scene,
    layer_id: i64,
    time_ms: f32,
    out_w: u32,
    out_h: u32,
) -> Result<(Vec<u8>, RenderReport), String> {
    if scene.element(layer_id).is_none() {
        return Err(format!("no element with id {layer_id}"));
    }
    let mut keep: Vec<i64> = vec![layer_id];
    loop {
        let mut added = false;
        for el in &scene.elements {
            if let Some(p) = el.parent {
                if keep.contains(&p) && !keep.contains(&el.id) {
                    keep.push(el.id);
                    added = true;
                }
            }
        }
        if !added {
            break;
        }
    }
    let mut solo = scene.clone();
    solo.elements.retain(|e| keep.contains(&e.id));
    solo.bgcolor = rusone_core::Color::rgba(0.0, 0.0, 0.0, 0.0);
    let frame = render_frame(&solo, time_ms, out_w, out_h);
    let png = frame.to_png()?;
    Ok((png, frame.report))
}

/// Render every frame of the scene at `fps` (export pipeline core).
pub fn render_all_frames(scene: &Scene, fps: f32, out_w: u32, out_h: u32) -> Vec<(f32, Frame)> {
    rusone_core::eval::frame_times(scene, fps)
        .into_iter()
        .map(|t| (t, render_frame(scene, t, out_w, out_h)))
        .collect()
}

/// Render every frame at `fps` and encode the result as an animated GIF89a.
pub fn render_gif(scene: &Scene, fps: f32, out_w: u32, out_h: u32) -> Result<(Vec<u8>, RenderReport), String> {
    let frames = render_all_frames(scene, fps, out_w, out_h);
    if frames.is_empty() {
        return Err("gif export: the scene produces no frames".to_string());
    }
    let report = frames[0].1.report.clone();
    let only: Vec<Frame> = frames.into_iter().map(|(_, f)| f).collect();
    let bytes = gif::encode_gif(&only, fps)?;
    Ok((bytes, report))
}

/// Render every frame at `fps` with media assets and encode the result as an animated GIF89a.
pub fn render_gif_with_assets(
    scene: &Scene,
    fps: f32,
    out_w: u32,
    out_h: u32,
    assets: &HashMap<String, Layer>,
) -> Result<(Vec<u8>, RenderReport), String> {
    let times = rusone_core::eval::frame_times(scene, fps);
    if times.is_empty() {
        return Err("gif export: the scene produces no frames".to_string());
    }
    let frames: Vec<Frame> = times
        .into_iter()
        .map(|t| render_frame_with_assets(scene, t, out_w, out_h, assets))
        .collect();
    let report = frames[0].report.clone();
    let bytes = gif::encode_gif(&frames, fps)?;
    Ok((bytes, report))
}

/// Preview helper: evaluate a transform at time without rasterising.
pub fn transform_value_at(el: &Element, scene_time_ms: f32) -> TransformValue {
    el.transform.evaluate(el.local_time(scene_time_ms))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusone_core::easing::Easing;
    use rusone_core::{Color, EffectInstance, Keyframe, PropType, Track};

    fn pixel(frame: &Frame, x: u32, y: u32) -> [u8; 4] {
        let i = (y * frame.width + x) as usize * 4;
        [frame.rgba[i], frame.rgba[i + 1], frame.rgba[i + 2], frame.rgba[i + 3]]
    }

    fn red_rect_scene() -> Scene {
        let mut s = Scene::new_project("t", 100, 100, 1000.0);
        s.bgcolor = Color::parse("#FF000000").unwrap();
        let mut el = Element::shape(1, "Rect", ".rect", 0.0, 1000.0);
        el.transform.location.value = Value::Vec3([50.0, 50.0, 0.0]);
        el.transform.scale.value = Value::Vec2([0.2, 0.2]); // 40x40 px
        el.fill_color = Some(Track::fixed(Value::Color(Color::parse("#FFFF0000").unwrap())));
        s.add_element(el);
        s
    }

    #[test]
    fn renders_shape_at_transformed_position() {
        let s = red_rect_scene();
        let f = render_frame(&s, 0.0, 100, 100);
        let center = pixel(&f, 50, 50);
        assert_eq!(center, [255, 0, 0, 255], "center must be red");
        assert_eq!(pixel(&f, 5, 5), [0, 0, 0, 255], "corner is background");
        assert_eq!(pixel(&f, 32, 32), [255, 0, 0, 255], "inside 40x40 box");
        assert_eq!(pixel(&f, 28, 50), [0, 0, 0, 255], "outside box");
        // Anti-aliased edge pixel between box edge (30.0) and inside.
        assert_eq!(f.report.rendered_elements, 1);
    }

    #[test]
    fn keyframed_transform_and_opacity_reach_pixels() {
        let mut s = red_rect_scene();
        let el = s.element_mut(1).unwrap();
        el.transform.location = Track::animated(vec![
            Keyframe { t: 0.0, value: Value::Vec3([25.0, 50.0, 0.0]), easing: Easing::Linear },
            Keyframe { t: 1.0, value: Value::Vec3([75.0, 50.0, 0.0]), easing: Easing::Linear },
        ]);
        el.transform.opacity = Track::animated(vec![
            Keyframe { t: 0.0, value: Value::Float(1.0), easing: Easing::Linear },
            Keyframe { t: 1.0, value: Value::Float(0.0), easing: Easing::Linear },
        ]);
        let start = render_frame(&s, 0.0, 100, 100);
        let mid = render_frame(&s, 500.0, 100, 100);
        let end = render_frame(&s, 1000.0, 100, 100);
        assert_eq!(pixel(&start, 25, 50), [255, 0, 0, 255]);
        assert_eq!(pixel(&start, 75, 50), [0, 0, 0, 255]);
        assert_eq!(pixel(&end, 75, 50), [0, 0, 0, 255], "opacity 0 at the end");
        assert_eq!(pixel(&mid, 50, 50), [128, 0, 0, 255], "halfway position, opacity 0.5");
    }

    #[test]
    fn easing_curve_changes_rendered_position() {
        let mut a = red_rect_scene();
        a.element_mut(1).unwrap().transform.location = Track::animated(vec![
            Keyframe { t: 0.0, value: Value::Vec3([10.0, 50.0, 0.0]), easing: Easing::Linear },
            Keyframe { t: 1.0, value: Value::Vec3([90.0, 50.0, 0.0]), easing: Easing::Linear },
        ]);
        let mut b = red_rect_scene();
        b.element_mut(1).unwrap().transform.location = Track::animated(vec![
            Keyframe { t: 0.0, value: Value::Vec3([10.0, 50.0, 0.0]), easing: Easing::CubicBezier(0.25, 0.1, 0.25, 1.0) },
            Keyframe { t: 1.0, value: Value::Vec3([90.0, 50.0, 0.0]), easing: Easing::Linear },
        ]);
        let fa = render_frame(&a, 500.0, 100, 100);
        let fb = render_frame(&b, 500.0, 100, 100);
        // Linear centre x = 50; eased centre x = 10 + 80*0.8024 ≈ 74.
        assert_eq!(pixel(&fa, 50, 50), [255, 0, 0, 255]);
        assert_eq!(pixel(&fa, 74, 50), [0, 0, 0, 255]);
        assert_eq!(pixel(&fb, 74, 50), [255, 0, 0, 255]);
        assert_ne!(fa.rgba, fb.rgba);
    }

    #[test]
    fn z_order_and_blend_mode_affect_compositing() {
        let mut s = Scene::new_project("t", 100, 100, 1000.0);
        s.bgcolor = Color::parse("#FFFFFFFF").unwrap();
        let mut lower = Element::shape(1, "lower", ".rect", 0.0, 1000.0);
        lower.transform.location.value = Value::Vec3([50.0, 50.0, 0.0]);
        lower.transform.scale.value = Value::Vec2([0.3, 0.3]);
        lower.fill_color = Some(Track::fixed(Value::Color(Color::rgba(1.0, 0.0, 0.0, 1.0))));
        s.add_element(lower);
        let mut upper = Element::shape(2, "upper", ".rect", 0.0, 1000.0);
        upper.transform.location.value = Value::Vec3([50.0, 50.0, 0.0]);
        upper.transform.scale.value = Value::Vec2([0.3, 0.3]);
        upper.fill_color = Some(Track::fixed(Value::Color(Color::rgba(0.0, 0.0, 1.0, 1.0))));
        s.add_element(upper);
        let f = render_frame(&s, 0.0, 100, 100);
        assert_eq!(pixel(&f, 50, 50), [0, 0, 255, 255], "upper layer covers lower");

        // Blend the top (blue) layer with multiply over the red layer below: blue * red = black.
        s.element_mut(2).unwrap().blending = Some(BlendMode::Multiply);
        let f = render_frame(&s, 0.0, 100, 100);
        assert_eq!(pixel(&f, 50, 50), [0, 0, 0, 255], "blue multiply red = black");
        // White background multiplied by blue -> blue outside the red box; here boxes coincide,
        // so check the un-blended area stays white.
        assert_eq!(pixel(&f, 5, 5), [255, 255, 255, 255]);
        // Reversing z-order puts the normal red layer on top again.
        s.elements.reverse();
        let f = render_frame(&s, 0.0, 100, 100);
        assert_eq!(pixel(&f, 50, 50), [255, 0, 0, 255], "red normal over multiply blue");
    }

    #[test]
    fn blur_effect_modifies_rendered_pixels() {
        let mut s = red_rect_scene();
        s.element_mut(1).unwrap().effects.push(
            EffectInstance::new("com.alightcreative.effects.gaussianblur")
                .with("strength", PropType::Float, Value::Float(0.3)),
        );
        let f = render_frame(&s, 0.0, 100, 100);
        // Without blur x=28 is background (box edge is at 30); blur spreads red into it.
        let p = pixel(&f, 28, 50);
        assert!(p[0] > 10, "blur should bleed red into neighbouring pixel: {p:?}");
        assert!(f.report.unimplemented_effects.is_empty());
    }

    #[test]
    fn unimplemented_effect_is_reported() {
        let mut s = red_rect_scene();
        s.element_mut(1).unwrap().effects.push(EffectInstance::new("com.alightcreative.effects.twirl"));
        let f = render_frame(&s, 0.0, 100, 100);
        assert_eq!(f.report.unimplemented_effects, vec!["com.alightcreative.effects.twirl".to_string()]);
    }

    #[test]
    fn copy_background_masks_lift() {
        // A full-frame rect with lift(fill=0) and invert should invert the composite below.
        let mut s = red_rect_scene();
        let mut grade = Element::shape(2, "Grade", ".rect", 0.0, 1000.0);
        grade.transform.location.value = Value::Vec3([50.0, 50.0, 0.0]);
        grade.transform.scale.value = Value::Vec2([0.5, 0.5]); // 100x100 covers canvas
        grade.effects.push(EffectInstance::new("com.alightcreative.effects.lift").with("fill", PropType::Float, Value::Float(0.0)));
        grade.effects.push(EffectInstance::new("com.alightcreative.effects.invert"));
        s.add_element(grade);
        let f = render_frame(&s, 0.0, 100, 100);
        assert_eq!(pixel(&f, 50, 50), [0, 255, 255, 255], "red inverted to cyan");
        assert_eq!(pixel(&f, 5, 5), [255, 255, 255, 255], "black background inverted to white");
    }

    #[test]
    fn parent_transform_moves_child() {
        let mut s = red_rect_scene();
        // Parent null moves by +20 in x; child location was 50 -> 70.
        let mut parent = Element::null_object(2, "Null", 0.0, 1000.0);
        parent.transform.location.value = Value::Vec3([20.0, 0.0, 0.0]);
        s.add_element(parent);
        s.element_mut(1).unwrap().parent = Some(2);
        let f = render_frame(&s, 0.0, 100, 100);
        assert_eq!(pixel(&f, 70, 50), [255, 0, 0, 255], "child moved by parent");
        assert_eq!(pixel(&f, 30, 50), [0, 0, 0, 255]);
    }

    #[test]
    fn gradient_fill_and_text_render() {
        let mut s = Scene::new_project("t", 100, 100, 1000.0);
        s.bgcolor = Color::parse("#FF000000").unwrap();
        let mut el = Element::shape(1, "G", ".rect", 0.0, 1000.0);
        el.fill_type = Some("gradient".into());
        el.transform.location.value = Value::Vec3([50.0, 50.0, 0.0]);
        el.transform.scale.value = Value::Vec2([0.5, 0.5]);
        el.gradient = Some(Gradient {
            kind: "linear".into(),
            start_color: Color::rgba(1.0, 0.0, 0.0, 1.0),
            end_color: Color::rgba(0.0, 0.0, 1.0, 1.0),
            start: [0.0, 0.0],
            end: [1.0, 0.0],
            stops: vec![],
        });
        s.add_element(el);
        let f = render_frame(&s, 0.0, 100, 100);
        let left = pixel(&f, 5, 50);
        let right = pixel(&f, 94, 50);
        assert!(left[0] > left[2], "left is red-ish: {left:?}");
        assert!(right[2] > right[0], "right is blue-ish: {right:?}");

        let mut st = Scene::new_project("t", 100, 100, 1000.0);
        st.bgcolor = Color::parse("#FF000000").unwrap();
        let mut tx = Element::text(1, "T", "I", 0.0, 1000.0);
        tx.transform.location.value = Value::Vec3([50.0, 50.0, 0.0]);
        st.add_element(tx);
        let f = render_frame(&st, 0.0, 100, 100);
        let lit = f.rgba.chunks(4).filter(|p| p[0] > 128).count();
        assert!(lit > 10, "text rasterised {lit} lit pixels");
        assert!(f.report.warnings.is_empty(), "{:?}", f.report.warnings);
    }

    #[test]
    fn png_output_has_valid_signature_and_size() {
        let s = red_rect_scene();
        let (png, report) = render_png(&s, 0.0, 64, 48).unwrap();
        assert_eq!(&png[..8], &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        assert!(png.len() > 100);
        let dec = png::Decoder::new(std::io::Cursor::new(&png));
        let reader = dec.read_info().unwrap();
        assert_eq!((reader.info().width, reader.info().height), (64, 48));
        assert_eq!(report.rendered_elements, 1);
    }

    #[test]
    fn fade_effect_uses_element_local_time() {
        let mut s = red_rect_scene();
        s.element_mut(1).unwrap().effects.push(
            EffectInstance::new("com.alightcreative.effects.fade")
                .with("inTime", PropType::Float, Value::Float(0.5))
                .with("outTime", PropType::Float, Value::Float(0.0)),
        );
        // Duration is 1000 ms, inTime 0.5 s: at t=0 alpha is 0, at t=250 ms alpha is 0.5,
        // at t=500 ms alpha is 1.
        let f0 = render_frame(&s, 0.0, 100, 100);
        let f250 = render_frame(&s, 250.0, 100, 100);
        let f500 = render_frame(&s, 500.0, 100, 100);
        assert_eq!(pixel(&f0, 50, 50), [0, 0, 0, 255], "fade in starts invisible");
        assert_eq!(pixel(&f250, 50, 50), [128, 0, 0, 255], "half faded red over black");
        assert_eq!(pixel(&f500, 50, 50), [255, 0, 0, 255], "fully visible");
        assert!(f500.report.unimplemented_effects.is_empty());
        assert!(f500.report.approximate_effects.is_empty());
    }

    #[test]
    fn hueshift_effect_rotates_hue_reported_as_applied() {
        let mut s = red_rect_scene();
        s.element_mut(1).unwrap().effects.push(
            EffectInstance::new("com.alightcreative.effects.hueshift")
                .with("hue", PropType::Float, Value::Float(1200.0)),
        );
        let f = render_frame(&s, 0.0, 100, 100);
        let p = pixel(&f, 50, 50);
        assert_eq!(p[0], 0, "red channel rotated away: {p:?}");
        assert!(p[1] > 250, "120 deg from red is green: {p:?}");
        assert!(f.report.unimplemented_effects.is_empty() && f.report.approximate_effects.is_empty());
    }

    #[test]
    fn gif_export_produces_animated_gif() {
        let s = red_rect_scene();
        let (gif, report) = render_gif(&s, 10.0, 32, 32).unwrap();
        assert_eq!(&gif[..6], b"GIF89a");
        assert_eq!(*gif.last().unwrap(), 0x3B);
        assert_eq!(u16::from_le_bytes([gif[6], gif[7]]), 32);
        assert_eq!(report.rendered_elements, 1);
        // 1000 ms at 10 fps -> 10 image descriptors (0x2C) at top level.
        let mut i = 13 + 768;
        let mut images = 0;
        while i < gif.len() {
            match gif[i] {
                0x21 => {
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
                    i += 11;
                    loop {
                        let n = gif[i] as usize;
                        i += 1 + n;
                        if n == 0 {
                            break;
                        }
                    }
                }
                0x3B => break,
                other => panic!("unexpected GIF block 0x{other:02X}"),
            }
        }
        assert_eq!(images, 10);
    }

    #[test]
    fn clipping_mask_layer_clips_the_composite_below() {
        let mut s = Scene::new_project("t", 100, 100, 1000.0);
        s.bgcolor = Color::rgba(0.0, 0.0, 0.0, 0.0);
        let mut red = Element::shape(1, "Red", ".rect", 0.0, 1000.0);
        red.transform.location.value = Value::Vec3([50.0, 50.0, 0.0]);
        red.transform.scale.value = Value::Vec2([0.4, 0.4]); // 10..90
        red.fill_color = Some(Track::fixed(Value::Color(Color::rgba(1.0, 0.0, 0.0, 1.0))));
        s.add_element(red);
        let mut mask = Element::shape(2, "Mask", ".rect", 0.0, 1000.0);
        mask.transform.location.value = Value::Vec3([50.0, 50.0, 0.0]);
        mask.transform.scale.value = Value::Vec2([0.15, 0.15]); // 35..65
        mask.clipping_mask = true;
        mask.fill_color = Some(Track::fixed(Value::Color(Color::rgba(0.0, 0.0, 1.0, 1.0))));
        s.add_element(mask);
        let f = render_frame(&s, 0.0, 100, 100);
        assert_eq!(pixel(&f, 50, 50), [255, 0, 0, 255], "inside mask shows the clipped red layer, not the blue mask");
        assert_eq!(pixel(&f, 20, 50), [0, 0, 0, 0], "outside the mask the composite is clipped");
        assert_eq!(pixel(&f, 80, 50), [0, 0, 0, 0], "red outside the mask is clipped");
        assert_eq!(f.report.rendered_elements, 2);
    }

    #[test]
    fn mask_blend_modes_restrict_alpha_in_render() {
        // Top layer uses blend mode `mask`: it only shows where the layer below is opaque.
        let mut s = red_rect_scene(); // black opaque background + red 40x40 at centre
        let mut top = Element::shape(2, "Top", ".rect", 0.0, 1000.0);
        top.transform.location.value = Value::Vec3([70.0, 50.0, 0.0]);
        top.transform.scale.value = Value::Vec2([0.4, 0.2]); // 50..90 x 40..60
        top.fill_color = Some(Track::fixed(Value::Color(Color::parse("#FF0000FF").unwrap())));
        top.blending = Some(BlendMode::Mask);
        s.add_element(top);
        let f = render_frame(&s, 0.0, 100, 100);
        // Overlap region (x 50..70 on red) gets the blue top colour.
        assert_eq!(pixel(&f, 60, 50), [0, 0, 255, 255]);
        // Region where only the top layer exists: backdrop is the opaque black bg, so the
        // mask mode shows the source there (alpha = 1 * 1).
        assert_eq!(pixel(&f, 80, 50), [0, 0, 255, 255]);
        // On a transparent backdrop the top layer disappears completely.
        let mut s2 = Scene::new_project("t", 100, 100, 1000.0);
        s2.bgcolor = Color::rgba(0.0, 0.0, 0.0, 0.0);
        let mut only = Element::shape(1, "Only", ".rect", 0.0, 1000.0);
        only.transform.location.value = Value::Vec3([50.0, 50.0, 0.0]);
        only.transform.scale.value = Value::Vec2([0.4, 0.4]);
        only.fill_color = Some(Track::fixed(Value::Color(Color::rgba(1.0, 0.0, 0.0, 1.0))));
        only.blending = Some(BlendMode::Mask);
        s2.add_element(only);
        let f2 = render_frame(&s2, 0.0, 100, 100);
        assert_eq!(pixel(&f2, 50, 50), [0, 0, 0, 0], "mask blend over transparent backdrop is empty");
    }

    #[test]
    fn speed_map_remaps_local_time_in_render() {
        // speed ramp 0 -> 1: remapped u' = u^2, so at scene time 500 ms (u=0.5) the
        // layer is evaluated at u'=0.25.
        let mut s = red_rect_scene();
        let el = s.element_mut(1).unwrap();
        el.speed_map = Some(Track::animated(vec![
            Keyframe { t: 0.0, value: Value::Float(0.0), easing: Easing::Linear },
            Keyframe { t: 1.0, value: Value::Float(1.0), easing: Easing::Linear },
        ]));
        let lt = s.element(1).unwrap().local_time(500.0);
        assert!((lt - 0.25).abs() < 0.02, "speed ramp remaps 0.5 -> 0.25: {lt}");
        // x keyframed 0..100 over the layer: at u=0.5 (u'=0.25) x = 25 instead of 50.
        s.element_mut(1).unwrap().transform.location = Track::animated(vec![
            Keyframe { t: 0.0, value: Value::Vec3([20.0, 50.0, 0.0]), easing: Easing::Linear },
            Keyframe { t: 1.0, value: Value::Vec3([80.0, 50.0, 0.0]), easing: Easing::Linear },
        ]);
        s.element_mut(1).unwrap().transform.scale.value = Value::Vec2([0.1, 0.2]);
        let f = render_frame(&s, 500.0, 100, 100);
        assert_eq!(pixel(&f, 35, 50), [255, 0, 0, 255], "x = 20 + 60*0.25 = 35");
        assert_eq!(pixel(&f, 50, 50), [0, 0, 0, 255], "linear time would put it at 50");
    }

    #[test]
    fn export_pipeline_produces_expected_frame_count() {
        let s = red_rect_scene();
        let frames = render_all_frames(&s, 10.0, 32, 32);
        assert_eq!(frames.len(), 10);
        assert_eq!(frames[0].0, 0.0);
        assert_eq!(frames[9].1.rgba.len(), 32 * 32 * 4);
    }

    #[test]
    fn camera_layer_shifts_scene_view() {
        let mut s = red_rect_scene();
        let mut cam = Element::new(
            2,
            "Camera",
            ElementKind::Camera(rusone_core::CameraData::default()),
            0.0,
            1000.0,
        );
        cam.transform.location.value = Value::Vec3([10.0, 0.0, 0.0]);
        s.add_element(cam);
        let f = render_frame(&s, 0.0, 100, 100);
        // Rect spans 30..70; the camera at +10 shifts it to 20..60.
        assert_eq!(pixel(&f, 25, 50), [255, 0, 0, 255], "shifted left by the camera");
        assert_eq!(pixel(&f, 65, 50), [0, 0, 0, 255], "old right side is now empty");
    }

    #[test]
    fn nested_embed_scene_renders_through_layer_transform() {
        let mut inner = Scene::new_project("inner", 100, 100, 1000.0);
        inner.bgcolor = Color::rgba(0.0, 1.0, 0.0, 1.0);
        let mut outer = Scene::new_project("outer", 100, 100, 1000.0);
        outer.bgcolor = Color::rgba(0.0, 0.0, 0.0, 1.0);
        let mut el = Element::new(
            1,
            "Nested",
            ElementKind::EmbedScene(rusone_core::EmbedSceneData { link: None, scene: Box::new(inner) }),
            0.0,
            1000.0,
        );
        el.transform.location.value = Value::Vec3([50.0, 50.0, 0.0]);
        el.transform.scale.value = Value::Vec2([0.2, 0.2]); // nested 100x100 -> 20x20 px
        outer.add_element(el);
        let f = render_frame(&outer, 0.0, 100, 100);
        assert_eq!(pixel(&f, 50, 50), [0, 255, 0, 255], "nested scene at centre");
        assert_eq!(pixel(&f, 45, 50), [0, 255, 0, 255], "inside the 20x20 footprint");
        assert_eq!(pixel(&f, 75, 50), [0, 0, 0, 255], "outside the footprint");
    }

    #[test]
    fn media_fill_samples_the_loaded_image() {
        let mut s = Scene::new_project("t", 100, 100, 1000.0);
        s.bgcolor = Color::rgba(0.0, 0.0, 0.0, 1.0);
        let mut el = Element::shape(1, "Img", ".rect", 0.0, 1000.0);
        el.transform.location.value = Value::Vec3([50.0, 50.0, 0.0]);
        el.transform.scale.value = Value::Vec2([0.2, 0.2]); // 40x40 px
        el.fill_type = Some("media".into());
        el.fill_media = Some("am-internal:///img".into());
        el.fill_color = None;
        s.add_element(el);
        let mut img = Layer::new(4, 1);
        img.px[0] = [1.0, 0.0, 0.0, 1.0];
        img.px[1] = [1.0, 0.0, 0.0, 1.0];
        img.px[2] = [0.0, 0.0, 1.0, 1.0];
        img.px[3] = [0.0, 0.0, 1.0, 1.0];
        let mut assets = HashMap::new();
        assets.insert("am-internal:///img".to_string(), img);
        let f = render_frame_with_assets(&s, 0.0, 100, 100, &assets);
        assert_eq!(pixel(&f, 35, 50), [255, 0, 0, 255], "left half samples the red pixel");
        assert_eq!(pixel(&f, 65, 50), [0, 0, 255, 255], "right half samples the blue pixel");
        // Without the asset the layer falls back to the fill colour and warns.
        let f2 = render_frame(&s, 0.0, 100, 100);
        assert!(
            f2.report.warnings.iter().any(|w| w.contains("fill media")),
            "{:?}",
            f2.report.warnings
        );
        assert_eq!(pixel(&f2, 50, 50), [255, 255, 255, 255]);
    }

    #[test]
    fn decorations_render_border_and_shadow() {
        let mut s = red_rect_scene();
        let el = s.element_mut(1).unwrap();
        el.decorations.push(rusone_core::Decoration {
            tag: "border".into(),
            attrs: vec![
                ("direction".into(), "inside".into()),
                ("color".into(), "#FFFFFFFF".into()),
                ("size".into(), "20".into()),
            ],
        });
        let f = render_frame(&s, 0.0, 100, 100);
        assert_eq!(pixel(&f, 50, 50), [255, 0, 0, 255], "centre stays red");
        let edge = pixel(&f, 31, 50);
        assert!(edge[0] > 200 && edge[1] > 200 && edge[2] > 200, "inside border is white: {edge:?}");

        // Shadow: white bg, red rect at 30..70, shadow offset 0,20 local = 4 px down.
        let mut s = red_rect_scene();
        s.bgcolor = Color::rgba(1.0, 1.0, 1.0, 1.0);
        let el = s.element_mut(1).unwrap();
        el.decorations.push(rusone_core::Decoration {
            tag: "shadow".into(),
            attrs: vec![
                ("direction".into(), "outside".into()),
                ("color".into(), "#FF000000".into()),
                ("opacity".into(), "0.8".into()),
                ("size".into(), "20".into()),
                ("hardness".into(), "0.4".into()),
                ("offset".into(), "0,20".into()),
            ],
        });
        let f = render_frame(&s, 0.0, 100, 100);
        let sh = pixel(&f, 50, 73);
        assert!(sh[0] < 250 && sh[0] > 0, "shadow darkens the area below the rect: {sh:?}");
    }

    #[test]
    fn render_png_with_assets_draws_imported_media() {
        let mut s = Scene::new_project("t", 100, 100, 1000.0);
        s.bgcolor = Color::rgba(0.0, 0.0, 0.0, 1.0);
        let mut el = Element::shape(1, "Img", ".rect", 0.0, 1000.0);
        el.transform.location.value = Value::Vec3([50.0, 50.0, 0.0]);
        el.transform.scale.value = Value::Vec2([0.4, 0.4]);
        el.fill_type = Some("media".into());
        el.fill_media = Some("media/green.png".into());
        el.fill_color = None;
        s.add_element(el);
        let mut img = Layer::new(1, 1);
        img.px[0] = [0.0, 1.0, 0.0, 1.0];
        let mut assets = HashMap::new();
        assets.insert("media/green.png".to_string(), img);
        let (png, report) = render_png_with_assets(&s, 0.0, 100, 100, &assets).unwrap();
        assert_eq!(&png[..8], &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        assert!(report.warnings.is_empty(), "{:?}", report.warnings);
        let dec = png::Decoder::new(std::io::Cursor::new(&png));
        let mut reader = dec.read_info().unwrap();
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).unwrap();
        let px = &buf[..info.buffer_size()];
        let at = |x: usize, y: usize| -> [u8; 4] {
            let i = (y * 100 + x) * 4;
            [px[i], px[i + 1], px[i + 2], px[i + 3]]
        };
        assert_eq!(at(50, 50), [0, 255, 0, 255], "imported green image at centre");
        assert_eq!(at(5, 5), [0, 0, 0, 255], "background outside the image");
    }

    #[test]
    fn render_layer_png_renders_only_the_requested_layer() {
        let mut s = red_rect_scene();
        // second layer: green rect overlapping at the centre
        let mut g = Element::shape(2, "Green", ".rect", 0.0, 1000.0);
        g.transform.location.value = Value::Vec3([50.0, 50.0, 0.0]);
        g.transform.scale.value = Value::Vec2([0.2, 0.2]);
        g.fill_color = Some(Track::fixed(Value::Color(Color::parse("#FF00FF00").unwrap())));
        s.add_element(g);
        // Full frame: green is above red at the centre.
        let f = render_frame(&s, 0.0, 100, 100);
        assert_eq!(pixel(&f, 50, 50), [0, 255, 0, 255]);
        // Layer 1 only: red rect on a transparent background.
        let (png1, r1) = render_layer_png(&s, 1, 0.0, 100, 100).unwrap();
        assert_eq!(r1.rendered_elements, 1, "only one element rendered");
        let dec = png::Decoder::new(std::io::Cursor::new(&png1));
        let mut reader = dec.read_info().unwrap();
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).unwrap();
        let px = &buf[..info.buffer_size()];
        let at = |x: usize, y: usize| -> [u8; 4] {
            let i = (y * 100 + x) * 4;
            [px[i], px[i + 1], px[i + 2], px[i + 3]]
        };
        assert_eq!(at(50, 50), [255, 0, 0, 255], "layer 1 is red, not covered by layer 2");
        assert_eq!(at(5, 5)[3], 0, "background is transparent for layer thumbnails");
        // Layer 2 only: green.
        let (png2, _) = render_layer_png(&s, 2, 0.0, 100, 100).unwrap();
        let dec = png::Decoder::new(std::io::Cursor::new(&png2));
        let mut reader = dec.read_info().unwrap();
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).unwrap();
        let px = &buf[..info.buffer_size()];
        let i = (50 * 100 + 50) * 4;
        assert_eq!([px[i], px[i + 1], px[i + 2], px[i + 3]], [0, 255, 0, 255]);
        // Unknown layer id is an explicit error.
        assert!(render_layer_png(&s, 99, 0.0, 100, 100).is_err());
    }
}
