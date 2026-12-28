//! Easing curves.
//!
//! Project XML serialises easing on a `<kf>` as `e="..."`, where the curve maps the
//! normalised progress into the next keyframe. Observed forms (see
//! `reference/am-xml-schema/reference/easing-types.md`): omitted/`linear`,
//! `cubicBezier x1 y1 x2 y2`. Other easing classes exist in the reference app with
//! serialised forms that are not verified (`UNVERIFIED`); unknown strings fall back to
//! linear and are reported by `Easing::parse` through the `Result` error.

use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum Easing {
    Linear,
    CubicBezier(f32, f32, f32, f32),
    /// `bounce <firstStepLength> <bounciness>` (reference defaults 0.3, 0.8). UNVERIFIED serialisation.
    Bounce { first_step: f32, bounciness: f32 },
    /// `elasticStep <stepLength> <magnitude>` (reference defaults 0.2, 0.5). UNVERIFIED serialisation.
    ElasticStep { step_length: f32, magnitude: f32 },
    /// `step <n>` — quantise progress into n equal steps. UNVERIFIED serialisation.
    Step(u32),
    /// Wraps another easing and repeats it. UNVERIFIED serialisation.
    Cyclic(Box<Easing>),
    /// Reverses another easing in time. UNVERIFIED serialisation.
    Reversed(Box<Easing>),
}

pub const EASE_IN: Easing = Easing::CubicBezier(0.42, 0.0, 1.0, 1.0);
pub const EASE_OUT: Easing = Easing::CubicBezier(0.0, 0.0, 0.58, 1.0);
pub const EASE_IN_OUT: Easing = Easing::CubicBezier(0.42, 0.0, 0.58, 1.0);

impl Easing {
    pub const CUBIC_DEFAULT_EASE_IN: Easing = EASE_IN;
    pub const CUBIC_DEFAULT_EASE_OUT: Easing = EASE_OUT;
    pub const CUBIC_DEFAULT_EASE_IN_OUT: Easing = EASE_IN_OUT;
}


impl Default for Easing {
    fn default() -> Self {
        Easing::Linear
    }
}

impl Easing {
    /// Parse the `e="..."` attribute of a `<kf>`.
    pub fn parse(s: &str) -> Result<Easing, String> {
        let s = s.trim();
        if s.is_empty() || s == "linear" {
            return Ok(Easing::Linear);
        }
        let mut it = s.split_whitespace();
        let head = it.next().unwrap_or("");
        let nums: Vec<f32> = it
            .map(|p| p.parse::<f32>().map_err(|_| format!("bad easing number '{p}' in '{s}'")))
            .collect::<Result<_, _>>()?;
        match head {
            "cubicBezier" | "cubic-bezier" => {
                if nums.len() != 4 {
                    return Err(format!("cubicBezier needs 4 numbers: '{s}'"));
                }
                Ok(Easing::CubicBezier(nums[0], nums[1], nums[2], nums[3]))
            }
            "bounce" => {
                if nums.len() != 2 {
                    return Err(format!("bounce needs 2 numbers: '{s}'"));
                }
                Ok(Easing::Bounce { first_step: nums[0], bounciness: nums[1] })
            }
            "elasticStep" | "elastic-step" => {
                if nums.len() != 2 {
                    return Err(format!("elasticStep needs 2 numbers: '{s}'"));
                }
                Ok(Easing::ElasticStep { step_length: nums[0], magnitude: nums[1] })
            }
            "step" | "stepped" => {
                if nums.len() != 1 {
                    return Err(format!("step needs 1 number: '{s}'"));
                }
                Ok(Easing::Step(nums[0].max(1.0).round() as u32))
            }
            "cyclic" => {
                let inner = s[head.len()..].trim();
                Ok(Easing::Cyclic(Box::new(Easing::parse(inner)?)))
            }
            "reversed" => {
                let inner = s[head.len()..].trim();
                Ok(Easing::Reversed(Box::new(Easing::parse(inner)?)))
            }
            _ => Err(format!("unknown easing '{s}'")),
        }
    }

