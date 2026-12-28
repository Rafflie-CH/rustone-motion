//! Blend modes.
//!
//! The 29 ids follow the reference list in `reference/am-xml-schema/reference/blend-modes.md`
//! (extracted from the reference app's `BlendingMode`). Separable modes use the W3C
//! Compositing and Blending formulas on straight (non-premultiplied) RGB in `[0,1]`.
//! Modes marked `UNVERIFIED` have no public formula; their behaviour is our own
//! approximation and is documented in `PROJECT_FORMAT.md`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BlendMode {
    Normal,
    Multiply,
    Screen,
    Mask,
    ClippingMask,
    Exclude,
    Diff,
    Exclusion,
    Lighten,
    Darken,
    DarkerColor,
    ColorBurn,
    LinearBurn,
    ColorDodge,
    LinearDodge,
    Overlay,
    SoftLight,
    HardLight,
    SoftOverlay,
    VividLight,
    LinearLight,
    PinLight,
    Hue,
    Saturation,
    Color,
    Luminance,
    Subtract,
    Divide,
    LighterColor,
}

impl Default for BlendMode {
    fn default() -> Self {
        BlendMode::Normal
    }
}

impl BlendMode {
    pub fn parse(id: &str) -> Option<BlendMode> {
        Some(match id.trim() {
            "normal" => BlendMode::Normal,
            "multiply" => BlendMode::Multiply,
            "screen" => BlendMode::Screen,
            "mask" => BlendMode::Mask,
            "clipping-mask" => BlendMode::ClippingMask,
            "exclude" => BlendMode::Exclude,
            "diff" | "difference" => BlendMode::Diff,
            "exclusion" => BlendMode::Exclusion,
            "lighten" => BlendMode::Lighten,
            "darken" => BlendMode::Darken,
            "darker-color" => BlendMode::DarkerColor,
            "color-burn" => BlendMode::ColorBurn,
            "linear-burn" => BlendMode::LinearBurn,
            "color-dodge" => BlendMode::ColorDodge,
            "linear-dodge" => BlendMode::LinearDodge,
            "overlay" => BlendMode::Overlay,
            "soft-light" => BlendMode::SoftLight,
            "hard-light" => BlendMode::HardLight,
            "soft-overlay" => BlendMode::SoftOverlay,
            "vivid-light" => BlendMode::VividLight,
            "linear-light" => BlendMode::LinearLight,
            "pin-light" => BlendMode::PinLight,
            "hue" => BlendMode::Hue,
            "saturation" => BlendMode::Saturation,
            "color" => BlendMode::Color,
            "luminance" => BlendMode::Luminance,
            "subtract" => BlendMode::Subtract,
            "divide" => BlendMode::Divide,
            "lighter-color" => BlendMode::LighterColor,
            _ => return None,
        })
    }

