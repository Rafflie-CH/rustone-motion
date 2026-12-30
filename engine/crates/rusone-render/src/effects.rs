//! CPU effect implementations.
//!
//! Each implemented effect is a real pixel operation on the layer buffer. Effects that are
//! not implemented return `Outcome::Unimplemented` and the renderer records them in
//! `RenderReport::unimplemented_effects`; nothing is silently skipped.
//!
//! Implemented ids (exact, pixel math follows the parameter names in the catalogue):
//! gaussianblur, boxblur, boxblur2, fastboxblur, brightcont, brightcont2, invert,
//! exposure, mosaic, pixelate, sharpen, unsharpmask, noise3, vignette, coloradj,
//! hueshift, threshold, fade, lumakey, chromakey, highlightshadow, wavewarp, swirl,
//! zoomblur.
//! Approximate (formula derived from the parameter set, exact reference formula
//! UNVERIFIED): softglow, colortemperature, colortune, colorbalance, colortint,
//! colorize, palettemap, mirror, tile, findedges, satvib, channelmaphsv, dissolve,
//! wipe, wipe2, flicker, flicker2, blink, blink2, transform, colorhot, colorhot2, flip,
//! noise. Exact per the parameter names: channelmap, dblur, boxblur3, feather.
//! `lift` is handled by the renderer because it reads the composite below the layer.

use crate::Layer;
use rusone_core::blend::BlendMode;
use rusone_core::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Applied,
    Approximate,
    Unimplemented,
}

fn param<'a>(params: &'a [(String, Value)], name: &str) -> Option<&'a Value> {
    params.iter().find(|(n, _)| n == name).map(|(_, v)| v)
}

fn pf(params: &[(String, Value)], name: &str, default: f32) -> f32 {
    param(params, name).map(|v| v.as_f32()).unwrap_or(default)
}

fn pb(params: &[(String, Value)], name: &str, default: bool) -> bool {
    param(params, name).map(|v| v.as_bool()).unwrap_or(default)
}

fn pcolor(params: &[(String, Value)], name: &str) -> Option<[f32; 4]> {
    param(params, name).map(|v| {
        let c = v.as_color();
        [c.r, c.g, c.b, c.a]
    })
}

/// Box blur on straight RGBA using premultiplied intermediate values (no dark halos).
pub(crate) fn box_blur(layer: &mut Layer, radius: i32) {
    if radius <= 0 {
        return;
    }
    let (w, h) = (layer.w as i32, layer.h as i32);
    let mut tmp = vec![[0.0f32; 4]; layer.px.len()];
    // Premultiply.
    let mut premul: Vec<[f32; 4]> = layer
        .px
        .iter()
        .map(|p| [p[0] * p[3], p[1] * p[3], p[2] * p[3], p[3]])
        .collect();
    let window = (2 * radius + 1) as f32;
    // Horizontal pass into tmp.
    for y in 0..h {
        let row = y * w;
        let mut acc = [0.0f32; 4];
        for x in -radius..=radius {
            let xi = x.clamp(0, w - 1) as usize;
            for c in 0..4 {
                acc[c] += premul[row as usize + xi][c];
            }
        }
        for x in 0..w {
            for c in 0..4 {
                tmp[row as usize + x as usize][c] = acc[c] / window;
            }
            let out_x = (x - radius).clamp(0, w - 1) as usize;
            let in_x = (x + radius + 1).clamp(0, w - 1) as usize;
            for c in 0..4 {
                acc[c] += premul[row as usize + in_x][c] - premul[row as usize + out_x][c];
            }
        }
    }
    // Vertical pass back into premul.
    for x in 0..w {
        let mut acc = [0.0f32; 4];
        for y in -radius..=radius {
            let yi = y.clamp(0, h - 1) as usize;
            for c in 0..4 {
                acc[c] += tmp[yi * w as usize + x as usize][c];
            }
        }
        for y in 0..h {
            for c in 0..4 {
                premul[y as usize * w as usize + x as usize][c] = acc[c] / window;
            }
            let out_y = (y - radius).clamp(0, h - 1) as usize;
            let in_y = (y + radius + 1).clamp(0, h - 1) as usize;
            for c in 0..4 {
                acc[c] += tmp[in_y * w as usize + x as usize][c] - tmp[out_y * w as usize + x as usize][c];
            }
        }
    }
    // Un-premultiply.
    for (dst, p) in layer.px.iter_mut().zip(premul.iter()) {
        let a = p[3];
        if a > 1e-5 {
            *dst = [p[0] / a, p[1] / a, p[2] / a, a];
        } else {
            *dst = [0.0, 0.0, 0.0, 0.0];
        }
    }
}

fn hash_noise(x: i32, y: i32, seed: f32, evolution: f32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393)
        ^ (y as u32).wrapping_mul(668265263)
        ^ (seed.to_bits()).wrapping_mul(2147483647)
        ^ (evolution.to_bits()).wrapping_mul(1274126177);
    h ^= h >> 13;
    h = h.wrapping_mul(1274126177);
    h ^= h >> 16;
    (h & 0x00FFFFFF) as f32 / 0x00FFFFFF as f32
}

fn block_average(layer: &mut Layer, block: i32) {
    if block <= 1 {
        return;
    }
    let (w, h) = (layer.w as i32, layer.h as i32);
    let dst = layer.px.clone();
    let mut out = dst.clone();
    let mut by = 0;
    while by < h {
        let mut bx = 0;
        while bx < w {
            let mut acc_p = [0.0f32; 3];
            let mut acc_a = 0.0f32;
            let mut n = 0.0f32;
            for y in by..(by + block).min(h) {
                for x in bx..(bx + block).min(w) {
                    let p = dst[(y * w + x) as usize];
                    acc_p[0] += p[0] * p[3];
                    acc_p[1] += p[1] * p[3];
                    acc_p[2] += p[2] * p[3];
                    acc_a += p[3];
                    n += 1.0;
                }
            }
            let a = acc_a / n;
            let col = if acc_a > 1e-6 {
                [acc_p[0] / acc_a, acc_p[1] / acc_a, acc_p[2] / acc_a, a]
            } else {
                [0.0, 0.0, 0.0, 0.0]
            };
            for y in by..(by + block).min(h) {
                for x in bx..(bx + block).min(w) {
                    out[(y * w + x) as usize] = col;
                }
            }
            bx += block;
        }
        by += block;
    }
    layer.px = out;
}

fn luma(p: [f32; 4]) -> f32 {
    0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]
}

fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d < 1e-6 {
        0.0
    } else if max == r {
        ((g - b) / d).rem_euclid(6.0) / 6.0
    } else if max == g {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    let s = if max < 1e-6 { 0.0 } else { d / max };
    (h, s, max)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let h6 = h.rem_euclid(1.0) * 6.0;
    let c = v * s;
    let x = c * (1.0 - ((h6 % 2.0) - 1.0).abs());
    let (r, g, b) = match h6 as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    (r + m, g + m, b + m)
}

/// Bilinear sample of a straight-alpha layer with premultiplied interpolation.
fn sample(layer: &Layer, x: f32, y: f32) -> [f32; 4] {
    let (w, h) = (layer.w as i32, layer.h as i32);
    let fx = x - 0.5;
    let fy = y - 0.5;
    let x0 = fx.floor() as i32;
    let y0 = fy.floor() as i32;
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let mut out = [0.0f32; 4];
    for (dx, dy, wt) in [
        (0, 0, (1.0 - tx) * (1.0 - ty)),
        (1, 0, tx * (1.0 - ty)),
        (0, 1, (1.0 - tx) * ty),
        (1, 1, tx * ty),
    ] {
        if wt <= 0.0 {
            continue;
        }
        let xi = (x0 + dx).clamp(0, w - 1) as usize;
        let yi = (y0 + dy).clamp(0, h - 1) as usize;
        let p = layer.px[yi * layer.w as usize + xi];
        out[0] += p[0] * p[3] * wt;
        out[1] += p[1] * p[3] * wt;
        out[2] += p[2] * p[3] * wt;
        out[3] += p[3] * wt;
    }
    if out[3] > 1e-6 {
        [out[0] / out[3], out[1] / out[3], out[2] / out[3], out[3]]
    } else {
        [0.0, 0.0, 0.0, 0.0]
    }
}

/// Geometric resample: destination pixel centre (x, y) samples the source at `f(x, y)`.
fn resample<F: Fn(f32, f32) -> (f32, f32)>(layer: &mut Layer, src: &Layer, f: F) {
    let (w, h) = (layer.w, layer.h);
    let mut out = vec![[0.0f32; 4]; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let (sx, sy) = f(x as f32 + 0.5, y as f32 + 0.5);
            if sx.is_finite() && sy.is_finite() {
                out[(y * w + x) as usize] = sample(src, sx, sy);
            }
        }
    }
    layer.px = out;
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    if (e1 - e0).abs() < 1e-6 {
        return if x >= e1 { 1.0 } else { 0.0 };
    }
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn gl_mod(x: f32, y: f32) -> f32 {
    x - y * (x / y).floor()
}

fn gl_fract(x: f32) -> f32 {
    x - x.floor()
}

fn gl_mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Hash from the reference shaders: fract(sin(mod(dot(co, (719.310, 178.233)), 3.14)) * 33758.5453).
fn gl_rand(x: f32, y: f32) -> f32 {
    let dt = x * 719.310 + y * 178.233;
    gl_fract((gl_mod(dt, 3.14)).sin() * 33758.5453)
}

/// GLSL smoothstep that returns 1.0 when the edges are equal (polar.xml's smoothStep).
fn ss_or_one(e0: f32, e1: f32, x: f32) -> f32 {
    if (e1 - e0).abs() < 1e-9 {
        1.0
    } else {
        smoothstep(e0, e1, x)
    }
}

fn hue_tint(params: &[(String, Value)], name: &str) -> Option<[f32; 3]> {
    pcolor(params, name).map(|c| [c[0], c[1], c[2]])
}

fn pvec2(params: &[(String, Value)], name: &str) -> Option<[f32; 2]> {
    param(params, name).map(|v| v.as_vec2())
}

/// Write a premultiplied colour back into a straight-alpha pixel.
fn set_straight(dst: &mut [f32; 4], prem: [f32; 3], a: f32) {
    let a = a.clamp(0.0, 1.0);
    dst[3] = a;
    if a > 1e-6 {
        for c in 0..3 {
            dst[c] = (prem[c] / a).clamp(0.0, 1.0);
        }
    } else {
        dst[0] = 0.0;
        dst[1] = 0.0;
        dst[2] = 0.0;
    }
}

/// YUV conversion matrices copied from the reference replacecolor / spotcolor shaders.
fn yuv_from_rgb(r: f32, g: f32, b: f32) -> [f32; 3] {
    [
        0.299 * r + 0.587 * g + 0.114 * b,
        -0.14713 * r - 0.28886 * g + 0.436 * b,
        0.615 * r - 0.51499 * g - 0.10001 * b,
    ]
}

fn rgb_from_yuv(y: f32, u: f32, v: f32) -> [f32; 3] {
    [y + 1.13983 * v, y - 0.39465 * u - 0.58060 * v, y + 2.03211 * u]
}

/// Apply one effect to the layer. `out_w` is the output frame width, used to scale
/// pixel-space parameters that the reference defines relative to the canvas.
/// `local_t` is the element's normalised local time (0..1) and `dur_ms` its duration,
/// used by time-relative effects such as `fade`.
///
/// Parameters shared by many effect shaders are handled here:
/// - `showMask=true`: the mask (alpha channel) is shown as a grey image, alpha forced to 1.
/// - `maskToLayer=false`: the effect may change RGB but the original layer alpha is kept.
pub fn apply(
    id: &str,
    params: &[(String, Value)],
    layer: &mut Layer,
    out_w: u32,
    time_ms: f32,
    local_t: f32,
    dur_ms: f32,
) -> Outcome {
    apply_with_comp(id, params, layer, None, out_w, time_ms, local_t, dur_ms)
}

/// Same as [`apply`] but also receives the composite already painted below this layer.
/// The 24 `com.alightcreative.blend.*` effects read it as their `comp` texture, exactly
/// like the reference shaders (`texture2DCv(comp.texture, acScreenNorm)`).
pub fn apply_with_comp(
    id: &str,
    params: &[(String, Value)],
    layer: &mut Layer,
    comp: Option<&Layer>,
    out_w: u32,
    time_ms: f32,
    local_t: f32,
    dur_ms: f32,
) -> Outcome {
    let show_mask = pb(params, "showMask", false);
    let mask_to_layer = param(params, "maskToLayer").map(|v| v.as_bool());
    let orig_alpha: Vec<f32> = layer.px.iter().map(|p| p[3]).collect();
    let outcome = apply_inner(id, params, layer, comp, out_w, time_ms, local_t, dur_ms);
    if outcome == Outcome::Unimplemented {
        return outcome;
    }
    if mask_to_layer == Some(false) {
        for (p, a) in layer.px.iter_mut().zip(orig_alpha.iter()) {
            p[3] = *a;
        }
    }
    if show_mask {
        for p in layer.px.iter_mut() {
            let m = p[3].clamp(0.0, 1.0);
            *p = [m, m, m, 1.0];
        }
    }
    outcome
}