    /// Serialise as the `e="..."` value. `None` means "omit the attribute" (linear).
    pub fn to_attr(&self) -> Option<String> {
        match self {
            Easing::Linear => None,
            Easing::CubicBezier(x1, y1, x2, y2) => Some(format!(
                "cubicBezier {} {} {} {}",
                fmt_num(*x1),
                fmt_num(*y1),
                fmt_num(*x2),
                fmt_num(*y2)
            )),
            Easing::Bounce { first_step, bounciness } => {
                Some(format!("bounce {} {}", fmt_num(*first_step), fmt_num(*bounciness)))
            }
            Easing::ElasticStep { step_length, magnitude } => {
                Some(format!("elasticStep {} {}", fmt_num(*step_length), fmt_num(*magnitude)))
            }
            Easing::Step(n) => Some(format!("step {n}")),
            Easing::Cyclic(inner) => {
                Some(format!("cyclic {}", inner.to_attr().unwrap_or_else(|| "linear".into())))
            }
            Easing::Reversed(inner) => {
                Some(format!("reversed {}", inner.to_attr().unwrap_or_else(|| "linear".into())))
            }
        }
    }

    /// Map linear progress `x` in `[0, 1]` to eased progress.
    pub fn apply(&self, x: f32) -> f32 {
        match self {
            Easing::Linear => x.clamp(0.0, 1.0),
            Easing::CubicBezier(x1, y1, x2, y2) => cubic_bezier(*x1, *y1, *x2, *y2, x),
            Easing::Bounce { first_step, bounciness } => bounce(x, *first_step, *bounciness),
            Easing::ElasticStep { step_length, magnitude } => {
                elastic_step(x, *step_length, *magnitude)
            }
            Easing::Step(n) => {
                let n = (*n).max(1) as f32;
                ((x.clamp(0.0, 1.0) * n).floor() / n).min(1.0)
            }
            Easing::Cyclic(inner) => {
                let f = x.clamp(0.0, 1.0).fract();
                inner.apply(f)
            }
            Easing::Reversed(inner) => 1.0 - inner.apply(1.0 - x.clamp(0.0, 1.0)),
        }
    }
}

impl fmt::Display for Easing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_attr().unwrap_or_else(|| "linear".into()))
    }
}

/// Format a float the way the project XML does: trim trailing zeros but keep at least
/// one decimal (and never use scientific notation for the small values we emit).
pub fn fmt_num(v: f32) -> String {
    if !v.is_finite() {
        return "0.0".into();
    }
    let mut s = format!("{v:.6}");
    if s.contains('.') {
        while s.ends_with('0') && !s.ends_with(".0") {
            s.pop();
        }
    }
    s
}