    pub fn id(self) -> &'static str {
        match self {
            BlendMode::Normal => "normal",
            BlendMode::Multiply => "multiply",
            BlendMode::Screen => "screen",
            BlendMode::Mask => "mask",
            BlendMode::ClippingMask => "clipping-mask",
            BlendMode::Exclude => "exclude",
            BlendMode::Diff => "diff",
            BlendMode::Exclusion => "exclusion",
            BlendMode::Lighten => "lighten",
            BlendMode::Darken => "darken",
            BlendMode::DarkerColor => "darker-color",
            BlendMode::ColorBurn => "color-burn",
            BlendMode::LinearBurn => "linear-burn",
            BlendMode::ColorDodge => "color-dodge",
            BlendMode::LinearDodge => "linear-dodge",
            BlendMode::Overlay => "overlay",
            BlendMode::SoftLight => "soft-light",
            BlendMode::HardLight => "hard-light",
            BlendMode::SoftOverlay => "soft-overlay",
            BlendMode::VividLight => "vivid-light",
            BlendMode::LinearLight => "linear-light",
            BlendMode::PinLight => "pin-light",
            BlendMode::Hue => "hue",
            BlendMode::Saturation => "saturation",
            BlendMode::Color => "color",
            BlendMode::Luminance => "luminance",
            BlendMode::Subtract => "subtract",
            BlendMode::Divide => "divide",
            BlendMode::LighterColor => "lighter-color",
        }
    }

    pub fn all() -> &'static [BlendMode] {
        &[
            BlendMode::Normal,
            BlendMode::Multiply,
            BlendMode::Screen,
            BlendMode::Mask,
            BlendMode::ClippingMask,
            BlendMode::Exclude,
            BlendMode::Diff,
            BlendMode::Exclusion,
            BlendMode::Lighten,
            BlendMode::Darken,
            BlendMode::DarkerColor,
            BlendMode::ColorBurn,
            BlendMode::LinearBurn,
            BlendMode::ColorDodge,
            BlendMode::LinearDodge,
            BlendMode::Overlay,
            BlendMode::SoftLight,
            BlendMode::HardLight,
            BlendMode::SoftOverlay,
            BlendMode::VividLight,
            BlendMode::LinearLight,
            BlendMode::PinLight,
            BlendMode::Hue,
            BlendMode::Saturation,
            BlendMode::Color,
            BlendMode::Luminance,
            BlendMode::Subtract,
            BlendMode::Divide,
            BlendMode::LighterColor,
        ]
    }

    /// True for modes that only restrict coverage (no colour blend function).
    pub fn is_compositing_only(self) -> bool {
        matches!(self, BlendMode::Mask | BlendMode::ClippingMask | BlendMode::Exclude)
    }
}

fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

fn multiply(cb: f32, cs: f32) -> f32 {
    cb * cs
}
fn screen(cb: f32, cs: f32) -> f32 {
    cb + cs - cb * cs
}
fn hard_light(cb: f32, cs: f32) -> f32 {
    if cs <= 0.5 {
        multiply(cb, 2.0 * cs)
    } else {
        screen(cb, 2.0 * cs - 1.0)
    }
}
fn overlay(cb: f32, cs: f32) -> f32 {
    hard_light(cs, cb)
}
fn color_dodge(cb: f32, cs: f32) -> f32 {
    if cb <= 0.0 {
        0.0
    } else if cs >= 1.0 {
        1.0
    } else {
        clamp01(cb / (1.0 - cs))
    }
}
fn color_burn(cb: f32, cs: f32) -> f32 {
    if cb >= 1.0 {
        1.0
    } else if cs <= 0.0 {
        0.0
    } else {
        clamp01(1.0 - (1.0 - cb) / cs)
    }
}
/// Soft light, ported from the reference shader `blend-soft-light.xml`:
/// `t = step(0.5, top); t*(1-(1-bot)*(1-(top-0.5))) + (1-t)*(bot*(top+0.5))`.
fn soft_light(cb: f32, cs: f32) -> f32 {
    let bot = cb;
    let top = cs;
    if top >= 0.5 {
        1.0 - (1.0 - bot) * (1.0 - (top - 0.5))
    } else {
        bot * (top + 0.5)
    }
}

/// Vivid light, ported from the reference shader `blend-vivid-light.xml`.
fn vivid_light(cb: f32, cs: f32) -> f32 {
    let bot = cb;
    let top = cs;
    if top >= 0.5 {
        1.0 - (1.0 - bot) * (2.0 * (top - 0.5))
    } else {
        bot * (1.0 - 2.0 * top)
    }
}

/// Soft overlay (AM-specific), ported from the reference shader
/// `blend-soft-overlay.xml`: `t = step(0.5, bot); t*(1-(1-bot)*(1-(top-0.5))) + (1-t)*(bot*(top+0.5))`.
fn soft_overlay(cb: f32, cs: f32) -> f32 {
    let bot = cb;
    let top = cs;
    if bot >= 0.5 {
        1.0 - (1.0 - bot) * (1.0 - (top - 0.5))
    } else {
        bot * (top + 0.5)
    }
}