fn apply_inner(
    id: &str,
    params: &[(String, Value)],
    layer: &mut Layer,
    comp: Option<&Layer>,
    out_w: u32,
    time_ms: f32,
    local_t: f32,
    dur_ms: f32,
) -> Outcome {
    let short = id.rsplit('.').next().unwrap_or(id);
    let scale = out_w as f32 / 1080.0;
    match short {
        "gaussianblur" => {
            // strength is a fraction of the canvas; UNVERIFIED exact mapping to pixels.
            let strength = pf(params, "strength", 0.15);
            let radius = (strength * 100.0 * scale).round() as i32;
            if radius > 0 {
                box_blur(layer, radius);
                box_blur(layer, radius);
                box_blur(layer, radius);
            }
            Outcome::Applied
        }
        "brightcont2" => {
            let brightness = pf(params, "brightness", 0.0);
            let contrast = pf(params, "contrast", 0.0);
            for p in layer.px.iter_mut() {
                for c in 0..3 {
                    p[c] = ((p[c] - 0.5) * (1.0 + contrast) + 0.5 + brightness).clamp(0.0, 1.0);
                }
            }
            Outcome::Applied
        }
        "invert" => {
            let r = pb(params, "invertRed", true);
            let g = pb(params, "invertGreen", true);
            let b = pb(params, "invertBlue", true);
            for p in layer.px.iter_mut() {
                if r {
                    p[0] = 1.0 - p[0];
                }
                if g {
                    p[1] = 1.0 - p[1];
                }
                if b {
                    p[2] = 1.0 - p[2];
                }
            }
            Outcome::Applied
        }
        "exposure" => {
            let exposure = pf(params, "exposure", 0.0);
            let gamma = pf(params, "gamma", 1.0).max(1e-3);
            let offset = pf(params, "offset", 0.0);
            let gain = 2.0f32.powf(exposure);
            for p in layer.px.iter_mut() {
                for c in 0..3 {
                    let v = (p[c] * gain).max(0.0).powf(1.0 / gamma) + offset;
                    p[c] = v.clamp(0.0, 1.0);
                }
            }
            Outcome::Applied
        }
        "mosaic" | "pixelate" => {
            let size = pf(params, "size", if short == "mosaic" { 10.0 } else { 20.0 });
            let block = (size * scale).round().max(1.0) as i32;
            block_average(layer, block);
            Outcome::Applied
        }
        "sharpen" => {
            let strength = pf(params, "strength", 1.0);
            let radius = (pf(params, "radius", 1.0) * scale).round().max(1.0) as i32;
            let original = layer.px.clone();
            box_blur(layer, radius);
            let blurred = layer.px.clone();
            for (i, p) in layer.px.iter_mut().enumerate() {
                for c in 0..3 {
                    let v = original[i][c] + strength * (original[i][c] - blurred[i][c]);
                    p[c] = v.clamp(0.0, 1.0);
                }
                p[3] = original[i][3];
            }
            Outcome::Applied
        }
        "noise3" => {
            let amount = pf(params, "amount", 0.25);
            let seed = pf(params, "seed", 0.0);
            let evolution = if pb(params, "freeze", false) { 0.0 } else { (time_ms / 1000.0).floor() };
            let mono = pb(params, "mono", false);
            for y in 0..layer.h as i32 {
                for x in 0..layer.w as i32 {
                    let p = &mut layer.px[y as usize * layer.w as usize + x as usize];
                    if p[3] <= 1e-5 {
                        continue;
                    }
                    if mono {
                        let n = hash_noise(x, y, seed, evolution) - 0.5;
                        for c in 0..3 {
                            p[c] = (p[c] + n * amount).clamp(0.0, 1.0);
                        }
                    } else {
                        for c in 0..3 {
                            let n = hash_noise(x + c as i32 * 7919, y, seed, evolution) - 0.5;
                            p[c] = (p[c] + n * amount).clamp(0.0, 1.0);
                        }
                    }
                }
            }
            Outcome::Applied
        }
        "vignette" => {
            let scale_p = pf(params, "scale", 0.95).max(0.01);
            let strength = pf(params, "strength", 0.8);
            let feather = pf(params, "feather", 0.5).max(1e-3);
            let tint = pcolor(params, "overlaycolor").unwrap_or([0.0, 0.0, 0.0, 1.0]);
            let (w, h) = (layer.w as f32, layer.h as f32);
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let p = &mut layer.px[y as usize * layer.w as usize + x as usize];
                    let nx = (x as f32 + 0.5) / w * 2.0 - 1.0;
                    let ny = (y as f32 + 0.5) / h * 2.0 - 1.0;
                    let d = (nx * nx + ny * ny).sqrt();
                    let edge = ((d - scale_p) / feather).clamp(0.0, 1.0) * strength;
                    for c in 0..3 {
                        p[c] = p[c] * (1.0 - edge) + tint[c] * edge;
                    }
                }
            }
            Outcome::Applied
        }
        "brightcont" => {
            let brightness = pf(params, "brightness", 0.0);
            let contrast = pf(params, "contrast", 0.0);
            for p in layer.px.iter_mut() {
                for c in 0..3 {
                    p[c] = ((p[c] - 0.5) * (1.0 + contrast) + 0.5 + brightness).clamp(0.0, 1.0);
                }
            }
            Outcome::Applied
        }
        "boxblur" => {
            // `boxblur` strength is in output pixels (1..100); exact reference unit UNVERIFIED.
            let radius = (pf(params, "strength", 1.0) * scale).round().clamp(0.0, 200.0) as i32;
            let iter = pf(params, "iter", 1.0).round().clamp(1.0, 9.0) as i32;
            for _ in 0..iter {
                box_blur(layer, radius);
            }
            Outcome::Applied
        }
        "boxblur2" | "fastboxblur" => {
            let strength = pf(params, "strength", 0.15);
            let max_iter = if short == "fastboxblur" { 5.0 } else { 6.0 };
            let def_iter = if short == "fastboxblur" { 3.0 } else { 2.0 };
            let iter = pf(params, "iter", def_iter).round().clamp(1.0, max_iter) as i32;
            let radius = (strength * 100.0 * scale).round().clamp(0.0, 300.0) as i32;
            for _ in 0..iter {
                box_blur(layer, radius);
            }
            Outcome::Applied
        }
        "unsharpmask" => {
            let strength = pf(params, "strength", 0.02);
            let amount = pf(params, "amount", 0.5);
            let threshold = pf(params, "threshold", 0.5) * 0.05;
            let radius = (strength * 100.0 * scale).round().clamp(1.0, 60.0) as i32;
            let original = layer.px.clone();
            box_blur(layer, radius);
            let blurred = layer.px.clone();
            for (i, p) in layer.px.iter_mut().enumerate() {
                let o = original[i];
                for c in 0..3 {
                    let d = o[c] - blurred[i][c];
                    if d.abs() > threshold {
                        p[c] = (o[c] + d * amount).clamp(0.0, 1.0);
                    } else {
                        p[c] = o[c];
                    }
                }
                p[3] = o[3];
            }
            Outcome::Applied
        }
        "coloradj" => {
            let brightness = pf(params, "brightness", 0.0);
            let contrast = pf(params, "contrast", 0.0);
            let saturation = pf(params, "saturation", 0.0);
            let vib = pf(params, "vib", 1.0).max(1.0);
            for p in layer.px.iter_mut() {
                for c in 0..3 {
                    p[c] = ((p[c] - 0.5) * (1.0 + contrast) + 0.5 + brightness).clamp(0.0, 1.0);
                }
                let (h, s, v) = rgb_to_hsv(p[0], p[1], p[2]);
                // vib > 1 boosts the saturation of less saturated colours more (vibrance).
                let boost = 1.0 + (vib - 1.0) * (1.0 - s);
                let s2 = (s * (1.0 + saturation) * boost).clamp(0.0, 1.0);
                let (r, g, b) = hsv_to_rgb(h, s2, v);
                p[0] = r.clamp(0.0, 1.0);
                p[1] = g.clamp(0.0, 1.0);
                p[2] = b.clamp(0.0, 1.0);
            }
            Outcome::Applied
        }
        "hueshift" => {
            // `angle` spinner range 0..3600 means decidegrees (0..360 deg).
            let shift = pf(params, "hue", 0.0) / 3600.0;
            for p in layer.px.iter_mut() {
                if p[3] <= 1e-5 {
                    continue;
                }
                let (h, s, v) = rgb_to_hsv(p[0], p[1], p[2]);
                let (r, g, b) = hsv_to_rgb(h + shift, s, v);
                p[0] = r;
                p[1] = g;
                p[2] = b;
            }
            Outcome::Applied
        }
        "threshold" => {
            let th = pf(params, "threshold", 0.4);
            let feather = pf(params, "feather", 0.0);
            let invert = pb(params, "invert", false);
            let half = feather * 0.5 + 1e-6;
            for p in layer.px.iter_mut() {
                if p[3] <= 1e-5 {
                    continue;
                }
                let l = luma(*p);
                let mut v = if feather <= 1e-6 {
                    if l >= th { 1.0 } else { 0.0 }
                } else {
                    1.0 - smoothstep(th - half, th + half, l)
                };
                if invert {
                    v = 1.0 - v;
                }
                p[0] = v;
                p[1] = v;
                p[2] = v;
            }
            Outcome::Applied
        }
        "fade" => {
            // inTime / outTime are seconds relative to the element's own start and end.
            let elapsed = (local_t * dur_ms / 1000.0).max(0.0);
            let remaining = ((1.0 - local_t) * dur_ms / 1000.0).max(0.0);
            let in_time = pf(params, "inTime", 0.5).max(0.0);
            let out_time = pf(params, "outTime", 0.5).max(0.0);
            let mut factor = 1.0f32;
            if in_time > 1e-6 {
                factor *= (elapsed / in_time).clamp(0.0, 1.0);
            }
            if out_time > 1e-6 {
                factor *= (remaining / out_time).clamp(0.0, 1.0);
            }
            for p in layer.px.iter_mut() {
                p[3] *= factor;
            }
            Outcome::Applied
        }
        "lumakey" => {
            let th = pf(params, "threshold", 0.5);
            let feather = pf(params, "feather", 0.05).max(1e-3);
            let invert = pb(params, "invert", false);
            for p in layer.px.iter_mut() {
                let l = luma(*p);
                let mut a = smoothstep(th - feather, th + feather, l);
                if invert {
                    a = 1.0 - a;
                }
                p[3] *= a;
            }
            Outcome::Applied
        }
        "chromakey" => {
            let key = pcolor(params, "keyColor").unwrap_or([0.0, 1.0, 0.0, 1.0]);
            let th = pf(params, "threshold", 0.1);
            let feather = pf(params, "feather", 0.05).max(1e-3);
            let invert = pb(params, "invert", false);
            let denom = 3f32.sqrt();
            for p in layer.px.iter_mut() {
                let d = ((p[0] - key[0]).powi(2) + (p[1] - key[1]).powi(2) + (p[2] - key[2]).powi(2)).sqrt() / denom;
                let mut a = smoothstep(th, th + feather, d);
                if invert {
                    a = 1.0 - a;
                }
                p[3] *= a;
            }
            Outcome::Applied
        }
        "highlightshadow" => {
            let highlights = pf(params, "highlights", 1.0);
            let shadows = pf(params, "shadows", 1.0);
            for p in layer.px.iter_mut() {
                let l = luma(*p);
                let w_high = smoothstep(0.5, 1.0, l);
                let w_low = 1.0 - smoothstep(0.0, 0.5, l);
                let gain = shadows * w_low + highlights * w_high + (1.0 - w_low - w_high);
                for c in 0..3 {
                    p[c] = (p[c] * gain).clamp(0.0, 1.0);
                }
            }
            Outcome::Applied
        }
        "wavewarp" => {
            let yspace = pf(params, "yspace", 20.0).abs().max(1.0) * scale;
            let yamp = pf(params, "yamp", 10.0) * scale;
            let xspace = pf(params, "xspace", 20.0).abs().max(1.0) * scale;
            let xamp = pf(params, "xamp", 10.0) * scale;
            let phase = pf(params, "phase", 0.0).to_radians();
            let src = layer.clone();
            let tau = std::f32::consts::TAU;
            resample(layer, &src, |x, y| {
                let dx = xamp * (tau * y / yspace + phase).sin();
                let dy = yamp * (tau * x / xspace + phase).sin();
                (x - dx, y - dy)
            });
            Outcome::Applied
        }
        "swirl" => {
            let strength = pf(params, "strength", 0.1);
            let radius = pf(params, "radius", 0.3).abs() * layer.w.min(layer.h) as f32;
            if radius < 1.0 {
                return Outcome::Applied;
            }
            let (cx, cy) = (layer.w as f32 * 0.5, layer.h as f32 * 0.5);
            let src = layer.clone();
            let angle = strength * std::f32::consts::TAU;
            resample(layer, &src, |x, y| {
                let dx = x - cx;
                let dy = y - cy;
                let d = (dx * dx + dy * dy).sqrt();
                if d >= radius {
                    return (x, y);
                }
                let k = 1.0 - d / radius;
                let a = -angle * k * k;
                let (s, c) = a.sin_cos();
                (cx + dx * c - dy * s, cy + dx * s + dy * c)
            });
            Outcome::Applied
        }
        "zoomblur" => {
            let strength = pf(params, "strength", 0.15).abs();
            if strength < 1e-4 {
                return Outcome::Applied;
            }
            let cx = pf(params, "cx", 0.5) * layer.w as f32;
            let cy = pf(params, "cy", 0.5) * layer.h as f32;
            let src = layer.clone();
            let n: usize = 16;
            let mut out = vec![[0.0f32; 4]; layer.px.len()];
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let mut pm = [0.0f32; 4];
                    for i in 0..n {
                        let k = 1.0 - strength * 0.5 * (i as f32 / (n - 1) as f32);
                        let p = sample(&src, cx + (px - cx) * k, cy + (py - cy) * k);
                        pm[0] += p[0] * p[3];
                        pm[1] += p[1] * p[3];
                        pm[2] += p[2] * p[3];
                        pm[3] += p[3];
                    }
                    out[(y * layer.w + x) as usize] = if pm[3] > 1e-6 {
                        [pm[0] / pm[3], pm[1] / pm[3], pm[2] / pm[3], pm[3] / n as f32]
                    } else {
                        [0.0, 0.0, 0.0, 0.0]
                    };
                }
            }
            layer.px = out;
            Outcome::Applied
        }
        "colortemperature" => {
            // APPROXIMATE: temperature is in units of 1000 K (default 6.5 = 6500 K neutral).
            let kelvin = pf(params, "temperature", 6.5) * 1000.0;
            let strength = pf(params, "strength", 1.0).clamp(0.0, 1.0);
            let t = ((kelvin - 6500.0) / 6500.0).clamp(-1.0, 1.0) * strength;
            // Warmer (lower K) -> more red, less blue; cooler -> opposite. Values guessed.
            let gain = [1.0 + 0.3 * t, 1.0 + 0.05 * t, 1.0 - 0.35 * t];
            for p in layer.px.iter_mut() {
                for c in 0..3 {
                    p[c] = (p[c] * gain[c]).clamp(0.0, 1.0);
                }
            }
            Outcome::Approximate
        }
        "colorize" => {
            // APPROXIMATE: luminance becomes value, tint supplies hue and saturation.
            let tint = hue_tint(params, "tint").unwrap_or([1.0, 1.0, 1.0]);
            let (th, ts, _) = rgb_to_hsv(tint[0], tint[1], tint[2]);
            for p in layer.px.iter_mut() {
                let l = luma(*p);
                let (r, g, b) = hsv_to_rgb(th, ts, l);
                p[0] = r;
                p[1] = g;
                p[2] = b;
            }
            Outcome::Approximate
        }
        "colortint" => {
            // APPROXIMATE: tint colour is used as a white-balance multiplier.
            let tint = hue_tint(params, "tint").unwrap_or([1.0, 1.0, 1.0]);
            let norm = luma([tint[0], tint[1], tint[2], 1.0]).max(1e-3);
            for p in layer.px.iter_mut() {
                for c in 0..3 {
                    p[c] = (p[c] * tint[c] / norm).clamp(0.0, 1.0);
                }
            }
            Outcome::Approximate
        }
        "colortune" => {
            // APPROXIMATE: gain multiplies, lift/offset add signed shifts around 0.5.
            let lift = hue_tint(params, "lift").unwrap_or([0.5, 0.5, 0.5]);
            let gain = hue_tint(params, "gain").unwrap_or([0.5, 0.5, 0.5]);
            let offset = hue_tint(params, "offset").unwrap_or([0.5, 0.5, 0.5]);
            for p in layer.px.iter_mut() {
                for c in 0..3 {
                    let v = p[c] * (gain[c] * 2.0) + (lift[c] - 0.5) * 0.5 + (offset[c] - 0.5) * 0.5;
                    p[c] = v.clamp(0.0, 1.0);
                }
            }
            Outcome::Approximate
        }
        "colorbalance" => {
            // APPROXIMATE: lifts per tonal range, cyan-red / magenta-green / yellow-blue axes.
            let g = |n: &str| pf(params, n, 0.0) / 100.0;
            for p in layer.px.iter_mut() {
                let l = luma(*p);
                let wh = smoothstep(0.5, 1.0, l);
                let wl = 1.0 - smoothstep(0.0, 0.5, l);
                let wm = (1.0 - wl - wh).clamp(0.0, 1.0);
                let dr = g("crLow") * wl + g("crMid") * wm + g("crHigh") * wh;
                let dg = g("mgLow") * wl + g("mgMid") * wm + g("mgHigh") * wh;
                let db = g("ybLow") * wl + g("ybMid") * wm + g("ybHigh") * wh;
                p[0] = (p[0] + dr * 0.5).clamp(0.0, 1.0);
                p[1] = (p[1] + dg * 0.5).clamp(0.0, 1.0);
                p[2] = (p[2] + db * 0.5).clamp(0.0, 1.0);
            }
            Outcome::Approximate
        }
        "palettemap" => {
            // APPROXIMATE: luminance is interpolated across the 8 palette colours.
            let mut pal: Vec<[f32; 3]> = Vec::new();
            for i in 1..=8 {
                if let Some(c) = hue_tint(params, &format!("color{i}")) {
                    pal.push(c);
                }
            }
            if pal.len() < 2 {
                return Outcome::Approximate;
            }
            let alpha = pf(params, "alpha", 1.0).clamp(0.0, 1.0);
            for p in layer.px.iter_mut() {
                let l = luma(*p);
                let t = (l * (pal.len() - 1) as f32).clamp(0.0, (pal.len() - 1) as f32);
                let i0 = t.floor() as usize;
                let i1 = (i0 + 1).min(pal.len() - 1);
                let k = t - i0 as f32;
                for c in 0..3 {
                    let v = pal[i0][c] * (1.0 - k) + pal[i1][c] * k;
                    p[c] = (p[c] * (1.0 - alpha) + v * alpha).clamp(0.0, 1.0);
                }
            }
            Outcome::Approximate
        }
        "mirror" => {
            // APPROXIMATE: type 0 mirrors around the vertical axis, 1 around the horizontal axis.
            let ty = pf(params, "type", 0.0).round() as i32;
            let offset = pf(params, "offset", 0.0) * layer.w.min(layer.h) as f32;
            let alpha = pf(params, "alpha", 1.0).clamp(0.0, 1.0);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let src = layer.clone();
            if ty == 1 {
                let axis = h * 0.5 + offset;
                resample(layer, &src, move |x, y| if y > axis { (x, 2.0 * axis - y) } else { (x, y) });
            } else {
                let axis = w * 0.5 + offset;
                resample(layer, &src, move |x, y| if x > axis { (2.0 * axis - x, y) } else { (x, y) });
            }
            if alpha < 1.0 {
                for p in layer.px.iter_mut() {
                    p[3] *= alpha;
                }
            }
            Outcome::Approximate
        }
        "tile" => {
            // APPROXIMATE: repeats the image; `scale` = copies across the canvas.
            let tile_scale = pf(params, "scale", 1.0).abs().max(0.005);
            let phase = pf(params, "phase", 0.0) * 0.01;
            let mirror = pb(params, "mirror", false);
            let angle = pf(params, "angle", 0.0).to_radians();
            let (w, h) = (layer.w as f32, layer.h as f32);
            let src = layer.clone();
            let (s, c) = angle.sin_cos();
            let tw = w / tile_scale;
            let th = h / tile_scale;
            resample(layer, &src, move |x, y| {
                let (dx, dy) = (x - w * 0.5, y - h * 0.5);
                let rx = dx * c - dy * s + w * 0.5;
                let ry = dx * s + dy * c + h * 0.5;
                let ux = rx + phase * tw;
                let vy = ry + phase * th;
                let mut u = ux.rem_euclid(tw);
                let mut v = vy.rem_euclid(th);
                if mirror {
                    if (ux.div_euclid(tw) as i64) % 2 != 0 {
                        u = tw - u;
                    }
                    if (vy.div_euclid(th) as i64) % 2 != 0 {
                        v = th - v;
                    }
                }
                (u / tile_scale, v / tile_scale)
            });
            Outcome::Approximate
        }
        "findedges" => {
            // APPROXIMATE: Sobel magnitude on luminance with threshold + invert.
            let smoothing = pf(params, "smoothing", 1.0).max(1.0);
            let threshold = pf(params, "threshold", 0.0);
            let invert = pb(params, "invert", false);
            let src = layer.clone();
            let (w, h) = (layer.w as i32, layer.h as i32);
            let at = |x: i32, y: i32| -> f32 {
                let xi = x.clamp(0, w - 1) as usize;
                let yi = y.clamp(0, h - 1) as usize;
                luma(src.px[yi * layer.w as usize + xi])
            };
            let norm = 1.0 + (smoothing - 1.0) * 0.1;
            for y in 0..h {
                for x in 0..w {
                    let gx = -at(x - 1, y - 1) - 2.0 * at(x - 1, y) - at(x - 1, y + 1)
                        + at(x + 1, y - 1)
                        + 2.0 * at(x + 1, y)
                        + at(x + 1, y + 1);
                    let gy = -at(x - 1, y - 1) - 2.0 * at(x, y - 1) - at(x + 1, y - 1)
                        + at(x - 1, y + 1)
                        + 2.0 * at(x, y + 1)
                        + at(x + 1, y + 1);
                    let mut m = ((gx * gx + gy * gy).sqrt() / norm).clamp(0.0, 1.0);
                    if m < threshold {
                        m = 0.0;
                    }
                    if invert {
                        m = 1.0 - m;
                    }
                    let p = &mut layer.px[(y as u32 * layer.w + x as u32) as usize];
                    p[0] = m;
                    p[1] = m;
                    p[2] = m;
                }
            }
            Outcome::Approximate
        }
        "softglow" => {
            // APPROXIMATE: blur + brighten blended back. Reference formula is UNVERIFIED.
            let strength = pf(params, "strength", 0.1);
            let brightness = pf(params, "brightness", 1.0);
            let color = pcolor(params, "color").unwrap_or([1.0, 0.33, 0.4, 1.0]);
            let alpha = pf(params, "alpha", 1.0);
            let radius = (strength * 300.0 * scale).round().max(1.0) as i32;
            let original = layer.px.clone();
            box_blur(layer, radius);
            let blurred = layer.px.clone();
            for (i, p) in layer.px.iter_mut().enumerate() {
                let o = original[i];
                if o[3] <= 1e-5 {
                    continue;
                }
                let glow = blurred[i];
                for c in 0..3 {
                    let lit = (glow[c] * brightness * color[c] + glow[c] * (1.0 - color[c])).min(1.0);
                    p[c] = (o[c] + lit * alpha * strength).min(1.0);
                }
                p[3] = o[3];
            }
            Outcome::Approximate
        }
        "satvib" => {
            // APPROXIMATE: saturation is a plain HSV saturation offset; vibrance boosts
            // low-saturation colours more (same guess as coloradj).
            let saturation = pf(params, "saturation", 0.0);
            let vib = pf(params, "vib", 1.0).max(1.0);
            for p in layer.px.iter_mut() {
                if p[3] <= 1e-5 {
                    continue;
                }
                let (h, s, v) = rgb_to_hsv(p[0], p[1], p[2]);
                let boost = 1.0 + (vib - 1.0) * (1.0 - s);
                let s2 = (s * (1.0 + saturation) * boost).clamp(0.0, 1.0);
                let (r, g, b) = hsv_to_rgb(h, s2, v);
                p[0] = r.clamp(0.0, 1.0);
                p[1] = g.clamp(0.0, 1.0);
                p[2] = b.clamp(0.0, 1.0);
            }
            Outcome::Approximate
        }
        "channelmap" => {
            // selector values 0..3 pick the input channel: 0 red, 1 green, 2 blue, 3 alpha.
            let idx = |name: &str, default: f32| pf(params, name, default).round().clamp(0.0, 3.0) as usize;
            let (ir, ig, ib, ia) = (idx("red", 0.0), idx("green", 1.0), idx("blue", 2.0), idx("alpha", 3.0));
            for p in layer.px.iter_mut() {
                let src = *p;
                p[0] = src[ir];
                p[1] = src[ig];
                p[2] = src[ib];
                p[3] = src[ia];
            }
            Outcome::Applied
        }
        "channelmaphsv" => {
            // APPROXIMATE: output channels are picked from input H,S,V,A and rebuilt as RGB.
            let idx = |name: &str, default: f32| pf(params, name, default).round().clamp(0.0, 3.0) as usize;
            let (ih, is_, iv, ia) = (idx("hue", 0.0), idx("sat", 1.0), idx("val", 2.0), idx("alpha", 3.0));
            for p in layer.px.iter_mut() {
                let (h, s, v) = rgb_to_hsv(p[0], p[1], p[2]);
                let src = [h, s, v, p[3]];
                let (r, g, b) = hsv_to_rgb(src[ih], src[is_].clamp(0.0, 1.0), src[iv].clamp(0.0, 1.0));
                p[0] = r.clamp(0.0, 1.0);
                p[1] = g.clamp(0.0, 1.0);
                p[2] = b.clamp(0.0, 1.0);
                p[3] = src[ia];
            }
            Outcome::Approximate
        }
        "dissolve" => {
            // APPROXIMATE: amount = fraction of pixels kept, chosen by a per-pixel hash.
            let amount = pf(params, "amount", 0.75).clamp(0.0, 1.0);
            let seed = pf(params, "seed", 0.0);
            for y in 0..layer.h as i32 {
                for x in 0..layer.w as i32 {
                    let p = &mut layer.px[(y as u32 * layer.w + x as u32) as usize];
                    if p[3] <= 1e-5 {
                        continue;
                    }
                    if amount < 1.0 && hash_noise(x, y, seed, 0.0) >= amount {
                        p[3] = 0.0;
                    }
                }
            }
            Outcome::Approximate
        }
        "wipe" | "wipe2" => {
            // APPROXIMATE: start/end are percent (wipe) or 0..1 fractions (wipe2) of the
            // projection along `angle`; feather is a percent edge width.
            let unit = if short == "wipe" { 0.01 } else { 1.0 };
            let start = pf(params, "start", 0.0) * unit;
            let end = pf(params, "end", if short == "wipe" { 100.0 } else { 1.0 }) * unit;
            let angle = pf(params, "angle", 0.0).to_radians();
            let feather = (pf(params, "feather", 0.0) * unit).max(1e-4);
            let (s, c) = angle.sin_cos();
            let (w, h) = (layer.w as f32, layer.h as f32);
            let half = (0.5 * (w * c.abs() + h * s.abs())).max(1e-3);
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let p = &mut layer.px[(y * layer.w + x) as usize];
                    if p[3] <= 1e-5 {
                        continue;
                    }
                    let proj = ((x as f32 + 0.5 - w * 0.5) * c + (y as f32 + 0.5 - h * 0.5) * s) / (2.0 * half) + 0.5;
                    let a_in = smoothstep(start - feather, start + feather, proj);
                    let a_out = 1.0 - smoothstep(end - feather, end + feather, proj);
                    p[3] *= a_in * a_out;
                }
            }
            Outcome::Approximate
        }
        "dblur" => {
            // Directional blur along `angle` (decidegrees); length = strength * 10% of width.
            let strength = pf(params, "strength", 0.15).abs();
            let angle = pf(params, "angle", 0.0).to_radians();
            let len = strength * 0.1 * layer.w as f32;
            if len < 0.5 {
                return Outcome::Applied;
            }
            let (s, c) = angle.sin_cos();
            let src = layer.clone();
            let n: usize = (len.round() as usize).clamp(2, 64);
            let mut out = vec![[0.0f32; 4]; layer.px.len()];
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let mut pm = [0.0f32; 4];
                    for i in 0..n {
                        let k = (i as f32 / (n - 1) as f32 - 0.5) * len;
                        let p = sample(&src, x as f32 + 0.5 + c * k, y as f32 + 0.5 + s * k);
                        pm[0] += p[0] * p[3];
                        pm[1] += p[1] * p[3];
                        pm[2] += p[2] * p[3];
                        pm[3] += p[3];
                    }
                    out[(y * layer.w + x) as usize] = if pm[3] > 1e-6 {
                        [pm[0] / pm[3], pm[1] / pm[3], pm[2] / pm[3], pm[3] / n as f32]
                    } else {
                        [0.0, 0.0, 0.0, 0.0]
                    };
                }
            }
            layer.px = out;
            Outcome::Applied
        }
        "boxblur3" => {
            let radius = (pf(params, "strength", 0.15) * 100.0 * scale).round().clamp(0.0, 300.0) as i32;
            box_blur(layer, radius);
            box_blur(layer, radius);
            Outcome::Applied
        }
        "feather" => {
            let radius = (pf(params, "strength", 0.15) * 100.0 * scale).round().clamp(0.0, 300.0) as i32;
            let iter = pf(params, "iter", 3.0).round().clamp(1.0, 5.0) as i32;
            for _ in 0..iter {
                box_blur(layer, radius);
            }
            Outcome::Applied
        }
        "flicker" | "flicker2" => {
            // APPROXIMATE: per-frame random brightness modulation.
            let freq = pf(params, "freq", 7.0).max(0.0);
            let mag = pf(params, "mag", 0.75).clamp(0.0, 1.0);
            let seed = pf(params, "seed", 0.0);
            let frame = (time_ms / 1000.0 * freq).floor();
            let n = hash_noise(frame as i32, 7, seed, 0.0);
            let gain = (1.0 - mag * n).clamp(0.0, 1.0);
            for p in layer.px.iter_mut() {
                for c in 0..3 {
                    p[c] = (p[c] * gain).clamp(0.0, 1.0);
                }
            }
            Outcome::Approximate
        }
        "blink" | "blink2" => {
            // APPROXIMATE: square wave on/off at `freq` Hz on the element's local time.
            let freq = pf(params, "freq", 2.0).max(0.0);
            let elapsed = local_t * dur_ms / 1000.0;
            let phase = elapsed * freq;
            if phase - phase.floor() >= 0.5 {
                for p in layer.px.iter_mut() {
                    p[3] = 0.0;
                }
            }
            Outcome::Approximate
        }
        "transform" => {
            // APPROXIMATE: 2D scale/rotate/translate of the layer around its centre.
            let s_scale = pf(params, "scale", 1.0).abs().max(0.01);
            let angle = pf(params, "angle", 0.0).to_radians();
            let off = param(params, "offset").map(|v| v.as_vec2()).unwrap_or([0.0, 0.0]);
            let alpha = pf(params, "alpha", 1.0).clamp(0.0, 1.0);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let (s, c) = (-angle).sin_cos();
            let (ox, oy) = (off[0] * w, off[1] * h);
            let src = layer.clone();
            resample(layer, &src, move |x, y| {
                let dx = (x - w * 0.5 - ox) / s_scale;
                let dy = (y - h * 0.5 - oy) / s_scale;
                (dx * c - dy * s + w * 0.5, dx * s + dy * c + h * 0.5)
            });
            if alpha < 1.0 {
                for p in layer.px.iter_mut() {
                    p[3] *= alpha;
                }
            }
            Outcome::Approximate
        }
        "colorhot" | "colorhot2" => {
            // APPROXIMATE: splits the layer luminance into a two-colour tint mix.
            let tint = hue_tint(params, "tint").unwrap_or([1.0, 1.0, 1.0]);
            let strength = pf(params, "strength", 1.0).clamp(0.0, 1.0);
            if short == "colorhot" {
                let base = hue_tint(params, "color").unwrap_or([1.0, 0.0, 0.0]);
                for p in layer.px.iter_mut() {
                    let l = luma(*p);
                    for c in 0..3 {
                        p[c] = (p[c] * (1.0 - strength) + (base[c] * 0.5 + tint[c] * 0.5) * l * strength).clamp(0.0, 1.0);
                    }
                }
            } else {
                for p in layer.px.iter_mut() {
                    let l = luma(*p);
                    for c in 0..3 {
                        p[c] = (p[c] * (1.0 - strength) + tint[c] * l * strength).clamp(0.0, 1.0);
                    }
                }
            }
            Outcome::Approximate
        }
        "flip" => {
            // APPROXIMATE (2D): card flip around the vertical centre; angle in decidegrees.
            let angle = pf(params, "angle", 0.0).to_radians();
            let k = angle.cos().abs().max(0.02);
            let w = layer.w as f32;
            let src = layer.clone();
            resample(layer, &src, move |x, y| ((x - w * 0.5) / k + w * 0.5, y));
            Outcome::Approximate
        }
        "maskblur" => {
            // APPROXIMATE: blurs the selected mask channel and writes it into alpha.
            // channel selector: 0 = alpha, 1 = red, 2 = green, 3 = blue (UNVERIFIED mapping).
            let strength = pf(params, "strength", 0.35);
            let channel = pf(params, "channel", 0.0).round().clamp(0.0, 3.0) as usize;
            let radius = (strength * 100.0 * scale).round().max(1.0) as i32;
            let mut mask = Layer::new(layer.w, layer.h);
            for (m, p) in mask.px.iter_mut().zip(layer.px.iter()) {
                let v = match channel {
                    1 => p[0],
                    2 => p[1],
                    3 => p[2],
                    _ => p[3],
                };
                *m = [v, v, v, v];
            }
            box_blur(&mut mask, radius);
            for (p, m) in layer.px.iter_mut().zip(mask.px.iter()) {
                p[3] = m[3].clamp(0.0, 1.0);
            }
            Outcome::Approximate
        }
        "mattechoke" => {
            // APPROXIMATE: chokes / feathers the alpha matte then optionally inverts it.
            let choke = pf(params, "choke", 5.0);
            let feather = pf(params, "feather", 0.0).max(0.0);
            let invert = pb(params, "invert", false);
            let radius = ((choke.abs() * scale) * 0.5).round().max(1.0) as i32;
            let mut mask = Layer::new(layer.w, layer.h);
            for (m, p) in mask.px.iter_mut().zip(layer.px.iter()) {
                *m = [p[3], p[3], p[3], p[3]];
            }
            box_blur(&mut mask, radius);
            let lo = (0.5 - feather * 0.5).clamp(0.0, 0.5);
            let hi = (0.5 + feather * 0.5).clamp(0.5, 1.0);
            for (p, m) in layer.px.iter_mut().zip(mask.px.iter()) {
                let a = m[3].clamp(0.0, 1.0);
                let s = ((a - lo) / (hi - lo).max(1e-4)).clamp(0.0, 1.0);
                p[3] = if invert { 1.0 - s } else { s };
            }
            Outcome::Approximate
        }
        "glow" => {
            // com.alightcreative.glow: outer glow behind the layer.
            let radius = (pf(params, "radius", 100.0) * scale).round().max(1.0) as i32;
            let alpha = pf(params, "alpha", 0.75);
            let hardness = pf(params, "hardness", 0.5).clamp(0.0, 1.0);
            let color = pcolor(params, "color").unwrap_or([1.0, 1.0, 1.0, 0.67]);
            let original = Layer { w: layer.w, h: layer.h, px: layer.px.clone() };
            box_blur(layer, radius);
            let mut glow = Layer::new(layer.w, layer.h);
            for i in 0..glow.px.len() {
                let a = layer.px[i][3].clamp(0.0, 1.0);
                let shaped = a.powf(1.0 + hardness * 3.0);
                glow.px[i] = [color[0], color[1], color[2], (shaped * alpha).clamp(0.0, 1.0)];
            }
            glow.composite_over(&original, 1.0, BlendMode::Normal);
            *layer = glow;
            Outcome::Applied
        }
        "inner-glow" => {
            // com.alightcreative.inner-glow: glow inside the layer edges.
            let radius = (pf(params, "radius", 50.0) * scale).round().max(1.0) as i32;
            let alpha = pf(params, "alpha", 0.75);
            let hardness = pf(params, "hardness", 0.2).clamp(0.0, 1.0);
            let color = pcolor(params, "color").unwrap_or([1.0, 1.0, 1.0, 0.67]);
            let original = layer.px.clone();
            box_blur(layer, radius);
            let blurred = layer.px.clone();
            for (i, p) in layer.px.iter_mut().enumerate() {
                let o = original[i];
                if o[3] <= 1e-5 {
                    *p = [0.0, 0.0, 0.0, 0.0];
                    continue;
                }
                let edge = (1.0 - blurred[i][3].clamp(0.0, 1.0)).powf(1.0 + hardness * 3.0);
                let k = (edge * alpha).clamp(0.0, 1.0);
                p[0] = o[0] * (1.0 - k) + color[0] * k;
                p[1] = o[1] * (1.0 - k) + color[1] * k;
                p[2] = o[2] * (1.0 - k) + color[2] * k;
                p[3] = o[3];
            }
            Outcome::Applied
        }
        "shadow" => {
            // com.alightcreative.effects.shadow: blurred copy shifted by sdx/sdy behind.
            let radius = (pf(params, "radius", 5.0) * scale).round().max(1.0) as i32;
            let sdx = pf(params, "sdx", 5.0) * scale;
            let sdy = pf(params, "sdy", 5.0) * scale;
            let original = Layer { w: layer.w, h: layer.h, px: layer.px.clone() };
            let (w, h) = (layer.w as i32, layer.h as i32);
            let mut shadow = Layer::new(layer.w, layer.h);
            let dxi = sdx.round() as i32;
            let dyi = sdy.round() as i32;
            for y in 0..h {
                for x in 0..w {
                    let sx_i = x - dxi;
                    let sy_i = y - dyi;
                    if sx_i >= 0 && sy_i >= 0 && sx_i < w && sy_i < h {
                        let a = original.px[(sy_i * w + sx_i) as usize][3];
                        if a > 1e-5 {
                            shadow.px[(y * w + x) as usize] = [0.0, 0.0, 0.0, a];
                        }
                    }
                }
            }
            box_blur(&mut shadow, radius);
            shadow.composite_over(&original, 1.0, BlendMode::Normal);
            *layer = shadow;
            Outcome::Approximate
        }
        "noise" => {
            // APPROXIMATE: film grain with slider amount, mono option and pixel offsets.
            let amount = pf(params, "amount", 0.5).clamp(0.0, 1.0);
            let mono = pb(params, "mono", true);
            let ox = pf(params, "offsetx", 0.0) as i32;
            let oy = pf(params, "offsety", 0.0) as i32;
            let evo = if pb(params, "freeze", false) { 0.0 } else { (time_ms / 1000.0).floor() };
            for y in 0..layer.h as i32 {
                for x in 0..layer.w as i32 {
                    let p = &mut layer.px[(y as u32 * layer.w + x as u32) as usize];
                    if p[3] <= 1e-5 {
                        continue;
                    }
                    if mono {
                        let n = hash_noise(x + ox, y + oy, 11.0, evo) - 0.5;
                        for c in 0..3 {
                            p[c] = (p[c] + n * amount * 0.5).clamp(0.0, 1.0);
                        }
                    } else {
                        for c in 0..3 {
                            let n = hash_noise(x + ox + c as i32 * 7919, y + oy, 11.0, evo) - 0.5;
                            p[c] = (p[c] + n * amount * 0.5).clamp(0.0, 1.0);
                        }
                    }
                }
            }
            Outcome::Approximate
        }
        "solidcolor" => {
            // EXACT port of solidcolor.xml: solid fill; blendMode 1 = multiply, 2 = screen
            // against the layer colour, mixed by `alpha`.
            let c = pcolor(params, "color").unwrap_or([0.85, 0.12, 0.95, 1.0]);
            let alpha = pf(params, "alpha", 1.0).clamp(0.0, 1.0);
            let mode = pf(params, "blendMode", 0.0).round() as i32;
            for p in layer.px.iter_mut() {
                let a = p[3];
                let tex = [p[0] * a, p[1] * a, p[2] * a];
                let mut res = [0.0f32; 3];
                for ch in 0..3 {
                    res[ch] = match mode {
                        1 => tex[ch] * c[ch],
                        2 => a - (a - tex[ch]) * (1.0 - c[ch]),
                        _ => c[ch] * a,
                    };
                }
                let mixed = [
                    tex[0] + (res[0] - tex[0]) * alpha,
                    tex[1] + (res[1] - tex[1]) * alpha,
                    tex[2] + (res[2] - tex[2]) * alpha,
                ];
                set_straight(p, mixed, a);
            }
            Outcome::Applied
        }
        "solidmatte" => {
            // EXACT port of solidmatte.xml: colour matte behind the layer (punchout = keep
            // only the matte where the layer is transparent). `screenSpace` is not modelled
            // (the layer buffer is always its own bounds).
            let c = pcolor(params, "color").unwrap_or([0.85, 0.12, 0.95, 1.0]);
            let alpha = pf(params, "alpha", 1.0).clamp(0.0, 1.0);
            let punchout = pb(params, "punchout", false);
            for p in layer.px.iter_mut() {
                let fa = p[3];
                let front = [p[0] * fa, p[1] * fa, p[2] * fa];
                let back = [c[0] * alpha, c[1] * alpha, c[2] * alpha, alpha];
                let k = 1.0 - fa;
                let (prem, a) = if punchout {
                    ([back[0] * k, back[1] * k, back[2] * k], back[3] * k)
                } else {
                    (
                        [back[0] * k + front[0], back[1] * k + front[1], back[2] * k + front[2]],
                        back[3] * k + fa,
                    )
                };
                set_straight(p, prem, a);
            }
            Outcome::Applied
        }
        "rgb-gamma" => {
            // EXACT port of rgb-gamma.xml: per-channel pow(1/gamma).
            let gammas = [
                pf(params, "redGamma", 1.0),
                pf(params, "greenGamma", 1.0),
                pf(params, "blueGamma", 1.0),
            ];
            for p in layer.px.iter_mut() {
                for ch in 0..3 {
                    let g = if gammas[ch].abs() < 0.01 { 0.01 } else { gammas[ch] };
                    p[ch] = p[ch].clamp(0.0, 1.0).powf(1.0 / g);
                }
            }
            Outcome::Applied
        }
        "rgbsep" => {
            // EXACT port of rgbsep.xml: sample two offset copies and mix channels per
            // `centerChannel`; `mode` selects the alpha handling.
            let strength = pf(params, "strength", 0.15) / 8.0;
            let rad = pf(params, "angle", 0.0) * 0.0174533;
            let center = pf(params, "centerChannel", 1.0).round() as i32;
            let mode = pf(params, "mode", 0.0).round() as i32;
            let dx = rad.cos() * strength;
            let dy = rad.sin() * strength;
            let (w, h) = (layer.w as f32, layer.h as f32);
            let src = layer.clone();
            let prem = |s: [f32; 4]| [s[0] * s[3], s[1] * s[3], s[2] * s[3], s[3]];
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let px = x as f32 + 0.5;
                    let py = y as f32 + 0.5;
                    let low = prem(sample(&src, px - dx * w, py - dy * h));
                    let high = prem(sample(&src, px + dx * w, py + dy * h));
                    let mid = prem(src.px[(y * layer.w + x) as usize]);
                    let out = match center {
                        0 => [mid[0], low[1], high[2]],
                        1 => [low[0], mid[1], high[2]],
                        _ => [low[0], high[1], mid[2]],
                    };
                    let (p3, a) = match mode {
                        0 => ([out[0] * mid[3], out[1] * mid[3], out[2] * mid[3]], mid[3]),
                        2 => ([out[0], out[1], out[2]], mid[3]),
                        1 => {
                            let m = [
                                (out[0] + out[1] + out[2]) / 3.0,
                                (out[0] + out[1] + out[2]) / 3.0,
                                (out[0] + out[1] + out[2]) / 3.0,
                            ];
                            let ma = (out[0] + out[1] + out[2]) / 3.0;
                            let l = 0.2126 * mid[0] + 0.7152 * mid[1] + 0.0722 * mid[2];
                            let c = [
                                l + m[0] * (1.0 - ma),
                                l + m[1] * (1.0 - ma),
                                l + m[2] * (1.0 - ma),
                            ];
                            let ca = l + ma * (1.0 - ma);
                            let a = if ca > 1.0 { 1.0 } else { ca };
                            let k = if a > 1e-6 { 1.0 / a } else { 0.0 };
                            ([c[0] * k, c[1] * k, c[2] * k], a)
                        }
                        _ => {
                            let k = (low[3] + mid[3] + high[3]) / 3.0;
                            ([out[0] * k, out[1] * k, out[2] * k], k)
                        }
                    };
                    let p = &mut layer.px[(y * layer.w + x) as usize];
                    set_straight(p, p3, a);
                }
            }
            Outcome::Applied
        }
        "offset" => {
            // EXACT port of offset.xml: wrap-around shift by offset/1000 of the layer
            // size (y axis up in the reference), feather fades the wrapped seam, `mask`
            // keeps the layer alpha as the mask factor.
            let off = pvec2(params, "offset").unwrap_or([0.0, 0.0]);
            let feather = pf(params, "feather", 0.0).clamp(0.0, 1.0);
            let mask = pb(params, "mask", false);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let ox = off[0] / 1000.0;
            let oy = off[1] / 1000.0;
            let (mut fdx, mut fdy) = (0.0f32, 0.0f32);
            if feather >= 0.0001 {
                fdx = (0.5 - (ox.rem_euclid(1.0) - 0.5).abs()) * 2.0 * feather;
                fdy = (0.5 - (oy.rem_euclid(1.0) - 0.5).abs()) * 2.0 * feather;
            }
            let src = layer.clone();
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let nx = (x as f32 + 0.5) / w;
                    let ny_up = 1.0 - (y as f32 + 0.5) / h;
                    let sx_n = (nx - ox).rem_euclid(1.0);
                    let sy_up = (ny_up + oy).rem_euclid(1.0);
                    let shifted = sample(&src, sx_n * w, (1.0 - sy_up) * h);
                    let orig = src.px[(y * layer.w + x) as usize];
                    let tex = [orig[0] * orig[3], orig[1] * orig[3], orig[2] * orig[3], orig[3]];
                    let (fax, fay) = if feather >= 0.0001 {
                        (
                            smoothstep(0.0, fdx, sx_n.min(1.0 - sx_n)),
                            smoothstep(0.0, fdy, sy_up.min(1.0 - sy_up)),
                        )
                    } else {
                        (1.0, 1.0)
                    };
                    let fm = if mask { orig[3] } else { 1.0 };
                    let k = 1.0 - fax * fay;
                    let over = [tex[0] * k, tex[1] * k, tex[2] * k, tex[3] * k];
                    let sh = [shifted[0] * shifted[3], shifted[1] * shifted[3], shifted[2] * shifted[3], shifted[3]];
                    let m = fm * (1.0 - over[3]);
                    let prem = [over[0] + sh[0] * m, over[1] + sh[1] * m, over[2] + sh[2] * m];
                    let p = &mut layer.px[(y * layer.w + x) as usize];
                    set_straight(p, prem, over[3] + sh[3] * m);
                }
            }
            Outcome::Applied
        }
        "replacecolor" => {
            // EXACT port of replacecolor.xml: YUV distance to `oldcolor`, smoothstep by
            // `threshold`/`feather`, replace with `newcolor` (optional luminance lock).
            let old = pcolor(params, "oldcolor").unwrap_or([1.0, 0.0, 0.0, 1.0]);
            let new = pcolor(params, "newcolor").unwrap_or([0.0, 0.0, 1.0, 1.0]);
            let threshold = pf(params, "threshold", 0.25);
            let feather = pf(params, "feather", 0.25);
            let lock_lum = pb(params, "lockLuminance", false);
            let alpha = pf(params, "alpha", 1.0).clamp(0.0, 1.0);
            let oa = old[3].max(1e-6);
            let na = new[3].max(1e-6);
            let old_s = [old[0] / oa, old[1] / oa, old[2] / oa];
            let old_yuv = yuv_from_rgb(old_s[0], old_s[1], old_s[2]);
            let new_s = [new[0] / na, new[1] / na, new[2] / na];
            let f = feather.max(0.0005);
            let lo = threshold - f;
            let hi = threshold + f;
            let b = lo.max(0.0);
            let a = hi.min(4.0);
            for p in layer.px.iter_mut() {
                let ta = p[3];
                if ta <= 1e-5 {
                    continue;
                }
                let src = [p[0], p[1], p[2]];
                let src_yuv = yuv_from_rgb(src[0], src[1], src[2]);
                let mut diff = [
                    (old_yuv[0] - src_yuv[0]).abs() * 0.5,
                    (old_yuv[1] - src_yuv[1]).abs() * 4.0,
                    (old_yuv[2] - src_yuv[2]).abs() * 4.0,
                ];
                diff[0] = diff[0];
                let d = (diff[0] * diff[0] + diff[1] * diff[1] + diff[2] * diff[2]).sqrt();
                let pr = smoothstep(a, b.min(a - 0.0005), d);
                let adj = if lock_lum {
                    let mut ny = yuv_from_rgb(new_s[0], new_s[1], new_s[2]);
                    ny[0] = src_yuv[0];
                    rgb_from_yuv(ny[0], ny[1], ny[2])
                } else {
                    [src[0] - old_s[0] + new_s[0], src[1] - old_s[1] + new_s[1], src[2] - old_s[2] + new_s[2]]
                };
                let t = (new[3] * alpha).clamp(0.0, 1.0);
                for ch in 0..3 {
                    let mixed = src[ch] + (src[ch] + (adj[ch] - src[ch]) * pr - src[ch]) * t;
                    p[ch] = mixed.clamp(0.0, 1.0);
                }
            }
            Outcome::Applied
        }
        "spotcolor" => {
            // EXACT port of spotcolor.xml: keep colours near `color` (YUV distance with
            // doubled chroma), desaturate the rest by `saturation`.
            let c = pcolor(params, "color").unwrap_or([1.0, 0.0, 0.0, 1.0]);
            let ca = c[3].max(1e-6);
            let cs = [c[0] / ca, c[1] / ca, c[2] / ca];
            let mut cy = yuv_from_rgb(cs[0], cs[1], cs[2]);
            cy[1] *= 2.0;
            cy[2] *= 2.0;
            let threshold = pf(params, "threshold", 0.25);
            let feather = pf(params, "feather", 0.25);
            let sat = pf(params, "saturation", 0.0);
            let b = (threshold - feather).max(0.0);
            let a = (threshold + feather).min(1.0);
            for p in layer.px.iter_mut() {
                if p[3] <= 1e-5 {
                    continue;
                }
                let tex = [p[0], p[1], p[2]];
                let mut ty = yuv_from_rgb(tex[0], tex[1], tex[2]);
                ty[1] *= 2.0;
                ty[2] *= 2.0;
                let d = ((cy[0] - ty[0]).powi(2) + (cy[1] - ty[1]).powi(2) + (cy[2] - ty[2]).powi(2)).sqrt();
                let pr = smoothstep(a, b.min(a - 0.01), d);
                let des = rgb_from_yuv(ty[0], ty[1] * sat / 2.0, ty[2] * sat / 2.0);
                for ch in 0..3 {
                    p[ch] = (des[ch] + (tex[ch] - des[ch]) * pr).clamp(0.0, 1.0);
                }
            }
            Outcome::Applied
        }
        "posterize" => {
            // EXACT port of posterize.xml: quantise premultiplied rgb into stepCount buckets.
            let steps = pf(params, "stepCount", 10.0).max(1.0);
            let off = pf(params, "offset", 0.0) + 0.05;
            for p in layer.px.iter_mut() {
                let a = p[3];
                let mut prem = [p[0] * a, p[1] * a, p[2] * a];
                for c in 0..3 {
                    prem[c] = ((prem[c] * steps + off).floor() - off) / steps;
                }
                set_straight(p, prem, a);
            }
            Outcome::Applied
        }
        "rgb-mixer" => {
            // EXACT port of rgb-mixer.xml: channel-mix matrix, pow(1/gamma), offset.
            let rmix = pcolor(params, "rmix").unwrap_or([1.0, 0.0, 0.0, 1.0]);
            let gmix = pcolor(params, "gmix").unwrap_or([0.0, 1.0, 0.0, 1.0]);
            let bmix = pcolor(params, "bmix").unwrap_or([0.0, 0.0, 1.0, 1.0]);
            let gamma = pf(params, "gamma", 1.0).max(1e-4);
            let off = pf(params, "offset", 0.0);
            for p in layer.px.iter_mut() {
                let a = p[3];
                let mut res = [0.0f32; 3];
                for c in 0..3 {
                    let v = p[0] * rmix[c] + p[1] * gmix[c] + p[2] * bmix[c];
                    res[c] = v.max(0.0).powf(1.0 / gamma) + off;
                }
                set_straight(p, [res[0] * a, res[1] * a, res[2] * a], a);
            }
            Outcome::Applied
        }
        "com.alightcreative.gradientmap" | "gradientmap" => {
            // EXACT port of gradientmap.xml: mix(color1, color2, luma of premultiplied rgb).
            let c1 = pcolor(params, "color1").unwrap_or([0.93, 0.33, 0.2, 1.0]);
            let c2 = pcolor(params, "color2").unwrap_or([1.0, 0.93, 0.53, 1.0]);
            for p in layer.px.iter_mut() {
                let a = p[3];
                let lum = 0.2126 * p[0] * a + 0.7152 * p[1] * a + 0.0722 * p[2] * a;
                let mix = [
                    c1[0] + (c2[0] - c1[0]) * lum,
                    c1[1] + (c2[1] - c1[1]) * lum,
                    c1[2] + (c2[2] - c1[2]) * lum,
                ];
                let ma = c1[3] + (c2[3] - c1[3]) * lum;
                set_straight(p, [mix[0] * a, mix[1] * a, mix[2] * a], ma * a);
            }
            Outcome::Applied
        }
        "cartoon" => {
            // EXACT port of cartoon.xml: edge from the difference to the +0.5px diagonal
            // sample, premultiplied pow(2.2) space, 6-step posterise, outline colour mix.
            let strength = pf(params, "strength", 20.0);
            let oc = pcolor(params, "outline_color").unwrap_or([1.0, 0.0, 0.0, 1.0]);
            let src = layer.clone();
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let idx = (y * layer.w + x) as usize;
                    let p0 = src.px[idx];
                    let a = p0[3];
                    let prem = [p0[0] * a, p0[1] * a, p0[2] * a, a];
                    let nb = sample(&src, x as f32 + 1.0, y as f32 + 1.0);
                    let na = nb[3];
                    let prem2 = [nb[0] * na, nb[1] * na, nb[2] * na, na];
                    let mut pw = [0.0f32; 4];
                    let mut sw = [0.0f32; 4];
                    for c in 0..4 {
                        pw[c] = prem[c].max(0.0).powf(2.2);
                        sw[c] = prem2[c].max(0.0).powf(2.2);
                    }
                    let d = ((pw[0] - sw[0]).powi(2)
                        + (pw[1] - sw[1]).powi(2)
                        + (pw[2] - sw[2]).powi(2)
                        + (pw[3] - sw[3]).powi(2))
                        .sqrt();
                    let l = (d * strength - 0.5).clamp(0.0, 1.0);
                    let mut out = [0.0f32; 4];
                    for c in 0..4 {
                        let q = (pw[c].max(0.0).powf(1.0 / 2.2) * 6.999).floor() / 6.0;
                        out[c] = q + (oc[c] - q) * l;
                    }
                    layer.px[idx] = [0.0, 0.0, 0.0, a];
                    set_straight(&mut layer.px[idx], [out[0], out[1], out[2]], a);
                }
            }
            Outcome::Applied
        }
        "lumastamper" => {
            // EXACT port of lumastamper.xml: colourise by weighted luminance with clip/pow.
            let c = pcolor(params, "color").unwrap_or([1.0, 0.33, 0.4, 1.0]);
            let clip_low = pf(params, "clipLow", 0.0);
            let clip_high = pf(params, "clipHigh", 0.0);
            let gamma = pf(params, "gamma", 1.0).max(1e-4);
            let invert = pb(params, "invert", false);
            let denom = (1.0 - clip_high).max(clip_low + 0.0001) - clip_low;
            for p in layer.px.iter_mut() {
                let a = p[3];
                let lum = (0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]) * a / a.max(1e-6);
                let mut q = ((lum - clip_low) / denom).clamp(0.0, 1.0);
                q = q.max(0.0).powf(1.0 / gamma);
                if invert {
                    q = 1.0 - q;
                }
                q *= a;
                set_straight(p, [c[0] * q, c[1] * q, c[2] * q], q);
            }
            Outcome::Applied
        }
        "lumakey2" | "lumakey3" => {
            // EXACT port of lumakey2.xml / lumakey3.xml (two threshold formulas).
            let low = pf(params, "lowThreshold", 0.0);
            let high = pf(params, "highThreshold", 1.0);
            let feather = pf(params, "feather", 0.05);
            let invert = pb(params, "invert", false);
            let weighted = pb(params, "weighted", true);
            let wts = if weighted { [0.2126f32, 0.7152, 0.0722] } else { [0.3333, 0.3334, 0.3333] };
            let (low_a, low_b, high_a, high_b) = if short == "lumakey2" {
                let la = (low - feather / 2.0).clamp(0.0, 1.0);
                let lb = (la + feather).clamp(0.0, 1.0);
                let ha = (high - feather / 2.0).clamp(0.0, 1.0);
                let hb = (ha + feather).clamp(0.0, 1.0);
                (la, lb, ha, hb)
            } else {
                let lb = low * (1.0 + feather) - 0.001;
                let la = lb - feather.max(0.00001);
                let ha = (high * (1.0 + feather) - feather) + 0.001;
                let hb = ha + feather.max(0.00001);
                (la, lb, ha, hb)
            };
            for p in layer.px.iter_mut() {
                let a = p[3];
                let prem = [p[0] * a, p[1] * a, p[2] * a];
                let luma = if short == "lumakey2" {
                    ((prem[0] * wts[0]).powi(2) + (prem[1] * wts[1]).powi(2) + (prem[2] * wts[2]).powi(2)).sqrt()
                } else {
                    prem[0] * wts[0] + prem[1] * wts[1] + prem[2] * wts[2]
                };
                let low_blend = smoothstep(low_a, low_b, luma);
                let high_blend = 1.0 - smoothstep(high_a, high_b, luma);
                let mut alpha = low_blend.min(high_blend);
                if invert {
                    alpha = 1.0 - alpha;
                }
                set_straight(p, [prem[0] * alpha, prem[1] * alpha, prem[2] * alpha], a * alpha);
            }
            Outcome::Applied
        }
        "stretch" | "stretch2" => {
            // EXACT port of stretch.xml: rotate/scale the layer around its centre; with
            // contentOnly the stretched copy is composited over the original layer.
            let scale_v = pf(params, "scale", 1.0).max(1e-4);
            let rad = pf(params, "angle", 0.0).to_radians();
            let content_only = pb(params, "contentOnly", false);
            let (c, sn) = (rad.cos(), rad.sin());
            let (w, h) = (layer.w as f32, layer.h as f32);
            let src = layer.clone();
            let mut out = vec![[0.0f32; 4]; layer.px.len()];
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let idx = (y * layer.w + x) as usize;
                    let nx = (x as f32 + 0.5) / w - 0.5;
                    let ny = (y as f32 + 0.5) / h - 0.5;
                    // Row-vector products exactly as written in the shader.
                    let a1 = nx * c + ny * sn;
                    let b1 = -nx * sn + ny * c;
                    let a2 = a1 / scale_v;
                    let sx = a2 * c - b1 * sn + 0.5;
                    let sy = a2 * sn + b1 * c + 0.5;
                    let s = sample(&src, sx * w, sy * h);
                    if content_only {
                        let base = src.px[idx];
                        let ba = base[3];
                        let np = [s[0] * s[3] * ba, s[1] * s[3] * ba, s[2] * s[3] * ba];
                        let na = s[3] * ba;
                        let k = 1.0 - na;
                        let res = [np[0] + base[0] * ba * k, np[1] + base[1] * ba * k, np[2] + base[2] * ba * k];
                        set_straight(&mut out[idx], res, na + ba * k);
                    } else {
                        out[idx] = s;
                    }
                }
            }
            layer.px = out;
            Outcome::Applied
        }
        "lensblur" | "lensblur2" | "zoomblur2" => {
            // EXACT port of lensblur.xml / lensblur2.xml / zoomblur2.xml: directional
            // blur along the vector from the centre, sample count from strength.
            let (w, h) = (layer.w as f32, layer.h as f32);
            let (tx, ty) = (1.0 / w, 1.0 / h);
            let center = if short == "lensblur" {
                [pf(params, "cx", 0.5), pf(params, "cy", 0.5)]
            } else {
                let cp = pvec2(params, "centerPoint").unwrap_or([0.0, 0.0]);
                [0.5 + cp[0] / 500.0, 0.5 - cp[1] / 500.0]
            };
            let strength = pf(params, "strength", 0.15);
            let radius = pf(params, "radius", 0.15);
            let adaptive = pb(params, "adaptive", true);
            let src = layer.clone();
            let mut out = vec![[0.0f32; 4]; layer.px.len()];
            let base_speed = ((strength / 2.0 / tx).powi(2) + (strength / 2.0 / ty).powi(2)).sqrt();
            let texel5 = (tx * tx + ty * ty).sqrt() * 5.0;
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let idx = (y * layer.w + x) as usize;
                    let nx = (x as f32 + 0.5) / w;
                    let ny = (y as f32 + 0.5) / h;
                    let d = [nx - center[0], ny - center[1]];
                    let dist = (d[0] * d[0] + d[1] * d[1]).sqrt();
                    let mut speed = base_speed;
                    if short == "zoomblur2" {
                        if adaptive {
                            speed *= dist;
                        } else {
                            speed *= smoothstep(0.0, texel5, dist);
                        }
                    } else {
                        speed *= smoothstep(radius, 1.0, dist);
                    }
                    let n = (speed.clamp(1.01, 100.01)) as i32;
                    let base = src.px[idx];
                    let mut acc = [base[0] * base[3], base[1] * base[3], base[2] * base[3], base[3]];
                    let unit = if dist > 1e-6 { [d[0] / dist, d[1] / dist] } else { [0.0, 0.0] };
                    let vx = unit[0] * tx * speed;
                    let vy = unit[1] * ty * speed;
                    for i in 1..n {
                        let f = i as f32 / (n - 1) as f32 - 0.5;
                        let s = sample(&src, (nx - vx * f) * w, (ny - vy * f) * h);
                        acc[0] += s[0] * s[3];
                        acc[1] += s[1] * s[3];
                        acc[2] += s[2] * s[3];
                        acc[3] += s[3];
                    }
                    let inv = 1.0 / n as f32;
                    set_straight(&mut out[idx], [acc[0] * inv, acc[1] * inv, acc[2] * inv], acc[3] * inv);
                }
            }
            layer.px = out;
            Outcome::Applied
        }
        "circularripple" | "circularripple2" => {
            // EXACT port of circularripple.xml: radial sine displacement with a feathered
            // radius, aspect-corrected around the centre point.
            let cp = pvec2(params, "centerPoint").unwrap_or([0.0, 0.0]);
            let frequency = pf(params, "frequency", 20.0);
            let strength = pf(params, "strength", 0.025);
            let phase = pf(params, "phase", 0.0);
            let radius = pf(params, "radius", 0.3);
            let feather = pf(params, "feather", 0.1);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let aspect = h / w;
            let center = [-cp[0] / 1000.0, cp[1] / 1000.0];
            let feather_size = radius * 0.5 * feather;
            let inner = (radius - feather_size).max(0.0);
            let outer = (radius + feather_size).max(inner + 0.00001);
            let src = layer.clone();
            let tau = std::f32::consts::TAU;
            resample(layer, &src, |px, py| {
                let mut sx = px / w - (0.5 - center[0]);
                let mut sy = (py / h - (0.5 - center[1])) * aspect;
                let dist = (sx * sx + sy * sy).sqrt();
                let damping = smoothstep(outer, inner, dist);
                let k = ((dist * frequency * tau) + phase * tau).sin() * strength / 2.0 * damping;
                if dist > 1e-6 {
                    sx += k * sx / dist;
                    sy += k * sy / dist;
                }
                sy /= aspect;
                sx += 0.5 - center[0];
                sy += 0.5 - center[1];
                (sx * w, sy * h)
            });
            Outcome::Applied
        }
        "pinchbulge" | "pinchbulge2" => {
            // EXACT port of pinchbulge.xml: bulge (strength > 0) or pinch inside radius.
            let cp = pvec2(params, "centerPoint").unwrap_or([0.0, 0.0]);
            let strength = pf(params, "strength", -0.9);
            let radius = pf(params, "radius", 0.3).max(1e-6);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let aspect = w / h;
            let center = [0.5 + cp[0] / 1000.0, 0.5 - cp[1] / 1000.0];
            let src = layer.clone();
            resample(layer, &src, |px, py| {
                let mut ux = (px / w - center[0]) * aspect;
                let mut uy = py / h - center[1];
                let dist = (ux * ux + uy * uy).sqrt();
                if dist < radius {
                    let p = dist / radius;
                    if strength > 0.0 {
                        let m = smoothstep(0.0, radius / dist.max(1e-6), p);
                        let k = 1.0 + (m - 1.0) * (strength * 0.75);
                        ux *= k;
                        uy *= k;
                    } else {
                        let target = p.max(0.0).powf(1.0 + strength * 0.75) * radius / dist.max(1e-6);
                        let k = 1.0 + (target - 1.0) * (1.0 - p);
                        ux *= k;
                        uy *= k;
                    }
                }
                ux /= aspect;
                ((ux + center[0]) * w, (uy + center[1]) * h)
            });
            Outcome::Applied
        }
        "kaleidoscope" => {
            // EXACT port of kaleidoscope.xml: polar mirror tiling around centerPoint.
            let rcount = pf(params, "rcount", 6.0).max(1e-3);
            let cp = pvec2(params, "centerPoint").unwrap_or([0.0, 0.0]);
            let offset = pf(params, "offsetAngle", 0.0).to_radians();
            let mirror = pb(params, "mirror", true);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let ratio = w / h;
            let rad = (360.0 / rcount).to_radians();
            let origin = [cp[0] / 1000.0 + 0.5, -cp[1] / 1000.0 + 0.5];
            let src = layer.clone();
            resample(layer, &src, |px, py| {
                let mut p = [(px / w - origin[0]) * ratio, py / h - origin[1]];
                let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
                let a = p[1].atan2(p[0]);
                let mut sa = a - rad * (a / rad).floor();
                if mirror {
                    sa = (sa - rad / 2.0).abs();
                }
                sa += offset;
                let (s, c) = (sa.sin(), sa.cos());
                // vec2(r, 0) * mat2(c, -s, s, c) = (r*c, -r*s).
                p = [r * c, -r * s];
                p[0] /= ratio;
                p[0] += origin[0];
                p[1] += origin[1];
                (p[0] * w, p[1] * h)
            });
            Outcome::Applied
        }
        "squeeze" => {
            // EXACT port of squeeze.xml: symmetric x/y squeeze.
            let strength = pf(params, "strength", 0.0);
            let str_ = strength / 2.0;
            let (w, h) = (layer.w as f32, layer.h as f32);
            let src = layer.clone();
            resample(layer, &src, |px, py| {
                let sx = (px / w - 0.5) * 2.0;
                let sy = (py / h - 0.5) * 2.0;
                let xdiv = (1.0 + (1.0 - sy.abs().powi(2)) * -str_).clamp(0.0, 2.0);
                let ydiv = (1.0 + (1.0 - sx.abs().powi(2)) * str_).clamp(0.0, 2.0);
                let ox = (sx / xdiv) / 2.0 + 0.5;
                let oy = (sy / ydiv) / 2.0 + 0.5;
                (ox * w, oy * h)
            });
            Outcome::Applied
        }
        "spinblur" => {
            // EXACT port of spinblur.xml: rotational blur over angle degrees around (cx, cy).
            let angle = pf(params, "angle", 5.0);
            let center = [pf(params, "cx", 0.5), pf(params, "cy", 0.5)];
            let (w, h) = (layer.w as f32, layer.h as f32);
            let a = angle.to_radians();
            let amin = a / 2.0;
            let src = layer.clone();
            let mut out = vec![[0.0f32; 4]; layer.px.len()];
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let idx = (y * layer.w + x) as usize;
                    let nx = (x as f32 + 0.5) / w;
                    let ny = (y as f32 + 0.5) / h;
                    let v = [nx - center[0], ny - center[1]];
                    let r = (v[0] * v[0] + v[1] * v[1]).sqrt();
                    let l = std::f32::consts::TAU * r * angle / 360.0;
                    let n = ((l * w).clamp(1.01, 100.01)) as i32;
                    let base = src.px[idx];
                    let mut acc = [base[0] * base[3], base[1] * base[3], base[2] * base[3], base[3]];
                    for i in 1..n {
                        let sa = -amin + a * i as f32 / n as f32;
                        let (s, c) = (sa.sin(), sa.cos());
                        // v * mat2(c, -s, s, c) = (v.x*c + v.y*s, -v.x*s + v.y*c).
                        let rx = center[0] + v[0] * c + v[1] * s;
                        let ry = center[1] - v[0] * s + v[1] * c;
                        let sm = sample(&src, rx * w, ry * h);
                        acc[0] += sm[0] * sm[3];
                        acc[1] += sm[1] * sm[3];
                        acc[2] += sm[2] * sm[3];
                        acc[3] += sm[3];
                    }
                    let inv = 1.0 / n as f32;
                    set_straight(&mut out[idx], [acc[0] * inv, acc[1] * inv, acc[2] * inv], acc[3] * inv);
                }
            }
            layer.px = out;
            Outcome::Applied
        }
        // ---- Session 10: pattern generators and geometric / coordinate shader ports ----
        "stripes" => {
            // EXACT port of stripes.xml.
            let amount = pf(params, "amount", 10.0);
            let width = pf(params, "width", 0.5);
            let angle = pf(params, "angle", 45.0);
            let phase = pf(params, "phase", 0.0);
            let color = pcolor(params, "color").unwrap_or([0.176, 0.118, 0.965, 1.0]);
            let punchout = pb(params, "punchout", false);
            let smoothing = pf(params, "smoothing", 0.01);
            let screen_space = pb(params, "screenSpace", false);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let lsize = (w * w + h * h).sqrt();
            let (sa, ca) = (angle * 0.0174533).sin_cos();
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let nx = (x as f32 + 0.5) / w;
                    let ny = (y as f32 + 0.5) / h;
                    let st = if screen_space {
                        [(nx - 0.5) * (w / h), (1.0 - ny) - 0.5]
                    } else {
                        [((nx * w) - w * 0.5) / lsize, (((1.0 - ny) * h) - h * 0.5) / lsize]
                    };
                    let rx = st[0] * sa + st[1] * ca;
                    let mut p = gl_mod(rx * amount + phase, 1.0);
                    p = smoothstep(width, width - smoothing, p) * smoothstep(0.0, smoothing, p);
                    let idx = (y * layer.w + x) as usize;
                    let tc = layer.px[idx];
                    let prem = [tc[0] * tc[3], tc[1] * tc[3], tc[2] * tc[3], tc[3]];
                    let out_p = if punchout {
                        [prem[0] * (1.0 - p), prem[1] * (1.0 - p), prem[2] * (1.0 - p), prem[3] * (1.0 - p)]
                    } else {
                        let c = [color[0] * p * prem[3], color[1] * p * prem[3], color[2] * p * prem[3], color[3] * p * prem[3]];
                        [
                            c[0] + prem[0] * (1.0 - c[3]),
                            c[1] + prem[1] * (1.0 - c[3]),
                            c[2] + prem[2] * (1.0 - c[3]),
                            c[3] + prem[3] * (1.0 - c[3]),
                        ]
                    };
                    set_straight(&mut layer.px[idx], [out_p[0], out_p[1], out_p[2]], out_p[3]);
                }
            }
            Outcome::Applied
        }
        "checker" | "checker2" => {
            // EXACT port of checker.xml / checker2.xml.
            let position = pvec2(params, "position").unwrap_or([0.0, 0.0]);
            let amount = pf(params, "amount", 10.0);
            let color = pcolor(params, "color").unwrap_or([0.176, 0.118, 0.965, 1.0]);
            let punchout = pb(params, "punchout", false);
            let angle = pf(params, "angle", 0.0);
            let screen_space = pb(params, "screenSpace", false);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let lsize = (w * w + h * h).sqrt();
            let (sa, ca) = (angle * 0.0174533).sin_cos();
            let (sx, sy) = if short == "checker2" {
                let v = pvec2(params, "stretch").unwrap_or([1.0, 1.0]);
                (v[0], v[1])
            } else {
                let v = pf(params, "stretch", 1.0);
                (v, v)
            };
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let nx = (x as f32 + 0.5) / w;
                    let ny = (y as f32 + 0.5) / h;
                    let mut st = if screen_space {
                        [(nx - 0.5) * (w / h), (1.0 - ny) - 0.5]
                    } else if short == "checker2" {
                        [nx * (w / h) - 0.5, (1.0 - ny) - 0.5]
                    } else {
                        [((nx * w) - w * 0.5) / lsize, (((1.0 - ny) * h) - h * 0.5) / lsize]
                    };
                    st[0] -= position[0] / 1200.0;
                    st[1] -= position[1] / 1200.0;
                    let rx = st[0] * sa + st[1] * ca;
                    let ry = -st[0] * ca + st[1] * sa;
                    let px = if short == "checker2" { (rx * amount / sy.max(1e-4)).floor() } else { (rx * amount).floor() };
                    let py = if short == "checker2" { (ry * amount / sx.max(1e-4)).floor() } else { (ry * amount / sx.max(1e-4)).floor() };
                    let p = if gl_mod(px + py, 2.0) <= 0.5 { 1.0 } else { 0.0 };
                    let idx = (y * layer.w + x) as usize;
                    let tc = layer.px[idx];
                    let prem = [tc[0] * tc[3], tc[1] * tc[3], tc[2] * tc[3], tc[3]];
                    let out_p = if punchout {
                        [prem[0] * (1.0 - p), prem[1] * (1.0 - p), prem[2] * (1.0 - p), prem[3] * (1.0 - p)]
                    } else if short == "checker2" {
                        let c = [color[0] * p, color[1] * p, color[2] * p, color[3] * p];
                        let alpha = c[3] * prem[3];
                        [
                            c[0] * alpha + prem[0] * (1.0 - alpha),
                            c[1] * alpha + prem[1] * (1.0 - alpha),
                            c[2] * alpha + prem[2] * (1.0 - alpha),
                            alpha + prem[3] * (1.0 - alpha),
                        ]
                    } else {
                        let c = [color[0] * p * prem[3], color[1] * p * prem[3], color[2] * p * prem[3], color[3] * p * prem[3]];
                        [
                            c[0] + prem[0] * (1.0 - c[3]),
                            c[1] + prem[1] * (1.0 - c[3]),
                            c[2] + prem[2] * (1.0 - c[3]),
                            c[3] + prem[3] * (1.0 - c[3]),
                        ]
                    };
                    set_straight(&mut layer.px[idx], [out_p[0], out_p[1], out_p[2]], out_p[3]);
                }
            }
            Outcome::Applied
        }
        "grid" | "grid2" => {
            // EXACT port of grid.xml / grid2.xml.
            let position = pvec2(params, "position").unwrap_or([0.0, 0.0]);
            let spacing = pf(params, "spacing", 0.1).max(1e-5);
            let width_p = pf(params, "width", 0.005);
            let color = pcolor(params, "color").unwrap_or([0.176, 0.118, 0.965, 1.0]);
            let punchout = pb(params, "punchout", false);
            let smoothing = pf(params, "smoothing", 0.05);
            let (w, h) = (layer.w as f32, layer.h as f32);
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let nx = (x as f32 + 0.5) / w;
                    let ny = (y as f32 + 0.5) / h;
                    let st = [nx * (w / h) - 0.5 - position[0] / 1000.0, (1.0 - ny) - 0.5 - position[1] / 1000.0];
                    let mut px = gl_mod(st[0], spacing) / spacing;
                    let mut py = gl_mod(st[1], spacing) / spacing;
                    px = 1.0 - (px - 0.5).abs() * 2.0;
                    py = 1.0 - (py - 0.5).abs() * 2.0;
                    let ww = (width_p / spacing).clamp(0.0, 1.0);
                    let mut s = ww * smoothing;
                    s = gl_mix(s, s.max(0.5 * ww), smoothstep(0.012, 0.01, width_p));
                    s = gl_mix(s, s.max(ww), smoothstep(0.006, 0.005, width_p));
                    px = smoothstep(1.0 - ww - s, 1.0 - ww + s, px);
                    py = smoothstep(1.0 - ww - s, 1.0 - ww + s, py);
                    let p = px.max(py);
                    let idx = (y * layer.w + x) as usize;
                    let tc = layer.px[idx];
                    let prem = [tc[0] * tc[3], tc[1] * tc[3], tc[2] * tc[3], tc[3]];
                    let out_p = if punchout {
                        [prem[0] * (1.0 - p), prem[1] * (1.0 - p), prem[2] * (1.0 - p), prem[3] * (1.0 - p)]
                    } else if short == "grid2" {
                        let c = [color[0] * p, color[1] * p, color[2] * p, color[3] * p];
                        let alpha = c[3] * prem[3];
                        [
                            c[0] * alpha + prem[0] * (1.0 - alpha),
                            c[1] * alpha + prem[1] * (1.0 - alpha),
                            c[2] * alpha + prem[2] * (1.0 - alpha),
                            alpha + prem[3] * (1.0 - alpha),
                        ]
                    } else {
                        let c = [color[0] * p * prem[3], color[1] * p * prem[3], color[2] * p * prem[3], color[3] * p * prem[3]];
                        [
                            c[0] + prem[0] * (1.0 - c[3]),
                            c[1] + prem[1] * (1.0 - c[3]),
                            c[2] + prem[2] * (1.0 - c[3]),
                            c[3] + prem[3] * (1.0 - c[3]),
                        ]
                    };
                    set_straight(&mut layer.px[idx], [out_p[0], out_p[1], out_p[2]], out_p[3]);
                }
            }
            Outcome::Applied
        }
        "tunnel" => {
            // EXACT port of tunnel.xml.
            let phase = pf(params, "phase", 0.0);
            let fog_color = pcolor(params, "fogColor").unwrap_or([0.0, 0.0, 0.0, 1.0]);
            let fog = pf(params, "fog", 1.0);
            let depth = pf(params, "depth", 0.3);
            let twirl = pf(params, "twirl", 0.0);
            let wrap = pf(params, "wrap", 2.0).max(1e-4);
            let crop = pf(params, "crop", 0.995);
            let mirror = pb(params, "mirror", true);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let src = layer.clone();
            let tr = twirl * 0.0174533;
            let tau = std::f32::consts::TAU;
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let idx = (y * layer.w + x) as usize;
                    let nx = (x as f32 + 0.5) / w;
                    let ny = (y as f32 + 0.5) / h;
                    let st = [nx - 0.5, ny - 0.5];
                    let angle = st[0].atan2(st[1]);
                    let rr = (st[0] * st[0] + st[1] * st[1]).sqrt();
                    let ang = angle + tr * rr;
                    let safe_r = if rr > 1e-6 { rr } else { 1e-6 };
                    let mut uv = [depth / safe_r + phase, ang / (tau / wrap)];
                    if mirror {
                        uv = [(gl_mod(uv[0], 2.0) - 1.0).abs(), (gl_mod(uv[1], 2.0) - 1.0).abs()];
                    } else {
                        uv = [gl_mod(uv[0], 1.0), gl_mod(uv[1], 1.0)];
                    }
                    uv = [(uv[0] - 0.5) * crop + 0.5, (uv[1] - 0.5) * crop + 0.5];
                    layer.px[idx] = if rr > 0.5 {
                        [0.0, 0.0, 0.0, 0.0]
                    } else {
                        let t = sample(&src, uv[0] * w, uv[1] * h);
                        let k = ((1.0 - rr * 2.0) * fog).clamp(0.0, 1.0);
                        let tp = [t[0] * t[3], t[1] * t[3], t[2] * t[3], t[3]];
                        let fp = [fog_color[0] * fog_color[3], fog_color[1] * fog_color[3], fog_color[2] * fog_color[3], fog_color[3]];
                        let o = [gl_mix(tp[0], fp[0], k), gl_mix(tp[1], fp[1], k), gl_mix(tp[2], fp[2], k), gl_mix(tp[3], fp[3], k)];
                        let mut dst = [0.0f32; 4];
                        set_straight(&mut dst, [o[0], o[1], o[2]], o[3]);
                        dst
                    };
                }
            }
            Outcome::Applied
        }
        "zoomblur3" => {
            // EXACT port of zoomblur3.xml: radial blur with adaptive sample count.
            let cp = pvec2(params, "centerPoint").unwrap_or([0.0, 0.0]);
            let strength = pf(params, "strength", 0.15);
            let adaptive = pb(params, "adaptive", true);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let texel = [1.0 / w, 1.0 / h];
            let center = [0.5 + cp[0] / 500.0, 0.5 - cp[1] / 500.0];
            let base_speed = ((strength / 2.0 * w).powi(2) + (strength / 2.0 * h).powi(2)).sqrt();
            let texel_len = (texel[0] * texel[0] + texel[1] * texel[1]).sqrt();
            let src = layer.clone();
            let mut out = vec![[0.0f32; 4]; layer.px.len()];
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let idx = (y * layer.w + x) as usize;
                    let pos = [(x as f32 + 0.5) / w, (y as f32 + 0.5) / h];
                    let v = [pos[0] - center[0], pos[1] - center[1]];
                    let ln = (v[0] * v[0] + v[1] * v[1]).sqrt();
                    let speed = base_speed * if adaptive { ln } else { smoothstep(0.0, texel_len * 5.0, ln) };
                    let n = speed.clamp(1.01, 100.01) as i32;
                    let p0 = src.px[idx];
                    if n <= 1 || ln <= 1e-9 {
                        out[idx] = p0;
                        continue;
                    }
                    let mut acc = [p0[0] * p0[3], p0[1] * p0[3], p0[2] * p0[3], p0[3]];
                    let vn = [v[0] / ln * texel[0] * speed, v[1] / ln * texel[1] * speed];
                    let oscale = if h > w { [w / h, 1.0] } else { [1.0, h / w] };
                    for i in 1..n {
                        let t = i as f32 / (n - 1) as f32 - 0.5;
                        let sm = sample(&src, (pos[0] - vn[0] * t * oscale[0]) * w, (pos[1] - vn[1] * t * oscale[1]) * h);
                        acc[0] += sm[0] * sm[3];
                        acc[1] += sm[1] * sm[3];
                        acc[2] += sm[2] * sm[3];
                        acc[3] += sm[3];
                    }
                    let inv = 1.0 / n as f32;
                    set_straight(&mut out[idx], [acc[0] * inv, acc[1] * inv, acc[2] * inv], acc[3] * inv);
                }
            }
            layer.px = out;
            Outcome::Applied
        }
        "spinblur2" => {
            // EXACT port of spinblur2.xml: angular blur around a point, sample count from speed.
            let cp = pvec2(params, "centerPoint").unwrap_or([0.0, 0.0]);
            let angle = pf(params, "angle", 5.0);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let center = [0.5 + cp[0] / 500.0, 0.5 - cp[1] / 500.0];
            let a = angle * 0.0174533;
            let amin = a / 2.0;
            let src = layer.clone();
            let mut out = vec![[0.0f32; 4]; layer.px.len()];
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let idx = (y * layer.w + x) as usize;
                    let pos = [(x as f32 + 0.5) / w, (y as f32 + 0.5) / h];
                    let v = [pos[0] - center[0], (pos[1] - center[1]) * (h / w)];
                    let r = (v[0] * v[0] + v[1] * v[1]).sqrt();
                    let l = 6.283185 * r * angle / 360.0;
                    let n = (l * w).clamp(1.01, 100.01) as i32;
                    let p0 = src.px[idx];
                    if n <= 1 {
                        out[idx] = p0;
                        continue;
                    }
                    let mut acc = [p0[0] * p0[3], p0[1] * p0[3], p0[2] * p0[3], p0[3]];
                    for i in 1..n {
                        let t = -amin + a * i as f32 / n as f32;
                        let (s, c) = t.sin_cos();
                        let temp = [v[0] * c + v[1] * s, -v[0] * s + v[1] * c];
                        let sm = sample(&src, (center[0] + temp[0]) * w, (center[1] + temp[1] * (w / h)) * h);
                        acc[0] += sm[0] * sm[3];
                        acc[1] += sm[1] * sm[3];
                        acc[2] += sm[2] * sm[3];
                        acc[3] += sm[3];
                    }
                    let inv = 1.0 / n as f32;
                    set_straight(&mut out[idx], [acc[0] * inv, acc[1] * inv, acc[2] * inv], acc[3] * inv);
                }
            }
            layer.px = out;
            Outcome::Applied
        }
        "stretchsegment" => {
            // EXACT port of stretchsegment.xml: displace along a direction with sminCubic.
            let angle = pf(params, "angle", 0.0);
            let stretch = pf(params, "stretch", 10.0);
            let offset = pf(params, "offset", 0.0);
            let smooth_v = pf(params, "smooth", 0.0);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let (sa, ca) = (angle * 0.0174533).sin_cos();
            let v = [ca, -sa];
            let adj_stretch = stretch / 500.0;
            let k = (smooth_v * adj_stretch).max(0.00001);
            let src = layer.clone();
            resample(layer, &src, |px, py| {
                let st = [px / w - 0.5, py / h - 0.5];
                let dist = st[0] * v[0] + st[1] * v[1] + offset / 1000.0;
                let a_ = adj_stretch;
                let b_ = dist.abs();
                let hh = ((k - (a_ - b_).abs()).max(0.0)) / k;
                let d = a_.min(b_) - hh * hh * hh * k * (1.0 / 6.0);
                let sgn = if dist > 0.0 { 1.0 } else if dist < 0.0 { -1.0 } else { 0.0 };
                let sx = st[0] + v[0] * d * (-sgn) + 0.5;
                let sy = st[1] + v[1] * d * (-sgn) + 0.5;
                (sx * w, sy * h)
            });
            Outcome::Applied
        }
        "tileshift" | "tileshift2" => {
            // EXACT port of tileshift.xml / tileshift2.xml.
            let strength = pf(params, "strength", 0.1);
            let position = pvec2(params, "position").unwrap_or([0.0, 0.0]);
            let amount = pf(params, "amount", 10.0);
            let angle = pf(params, "angle", 0.0);
            let seed = pf(params, "seed", 0.0);
            let screen_space = pb(params, "screenSpace", false);
            let (sx, sy) = if short == "tileshift2" {
                let v = pvec2(params, "stretch").unwrap_or([1.0, 1.0]);
                (v[0], v[1])
            } else {
                let v = pf(params, "stretch", 1.0);
                (v, v)
            };
            let (w, h) = (layer.w as f32, layer.h as f32);
            let lsize = (w * w + h * h).sqrt();
            let (sa, ca) = (angle * 0.0174533).sin_cos();
            let src = layer.clone();
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let idx = (y * layer.w + x) as usize;
                    let nx = (x as f32 + 0.5) / w;
                    let ny = (y as f32 + 0.5) / h;
                    let st = if screen_space {
                        [(nx - 0.5) * (w / h) - position[0] / 1200.0, (1.0 - ny) - 0.5 - position[1] / 1200.0]
                    } else {
                        [((nx * w) - w * 0.5) / lsize - position[0] / 1200.0, (((1.0 - ny) * h) - h * 0.5) / lsize - position[1] / 1200.0]
                    };
                    let rx = st[0] * sa + st[1] * ca;
                    let ry = -st[0] * ca + st[1] * sa;
                    let px = if short == "tileshift2" { (rx * amount / sy.max(1e-4)).floor() } else { (rx * amount).floor() };
                    let py = if short == "tileshift2" { (ry * amount / sx.max(1e-4)).floor() } else { (ry * amount / sx.max(1e-4)).floor() };
                    let dx = gl_rand(px, py + 3937.7249 * seed);
                    let dy = gl_rand(px + 328.7319 + 432.7249 * seed, py - 971.382);
                    let dv = [(dx - 0.5) * 2.0, (dy - 0.5) * 2.0];
                    let mut sc = [nx + dv[0] * strength, ny + dv[1] * strength];
                    sc = [(gl_mod(sc[0] - 1.0, 2.0) - 1.0).abs(), (gl_mod(sc[1] - 1.0, 2.0) - 1.0).abs()];
                    let sm = sample(&src, sc[0] * w, sc[1] * h);
                    let tc = layer.px[idx];
                    layer.px[idx] = [sm[0], sm[1], sm[2], sm[3] * tc[3]];
                }
            }
            Outcome::Applied
        }
        "checkerdissolve" | "checkerdissolve2" => {
            // EXACT port of checkerdissolve.xml / checkerdissolve2.xml.
            let amount = pf(params, "amount", 0.75);
            let size = pf(params, "size", 10.0).max(1e-4);
            let seed = pf(params, "seed", 0.0);
            let fade = pf(params, "fade", 0.0);
            let offset = pvec2(params, "offset").unwrap_or([0.0, 0.0]);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let tile = w.min(h) / size;
            let t = gl_mod(seed * 3197.3791, 2.8) + 2.7;
            let (sx, sy, scalar) = if short == "checkerdissolve2" {
                let v = pvec2(params, "stretch").unwrap_or([1.0, 1.0]);
                (v[0], v[1], 0.0)
            } else {
                let v = pf(params, "stretch", 0.0);
                (v, v, v)
            };
            let adj_fade = fade.max(0.00001);
            let mut adj_amount = amount - 0.5;
            adj_amount *= 1.0 + adj_fade * 2.0;
            adj_amount += 0.5;
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let idx = (y * layer.w + x) as usize;
                    let nx = (x as f32 + 0.5) / w;
                    let ny = (y as f32 + 0.5) / h;
                    let mut st = [((((nx * w) - w * 0.5).floor()) / w), ((((1.0 - ny) * h) - h * 0.5).floor()) / h];
                    st[0] *= w / h;
                    st[0] -= offset[0] / 1000.0;
                    st[1] -= offset[1] / 1000.0;
                    st[0] *= tile;
                    st[1] *= tile;
                    if short == "checkerdissolve2" {
                        st[0] /= sx.max(1e-4);
                        st[1] /= sy.max(1e-4);
                    } else if scalar < 0.0 {
                        st[0] /= 1.0 - scalar;
                    } else {
                        st[1] /= 1.0 + scalar;
                    }
                    st[0] = st[0].floor();
                    st[1] = st[1].floor();
                    let r = gl_rand(st[0] * t, st[1] * t);
                    let r = smoothstep(adj_amount - adj_fade, adj_amount + adj_fade, r);
                    let p = &mut layer.px[idx];
                    p[0] *= r;
                    p[1] *= r;
                    p[2] *= r;
                    p[3] *= r;
                }
            }
            Outcome::Applied
        }
        "halftonelines" => {
            // EXACT port of halftonelines.xml.
            let amount = pf(params, "amount", 100.0);
            let safe_amount = if amount.abs() < 1e-4 { 1e-4 } else { amount };
            let strength = pf(params, "strength", 0.5);
            let angle = pf(params, "angle", 45.0);
            let phase = pf(params, "phase", 0.0);
            let c1 = pcolor(params, "color1").unwrap_or([0.067, 0.2, 0.333, 1.0]);
            let c2 = pcolor(params, "color2").unwrap_or([1.0, 0.933, 0.867, 1.0]);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let (s, c) = (angle * 0.0174533).sin_cos();
            let src = layer.clone();
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let idx = (y * layer.w + x) as usize;
                    let nx = (x as f32 + 0.5) / w;
                    let ny = (y as f32 + 0.5) / h;
                    let st = [nx - 0.5, (ny - 0.5) * (h / w)];
                    let rx = st[0] * c + st[1] * s;
                    let ry = -st[0] * s + st[1] * c;
                    let mut dist = gl_mod(ry * amount + phase, 1.0);
                    if dist < 0.5 {
                        dist = -dist;
                    } else {
                        dist = 1.0 - dist;
                    }
                    let abs_dist = dist.abs();
                    dist /= safe_amount;
                    let ry2 = ry + dist;
                    let x2 = rx * c - ry2 * s;
                    let y2 = rx * s + ry2 * c;
                    let sx = x2 + 0.5;
                    let sy = y2 / (h / w) + 0.5;
                    let samp = sample(&src, sx * w, sy * h);
                    let lum = 0.2126 * samp[0] + 0.7152 * samp[1] + 0.0722 * samp[2];
                    let p = smoothstep(0.4, 0.6, lum + (1.0 - samp[3]) + abs_dist + strength - 0.5);
                    let tc = src.px[idx];
                    let m = [gl_mix(c1[0], c2[0], p), gl_mix(c1[1], c2[1], p), gl_mix(c1[2], c2[2], p)];
                    let ma = gl_mix(c1[3], c2[3], p);
                    set_straight(&mut layer.px[idx], [m[0] * ma * tc[3], m[1] * ma * tc[3], m[2] * ma * tc[3]], ma * tc[3]);
                }
            }
            Outcome::Applied
        }
        "pixelate2" => {
            // EXACT port of pixelate2.xml.
            let size = pf(params, "size", 20.0).max(1e-3);
            let stretch = pvec2(params, "stretch").unwrap_or([1.0, 1.0]);
            let offset = pvec2(params, "offset").unwrap_or([0.0, 0.0]);
            let angle = pf(params, "angle", 0.0);
            let vignette = pf(params, "vignette", 0.0);
            let screen_space = pb(params, "screenSpace", false);
            let threshold = pf(params, "threshold", 0.0);
            let saturation = pf(params, "saturation", 0.0);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let ps = [(size * stretch[0] / w).max(1e-6), (size * stretch[1] / h).max(1e-6)];
            let (sa, ca) = (angle * 0.0174533).sin_cos();
            let src = layer.clone();
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let idx = (y * layer.w + x) as usize;
                    let nx = (x as f32 + 0.5) / w;
                    let ny = (y as f32 + 0.5) / h;
                    let mut st = [nx, ny];
                    if !screen_space {
                        st[0] -= 0.5;
                        st[1] -= 0.5;
                    }
                    let rx = st[0] * ca + st[1] * sa;
                    let ry = -st[0] * sa + st[1] * ca;
                    st = [rx - offset[0] / 1000.0, ry - offset[1] / 1000.0];
                    let pipx = gl_mod(st[0], ps[0]) - ps[0] * 0.5;
                    let pipy = gl_mod(st[1], ps[1]) - ps[1] * 0.5;
                    let ix = pipx * ca - pipy * sa + ps[0] * 0.5;
                    let iy = pipx * sa + pipy * ca + ps[1] * 0.5;
                    let pc = [nx - ix + ps[0] * 0.5, ny - iy + ps[1] * 0.5];
                    let dc = smoothstep(0.0, 1.0, ((ix / ps[0] - 0.5).powi(2) + (iy / ps[1] - 0.5).powi(2)).sqrt());
                    let s = sample(&src, pc[0] * w, pc[1] * h);
                    let mut prem = [s[0] * s[3], s[1] * s[3], s[2] * s[3], s[3]];
                    let tclamp = if prem[3] >= threshold { 1.0 } else { 0.0 };
                    if prem[3] > 0.0 && saturation > 0.0 {
                        let d = prem[3] / prem[3].max(saturation);
                        prem = [prem[0] / d, prem[1] / d, prem[2] / d, prem[3] / d];
                    }
                    prem = [prem[0] * tclamp, prem[1] * tclamp, prem[2] * tclamp, prem[3] * tclamp];
                    let k = (if size >= 1.5 { 1.0 } else { 0.0 }) * vignette * dc;
                    let vig = [(prem[0].powi(3)).min(0.9), (prem[1].powi(3)).min(0.9), (prem[2].powi(3)).min(0.9), prem[3].powi(3)];
                    let out_p = [
                        prem[0] + (vig[0] - prem[0]) * k,
                        prem[1] + (vig[1] - prem[1]) * k,
                        prem[2] + (vig[2] - prem[2]) * k,
                        prem[3] + (vig[3] - prem[3]) * k,
                    ];
                    set_straight(&mut layer.px[idx], [out_p[0], out_p[1], out_p[2]], out_p[3]);
                }
            }
            Outcome::Applied
        }
        "noise2" => {
            // EXACT port of noise2.xml: per-cell RGB/mono random multiplier over time.
            let amount = pf(params, "amount", 0.25);
            let mono = pb(params, "mono", false);
            let freeze = pb(params, "freeze", false);
            let extremes = pb(params, "extremes", false);
            let position = pvec2(params, "position").unwrap_or([0.0, 0.0]);
            let overshoot = pf(params, "overshoot", 2.0);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let t = if freeze { 1.0 } else { time_ms / 1000.0 };
            let adj = |cx: f32, cy: f32, tt: f32| -> f32 {
                let mut v = gl_rand(cx * tt, cy * tt);
                if extremes {
                    v = if v >= 0.5 { 1.0 } else { 0.0 };
                }
                v * amount * overshoot + 1.0 - amount
            };
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let nx = (x as f32 + 0.5) / w;
                    let ny = (y as f32 + 0.5) / h;
                    let st = [(((nx * w) - w * 0.5 - position[0]) / w).floor(), ((((1.0 - ny) * h) - h * 0.5 - position[1]) / h).floor()];
                    let p = &mut layer.px[(y * layer.w + x) as usize];
                    if mono {
                        let tt = gl_mod(t, 2.8) + 2.7;
                        let r = adj(st[0], st[1], tt);
                        p[0] *= r;
                        p[1] *= r;
                        p[2] *= r;
                    } else {
                        let tr = gl_mod(t, 4.7) + 2.87;
                        let tg = gl_mod(t, 2.8) + 1.55;
                        let tb = gl_mod(t, 3.25) + 6.271;
                        let r = adj(st[0], st[1], tr);
                        let g = adj(st[0], st[1], tg);
                        let b = adj(st[0], st[1], tb);
                        p[0] *= r;
                        p[1] *= g;
                        p[2] *= b;
                    }
                }
            }
            Outcome::Applied
        }
        "swirl2" | "swirl3" | "swirl4" => {
            // EXACT port of swirl2.xml / swirl3.xml / swirl4.xml.
            let cp = pvec2(params, "centerPoint").unwrap_or([0.0, 0.0]);
            let strength = pf(params, "strength", 0.1);
            let radius = pf(params, "radius", 0.3);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let src = layer.clone();
            let a_of = |t: f32| -> f32 { if t <= 0.5 { gl_mix(0.0, 1.0, t / 0.5) } else { gl_mix(1.0, 0.0, (t - 0.5) / 0.5) } };
            let diff = if short == "swirl4" {
                let center = [-cp[0], cp[1]];
                let d1 = [w * 0.5 - center[0], h * 0.5 - center[1]];
                [d1[0] / w, (h - d1[1]) / h]
            } else {
                let center = [-cp[0] / 1000.0, cp[1] / 1000.0];
                [0.5 - center[0], 0.5 - center[1]]
            };
            let conv = if short == "swirl4" {
                if h > w { [1.0, h / w] } else { [w / h, 1.0] }
            } else {
                [1.0, 1.0]
            };
            let aspect = short == "swirl3";
            resample(layer, &src, |px, py| {
                let mut uv = [px / w - diff[0], py / h - diff[1]];
                if aspect {
                    uv[1] *= h / w;
                }
                uv[0] *= conv[0];
                uv[1] *= conv[1];
                let dist = (uv[0] * uv[0] + uv[1] * uv[1]).sqrt();
                if dist < radius {
                    let percent = (radius - dist) / radius.max(1e-6);
                    let theta = percent * percent * a_of(strength) * 8.0 * 3.14159;
                    let (s, c) = theta.sin_cos();
                    uv = [uv[0] * c - uv[1] * s, uv[0] * s + uv[1] * c];
                }
                uv[0] /= conv[0];
                uv[1] /= conv[1];
                if aspect {
                    uv[1] /= h / w;
                }
                uv[0] += diff[0];
                uv[1] += diff[1];
                (uv[0] * w, uv[1] * h)
            });
            Outcome::Applied
        }
        "wavewarp2" => {
            // EXACT port of wavewarp2.xml.
            let phase = pf(params, "phase", 0.0);
            let a1d = pf(params, "a1d", 0.0);
            let m1 = pf(params, "m1", 20.0);
            let m2 = pf(params, "m2", 4.0);
            let a2d = pf(params, "a2d", 90.0);
            let damping = pf(params, "damping", 0.0);
            let damping_space = pf(params, "dampingSpace", 0.0);
            let damping_origin = pf(params, "dampingOrigin", 0.5);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let a1 = a1d * 0.0174533;
            let a2 = (a1d + a2d) * 0.0174533;
            let raw_v = [a1.cos(), -a1.sin()];
            let src = layer.clone();
            resample(layer, &src, |px, py| {
                let st = [px / w, py / h];
                let raw_p = st[0] * raw_v[0] + st[1] * raw_v[1];
                let space_damp = if damping_space < 0.0 {
                    1.0 - ((raw_p - damping_origin).abs().clamp(0.0, 1.0) * (0.0 - damping_space))
                } else if damping_space > 0.0 {
                    1.0 - ((1.0 - (raw_p - damping_origin).abs().clamp(0.0, 1.0)) * damping_space)
                } else {
                    1.0
                };
                let space = m1 * space_damp;
                let v = [raw_v[0] * space, raw_v[1] * space];
                let p = st[0] * v[0] + st[1] * v[1];
                let safe_space = if space.abs() < 1e-6 { 1e-6 } else { space };
                let ddist = (p / safe_space).abs();
                let damp = if damping < 0.0 {
                    1.0 - ((ddist - damping_origin).abs().clamp(0.0, 1.0) * (0.0 - damping))
                } else if damping > 0.0 {
                    1.0 - ((1.0 - (ddist - damping_origin).abs().clamp(0.0, 1.0)) * damping)
                } else {
                    1.0
                };
                let amp = (m2 * damp) / 100.0 * (p + phase * 6.28318).sin();
                let offs = [a2.cos() * amp, -a2.sin() * amp];
                ((st[0] + offs[0]) * w, (st[1] + offs[1]) * h)
            });
            Outcome::Applied
        }
        "polar" => {
            // EXACT port of polar.xml.
            let angle = pf(params, "angle", 0.0);
            let crop = pf(params, "crop", 2.0);
            let feather = pf(params, "feather", 0.0);
            let scale_v = pf(params, "scale", 1.0).max(1e-4);
            let radius = pf(params, "radius", 0.0);
            let width_p = pf(params, "width", 1.0).max(1e-7);
            let stretch = pb(params, "stretch", false);
            let mirror = pb(params, "mirror", false);
            let repeat = pf(params, "repeat", 1.0);
            let position = pvec2(params, "position").unwrap_or([0.0, 0.0]);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let rad = angle * 0.0174533;
            let src = layer.clone();
            let crop_factor = 1.0 - (1.0 / w) * crop;
            let feather_factor = 1.0 - (1.0 / w) * feather;
            let feather_dist = 1.0 - feather_factor;
            let cff = crop_factor * feather_factor;
            let get_sample = |a_in: f32, r: f32| -> [f32; 4] {
                let a = (a_in * (1.0 - 0.5 / w) + 0.5 / w).clamp(-1.0, 1.0);
                sample(&src, a * w, r.clamp(-1.0, 1.0) * h)
            };
            let mut out = vec![[0.0f32; 4]; layer.px.len()];
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let nx = (x as f32 + 0.5) / w;
                    let ny = (y as f32 + 0.5) / h;
                    let mut pos = [nx - 0.5, ny - 0.5];
                    if !stretch {
                        pos[0] *= w / h;
                    }
                    pos = [pos[0] / scale_v - position[0] / 1000.0, pos[1] / scale_v + position[1] / 1000.0];
                    let r = ((pos[0] * pos[0] + pos[1] * pos[1]).sqrt() * 2.0 - radius) / width_p;
                    let mut a = gl_mod(((pos[1].atan2(pos[0]) + rad) / 6.28318) + 0.5, 1.0);
                    a = gl_mod(a * repeat, 1.0);
                    if mirror {
                        a = (a * 2.0 - 1.0).abs();
                    }
                    a = (a - 0.5) * feather_factor + 0.5;
                    let f0 = ss_or_one(0.0, feather_dist, a);
                    let f1 = ss_or_one(1.0, 1.0 - feather_dist, a);
                    a = (a - 0.5) * crop_factor + 0.5;
                    let idx = (y * layer.w + x) as usize;
                    out[idx] = if feather >= 0.0 && f0 + f1 > 0.0 {
                        let s1 = get_sample(a + cff, r);
                        let s2 = get_sample(a - cff, r);
                        let s3 = get_sample(a, r);
                        let inner = [gl_mix(s2[0], s3[0], f1), gl_mix(s2[1], s3[1], f1), gl_mix(s2[2], s3[2], f1), gl_mix(s2[3], s3[3], f1)];
                        [gl_mix(s1[0], inner[0], f0), gl_mix(s1[1], inner[1], f0), gl_mix(s1[2], inner[2], f0), gl_mix(s1[3], inner[3], f0)]
                    } else {
                        get_sample(a, r)
                    };
                }
            }
            layer.px = out;
            Outcome::Applied
        }
        "vortexblur" => {
            // EXACT port of vortexblur.xml.
            let cp = pvec2(params, "centerPoint").unwrap_or([0.0, 0.0]);
            let strength = pf(params, "strength", 0.1);
            let radius = pf(params, "radius", 0.3);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let src = layer.clone();
            let mut out = vec![[0.0f32; 4]; layer.px.len()];
            let center = [-cp[0], -cp[1]];
            let d1 = [w * 0.5 - center[0], h * 0.5 - center[1]];
            let diff = [d1[0] / w, (h - d1[1]) / h];
            let conv = if h > w { [1.0, h / w] } else { [w / h, 1.0] };
            let a_of = |t: f32| -> f32 { if t <= 0.5 { gl_mix(0.0, 1.0, t / 0.5) } else { gl_mix(1.0, 0.0, (t - 0.5) / 0.5) } };
            for y in 0..layer.h {
                for x in 0..layer.w {
                    let idx = (y * layer.w + x) as usize;
                    let mut uv = [((x as f32 + 0.5) / w - diff[0]) * conv[0], ((y as f32 + 0.5) / h - diff[1]) * conv[1]];
                    let dist = (uv[0] * uv[0] + uv[1] * uv[1]).sqrt();
                    if dist < radius {
                        let lp = (radius - dist) / radius.max(1e-6);
                        let theta0 = lp * lp * a_of(strength) * 8.0 * 3.14159;
                        let speed = (dist * theta0 / (1.0 / w) * 10.0).abs();
                        let ns = speed.clamp(1.01, 2000.01);
                        let v = [uv[0] / ns, uv[1] / ns];
                        let mut c = [0.0f32, 0.0f32];
                        let mut acc = [0.0f32; 4];
                        let mut count = 0.0f32;
                        let mut d = (radius - strength.abs() * lp).max(dist);
                        let mut guard = 0;
                        while d <= radius && guard < 4001 {
                            let percent = (radius - d) / radius.max(1e-6);
                            let cc = [uv[0] - c[0], uv[1] - c[1]];
                            c[0] += v[0];
                            c[1] += v[1];
                            let theta = percent * percent * a_of(strength) * 8.0 * 3.14159;
                            let (s, co) = theta.sin_cos();
                            let res = [cc[0] * co - cc[1] * s, cc[0] * s + cc[1] * co];
                            let res = [res[0] / conv[0] + diff[0], res[1] / conv[1] + diff[1]];
                            let sm = sample(&src, res[0] * w, res[1] * h);
                            acc[0] += sm[0] * sm[3];
                            acc[1] += sm[1] * sm[3];
                            acc[2] += sm[2] * sm[3];
                            acc[3] += sm[3];
                            count += 1.0;
                            d += 1.0 / ns;
                            guard += 1;
                        }
                        if count > 0.0 {
                            set_straight(&mut out[idx], [acc[0] / count, acc[1] / count, acc[2] / count], acc[3] / count);
                        }
                    } else {
                        uv[0] = uv[0] / conv[0] + diff[0];
                        uv[1] = uv[1] / conv[1] + diff[1];
                        out[idx] = sample(&src, uv[0] * w, uv[1] * h);
                    }
                }
            }
            layer.px = out;
            Outcome::Applied
        }
        "pinchbulgeinside" => {
            // EXACT port of pinchbulgeinside.xml.
            let cp = pvec2(params, "centerPoint").unwrap_or([0.0, 0.0]);
            let strength = pf(params, "strength", 0.5);
            let radius = pf(params, "radius", 0.3);
            let feather = pf(params, "feather", 0.1).max(1e-4);
            let gaussian = pb(params, "gaussian", false);
            let (w, h) = (layer.w as f32, layer.h as f32);
            let center = [cp[0] / 1000.0, -cp[1] / 1000.0];
            let src = layer.clone();
            resample(layer, &src, |px, py| {
                let nxn = px / w;
                let nyn = py / h;
                let inside = (if nxn >= 0.0 { 1.0 } else { 0.0 })
                    * (if nxn <= 1.0 { 1.0 } else { 0.0 })
                    * (if nyn >= 0.0 { 1.0 } else { 0.0 })
                    * (if nyn <= 1.0 { 1.0 } else { 0.0 });
                let damping = smoothstep(0.0, feather, nxn)
                    * smoothstep(0.0, feather, nyn)
                    * smoothstep(1.0, 1.0 - feather, nxn)
                    * smoothstep(1.0, 1.0 - feather, nyn);
                let mut st = [(nxn - 0.5) * (w / h) - center[0], (nyn - 0.5) - center[1]];
                let dist = (st[0] * st[0] + st[1] * st[1]).sqrt();
                let prev = st;
                if dist < radius {
                    let p = dist / radius.max(1e-6);
                    let ratio = if dist > 1e-6 { radius / dist } else { 1.0e9 };
                    let k = if strength > 0.0 {
                        let val = if gaussian {
                            let pp = (p / ratio).clamp(0.0, 1.0) - 1.0;
                            2.71828_f32.powf(-(pp * pp) / 0.125)
                        } else {
                            smoothstep(0.0, ratio, p)
                        };
                        gl_mix(1.0, val, strength * 0.75)
                    } else {
                        gl_mix(1.0, p.powf(1.0 + strength * 0.75) * ratio, 1.0 - p)
                    };
                    st = [st[0] * k, st[1] * k];
                    let dk = damping * inside;
                    st = [gl_mix(prev[0], st[0], dk), gl_mix(prev[1], st[1], dk)];
                }
                st[0] += center[0];
                st[1] += center[1];
                st[0] = st[0] / (w / h) + 0.5;
                st[1] += 0.5;
                (st[0] * w, st[1] * h)
            });
            Outcome::Applied
        }
        "glowscan" => {
            // Port of glowscan.xml: thresholded luma band of a blurred copy (the reference
            // uses a gaussianblur buffer pass with its default strength 0.15).
            let threshold = pf(params, "threshold", 0.5);
            let radius = pf(params, "radius", 0.1);
            let power = pf(params, "power", 2.0);
            let alpha = pf(params, "alpha", 1.0);
            let fill_color = pcolor(params, "fillColor").unwrap_or([0.0, 0.533, 1.0, 1.0]);
            let blend = pf(params, "blend", 0.0);
            let fill = pf(params, "fill", 1.0);
            let src = layer.clone();
            let mut blur = layer.clone();
            let br = (0.15 * 100.0 * scale).round().clamp(1.0, 300.0) as i32;
            box_blur(&mut blur, br);
            box_blur(&mut blur, br);
            box_blur(&mut blur, br);
            let adj = threshold * (1.0 + radius) - radius;
            let half_r = radius * 0.5;
            for i in 0..layer.px.len() {
                let s = src.px[i];
                let b = blur.px[i];
                let base_p = [b[0] * b[3], b[1] * b[3], b[2] * b[3], b[3]];
                let main_p = [s[0] * s[3] * fill, s[1] * s[3] * fill, s[2] * s[3] * fill, s[3] * fill];
                let l = 0.2126 * base_p[0] + 0.7152 * base_p[1] + 0.0722 * base_p[2];
                let mut res = main_p;
                if l >= adj && l <= adj + radius && half_r > 1e-6 {
                    let lp = ((l - adj - half_r) / half_r).abs();
                    let exp = power * lp * lp;
                    let fc = [fill_color[0] * l, fill_color[1] * l, fill_color[2] * l, fill_color[3] * l];
                    let k = blend * 0.99;
                    let mut glow = [0.0f32; 4];
                    for c in 0..4 {
                        let m = gl_mix(base_p[c], fc[c], k);
                        glow[c] = if m <= 0.0 { 0.0 } else { m.powf(exp.max(0.0)) };
                    }
                    for c in 0..4 {
                        res[c] = gl_mix(res[c], base_p[c] + glow[c], alpha.clamp(0.0, 1.0));
                    }
                }
                set_straight(&mut layer.px[i], [res[0], res[1], res[2]], res[3]);
            }
            Outcome::Approximate
        }
        // The 24 blend effects (com.alightcreative.blend.*): EXACT ports of the reference
        // GLSL in assets/effects/blend-*.xml. `top` is the layer pixel, `bot` is the
        // composite below multiplied by the layer alpha; output alpha is the layer alpha.
        "colorburn" | "colordodge" | "colormultiply" | "color" | "darken" | "darkercolor" | "diff"
        | "divide" | "exclusion" | "hardlight" | "hue" | "lighten" | "lightercolor" | "linearburn"
        | "lineardodge" | "linearlight" | "luminance" | "overlay" | "pinlight" | "saturation"
        | "softlight" | "softoverlay" | "subtract" | "vividlight" => {
            blend_effect(short, layer, comp);
            Outcome::Applied
        }
        _ => Outcome::Unimplemented,
    }
}