/// Evaluate a cubic-bezier timing function with implicit endpoints (0,0) and (1,1).
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    // Linear shortcut.
    if (x1 - y1).abs() < 1e-7 && (x2 - y2).abs() < 1e-7 {
        return x;
    }
    let cx = 3.0 * x1;
    let bx = 3.0 * (x2 - x1) - cx;
    let ax = 1.0 - cx - bx;
    let sample_x = |t: f32| ((ax * t + bx) * t + cx) * t;
    let sample_dx = |t: f32| (3.0 * ax * t + 2.0 * bx) * t + cx;

    // Newton-Raphson first.
    let mut t = x;
    for _ in 0..8 {
        let err = sample_x(t) - x;
        if err.abs() < 1e-6 {
            break;
        }
        let d = sample_dx(t);
        if d.abs() < 1e-6 {
            break;
        }
        t -= err / d;
        t = t.clamp(0.0, 1.0);
    }
    if (sample_x(t) - x).abs() > 1e-5 {
        // Bisection fallback (always converges for monotone x1, x2 in [0,1]).
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..40 {
            let mid = 0.5 * (lo + hi);
            if sample_x(mid) < x {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        t = 0.5 * (lo + hi);
    }
    let cy = 3.0 * y1;
    let by = 3.0 * (y2 - y1) - cy;
    let ay = 1.0 - cy - by;
    ((ay * t + by) * t + cy) * t
}

/// Bounce easing: a sequence of decaying parabolic arcs.
fn bounce(x: f32, first_step: f32, bounciness: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let b = bounciness.clamp(0.0, 0.999);
    let step = first_step.clamp(0.01, 1.0);
    // Build bounce segments: first segment runs 0..step with full height, later segments
    // decay by sqrt(bounciness) in duration and bounciness in amplitude.
    let mut t0 = 0.0f32;
    let mut dur = step;
    let mut amp = 1.0f32;
    let mut remaining = 1.0f32;
    let mut prev_end_value = 0.0f32;
    for _ in 0..32 {
        let t1 = (t0 + dur).min(1.0);
        if x <= t1 || (t1 - t0).abs() < 1e-6 {
            let u = ((x - t0) / dur).clamp(0.0, 1.0);
            // Parabolic arc satisfying ease-out style flattening: y = u*(2-u) scaled.
            let arc = 1.0 - (1.0 - u) * (1.0 - u);
            return prev_end_value + (amp - prev_end_value) * arc;
        }
        prev_end_value = amp;
        t0 = t1;
        remaining *= b;
        amp = remaining;
        dur *= b.sqrt().max(0.05);
    }
    1.0
}

fn elastic_step(x: f32, step_length: f32, magnitude: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let len = step_length.clamp(0.001, 1.0);
    let step_index = (x / len).floor();
    let base = (step_index * len).min(1.0);
    // Overshoot that decays with each step.
    let decay = (0.5f32).powf(step_index + 1.0);
    (base + magnitude * decay * (1.0 - len)).clamp(0.0, 1.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cubic_bezier_reference_value() {
        // cubic-bezier(0.25, 0.1, 0.25, 1.0) at progress 0.5 ≈ 0.8024
        let v = cubic_bezier(0.25, 0.1, 0.25, 1.0, 0.5);
        assert!((v - 0.8024).abs() < 1e-3, "got {v}");
    }

    #[test]
    fn cubic_bezier_endpoints_and_identity() {
        assert_eq!(cubic_bezier(0.42, 0.0, 0.58, 1.0, 0.0), 0.0);
        assert_eq!(cubic_bezier(0.42, 0.0, 0.58, 1.0, 1.0), 1.0);
        let linear = cubic_bezier(0.0, 0.0, 1.0, 1.0, 0.37);
        assert!((linear - 0.37).abs() < 1e-5);
    }

    #[test]
    fn cubic_bezier_monotone_and_symmetric() {
        let mut prev = -1.0;
        for i in 0..=100 {
            let x = i as f32 / 100.0;
            let v = cubic_bezier(0.42, 0.0, 0.58, 1.0, x);
            assert!(v >= prev - 1e-6, "not monotone at {x}: {v} < {prev}");
            prev = v;
        }
        let a = cubic_bezier(0.42, 0.0, 0.58, 1.0, 0.25);
        let b = cubic_bezier(0.42, 0.0, 0.58, 1.0, 0.75);
        assert!((a + b - 1.0).abs() < 1e-3, "ease-in-out should be symmetric: {a} {b}");
    }

    #[test]
    fn overshoot_bezier_is_allowed() {
        // Ease out back: 0.175 0.885 0.32 1.275 overshoots above 1 near the end.
        let v = cubic_bezier(0.175, 0.885, 0.32, 1.275, 0.85);
        assert!(v > 1.0, "expected overshoot, got {v}");
    }

    #[test]
    fn parse_and_roundtrip() {
        let e = Easing::parse("cubicBezier 0.42 0.0 0.58 1.0").unwrap();
        assert_eq!(e, Easing::CubicBezier(0.42, 0.0, 0.58, 1.0));
        assert_eq!(e.to_attr().unwrap(), "cubicBezier 0.42 0.0 0.58 1.0");
        assert_eq!(Easing::parse("linear").unwrap(), Easing::Linear);
        assert_eq!(Easing::Linear.to_attr(), None);
        assert!(Easing::parse("wobble 1 2").is_err());
    }

    #[test]
    fn reversed_and_step_easings() {
        let r = Easing::Reversed(Box::new(EASE_IN));
        let v = r.apply(0.2);
        let direct = 1.0 - EASE_IN.apply(0.8);
        assert!((v - direct).abs() < 1e-6);
        let s = Easing::Step(4);
        assert_eq!(s.apply(0.3), 0.25);
        assert_eq!(s.apply(0.99), 0.75);
    }
}