/// Separable blend function on one channel.
fn separable(mode: BlendMode, cb: f32, cs: f32) -> f32 {
    clamp01(match mode {
        BlendMode::Normal => cs,
        BlendMode::Multiply => multiply(cb, cs),
        BlendMode::Screen => screen(cb, cs),
        BlendMode::Darken => cb.min(cs),
        BlendMode::Lighten => cb.max(cs),
        BlendMode::ColorDodge => color_dodge(cb, cs),
        BlendMode::ColorBurn => color_burn(cb, cs),
        BlendMode::HardLight => hard_light(cb, cs),
        BlendMode::Overlay => overlay(cb, cs),
        BlendMode::SoftLight => soft_light(cb, cs),
        BlendMode::Diff => (cb - cs).abs(),
        BlendMode::Exclusion => cb + cs - 2.0 * cb * cs,
        BlendMode::Subtract => cb - cs,
        BlendMode::Divide => {
            if cb <= 0.0 || cs <= 0.0 {
                0.0
            } else {
                (cb / cs).min(1.0)
            }
        }
        BlendMode::LinearBurn => cb + cs - 1.0,
        BlendMode::LinearDodge => cb + cs,
        BlendMode::VividLight => vivid_light(cb, cs),
        BlendMode::LinearLight => cb + 2.0 * cs - 1.0,
        BlendMode::PinLight => {
            if cs <= 0.5 {
                cb.min(2.0 * cs)
            } else {
                cb.max(2.0 * cs - 1.0)
            }
        }
        BlendMode::SoftOverlay => soft_overlay(cb, cs),
        // Handled at the RGB level below.
        _ => cs,
    })
}

fn lum(c: [f32; 3]) -> f32 {
    0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]
}

fn sat(c: [f32; 3]) -> f32 {
    c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2])
}

fn clip_color(mut c: [f32; 3]) -> [f32; 3] {
    let l = lum(c);
    let n = c[0].min(c[1]).min(c[2]);
    let x = c[0].max(c[1]).max(c[2]);
    if n < 0.0 {
        for v in c.iter_mut() {
            *v = l + (*v - l) * l / (l - n + 1e-12);
        }
    }
    if x > 1.0 {
        for v in c.iter_mut() {
            *v = l + (*v - l) * (1.0 - l) / (x - l + 1e-12);
        }
    }
    c
}

fn set_lum(c: [f32; 3], l: f32) -> [f32; 3] {
    let d = l - lum(c);
    clip_color([c[0] + d, c[1] + d, c[2] + d])
}

fn set_sat(c: [f32; 3], s: f32) -> [f32; 3] {
    // Classic min/mid/max formulation.
    let mut idx = [0usize, 1, 2];
    idx.sort_by(|&a, &b| c[a].partial_cmp(&c[b]).unwrap_or(std::cmp::Ordering::Equal));
    let (mn, md, mx) = (idx[0], idx[1], idx[2]);
    let mut out = [0.0f32; 3];
    if c[mx] > c[mn] {
        out[md] = (c[md] - c[mn]) * s / (c[mx] - c[mn]);
        out[mx] = s;
    } else {
        out[md] = 0.0;
        out[mx] = 0.0;
    }
    out[mn] = 0.0;
    out
}