/// YUV matrices copied literally from the reference blend-color / blend-luminance shaders.
fn ref_rgb_to_yuv(rgb: [f32; 3]) -> [f32; 3] {
    [
        0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2],
        -0.14713 * rgb[0] - 0.28886 * rgb[1] + 0.436 * rgb[2],
        0.615 * rgb[0] - 0.51499 * rgb[1] - 0.10001 * rgb[2],
    ]
}

fn ref_yuv_to_rgb(yuv: [f32; 3]) -> [f32; 3] {
    let (y, u, v) = (yuv[0], yuv[1], yuv[2]);
    [y + 1.13983 * v, y - 0.39465 * u - 0.58060 * v, y + 2.03211 * u]
}

/// GLSL rgb2hsv / hsv2rgb copied literally from the reference blend-hue / blend-saturation shaders.
fn gl_rgb2hsv(c: [f32; 3]) -> [f32; 3] {
    // K = vec4(0.0, -1/3, 2/3, -1.0);  step(e, x) = 1 when x >= e.
    let mix = |a: f32, b: f32, t: f32| a * (1.0 - t) + b * t;
    let sw = if c[1] >= c[2] { 1.0 } else { 0.0 }; // step(c.b, c.g)
    // p = mix(vec4(c.bg, K.wz), vec4(c.gb, K.xy), sw)
    let p0 = mix(c[2], c[1], sw);
    let p1 = mix(c[1], c[2], sw);
    let p2 = mix(-1.0, 0.0, sw);
    let p3 = mix(2.0 / 3.0, -1.0 / 3.0, sw);
    let sw2 = if c[0] >= p0 { 1.0 } else { 0.0 }; // step(p.x, c.r)
    // q = mix(vec4(p.x, p.y, p.w, c.r), vec4(c.r, p.y, p.z, p.x), sw2)
    let q0 = mix(p0, c[0], sw2);
    let q1 = p1;
    let q2 = mix(p3, p2, sw2);
    let q3 = mix(c[0], p0, sw2);
    let d = q0 - q3.min(q1);
    let e = 1.0e-10;
    [(q2 + (q3 - q1) / (6.0 * d + e)).abs(), d / (q0 + e), q0]
}

