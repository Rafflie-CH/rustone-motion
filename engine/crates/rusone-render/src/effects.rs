//! CPU effect implementations.
//!
//! Each implemented effect is a real pixel operation on the layer buffer. Effects that are
//! not implemented return `Outcome::Unimplemented` and the renderer records them in
//! `RenderReport::unimplemented_effects`; nothing is silently skipped.
//!
//! Implemented ids: gaussianblur, brightcont2, invert, exposure, mosaic, pixelate,
//! sharpen, noise3, vignette, softglow (approximate). `lift` is handled by the renderer
//! because it reads the composite below the layer.

use crate::Layer;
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
fn box_blur(layer: &mut Layer, radius: i32) {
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

/// Apply one effect to the layer. `out_w` is the output frame width, used to scale
/// pixel-space parameters that the reference defines relative to the canvas.
pub fn apply(id: &str, params: &[(String, Value)], layer: &mut Layer, out_w: u32, time_ms: f32) -> Outcome {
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
        _ => Outcome::Unimplemented,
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
        );
        assert!((l.px[0][0] - 0.75).abs() < 1e-5);
        let mut l = Layer::filled(2, 2, [0.75, 0.25, 0.5, 1.0]);
        apply("com.alightcreative.effects.invert", &[], &mut l, 1080, 0.0);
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
        );
        assert_eq!(out, Outcome::Applied);
        for i in 0..16 {
            assert!((l.px[i][0] - 0.5).abs() < 1e-5, "2x2 block averaged: {:?}", l.px[i]);
        }
    }

    #[test]
    fn unknown_effect_is_reported_not_ignored() {
        let mut l = Layer::new(2, 2);
        let out = apply("com.alightcreative.effects.twirl", &[], &mut l, 1080, 0.0);
        assert_eq!(out, Outcome::Unimplemented);
        let out = apply(
            "com.alightcreative.effects.softglow",
            &[],
            &mut Layer::new(8, 8),
            1080,
            0.0,
        );
        assert_eq!(out, Outcome::Approximate);
    }
}
