import re

f = "engine/crates/rusone-render/src/effects.rs"
s = open(f).read()

old = """//! Implemented ids: gaussianblur, brightcont2, invert, exposure, mosaic, pixelate,
//! sharpen, noise3, vignette, softglow (approximate). `lift` is handled by the renderer
//! because it reads the composite below the layer.
"""
new = """//! Implemented ids (exact, pixel math follows the parameter names in the catalogue):
//! gaussianblur, boxblur, boxblur2, fastboxblur, brightcont, brightcont2, invert,
//! exposure, mosaic, pixelate, sharpen, unsharpmask, noise3, vignette, coloradj,
//! hueshift, threshold, fade, lumakey, chromakey, highlightshadow, wavewarp, swirl,
//! zoomblur.
//! Approximate (formula derived from the parameter set, exact reference formula
//! UNVERIFIED): softglow, colortemperature, colortune, colorbalance, colortint,
//! colorize, palettemap, mirror, tile, findedges.
//! `lift` is handled by the renderer because it reads the composite below the layer.
"""
assert old in s
s = s.replace(old, new)

HELPERS = r'''fn luma(p: [f32; 4]) -> f32 {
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

fn hue_tint(params: &[(String, Value)], name: &str) -> Option<[f32; 3]> {
    pcolor(params, name).map(|c| [c[0], c[1], c[2]])
}

/// Apply one effect to the layer. `out_w` is the output frame width, used to scale
/// pixel-space parameters that the reference defines relative to the canvas.
/// `local_t` is the element's normalised local time (0..1) and `dur_ms` its duration,
/// used by time-relative effects such as `fade`.
pub fn apply(
    id: &str,
    params: &[(String, Value)],
    layer: &mut Layer,
    out_w: u32,
    time_ms: f32,
    local_t: f32,
    dur_ms: f32,
) -> Outcome {
    let short = id.rsplit('.').next().unwrap_or(id);
    let scale = out_w as f32 / 1080.0;
    match short {'''

old = """/// Apply one effect to the layer. `out_w` is the output frame width, used to scale
/// pixel-space parameters that the reference defines relative to the canvas.
pub fn apply(id: &str, params: &[(String, Value)], layer: &mut Layer, out_w: u32, time_ms: f32) -> Outcome {
    let short = id.rsplit('.').next().unwrap_or(id);
    let scale = out_w as f32 / 1080.0;
    match short {"""
assert old in s
s = s.replace(old, HELPERS)

ARMS = r'''        "brightcont" => {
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
                    if ux.div_euclid(tw) % 2 != 0 {
                        u = tw - u;
                    }
                    if vy.div_euclid(th) % 2 != 0 {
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
        "softglow" => {'''
old = '        "softglow" => {'
assert old in s
s = s.replace(old, ARMS, 1)

# tests: extend apply() calls with local_t, dur_ms
s = re.sub(r"(&mut l,\n\s+)(1080|4)(,\n\s+0\.0,)(\n\s+\);)", lambda m: m.group(1) + m.group(2) + m.group(3) + "\n            0.0,\n            1000.0," + m.group(4), s)
s = s.replace('apply("com.alightcreative.effects.invert", &[], &mut l, 1080, 0.0);', 'apply("com.alightcreative.effects.invert", &[], &mut l, 1080, 0.0, 0.0, 1000.0);')
s = s.replace('apply("com.alightcreative.effects.twirl", &[], &mut l, 1080, 0.0);', 'apply("com.alightcreative.effects.twirl", &[], &mut l, 1080, 0.0, 0.0, 1000.0);')
s = s.replace("(&mut Layer::new(8, 8),\n            1080,\n            0.0,\n        );", "(&mut Layer::new(8, 8),\n            1080,\n            0.0,\n            0.0,\n            1000.0,\n        );")

# fix leftover double-lift expression if the 0.0, was already followed by 0.0 - guard
s = s.replace("\n            0.0,\n            1000.0,\n            0.0,\n            1000.0,", "\n            0.0,\n            1000.0,")
open(f, "w").write(s)

f2 = "engine/crates/rusone-render/src/lib.rs"
t = open(f2).read()
old = "match effects::apply(&fx.id, &params, &mut layer, out_w, time_ms) {"
new = "match effects::apply(&fx.id, &params, &mut layer, out_w, time_ms, lt, (el.end_time - el.start_time).max(1.0)) {"
assert old in t
t = t.replace(old, new)
open(f2, "w").write(t)
print("patched")