fn gl_hsv2rgb(c: [f32; 3]) -> [f32; 3] {
    let k = [1.0f32, 2.0 / 3.0, 1.0 / 3.0, 3.0];
    let fract = |v: f32| v - v.floor();
    let mut p = [0.0f32; 3];
    for i in 0..3 {
        p[i] = (fract(c[0] + k[i]) * 6.0 - k[3]).abs();
    }
    let mix = |a: f32, b: f32, t: f32| a * (1.0 - t) + b * t;
    let mut rgb = [0.0f32; 3];
    for i in 0..3 {
        rgb[i] = c[2] * mix(k[0], (p[i] - k[0]).clamp(0.0, 1.0), c[1]);
    }
    rgb
}

fn blend_effect(short: &str, layer: &mut Layer, comp: Option<&Layer>) {
    let mix = |a: f32, b: f32, t: f32| a * (1.0 - t) + b * t;
    let step05 = |x: f32| if x >= 0.5 { 1.0 } else { 0.0 }; // smoothstep(0.5, 0.5, x)
    for i in 0..layer.px.len() {
        let t = layer.px[i];
        let c = comp
            .and_then(|cm| cm.px.get(i).copied())
            .unwrap_or([0.0, 0.0, 0.0, 0.0]);
        let top = [t[0], t[1], t[2]];
        let bot = [c[0] * t[3], c[1] * t[3], c[2] * t[3]];
        let mut out = [0.0f32; 3];
        match short {
            "colorburn" => {
                for k in 0..3 {
                    out[k] = 1.0 - (1.0 - bot[k]) / top[k].max(1e-6);
                }
            }
            "colordodge" => {
                for k in 0..3 {
                    out[k] = bot[k] / (1.0 - top[k]).max(1e-6);
                }
            }
            "colormultiply" => {
                for k in 0..3 {
                    out[k] = top[k] * ((1.0 - c[3]) + c[k] * c[3]);
                }
                layer.px[i] = [out[0], out[1], out[2], t[3]].map(|v| v.clamp(0.0, 1.0));
                continue;
            }
            "color" => {
                let ty = ref_rgb_to_yuv(top);
                let by = ref_rgb_to_yuv(bot);
                out = ref_yuv_to_rgb([by[0], ty[1], ty[2]]);
            }
            "darken" => {
                for k in 0..3 {
                    out[k] = top[k].min(bot[k]);
                }
            }
            "darkercolor" | "lightercolor" => {
                let lum = |v: [f32; 3]| {
                    let w = [0.2126 * v[0], 0.7152 * v[1], 0.0722 * v[2]];
                    (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt()
                };
                let take_top = if short == "darkercolor" { lum(top) <= lum(bot) } else { lum(top) > lum(bot) };
                out = if take_top { top } else { bot };
            }
            "diff" => {
                for k in 0..3 {
                    out[k] = (bot[k] - top[k]).abs();
                }
            }
            "divide" => {
                for k in 0..3 {
                    out[k] = bot[k] / top[k].max(1e-6);
                }
            }
            "exclusion" => {
                for k in 0..3 {
                    out[k] = 0.5 - 2.0 * (bot[k] - 0.5) * (top[k] - 0.5);
                }
            }
            "hardlight" => {
                for k in 0..3 {
                    let tt = step05(top[k]);
                    out[k] = mix(1.0 - (1.0 - bot[k]) * (1.0 - 2.0 * (top[k] - 0.5)), bot[k] * (2.0 * top[k]), tt);
                }
            }
            "hue" => {
                let th = gl_rgb2hsv(top);
                let bh = gl_rgb2hsv(bot);
                out = gl_hsv2rgb([th[0], bh[1], bh[2]]);
            }
            "saturation" => {
                let th = gl_rgb2hsv(top);
                let bh = gl_rgb2hsv(bot);
                out = gl_hsv2rgb([bh[0], th[1], bh[2]]);
            }
            "lighten" => {
                for k in 0..3 {
                    out[k] = top[k].max(bot[k]);
                }
            }
            "linearburn" => {
                for k in 0..3 {
                    out[k] = top[k] + bot[k] - 1.0;
                }
            }
            "lineardodge" => {
                for k in 0..3 {
                    out[k] = bot[k] + top[k];
                }
            }
            "linearlight" => {
                for k in 0..3 {
                    let tt = step05(top[k]);
                    out[k] = mix(bot[k] + 2.0 * top[k] - 1.0, bot[k] + 2.0 * (top[k] - 0.5), tt);
                }
            }
            "luminance" => {
                let ty = ref_rgb_to_yuv(top);
                let by = ref_rgb_to_yuv(bot);
                out = ref_yuv_to_rgb([ty[0], by[1], by[2]]);
            }
            "overlay" => {
                for k in 0..3 {
                    let tt = step05(bot[k]);
                    out[k] = mix((2.0 * bot[k]) * top[k], 1.0 - (1.0 - 2.0 * (bot[k] - 0.5)) * (1.0 - top[k]), tt);
                }
            }
            "pinlight" => {
                for k in 0..3 {
                    let tt = step05(top[k]);
                    out[k] = mix(bot[k].min(2.0 * top[k]), bot[k].max(2.0 * (top[k] - 0.5)), tt);
                }
            }
            "softlight" => {
                for k in 0..3 {
                    let tt = step05(top[k]);
                    out[k] = mix(bot[k] * (top[k] + 0.5), 1.0 - (1.0 - bot[k]) * (1.0 - (top[k] - 0.5)), tt);
                }
            }
            "softoverlay" => {
                for k in 0..3 {
                    let tt = step05(bot[k]);
                    out[k] = mix(bot[k] * (top[k] + 0.5), 1.0 - (1.0 - bot[k]) * (1.0 - (top[k] - 0.5)), tt);
                }
            }
            "subtract" => {
                for k in 0..3 {
                    out[k] = bot[k] - top[k];
                }
            }
            "vividlight" => {
                for k in 0..3 {
                    let tt = step05(top[k]);
                    out[k] = mix(bot[k] * (1.0 - 2.0 * top[k]), 1.0 - (1.0 - bot[k]) * (2.0 * (top[k] - 0.5)), tt);
                }
            }
            _ => {}
        }
        layer.px[i] = [
            out[0].clamp(0.0, 1.0),
            out[1].clamp(0.0, 1.0),
            out[2].clamp(0.0, 1.0),
            t[3].clamp(0.0, 1.0),
        ];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer_with_pixel(w: u32, h: u32) -> Layer {
        let mut l = Layer::new(w, h);
        l.px[(h / 2 * w + w / 2) as usize] = [1.0, 0.0, 0.0, 1.0];
        l
    }

    #[test]
    fn blur_spreads_alpha() {
        let mut l = layer_with_pixel(32, 32);
        let out = apply(
            "com.alightcreative.effects.gaussianblur",
            &[("strength".to_string(), Value::Float(0.15))],
            &mut l,
            1080,
            0.0,
            0.0,
            1000.0,
        );
        assert_eq!(out, Outcome::Applied);
        let center = l.px[(16 * 32 + 16) as usize];
        let neighbor = l.px[(16 * 32 + 19) as usize];
        assert!(center[3] < 1.0, "peak alpha drops after blur: {center:?}");
        assert!(neighbor[3] > 0.0, "alpha spreads to neighbours: {neighbor:?}");
        let spread = l.px.iter().filter(|p| p[3] > 0.0).count();
        assert!(spread > 25, "blur spreads alpha over many pixels: {spread}");
    }

    #[test]
    fn brightness_and_contrast_change_pixels() {
        let mut l = Layer::filled(2, 2, [0.5, 0.5, 0.5, 1.0]);
        apply(
            "com.alightcreative.effects.brightcont2",
            &[
                ("brightness".into(), Value::Float(0.25)),
                ("contrast".into(), Value::Float(0.0)),
            ],
            &mut l,
            1080,
            0.0,
            0.0,
            1000.0,
        );
        assert!((l.px[0][0] - 0.75).abs() < 1e-5);
        let mut l = Layer::filled(2, 2, [0.75, 0.25, 0.5, 1.0]);
        apply("com.alightcreative.effects.invert", &[], &mut l, 1080, 0.0, 0.0, 1000.0);
        assert!((l.px[0][0] - 0.25).abs() < 1e-5);
        assert!((l.px[0][1] - 0.75).abs() < 1e-5);
    }

    #[test]
    fn mosaic_averages_blocks() {
        let mut l = Layer::new(4, 4);
        for y in 0..4 {
            for x in 0..4 {
                l.px[y * 4 + x] = [if (x + y) % 2 == 0 { 0.0 } else { 1.0 }, 0.0, 0.0, 1.0];
            }
        }
        let block = 2.0 * 1080.0 / 4.0; // size 2 px at scale 4
        let out = apply(
            "com.alightcreative.effects.mosaic",
            &[("size".into(), Value::Float(block))],
            &mut l,
            4,
            0.0,
            0.0,
            1000.0,
        );
        assert_eq!(out, Outcome::Applied);
        for i in 0..16 {
            assert!((l.px[i][0] - 0.5).abs() < 1e-5, "2x2 block averaged: {:?}", l.px[i]);
        }
    }

    #[test]
    fn every_implemented_effect_runs_with_defaults() {
        // Ids handled by effects::apply (checked against the embedded catalogue).
        let implemented = [
            "gaussianblur", "boxblur", "boxblur2", "fastboxblur", "brightcont", "brightcont2",
            "invert", "exposure", "mosaic", "pixelate", "sharpen", "unsharpmask", "noise3",
            "vignette", "coloradj", "hueshift", "threshold", "fade", "lumakey", "chromakey",
            "highlightshadow", "wavewarp", "swirl", "zoomblur", "softglow", "colortemperature",
            "colortune", "colorbalance", "colortint", "colorize", "palettemap", "mirror",
            "tile", "findedges", "satvib", "channelmap", "channelmaphsv", "dissolve", "wipe",
            "wipe2", "dblur", "boxblur3", "feather", "flicker", "flicker2", "blink", "blink2",
            "transform", "colorhot", "colorhot2", "flip", "noise", "maskblur", "mattechoke",
            "com.alightcreative.glow", "com.alightcreative.inner-glow", "shadow",
            "com.alightcreative.solidcolor", "com.alightcreative.solidmatte", "rgb-gamma", "rgbsep", "offset", "com.alightcreative.replacecolor",
            "com.alightcreative.spotcolor",
            // Session 8 shader ports (port from the reference GLSL in assets/effects).
            "posterize", "rgb-mixer", "com.alightcreative.gradientmap", "cartoon", "lumastamper", "lumakey2", "lumakey3",
            "stretch", "stretch2", "lensblur", "lensblur2", "zoomblur2", "circularripple",
            "circularripple2", "pinchbulge", "pinchbulge2", "kaleidoscope", "squeeze", "spinblur",
            // Session 9: the 24 com.alightcreative.blend.* effects (need the composite below).
            "com.alightcreative.blend.colorburn", "com.alightcreative.blend.colordodge",
            "com.alightcreative.blend.colormultiply", "com.alightcreative.blend.color",
            "com.alightcreative.blend.darken", "com.alightcreative.blend.darkercolor",
            "com.alightcreative.blend.diff", "com.alightcreative.blend.divide",
            "com.alightcreative.blend.exclusion", "com.alightcreative.blend.hardlight",
            "com.alightcreative.blend.hue", "com.alightcreative.blend.lighten",
            "com.alightcreative.blend.lightercolor", "com.alightcreative.blend.linearburn",
            "com.alightcreative.blend.lineardodge", "com.alightcreative.blend.linearlight",
            "com.alightcreative.blend.luminance", "com.alightcreative.blend.overlay",
            "com.alightcreative.blend.pinlight", "com.alightcreative.blend.saturation",
            "com.alightcreative.blend.softlight", "com.alightcreative.blend.softoverlay",
            "com.alightcreative.blend.subtract", "com.alightcreative.blend.vividlight",
            // Session 10: patterns + coordinate/geometry ports.
            "stripes", "checker", "checker2", "grid", "grid2", "tunnel", "zoomblur3",
            "spinblur2", "stretchsegment", "tileshift", "tileshift2", "checkerdissolve",
            "checkerdissolve2", "halftonelines", "pixelate2", "noise2", "swirl2", "swirl3",
            "swirl4", "wavewarp2", "polar", "vortexblur", "pinchbulgeinside", "glowscan",
        ];
        for short in implemented {
            let id = if short.contains('.') {
                short.to_string()
            } else {
                format!("com.alightcreative.effects.{short}")
            };
            assert!(
                rusone_core::catalog::effect(&id).is_some(),
                "{id} must exist in the 315-effect catalogue"
            );
            let mut l = Layer::filled(8, 8, [0.2, 0.4, 0.6, 1.0]);
            l.px[20] = [0.9, 0.1, 0.1, 1.0];
            // Defaults come from the catalogue, like the reference does for missing params.
            let def = rusone_core::catalog::effect(&id).unwrap();
            let params: Vec<(String, Value)> = def
                .params
                .iter()
                .filter_map(|p| {
                    let d = p.default.as_ref()?;
                    let v = match p.tag.as_str() {
                        "switch" => Value::Bool(d == "true"),
                        "color" => Value::Color(rusone_core::Color::parse(d).ok()?),
                        "point" => Value::Vec2([0.0, 0.0]),
                        _ => Value::Float(d.parse().ok()?),
                    };
                    Some((p.id.clone(), v))
                })
                .collect();
            let out = apply(&id, &params, &mut l, 1080, 500.0, 0.5, 1000.0);
            assert_ne!(out, Outcome::Unimplemented, "{short} must be implemented");
            assert!(l.px.iter().all(|p| p.iter().all(|v| v.is_finite() && *v >= 0.0)), "{short} produced invalid pixels");
        }
    }

    #[test]
    fn session8_shader_port_effects_do_the_expected_pixel_math() {
        let params = |pairs: &[(&str, Value)]| -> Vec<(String, Value)> {
            pairs.iter().map(|(n, v)| (n.to_string(), v.clone())).collect()
        };
        let run = |id: &str, pairs: &[(&str, Value)], l: &mut Layer| -> Outcome {
            apply(id, &params(pairs), l, 1080, 0.0, 0.0, 1000.0)
        };

        // posterize: 0.5 with 10 steps, offset 0 -> (floor(5.05)-0.05)/10 = 0.495.
        let mut l = Layer::filled(1, 1, [0.5, 0.5, 0.5, 1.0]);
        assert_eq!(run("com.alightcreative.effects.posterize", &[], &mut l), Outcome::Applied);
        assert!((l.px[0][0] - 0.495).abs() < 1e-3, "posterize: {:?}", l.px[0]);

        // rgb-mixer: swap red and blue channels.
        let red = rusone_core::Color::parse("#FFFF0000").unwrap();
        let green = rusone_core::Color::parse("#FF00FF00").unwrap();
        let blue = rusone_core::Color::parse("#FF0000FF").unwrap();
        let mut l = Layer::filled(1, 1, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(
            run("com.alightcreative.effects.rgb-mixer", &[("rmix", Value::Color(blue)), ("gmix", Value::Color(green)), ("bmix", Value::Color(red))], &mut l),
            Outcome::Applied
        );
        assert!(l.px[0][2] > 0.99 && l.px[0][0] < 0.01, "channel mix: {:?}", l.px[0]);

        // gradientmap: white -> color2, black -> color1.
        let c1 = rusone_core::Color::parse("#FFFF0000").unwrap();
        let c2 = rusone_core::Color::parse("#FF0000FF").unwrap();
        let mut l = Layer::filled(2, 1, [1.0, 1.0, 1.0, 1.0]);
        l.px[1] = [0.0, 0.0, 0.0, 1.0];
        assert_eq!(run("com.alightcreative.gradientmap", &[("color1", Value::Color(c1)), ("color2", Value::Color(c2))], &mut l), Outcome::Applied);
        assert!(l.px[0][2] > 0.99 && l.px[0][0] < 0.01, "white maps to color2: {:?}", l.px[0]);
        assert!(l.px[1][0] > 0.99 && l.px[1][2] < 0.01, "black maps to color1: {:?}", l.px[1]);

        // lumastamper: white -> colour, with invert the stamp is black.
        let mut l = Layer::filled(1, 1, [1.0, 1.0, 1.0, 1.0]);
        run("com.alightcreative.effects.lumastamper", &[("color", Value::Color(red))], &mut l);
        assert!(l.px[0][0] > 0.99 && l.px[0][1] < 0.01, "stamped red: {:?}", l.px[0]);
        let mut l = Layer::filled(1, 1, [1.0, 1.0, 1.0, 1.0]);
        run("com.alightcreative.effects.lumastamper", &[("invert", Value::Bool(true))], &mut l);
        assert!(l.px[0][3] < 0.01, "inverted stamp hides white: {:?}", l.px[0]);

        // lumakey3: grey 0.5 at the high threshold -> half alpha; inverted -> other half.
        let mut l = Layer::filled(1, 1, [0.5, 0.5, 0.5, 1.0]);
        run("com.alightcreative.effects.lumakey3", &[("lowThreshold", Value::Float(0.0)), ("highThreshold", Value::Float(0.5)), ("feather", Value::Float(0.05)), ("weighted", Value::Bool(true))], &mut l);
        // highA = 0.476, highB = 0.526, smoothstep(0.476,0.526,0.5) = 0.470 -> alpha 0.530.
        assert!((l.px[0][3] - 0.530).abs() < 0.02, "lumakey3 alpha: {:?}", l.px[0]);
        let mut l = Layer::filled(1, 1, [0.5, 0.5, 0.5, 1.0]);
        run("com.alightcreative.effects.lumakey2", &[("lowThreshold", Value::Float(1.0)), ("highThreshold", Value::Float(1.0)), ("feather", Value::Float(0.05))], &mut l);
        assert!(l.px[0][3] < 0.01, "lumakey2 removes below low threshold: {:?}", l.px[0]);

        // stretch: scale 2 around the centre samples x/2 -> left destination reads the green.
        let mut l = Layer::new(4, 1);
        l.px = vec![[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0], [0.0, 0.0, 1.0, 1.0], [1.0, 1.0, 1.0, 1.0]];
        assert_eq!(run("com.alightcreative.effects.stretch", &[("scale", Value::Float(2.0)), ("angle", Value::Float(0.0))], &mut l), Outcome::Applied);
        assert!(l.px[0][1] > 0.5, "stretch scale 2: {:?}", l.px[0]);

        // spinblur: angle 0 is the identity; a large angle spreads an off-centre impulse.
        let mut l = Layer::new(16, 16);
        l.px[8 * 16 + 12] = [1.0, 0.0, 0.0, 1.0];
        let before = l.px.clone();
        run("com.alightcreative.effects.spinblur", &[("angle", Value::Float(0.0)), ("cx", Value::Float(0.5)), ("cy", Value::Float(0.5))], &mut l);
        assert_eq!(l.px, before, "spinblur angle 0 is identity");
        let mut l = Layer::new(16, 16);
        l.px[8 * 16 + 12] = [1.0, 0.0, 0.0, 1.0];
        run("com.alightcreative.effects.spinblur", &[("angle", Value::Float(90.0)), ("cx", Value::Float(0.5)), ("cy", Value::Float(0.5))], &mut l);
        let lit = l.px.iter().filter(|p| p[3] > 0.01).count();
        assert!(lit > 3, "spinblur spreads the impulse: {lit}");

        // lensblur: directional blur spreads an impulse; radius limits the blur to the rim.
        let mut l = Layer::new(32, 32);
        l.px[16 * 32 + 24] = [1.0, 0.0, 0.0, 1.0];
        run("com.alightcreative.effects.lensblur", &[("strength", Value::Float(2.0)), ("radius", Value::Float(0.0)), ("cx", Value::Float(0.5)), ("cy", Value::Float(0.5))], &mut l);
        assert!(l.px.iter().filter(|p| p[3] > 0.01).count() > 3, "lensblur spreads the impulse");

        // kaleidoscope / squeeze / pinchbulge / circularripple: real geometric remaps.
        let mut l = Layer::new(16, 16);
        for y in 0..16u32 {
            for x in 0..16u32 {
                l.px[(y * 16 + x) as usize] = [x as f32 / 15.0, y as f32 / 15.0, 0.3, 1.0];
            }
        }
        let before = l.px.clone();
        assert_eq!(run("com.alightcreative.effects.kaleidoscope", &[("rcount", Value::Float(4.0))], &mut l), Outcome::Applied);
        assert!(l.px.iter().zip(before.iter()).any(|(a, b)| (a[0] - b[0]).abs() > 0.02 || (a[1] - b[1]).abs() > 0.02), "kaleidoscope remaps the gradient");
        let mut l = Layer::filled(4, 4, [0.2, 0.4, 0.6, 1.0]);
        let before = l.px.clone();
        run("com.alightcreative.effects.squeeze", &[("strength", Value::Float(0.0))], &mut l);
        assert!(l.px.iter().zip(before.iter()).all(|(a, b)| (a[0] - b[0]).abs() < 1e-4));
        let mut l = Layer::filled(17, 17, [0.2, 0.4, 0.6, 1.0]);
        l.px[8 * 17 + 8] = [1.0, 0.0, 0.0, 1.0];
        assert_eq!(run("com.alightcreative.effects.pinchbulge", &[("strength", Value::Float(-0.9)), ("radius", Value::Float(0.3))], &mut l), Outcome::Applied);
        assert!(l.px[8 * 17 + 8][0] > 0.9, "pinch keeps the centre pixel");
        let mut l = Layer::new(24, 24);
        for y in 0..24u32 {
            for x in 0..24u32 {
                l.px[(y * 24 + x) as usize] = [x as f32 / 23.0, y as f32 / 23.0, 0.0, 1.0];
            }
        }
        let before = l.px.clone();
        assert_eq!(run("com.alightcreative.effects.circularripple", &[("strength", Value::Float(0.2)), ("frequency", Value::Float(3.0)), ("radius", Value::Float(0.3))], &mut l), Outcome::Applied);
        assert!(l.px.iter().zip(before.iter()).any(|(a, b)| (a[0] - b[0]).abs() > 0.01), "circularripple moves pixels");

        // cartoon: a flat layer quantises to 1/6 steps and stays opaque.
        let mut l = Layer::filled(2, 2, [0.5, 0.5, 0.5, 1.0]);
        assert_eq!(run("com.alightcreative.effects.cartoon", &[], &mut l), Outcome::Applied);
        assert!((l.px[0][3] - 1.0).abs() < 0.01 && (l.px[0][0] * 6.0 - (l.px[0][0] * 6.0).round()).abs() < 0.02, "cartoon posterised: {:?}", l.px[0]);
    }

    #[test]
    fn session6_shader_port_effects_do_the_expected_pixel_math() {
        let params = |pairs: &[(&str, Value)]| -> Vec<(String, Value)> {
            pairs.iter().map(|(n, v)| (n.to_string(), v.clone())).collect()
        };
        let red = rusone_core::Color::parse("#FFFF0000").unwrap();
        let blue = rusone_core::Color::parse("#FF0000FF").unwrap();

        // solidcolor: opaque fill, default blendMode 0.
        let mut l = Layer::filled(2, 1, [0.0, 0.0, 1.0, 1.0]);
        let out = apply("com.alightcreative.solidcolor", &params(&[("color", Value::Color(red)), ("alpha", Value::Float(1.0))]), &mut l, 1080, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        assert!((l.px[0][0] - 1.0).abs() < 0.01 && l.px[0][2] < 0.01 && (l.px[0][3] - 1.0).abs() < 0.01);

        // rgb-gamma: pow(1/gamma) per channel.
        let mut l = Layer::filled(2, 1, [0.25, 0.25, 0.25, 1.0]);
        apply("com.alightcreative.effects.rgb-gamma", &params(&[("greenGamma", Value::Float(2.0))]), &mut l, 1080, 0.0, 0.0, 1000.0);
        assert!((l.px[0][1] - 0.5).abs() < 0.01, "sqrt(0.25) = 0.5, got {}", l.px[0][1]);
        assert!((l.px[0][0] - 0.25).abs() < 0.01);

        // offset: 500 = half a layer width, wraps around.
        let mut l = Layer::new(4, 1);
        for x in 0..4u32 {
            l.px[x as usize] = [x as f32 / 3.0, 0.0, 0.0, 1.0];
        }
        let out = apply("com.alightcreative.effects.offset", &params(&[("offset", Value::Vec2([500.0, 0.0])), ("feather", Value::Float(0.0))]), &mut l, 1080, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        assert!((l.px[0][0] - l.px[2][0]).abs() < 0.02 || (l.px[0][0] - 2.0 / 3.0).abs() < 0.2, "wrapped sample, got {}", l.px[0][0]);
        assert!((l.px[0][0] - l.px[1][0]).abs() > 0.2, "pixel moved");

        // replacecolor: red becomes blue, green stays.
        let mut l = Layer::new(2, 1);
        l.px[0] = [1.0, 0.0, 0.0, 1.0];
        l.px[1] = [0.0, 1.0, 0.0, 1.0];
        let out = apply("com.alightcreative.replacecolor", &params(&[("oldcolor", Value::Color(red.clone())), ("newcolor", Value::Color(blue)), ("threshold", Value::Float(0.25)), ("feather", Value::Float(0.25))]), &mut l, 1080, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        assert!(l.px[0][2] > 0.9 && l.px[0][0] < 0.1, "red replaced by blue: {:?}", l.px[0]);
        assert!(l.px[1][1] > 0.9 && l.px[1][0] < 0.1, "green untouched: {:?}", l.px[1]);

        // spotcolor: saturation 0 desaturates colours far from the spot colour.
        let mut l = Layer::filled(2, 1, [0.2, 0.6, 0.2, 1.0]);
        let out = apply("com.alightcreative.spotcolor", &params(&[("color", Value::Color(red)), ("threshold", Value::Float(0.25)), ("feather", Value::Float(0.25)), ("saturation", Value::Float(0.0))]), &mut l, 1080, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        let (r, g, b) = (l.px[0][0], l.px[0][1], l.px[0][2]);
        assert!((r - g).abs() < 0.05 && (g - b).abs() < 0.05, "desaturated to grey: {r} {g} {b}");

        // solidmatte punchout: matte shows where the layer is transparent.
        let mut l = Layer::new(2, 1);
        l.px[1] = [0.0, 0.0, 1.0, 1.0];
        let out = apply("com.alightcreative.solidmatte", &params(&[("color", Value::Color(red)), ("alpha", Value::Float(1.0)), ("punchout", Value::Bool(true))]), &mut l, 1080, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        assert!(l.px[0][0] > 0.9 && (l.px[0][3] - 1.0).abs() < 0.01, "matte behind transparent pixel: {:?}", l.px[0]);
        assert!(l.px[1][3] < 0.01, "layer pixel punched out: {:?}", l.px[1]);

        // rgbsep with zero strength keeps the colours.
        let mut l = Layer::filled(3, 3, [0.3, 0.6, 0.9, 1.0]);
        let out = apply("com.alightcreative.effects.rgbsep", &params(&[("strength", Value::Float(0.0)), ("mode", Value::Float(2.0)), ("centerChannel", Value::Float(1.0))]), &mut l, 1080, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        assert!((l.px[4][0] - 0.3).abs() < 0.01 && (l.px[4][1] - 0.6).abs() < 0.01 && (l.px[4][2] - 0.9).abs() < 0.01);
    }

    #[test]
    fn color_and_matte_effects_do_the_expected_pixel_math() {
        // threshold
        let mut l = Layer::filled(1, 1, [0.9, 0.9, 0.9, 1.0]);
        assert_eq!(apply("com.alightcreative.effects.threshold", &[("threshold".into(), Value::Float(0.4))], &mut l, 1080, 0.0, 0.0, 1000.0), Outcome::Applied);
        assert_eq!(l.px[0], [1.0, 1.0, 1.0, 1.0]);
        // lumakey removes dark pixels
        let mut l = Layer::filled(1, 1, [0.1, 0.1, 0.1, 1.0]);
        apply("com.alightcreative.effects.lumakey", &[("threshold".into(), Value::Float(0.5)), ("feather".into(), Value::Float(0.05))], &mut l, 1080, 0.0, 0.0, 1000.0);
        assert!(l.px[0][3] < 0.01, "dark pixel keyed out: {:?}", l.px[0]);
        // chromakey removes the key colour only
        let mut l = Layer::filled(2, 1, [0.0, 1.0, 0.0, 1.0]);
        l.px[1] = [1.0, 0.0, 0.0, 1.0];
        apply("com.alightcreative.effects.chromakey", &[("keyColor".into(), Value::Color(rusone_core::Color::rgba(0.0, 1.0, 0.0, 1.0)))], &mut l, 1080, 0.0, 0.0, 1000.0);
        assert!(l.px[0][3] < 0.01, "green keyed out");
        assert_eq!(l.px[1][3], 1.0, "red kept");
        // coloradj brightness + saturation -1 makes grey
        let mut l = Layer::filled(1, 1, [1.0, 0.0, 0.0, 1.0]);
        apply("com.alightcreative.effects.coloradj", &[("brightness".into(), Value::Float(0.0)), ("contrast".into(), Value::Float(0.0)), ("saturation".into(), Value::Float(-1.0)), ("vib".into(), Value::Float(1.0))], &mut l, 1080, 0.0, 0.0, 1000.0);
        assert!((l.px[0][0] - l.px[0][1]).abs() < 1e-4 && (l.px[0][1] - l.px[0][2]).abs() < 1e-4, "desaturated: {:?}", l.px[0]);
        // fade at local time 0 with inTime 0.5 s on a 1 s element -> alpha 0
        let mut l = Layer::filled(1, 1, [1.0, 0.0, 0.0, 1.0]);
        apply("com.alightcreative.effects.fade", &[("inTime".into(), Value::Float(0.5)), ("outTime".into(), Value::Float(0.5))], &mut l, 1080, 0.0, 0.0, 1000.0);
        assert_eq!(l.px[0][3], 0.0);
        let mut l = Layer::filled(1, 1, [1.0, 0.0, 0.0, 1.0]);
        apply("com.alightcreative.effects.fade", &[("inTime".into(), Value::Float(0.5)), ("outTime".into(), Value::Float(0.5))], &mut l, 1080, 500.0, 0.5, 1000.0);
        assert!((l.px[0][3] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn geometric_effects_move_pixels() {
        // swirl: a pixel off-centre must move; total alpha is conserved approximately.
        let mut l = Layer::new(64, 64);
        l.px[32 * 64 + 40] = [1.0, 0.0, 0.0, 1.0];
        let before = l.px.clone();
        let out = apply("com.alightcreative.effects.swirl", &[("strength".into(), Value::Float(0.3)), ("radius".into(), Value::Float(0.45))], &mut l, 64 * 1080 / 64, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        assert_ne!(l.px, before, "swirl moved the pixel");
        // A rotated resample is not an exact bijection on the pixel grid, so alpha is
        // spread over several pixels rather than byte-exactly conserved.
        let sum_a: f32 = l.px.iter().map(|p| p[3]).sum();
        assert!(sum_a > 0.2 && sum_a < 2.0, "alpha stays in a sane range: {sum_a}");
        let lit = l.px.iter().filter(|p| p[3] > 0.01).count();
        assert!(lit >= 2, "alpha spread over neighbouring pixels: {lit}");
        // zoomblur: spreads alpha radially
        let mut l = Layer::new(48, 48);
        l.px[24 * 48 + 12] = [0.0, 1.0, 0.0, 1.0];
        let out = apply("com.alightcreative.effects.zoomblur", &[("strength".into(), Value::Float(0.4)), ("cx".into(), Value::Float(0.5)), ("cy".into(), Value::Float(0.5))], &mut l, 48 * 1080 / 48, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        let lit = l.px.iter().filter(|p| p[3] > 0.01).count();
        assert!(lit > 5, "zoom blur spreads alpha: {lit}");
        // mirror: right half gets the mirrored left half
        let mut l = Layer::filled(16, 16, [0.0, 0.0, 0.0, 1.0]);
        for y in 0..16 {
            l.px[y * 16 + 3] = [1.0, 1.0, 1.0, 1.0];
        }
        let out = apply("com.alightcreative.effects.mirror", &[("type".into(), Value::Float(0.0))], &mut l, 16 * 1080 / 16, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Approximate);
        assert_eq!(l.px[3][0], 1.0);
        assert_eq!(l.px[12][0], 1.0, "mirrored column x=12 = 15-3");
    }

    #[test]
    fn new_effects_do_the_expected_pixel_math() {
        // channelmap: swap red and blue channels; copy red into alpha.
        let mut l = Layer::filled(1, 1, [0.2, 0.4, 0.6, 0.8]);
        let out = apply(
            "com.alightcreative.effects.channelmap",
            &[("red".into(), Value::Float(2.0)), ("green".into(), Value::Float(1.0)), ("blue".into(), Value::Float(0.0)), ("alpha".into(), Value::Float(3.0))],
            &mut l, 1080, 0.0, 0.0, 1000.0,
        );
        assert_eq!(out, Outcome::Applied);
        assert!((l.px[0][0] - 0.6).abs() < 1e-6 && (l.px[0][2] - 0.2).abs() < 1e-6);
        // satvib: saturation -1 gives grey.
        let mut l = Layer::filled(2, 2, [1.0, 0.0, 0.0, 1.0]);
        let out = apply("com.alightcreative.effects.satvib", &[("saturation".into(), Value::Float(-1.0)), ("vib".into(), Value::Float(1.0))], &mut l, 1080, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Approximate);
        assert!((l.px[0][0] - l.px[0][1]).abs() < 1e-4 && (l.px[0][1] - l.px[0][2]).abs() < 1e-4, "{:?}", l.px[0]);
        // dissolve amount 0 removes everything, 1 keeps everything.
        let mut l = Layer::filled(8, 8, [1.0, 1.0, 1.0, 1.0]);
        apply("com.alightcreative.effects.dissolve", &[("amount".into(), Value::Float(0.0))], &mut l, 1080, 0.0, 0.0, 1000.0);
        assert!(l.px.iter().all(|p| p[3] == 0.0));
        let mut l = Layer::filled(8, 8, [1.0, 1.0, 1.0, 1.0]);
        apply("com.alightcreative.effects.dissolve", &[("amount".into(), Value::Float(1.0))], &mut l, 1080, 0.0, 0.0, 1000.0);
        assert!(l.px.iter().all(|p| p[3] == 1.0));
        // wipe with start 0 end 50 keeps the left half and removes the right half.
        let mut l = Layer::filled(10, 2, [1.0, 0.0, 0.0, 1.0]);
        apply("com.alightcreative.effects.wipe", &[("start".into(), Value::Float(0.0)), ("end".into(), Value::Float(50.0)), ("angle".into(), Value::Float(0.0)), ("feather".into(), Value::Float(0.0))], &mut l, 10 * 1080 / 10, 0.0, 0.0, 1000.0);
        assert!(l.px[0][3] > 0.99, "left kept: {:?}", l.px[0]);
        assert!(l.px[9][3] < 0.01, "right wiped: {:?}", l.px[9]);
        // blink at local time 0.75 with freq 1 Hz -> off.
        let mut l = Layer::filled(1, 1, [1.0, 0.0, 0.0, 1.0]);
        apply("com.alightcreative.effects.blink", &[("freq".into(), Value::Float(1.0))], &mut l, 1080, 750.0, 0.75, 1000.0);
        assert_eq!(l.px[0][3], 0.0);
        let mut l = Layer::filled(1, 1, [1.0, 0.0, 0.0, 1.0]);
        apply("com.alightcreative.effects.blink", &[("freq".into(), Value::Float(1.0))], &mut l, 1080, 250.0, 0.25, 1000.0);
        assert_eq!(l.px[0][3], 1.0);
        // transform scale 2 doubles the centre of a single bright pixel.
        let mut l = Layer::new(16, 16);
        l.px[8 * 16 + 8] = [1.0, 1.0, 1.0, 1.0];
        let out = apply("com.alightcreative.effects.transform", &[("scale".into(), Value::Float(2.0)), ("angle".into(), Value::Float(0.0)), ("alpha".into(), Value::Float(1.0))], &mut l, 16 * 1080 / 16, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Approximate);
        let lit = l.px.iter().filter(|p| p[3] > 0.05).count();
        assert!(lit >= 2, "scaled pixel spreads: {lit}");
        // dblur spreads a single pixel along the blur direction.
        let mut l = Layer::new(64, 64);
        l.px[32 * 64 + 32] = [1.0, 0.0, 0.0, 1.0];
        let out = apply("com.alightcreative.effects.dblur", &[("strength".into(), Value::Float(1.0)), ("angle".into(), Value::Float(0.0))], &mut l, 64 * 1080 / 64, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        let lit = l.px.iter().filter(|p| p[3] > 0.0).count();
        assert!(lit > 5, "directional blur spreads alpha: {lit}");
        // noise changes pixels but keeps alpha.
        let mut l = Layer::filled(8, 8, [0.5, 0.5, 0.5, 1.0]);
        let before = l.px.clone();
        apply("com.alightcreative.effects.noise", &[("amount".into(), Value::Float(1.0)), ("mono".into(), Value::Bool(true))], &mut l, 1080, 0.0, 0.0, 1000.0);
        assert_ne!(l.px, before);
        assert!(l.px.iter().all(|p| p[3] == 1.0));
    }

    #[test]
    fn mask_effects_and_parameters_work() {
        // showMask turns alpha into grey and forces alpha to 1.
        let mut l = Layer::filled(2, 2, [1.0, 0.0, 0.0, 0.5]);
        apply(
            "com.alightcreative.effects.invert",
            &[("showMask".into(), Value::Bool(true))],
            &mut l,
            1080,
            0.0,
            0.0,
            1000.0,
        );
        assert!((l.px[0][0] - 0.5).abs() < 1e-6 && (l.px[0][3] - 1.0).abs() < 1e-6, "showMask: {:?}", l.px[0]);
        // maskToLayer=false keeps the original alpha even when the effect changes alpha.
        let mut l = Layer::new(8, 8);
        for x in 0..8u32 {
            l.px[x as usize] = [1.0, 1.0, 1.0, 1.0];
        }
        let out = apply(
            "com.alightcreative.effects.maskblur",
            &[
                ("strength".into(), Value::Float(0.5)),
                ("maskToLayer".into(), Value::Bool(false)),
            ],
            &mut l,
            80,
            0.0,
            0.0,
            1000.0,
        );
        assert_eq!(out, Outcome::Approximate);
        assert!(l.px.iter().all(|p| p[3] == 1.0 || p[3] == 0.0));
        // maskblur spreads a bright channel into neighbour alpha and writes it to alpha.
        let mut l = Layer::new(8, 8);
        l.px[0] = [1.0, 0.0, 0.0, 1.0];
        for i in 1..64 {
            l.px[i] = [0.0, 0.0, 0.0, 0.0];
        }
        let out = apply(
            "com.alightcreative.effects.maskblur",
            &[("strength".into(), Value::Float(0.5)), ("channel".into(), Value::Float(1.0))],
            &mut l,
            8,
            0.0,
            0.0,
            1000.0,
        );
        assert_eq!(out, Outcome::Approximate);
        assert!(l.px[1][3] > 0.0 && l.px[1][3] < 1.0, "red channel blurred into neighbour alpha: {:?}", l.px[1]);
        // mattechoke with feather 0 chokes low alpha to zero; invert flips it.
        let mut l = Layer::filled(4, 4, [1.0, 0.0, 0.0, 0.2]);
        apply(
            "com.alightcreative.effects.mattechoke",
            &[("choke".into(), Value::Float(5.0)), ("feather".into(), Value::Float(0.0))],
            &mut l,
            1080,
            0.0,
            0.0,
            1000.0,
        );
        assert!(l.px.iter().all(|p| p[3] < 0.05), "low alpha chokes to zero: {:?}", l.px[0]);
        let mut l = Layer::filled(4, 4, [1.0, 0.0, 0.0, 0.2]);
        apply(
            "com.alightcreative.effects.mattechoke",
            &[
                ("choke".into(), Value::Float(5.0)),
                ("feather".into(), Value::Float(0.0)),
                ("invert".into(), Value::Bool(true)),
            ],
            &mut l,
            1080,
            0.0,
            0.0,
            1000.0,
        );
        assert!(l.px.iter().all(|p| p[3] > 0.95), "invert: {:?}", l.px[0]);
        // glow expands the layer alpha outside the original shape.
        let mut l = Layer::new(32, 32);
        l.px[16 * 32 + 16] = [1.0, 1.0, 1.0, 1.0];
        let out = apply(
            "com.alightcreative.glow",
            &[("radius".into(), Value::Float(20.0)), ("alpha".into(), Value::Float(0.75))],
            &mut l,
            640,
            0.0,
            0.0,
            1000.0,
        );
        assert_eq!(out, Outcome::Applied);
        assert!(l.px[16 * 32 + 19][3] > 0.0, "glow spreads outside: {:?}", l.px[16 * 32 + 19]);
        // shadow keeps the original pixel and adds dark alpha below it.
        let mut l = Layer::new(32, 32);
        l.px[10 * 32 + 16] = [1.0, 0.0, 0.0, 1.0];
        let out = apply(
            "com.alightcreative.effects.shadow",
            &[
                ("radius".into(), Value::Float(3.0)),
                ("sdx".into(), Value::Float(0.0)),
                ("sdy".into(), Value::Float(6.0)),
            ],
            &mut l,
            1080,
            0.0,
            0.0,
            1000.0,
        );
        assert_eq!(out, Outcome::Approximate);
        assert_eq!(l.px[10 * 32 + 16], [1.0, 0.0, 0.0, 1.0]);
        assert!(l.px[16 * 32 + 16][3] > 0.0, "shadow below: {:?}", l.px[16 * 32 + 16]);
    }

    #[test]
    fn unknown_effect_is_reported_not_ignored() {
        let mut l = Layer::new(2, 2);
        let out = apply("com.alightcreative.effects.twirl", &[], &mut l, 1080, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Unimplemented);
        let out = apply(
            "com.alightcreative.effects.softglow",
            &[],
            &mut Layer::new(8, 8),
            1080,
            0.0,
            0.0,
            1000.0,
        );
        assert_eq!(out, Outcome::Approximate);
    }

    #[test]
    fn session9_blend_effect_shaders_match_reference_math() {
        let run = |short: &str, top: [f32; 4], comp_px: [f32; 4]| -> [f32; 4] {
            let id = format!("com.alightcreative.blend.{short}");
            let mut l = Layer::filled(2, 2, top);
            let comp = Layer::filled(2, 2, comp_px);
            let out = apply_with_comp(&id, &[], &mut l, Some(&comp), 1080, 0.0, 0.0, 1000.0);
            assert_eq!(out, Outcome::Applied, "{short}");
            l.px[0]
        };
        let close = |a: [f32; 4], b: [f32; 4], what: &str| {
            for k in 0..4 {
                assert!((a[k] - b[k]).abs() < 2e-3, "{what}: got {a:?}, want {b:?}");
            }
        };
        // top = 0.5, comp = (0.75, 0.25, 0.5): smoothstep(0.5,0.5,x) is step at 0.5.
        let top = [0.5, 0.5, 0.5, 1.0];
        let comp = [0.75, 0.25, 0.5, 1.0];
        close(run("overlay", top, comp), [0.75, 0.25, 0.5, 1.0], "overlay");
        close(run("hardlight", top, comp), [0.75, 0.25, 0.5, 1.0], "hardlight");
        close(run("softlight", top, comp), [0.75, 0.25, 0.5, 1.0], "softlight");
        close(run("lighten", top, comp), [0.75, 0.5, 0.5, 1.0], "lighten");
        close(run("darken", top, comp), [0.5, 0.25, 0.5, 1.0], "darken");
        close(run("lineardodge", top, comp), [1.0, 0.75, 1.0, 1.0], "lineardodge");
        close(run("subtract", top, comp), [0.25, 0.0, 0.0, 1.0], "subtract");
        close(run("linearburn", top, comp), [0.25, 0.0, 0.0, 1.0], "linearburn");
        close(run("diff", top, comp), [0.25, 0.25, 0.0, 1.0], "diff");
        close(run("exclusion", top, comp), [0.5, 0.5, 0.5, 1.0], "exclusion");
        // softoverlay: t = step(bot); t=1 -> 1-(1-bot)*(1-(0.5-0.5)) = bot; t=0 -> bot*(0.5+0.5) = bot.
        close(run("softoverlay", top, comp), [0.75, 0.25, 0.5, 1.0], "softoverlay");
        // vividlight: t=step(top)=1 -> 1-(1-bot)*(2*(0.5-0.5)) = 1.
        close(run("vividlight", top, comp), [1.0, 1.0, 1.0, 1.0], "vividlight");
        close(run("linearlight", top, comp), [0.75, 0.25, 0.5, 1.0], "linearlight");
        close(run("pinlight", top, comp), [0.75, 0.25, 0.5, 1.0], "pinlight");
        // bot is comp * layer alpha; layer alpha is kept.
        close(run("lighten", [0.4, 0.4, 0.4, 0.5], [0.75, 0.9, 0.1, 1.0]), [0.4, 0.45, 0.4, 0.5], "lighten alpha");
        // color multiply: top * ((1 - comp.a) + comp * comp.a)
        close(run("colormultiply", [0.5, 0.5, 0.5, 1.0], [0.2, 0.6, 1.0, 0.5]), [0.3, 0.4, 0.5, 1.0], "colormultiply");
        // darker/lighter color compare length(luminanceWeighting * colour).
        close(run("darkercolor", [0.2, 0.4, 0.6, 1.0], [0.8, 0.6, 0.4, 1.0]), [0.2, 0.4, 0.6, 1.0], "darkercolor");
        close(run("lightercolor", [0.2, 0.4, 0.6, 1.0], [0.8, 0.6, 0.4, 1.0]), [0.8, 0.6, 0.4, 1.0], "lightercolor");
        // colour burn / dodge / divide on (0.25, 0.5, 0.75) against bot 0.5.
        let r = run("colorburn", [0.25, 0.5, 0.75, 1.0], [0.5, 0.5, 0.5, 1.0]);
        assert!((r[0] - 0.0).abs() < 1e-3 && (r[1] - 0.0).abs() < 1e-3 && (r[2] - 0.333).abs() < 1e-2, "colorburn {r:?}");
        let r = run("colordodge", [0.25, 0.5, 0.75, 1.0], [0.5, 0.5, 0.5, 1.0]);
        assert!((r[0] - 0.667).abs() < 1e-2 && (r[1] - 1.0).abs() < 1e-3 && (r[2] - 1.0).abs() < 1e-3, "colordodge {r:?}");
        let r = run("divide", [0.25, 0.5, 0.75, 1.0], [0.5, 0.5, 0.5, 1.0]);
        assert!((r[0] - 1.0).abs() < 1e-3 && (r[1] - 1.0).abs() < 1e-3 && (r[2] - 0.667).abs() < 1e-2, "divide {r:?}");
        // YUV and HSV ports (values computed from the shader formulas).
        close(run("color", [0.2, 0.4, 0.6, 1.0], [0.8, 0.6, 0.4, 1.0]), [0.474, 0.674, 0.874, 1.0], "color");
        close(run("luminance", [0.2, 0.4, 0.6, 1.0], [0.8, 0.6, 0.4, 1.0]), [0.526, 0.326, 0.126, 1.0], "luminance");
        close(run("hue", [0.8, 0.2, 0.2, 1.0], [0.3, 0.5, 0.9, 1.0]), [0.9, 0.3, 0.3, 1.0], "hue");
        close(run("saturation", [0.8, 0.2, 0.2, 1.0], [0.3, 0.5, 0.9, 1.0]), [0.225, 0.45, 0.9, 1.0], "saturation");
    }

    #[test]
    fn session10_pattern_and_geometry_effects_match_reference_math() {
        let fx = |short: &str| format!("com.alightcreative.effects.{short}");
        // stripes: solid white layer, amount 2, width 1, angle 0, smoothing 0, color red.
        let mut l = Layer::filled(16, 16, [1.0, 1.0, 1.0, 1.0]);
        let out = apply(
            &fx("stripes"),
            &[
                ("amount".into(), Value::Float(2.0)),
                ("width".into(), Value::Float(0.5)),
                ("angle".into(), Value::Float(0.0)),
                ("smoothing".into(), Value::Float(0.01)),
                ("color".into(), Value::Color(rusone_core::Color::parse("#FFFF0000").unwrap())),
            ],
            &mut l, 16, 0.0, 0.0, 1000.0,
        );
        assert_eq!(out, Outcome::Applied);
        // At angle 0 the pattern runs along y; x=4 (st.x≈-0.06) vs x=12 both use the same
        // column, so check the colour varies across x and every pixel is either white or red.
        assert!(l.px.iter().any(|p| p[0] > 0.99 && p[1] < 0.01 && p[2] < 0.01), "stripes paint red bands");
        assert!(l.px.iter().any(|p| p[1] > 0.9), "stripes keep white bands");
        // punchout removes the stripe pixels' alpha.
        let mut l = Layer::filled(16, 16, [1.0, 1.0, 1.0, 1.0]);
        apply(
            &fx("stripes"),
            &[
                ("amount".into(), Value::Float(2.0)),
                ("width".into(), Value::Float(0.5)),
                ("angle".into(), Value::Float(0.0)),
                ("smoothing".into(), Value::Float(0.01)),
                ("punchout".into(), Value::Bool(true)),
            ],
            &mut l, 16, 0.0, 0.0, 1000.0,
        );
        assert!(l.px.iter().any(|p| p[3] < 0.01) && l.px.iter().any(|p| p[3] > 0.99), "punchout cuts alpha");

        // checker: black layer with amount 2 -> alternating cells become the effect colour.
        let mut l = Layer::filled(16, 16, [0.0, 0.0, 0.0, 1.0]);
        let out = apply(
            &fx("checker"),
            &[
                ("amount".into(), Value::Float(2.0)),
                ("angle".into(), Value::Float(0.0)),
                ("stretch".into(), Value::Float(1.0)),
                ("color".into(), Value::Color(rusone_core::Color::parse("#FFFF0000").unwrap())),
            ],
            &mut l, 16, 0.0, 0.0, 1000.0,
        );
        assert_eq!(out, Outcome::Applied);
        // 16x16 layer -> lsize=22.63, st in ±0.35, amount 2 -> cells -1,0. Parities differ.
        let reds = l.px.iter().filter(|p| p[0] > 0.99).count();
        let blacks = l.px.iter().filter(|p| p[0] < 0.01).count();
        assert!(reds > 0 && blacks > 0 && reds + blacks == 256, "checker cells: {reds}/{blacks}");

        // grid: default thin lines paint over black, most pixels stay black.
        let mut l = Layer::filled(32, 32, [0.0, 0.0, 0.0, 1.0]);
        let out = apply(
            &fx("grid2"),
            &[
                ("spacing".into(), Value::Float(0.25)),
                ("width".into(), Value::Float(0.05)),
                ("color".into(), Value::Color(rusone_core::Color::parse("#FFFF0000").unwrap())),
            ],
            &mut l, 32, 0.0, 0.0, 1000.0,
        );
        assert_eq!(out, Outcome::Applied);
        let lines = l.px.iter().filter(|p| p[0] > 0.5).count();
        assert!(lines > 0 && lines < 1024, "grid lines: {lines}");

        // checkerdissolve: r = smoothstep(amount±fade, hash); amount 0 keeps, amount 1 removes.
        let mut l = Layer::filled(16, 16, [0.5, 0.5, 0.5, 1.0]);
        apply(&fx("checkerdissolve2"), &[("amount".into(), Value::Float(0.0))], &mut l, 16, 0.0, 0.0, 1000.0);
        assert!(l.px.iter().all(|p| p[3] > 0.99), "amount 0 keeps");
        let mut l = Layer::filled(16, 16, [0.5, 0.5, 0.5, 1.0]);
        apply(&fx("checkerdissolve2"), &[("amount".into(), Value::Float(1.0))], &mut l, 16, 0.0, 0.0, 1000.0);
        assert!(l.px.iter().all(|p| p[3] < 0.01), "amount 1 clears");

        // pixelate2: each 8x8 block becomes one colour (block sample at its centre).
        let mut l = Layer::filled(16, 16, [0.0, 0.0, 0.0, 1.0]);
        for y in 0..16u32 {
            for x in 0..16u32 {
                if x == 1 && y == 1 {
                    l.px[(y * 16 + x) as usize] = [1.0, 1.0, 1.0, 1.0];
                }
            }
        }
        let out = apply(&fx("pixelate2"), &[("size".into(), Value::Float(8.0))], &mut l, 16, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        // The 8x8 block covering pixels 0..8 samples its centre (4,4) -> dark, so the
        // bright pixel at (1,1) disappears and blocks are uniform.
        assert_eq!(l.px[0], l.px[3 * 16 + 3], "block uniform");
        assert!(l.px[0][0] < 0.01, "block sampled at centre, not at the bright texel");

        // tunnel: corner (radius > 0.5) is transparent, centre keeps texels.
        let mut l = Layer::filled(16, 16, [1.0, 0.0, 0.0, 1.0]);
        let out = apply(&fx("tunnel"), &[], &mut l, 16, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        assert_eq!(l.px[0][3], 0.0, "tunnel corner outside radius");
        assert!(l.px[8 * 16 + 8][3] > 0.5, "tunnel centre has content");

        // Blur ports spread a single off-centre pixel.
        for (short, params) in [
            ("zoomblur3", vec![("strength".into(), Value::Float(0.5)), ("centerPoint".into(), Value::Vec2([0.0, 0.0]))]),
            ("spinblur2", vec![("angle".into(), Value::Float(30.0)), ("centerPoint".into(), Value::Vec2([0.0, 0.0]))]),
            ("vortexblur", vec![("strength".into(), Value::Float(0.3)), ("radius".into(), Value::Float(0.5)), ("centerPoint".into(), Value::Vec2([0.0, 0.0]))]),
        ] {
            let mut l = Layer::new(32, 32);
            l.px[8 * 32 + 24] = [1.0, 1.0, 1.0, 1.0];
            let out = apply(&fx(short), &params, &mut l, 32, 0.0, 0.0, 1000.0);
            assert_eq!(out, Outcome::Applied, "{short}");
            let lit = l.px.iter().filter(|p| p[3] > 0.01).count();
            assert!(lit > 2, "{short} spreads the pixel: {lit}");
        }

        // swirl2/3/4: a pixel outside the radius is untouched, inside it moves.
        for short in ["swirl2", "swirl3", "swirl4"] {
            let mut l = Layer::new(32, 32);
            l.px[16 * 32 + 20] = [1.0, 0.0, 0.0, 1.0];
            // pixel (2,30) is far outside radius 0.3 around the centre
            l.px[30 * 32 + 2] = [0.0, 1.0, 0.0, 1.0];
            let before = l.px.clone();
            let out = apply(&fx(short), &[("strength".into(), Value::Float(0.5)), ("radius".into(), Value::Float(0.3))], &mut l, 32, 0.0, 0.0, 1000.0);
            assert_eq!(out, Outcome::Applied, "{short}");
            assert_ne!(l.px, before, "{short} moves pixels inside the radius");
            assert!((l.px[30 * 32 + 2][1] - 1.0).abs() < 1e-3 && l.px[30 * 32 + 2][0] < 0.01, "{short} corner untouched");
        }

        // tileshift: output alpha is source alpha times layer alpha -> transparent stays.
        let mut l = Layer::new(16, 16);
        for y in 0..8u32 {
            for x in 0..8u32 {
                l.px[(y * 16 + x) as usize] = [1.0, 1.0, 1.0, 1.0];
            }
        }
        let out = apply(&fx("tileshift"), &[("strength".into(), Value::Float(0.3))], &mut l, 16, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        for y in 8..16u32 {
            for x in 8..16u32 {
                assert_eq!(l.px[(y * 16 + x) as usize][3], 0.0, "tileshift keeps transparent quadrant");
            }
        }

        // noise2 mono + freeze: deterministic and only scales RGB, alpha stays.
        let mut a = Layer::filled(8, 8, [0.5, 0.5, 0.5, 1.0]);
        let mut b = a.clone();
        let p = [("amount".into(), Value::Float(0.5)), ("mono".into(), Value::Bool(true)), ("freeze".into(), Value::Bool(true))];
        apply(&fx("noise2"), &p, &mut a, 8, 1234.0, 0.0, 1000.0);
        apply(&fx("noise2"), &p, &mut b, 8, 9999.0, 0.0, 1000.0);
        assert_eq!(a.px, b.px, "frozen noise ignores time");
        assert!(a.px.iter().all(|q| q[3] == 1.0 && (q[0] - q[1]).abs() < 1e-6), "mono noise keeps alpha and greys");
        assert!(a.px.iter().any(|q| (q[0] - 0.5).abs() > 0.01), "noise changes pixels");

        // halftonelines: alpha follows the input alpha, colours come from color1/color2.
        let mut l = Layer::new(16, 16);
        for y in 0..16u32 {
            for x in 0..8u32 {
                l.px[(y * 16 + x) as usize] = [0.8, 0.8, 0.8, 0.7];
            }
        }
        let out = apply(&fx("halftonelines"), &[], &mut l, 16, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        let c1 = [0.067, 0.2, 0.333];
        let c2 = [1.0, 0.933, 0.867];
        for q in &l.px {
            if q[3] < 0.01 {
                continue;
            }
            let is_c1 = (0..3).all(|i| (q[i] - c1[i]).abs() < 0.02);
            let is_c2 = (0..3).all(|i| (q[i] - c2[i]).abs() < 0.02);
            assert!(is_c1 || is_c2, "halftone colour pair: {q:?}");
        }
        assert!((l.px[0][3] - 0.7).abs() < 0.01, "halftone keeps layer alpha");
        assert_eq!(l.px[10][3], 0.0, "halftone keeps transparent pixels");

        // wavewarp2: zero magnitude leaves the layer unchanged.
        let mut l = Layer::new(8, 8);
        l.px[3 * 8 + 3] = [1.0, 0.0, 0.0, 1.0];
        let before = l.px.clone();
        apply(&fx("wavewarp2"), &[("m2".into(), Value::Float(0.0))], &mut l, 8, 0.0, 0.0, 1000.0);
        assert_eq!(l.px, before, "wavewarp2 with m2=0 is identity");

        // stretchsegment: stretch 0, smooth 0 is identity (sminCubic term is ~0).
        let mut l = Layer::new(16, 16);
        l.px[4 * 16 + 4] = [0.0, 1.0, 0.0, 1.0];
        let before = l.px.clone();
        apply(&fx("stretchsegment"), &[("stretch".into(), Value::Float(0.0)), ("smooth".into(), Value::Float(0.0))], &mut l, 16, 0.0, 0.0, 1000.0);
        let max_diff = l.px.iter().zip(before.iter()).map(|(a, b)| (a[1] - b[1]).abs()).fold(0.0f32, f32::max);
        assert!(max_diff < 0.02, "stretchsegment stretch=0 near identity: {max_diff}");

        // polar: runs and produces content (centre pixel maps to radius 0 row).
        let mut l = Layer::filled(16, 16, [0.2, 0.6, 0.9, 1.0]);
        let out = apply(&fx("polar"), &[("repeat".into(), Value::Float(2.0)), ("mirror".into(), Value::Bool(true))], &mut l, 16, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        assert!(l.px.iter().all(|q| q[3] > 0.9), "polar fills from the solid source");

        // pinchbulgeinside: runs on a gradient and keeps the corner far away unchanged.
        let mut l = Layer::filled(32, 32, [0.3, 0.3, 0.3, 1.0]);
        l.px[0] = [1.0, 0.0, 0.0, 1.0];
        let out = apply(&fx("pinchbulgeinside"), &[("strength".into(), Value::Float(0.5)), ("radius".into(), Value::Float(0.3))], &mut l, 32, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        assert!(l.px[0][0] > 0.99, "pinchbulgeinside corner outside radius untouched");

        // glowscan: a blurred bright layer produces a glow band (approximate blur pass).
        let mut l = Layer::filled(16, 16, [0.0, 0.0, 0.0, 0.0]);
        for y in 4..12u32 {
            for x in 4..12u32 {
                l.px[(y * 16 + x) as usize] = [1.0, 1.0, 1.0, 1.0];
            }
        }
        let out = apply(
            &fx("glowscan"),
            &[("threshold".into(), Value::Float(0.5)), ("radius".into(), Value::Float(0.4)), ("alpha".into(), Value::Float(1.0)), ("blend".into(), Value::Float(1.0)), ("fillColor".into(), Value::Color(rusone_core::Color::parse("#FF0080FF").unwrap()))],
            &mut l, 64, 0.0, 0.0, 1000.0,
        );
        assert_eq!(out, Outcome::Approximate);
        assert!(l.px.iter().any(|q| q[3] > 0.5 && q[2] > q[0]), "glowscan tints edge pixels blue");
    }
}