/// Blend source RGB `cs` over backdrop RGB `cb` according to `mode`, before alpha
/// compositing. Inputs and output are straight RGB in `[0,1]`.
pub fn blend_rgb(mode: BlendMode, cb: [f32; 3], cs: [f32; 3]) -> [f32; 3] {
    match mode {
        BlendMode::DarkerColor => {
            if lum(cb) < lum(cs) {
                cb
            } else {
                cs
            }
        }
        BlendMode::LighterColor => {
            if lum(cb) > lum(cs) {
                cb
            } else {
                cs
            }
        }
        BlendMode::Hue => set_lum(set_sat(cs, sat(cb)), lum(cb)),
        BlendMode::Saturation => set_lum(set_sat(cb, sat(cs)), lum(cb)),
        BlendMode::Color => set_lum(cs, lum(cb)),
        BlendMode::Luminance => set_lum(cb, lum(cs)),
        // Compositing-only modes do not change colour here; the renderer restricts alpha.
        BlendMode::Mask | BlendMode::ClippingMask | BlendMode::Exclude => cs,
        _ => [
            separable(mode, cb[0], cs[0]),
            separable(mode, cb[1], cs[1]),
            separable(mode, cb[2], cs[2]),
        ],
    }
}

/// Full W3C "source over backdrop with blend mode" on straight RGBA in `[0,1]`.
pub fn composite(mode: BlendMode, backdrop: [f32; 4], source: [f32; 4]) -> [f32; 4] {
    let ab = backdrop[3];
    let as_ = source[3];
    let cb = [backdrop[0], backdrop[1], backdrop[2]];
    let cs = [source[0], source[1], source[2]];

    // Coverage restriction modes operate on alpha only.
    let out_alpha = match mode {
        BlendMode::Mask => as_ * ab,
        BlendMode::ClippingMask => as_ * ab,
        BlendMode::Exclude => as_ * (1.0 - ab),
        _ => as_ + ab * (1.0 - as_),
    };
    if out_alpha <= 1e-6 {
        return [0.0, 0.0, 0.0, 0.0];
    }
    if matches!(mode, BlendMode::Mask | BlendMode::ClippingMask | BlendMode::Exclude) {
        let w = as_ / (as_ + 1e-9);
        let rgb = [
            cb[0] * (1.0 - w) + cs[0] * w,
            cb[1] * (1.0 - w) + cs[1] * w,
            cb[2] * (1.0 - w) + cs[2] * w,
        ];
        return [rgb[0], rgb[1], rgb[2], out_alpha];
    }
    let blended = blend_rgb(mode, cb, cs);
    // Cs' = (1 - ab) * Cs + ab * B(Cb, Cs)
    let cs_mixed = [
        (1.0 - ab) * cs[0] + ab * blended[0],
        (1.0 - ab) * cs[1] + ab * blended[1],
        (1.0 - ab) * cs[2] + ab * blended[2],
    ];
    // Co = as * Cs' + (1 - as) * ab * Cb, divided by out_alpha.
    let w_src = as_ / out_alpha;
    let w_dst = ab * (1.0 - as_) / out_alpha;
    [
        cs_mixed[0] * w_src + cb[0] * w_dst,
        cs_mixed[1] * w_src + cb[1] * w_dst,
        cs_mixed[2] * w_src + cb[2] * w_dst,
        out_alpha,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_modes_have_stable_ids() {
        assert_eq!(BlendMode::all().len(), 29);
        for m in BlendMode::all() {
            assert_eq!(BlendMode::parse(m.id()), Some(*m), "id roundtrip for {:?}", m);
        }
        assert_eq!(BlendMode::parse("nope"), None);
        // 24 colour blend modes + 5 compositing/basic modes.
        let colour: Vec<_> = BlendMode::all().iter().filter(|m| !m.is_compositing_only()).collect();
        assert_eq!(colour.len(), 26); // normal, screen + 24 blend formulas
    }

    #[test]
    fn separable_formulas() {
        assert!((separable(BlendMode::Multiply, 0.5, 0.5) - 0.25).abs() < 1e-6);
        assert!((separable(BlendMode::Screen, 0.5, 0.5) - 0.75).abs() < 1e-6);
        assert!((separable(BlendMode::Darken, 0.3, 0.7) - 0.3).abs() < 1e-6);
        assert!((separable(BlendMode::Lighten, 0.3, 0.7) - 0.7).abs() < 1e-6);
        assert!((separable(BlendMode::Diff, 0.3, 0.7) - 0.4).abs() < 1e-6);
        assert!((separable(BlendMode::Exclusion, 0.5, 0.5) - 0.5).abs() < 1e-6);
        assert!((separable(BlendMode::LinearDodge, 0.6, 0.6) - 1.0).abs() < 1e-6);
        assert!((separable(BlendMode::LinearBurn, 0.3, 0.3) - 0.0).abs() < 1e-6);
        assert!((separable(BlendMode::ColorDodge, 0.5, 0.5) - 1.0).abs() < 1e-6);
        assert!((separable(BlendMode::Overlay, 0.25, 0.5) - 0.25).abs() < 1e-6);
    }

    #[test]
    fn soft_overlay_and_vivid_light_follow_reference_shaders() {
        // blend-soft-overlay.xml: bot >= 0.5 -> 1-(1-bot)*(1-(top-0.5)).
        assert!((separable(BlendMode::SoftOverlay, 0.8, 0.5) - (1.0 - 0.2 * 1.0)).abs() < 1e-6);
        // bot < 0.5 -> bot*(top+0.5).
        assert!((separable(BlendMode::SoftOverlay, 0.2, 0.5) - 0.2).abs() < 1e-6);
        // blend-vivid-light.xml: top >= 0.5 -> 1-(1-bot)*(2*(top-0.5)).
        assert!((separable(BlendMode::VividLight, 0.25, 0.75) - (1.0 - 0.75 * 0.5)).abs() < 1e-6);
        // top < 0.5 -> bot*(1-2*top).
        assert!((separable(BlendMode::VividLight, 0.5, 0.25) - 0.25).abs() < 1e-6);
        // blend-soft-light.xml: t on top.
        assert!((separable(BlendMode::SoftLight, 0.4, 0.75) - (1.0 - 0.6 * 0.75)).abs() < 1e-6);
        assert!((separable(BlendMode::SoftLight, 0.4, 0.25) - 0.3).abs() < 1e-6);
    }

    #[test]
    fn non_separable_modes() {
        let cb = [0.2, 0.4, 0.8];
        let cs = [0.9, 0.1, 0.3];
        // Luminance takes backdrop colour with source luminance.
        let l = blend_rgb(BlendMode::Luminance, cb, cs);
        assert!((lum(l) - lum(cs)).abs() < 1e-3, "{l:?}");
        // Hue takes source hue with backdrop sat/lum.
        let h = blend_rgb(BlendMode::Hue, cb, cs);
        assert!((lum(h) - lum(cb)).abs() < 1e-3);
        assert!((sat(h) - sat(cb)).abs() < 1e-3);
    }

    #[test]
    fn normal_compositing_is_plain_alpha_over() {
        let out = composite(BlendMode::Normal, [0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 0.5]);
        assert!((out[0] - 0.5).abs() < 1e-6);
        assert!((out[3] - 1.0).abs() < 1e-6);
        let out = composite(BlendMode::Normal, [0.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.5]);
        assert!((out[0] - 1.0).abs() < 1e-6, "colour preserved on empty backdrop");
        assert!((out[3] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn multiply_over_white_keeps_source() {
        let out = composite(BlendMode::Multiply, [1.0, 1.0, 1.0, 1.0], [0.25, 0.5, 0.75, 1.0]);
        assert!((out[0] - 0.25).abs() < 1e-6);
        assert!((out[2] - 0.75).abs() < 1e-6);
    }

    #[test]
    fn clipping_mask_restricts_to_backdrop_alpha() {
        let out = composite(BlendMode::ClippingMask, [0.0, 0.0, 0.0, 0.0], [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(out[3], 0.0);
        let out = composite(BlendMode::ClippingMask, [0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0]);
        assert!((out[3] - 1.0).abs() < 1e-6);
    }
}
