//! Shape-template path generation in local layer units.
//!
//! Template parameter names and defaults come from `assets/shapes/*.xml` in the reference
//! APK (see `engine/crates/rusone-core/data/shape_catalog.json`). The reference executes a
//! small JS script per template for its outline; we re-implement the outlines natively.
//! Templates not listed here fall back to a rectangle and are reported in
//! `RenderReport::approximate_shapes` by the caller when the outline does not match.

use rusone_core::Value;
use std::collections::HashMap;

pub type Params = HashMap<String, Value>;

fn f(p: &Params, name: &str, default: f32) -> f32 {
    p.get(name).map(|v| v.as_f32()).unwrap_or(default)
}

fn v2(p: &Params, name: &str, default: [f32; 2]) -> [f32; 2] {
    p.get(name).map(|v| v.as_vec2()).unwrap_or(default)
}

fn rect_points(hw: f32, hh: f32) -> Vec<[f32; 2]> {
    vec![[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]]
}

fn ellipse_points(cx: f32, cy: f32, rx: f32, ry: f32, segments: usize) -> Vec<[f32; 2]> {
    (0..segments)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / segments as f32;
            [cx + rx * a.cos(), cy + ry * a.sin()]
        })
        .collect()
}

/// Filled outlines for a shape template. Each inner Vec is a closed polygon in local
/// units; contours combine with the even-odd rule.
pub fn paths(slug: &str, p: &Params) -> Vec<Vec<[f32; 2]>> {
    match slug {
        "rect" => {
            let s = v2(p, "size", [100.0, 100.0]);
            vec![rect_points(s[0], s[1])]
        }
        "roundrect" => {
            let s = v2(p, "size", [100.0, 100.0]);
            let r = f(p, "cornerRadius", 25.0).min(s[0]).min(s[1]).max(0.0);
            let (hw, hh) = (s[0], s[1]);
            if r <= 0.01 {
                return vec![rect_points(hw, hh)];
            }
            // Callout variant when a `tail` parameter is present.
            let mut pts = Vec::new();
            let corners = [
                ([hw - r, -hh + r], -std::f32::consts::FRAC_PI_2), // top-right
                ([hw - r, hh - r], 0.0),                           // bottom-right
                ([-hw + r, hh - r], std::f32::consts::FRAC_PI_2),  // bottom-left
                ([-hw + r, -hh + r], std::f32::consts::PI),        // top-left
            ];
            for (c, start) in corners {
                for i in 0..=8 {
                    let a = start + std::f32::consts::FRAC_PI_2 * i as f32 / 8.0;
                    pts.push([c[0] + r * a.cos(), c[1] + r * a.sin()]);
                }
            }
            if let Some(tail) = p.get("tail") {
                let t = tail.as_vec2();
                let tw = f(p, "tailWidth", 40.0);
                let center = [0.0f32, hh];
                let dir = [t[0] - center[0], t[1] - center[1]];
                let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-3);
                let n = [-dir[1] / len * tw, dir[0] / len * tw];
                // Insert the tail into the bottom edge (after bottom-right arc).
                let idx = pts
                    .iter()
                    .position(|q| q[1] >= hh - 1e-3 && q[0] > 0.0)
                    .unwrap_or(pts.len());
                pts.splice(idx..idx, [t, [center[0] - n[0], center[1] - n[1]], [center[0] + n[0], center[1] + n[1]]]);
            }
            vec![pts]
        }
        "circle" => {
            let s = v2(p, "size", [100.0, 100.0]);
            vec![ellipse_points(0.0, 0.0, s[0], s[1], 96)]
        }
        "triangle" => {
            let p1 = v2(p, "p1", [-100.0, 100.0]);
            let p2 = v2(p, "p2", [0.0, -100.0]);
            let p3 = v2(p, "p3", [100.0, 100.0]);
            vec![vec![p1, p2, p3]]
        }
        "quad" => {
            let p1 = v2(p, "p1", [-100.0, -100.0]);
            let p2 = v2(p, "p2", [50.0, -100.0]);
            let p3 = v2(p, "p3", [100.0, 100.0]);
            let p4 = v2(p, "p4", [-100.0, 100.0]);
            vec![vec![p1, p2, p3, p4]]
        }
        "penta" => {
            let d = [
                ([-100.0, -100.0], [-100.0, -100.0]),
                ([0.0, -100.0], [0.0, -100.0]),
                ([0.0, 0.0], [0.0, 0.0]),
                ([100.0, 100.0], [100.0, 100.0]),
                ([-100.0, 100.0], [-100.0, 100.0]),
            ];
            let pts = (1..=5).map(|i| v2(p, &format!("p{i}"), d[i - 1].1)).collect();
            vec![pts]
        }
        "poly" => {
            let n = f(p, "sideCount", 6.0).round().max(3.0) as usize;
            let r = f(p, "radius", 100.0);
            let off = f(p, "offsetAngle", 0.0).to_radians();
            let pts = (0..n)
                .map(|i| {
                    let a = off - std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * i as f32 / n as f32;
                    [r * a.cos(), r * a.sin()]
                })
                .collect();
            vec![pts]
        }
        "star" | "multifoil" => {
            let n = f(p, "pointCount", 5.0).round().max(2.0) as usize;
            let ro = f(p, "outerRadius", 100.0);
            let ri = f(p, "innerRadius", 50.0);
            let off = f(p, "offsetAngle", 0.0).to_radians();
            let mut pts = Vec::with_capacity(n * 2);
            for i in 0..n * 2 {
                let r = if i % 2 == 0 { ro } else { ri };
                let a = off - std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / n as f32;
                pts.push([r * a.cos(), r * a.sin()]);
            }
            vec![pts]
        }
        "plus" => {
            let s = v2(p, "size", [100.0, 100.0]);
            let st = f(p, "stemSize", 50.0);
            let (w, h) = (s[0], s[1]);
            vec![vec![
                [-st, -h],
                [st, -h],
                [st, -st],
                [w, -st],
                [w, st],
                [st, st],
                [st, h],
                [-st, h],
                [-st, st],
                [-w, st],
                [-w, -st],
                [-st, -st],
            ]]
        }
        "line" => {
            let a = v2(p, "p1", [-100.0, 100.0]);
            let b = v2(p, "p2", [100.0, -100.0]);
            vec![thick_line(a, b, 2.0)]
        }
        "wideline" => {
            let a = v2(p, "start", [0.0, 0.0]);
            let b = v2(p, "end", [250.0, -250.0]);
            vec![thick_line(a, b, f(p, "lineWidth", 40.0))]
        }
        "arrow" => {
            let a = v2(p, "start", [0.0, 0.0]);
            let b = v2(p, "end", [250.0, -250.0]);
            let lw = f(p, "lineWidth", 40.0);
            let hw = f(p, "headWidth", 120.0);
            let hl = f(p, "headLength", 130.0);
            let d = [b[0] - a[0], b[1] - a[1]];
            let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
            let u = [d[0] / len, d[1] / len];
            let n = [-u[1], u[0]];
            let base = [b[0] - u[0] * hl, b[1] - u[1] * hl];
            let shaft = thick_line(a, base, lw);
            let head = vec![
                b,
                [base[0] + n[0] * hw * 0.5, base[1] + n[1] * hw * 0.5],
                [base[0] - n[0] * hw * 0.5, base[1] - n[1] * hw * 0.5],
            ];
            vec![shaft, head]
        }
        "pie" => {
            let sa = f(p, "startAngle", 45.0).to_radians();
            let ea = f(p, "endAngle", 90.0).to_radians();
            let r = f(p, "radius", 100.0);
            let mut pts = vec![[0.0, 0.0]];
            let mut a = sa;
            let mut guard = 0;
            while a <= ea + 1e-4 && guard < 720 {
                pts.push([r * a.cos(), r * a.sin()]);
                a += (ea - sa).abs().max(1e-3) / 48.0;
                guard += 1;
            }
            vec![pts]
        }
        "arc" => {
            let sa = f(p, "startAngle", 0.0).to_radians();
            let ea = f(p, "endAngle", 90.0).to_radians();
            let r = f(p, "radius", 100.0);
            let closed = p.get("closed").map(|v| v.as_bool()).unwrap_or(false);
            let steps = 48;
            let mut pts: Vec<[f32; 2]> = (0..=steps)
                .map(|i| {
                    let a = sa + (ea - sa) * i as f32 / steps as f32;
                    [r * a.cos(), r * a.sin()]
                })
                .collect();
            if closed {
                vec![pts]
            } else {
                // Open arc: give the polyline a 2-unit thickness so it is visible.
                let mut poly = Vec::new();
                for i in 0..steps {
                    poly.extend(thick_line(pts[i], pts[i + 1], 2.0));
                }
                let _ = &mut pts;
                vec![poly]
            }
        }
        "moon" => {
            let r = f(p, "radius", 100.0);
            let off = f(p, "offset", 250.0);
            if off >= 2.0 * r {
                return vec![ellipse_points(0.0, 0.0, r, r, 96)];
            }
            if off <= 0.0 {
                return vec![vec![]];
            }
            let a = (off / (2.0 * r)).clamp(-1.0, 1.0).acos();
            let mut pts = Vec::new();
            let steps = 64;
            // Outer circle from angle +a to TAU - a (the side away from the cutter).
            for i in 0..=steps {
                let th = a + (std::f32::consts::TAU - 2.0 * a) * i as f32 / steps as f32;
                pts.push([r * th.cos(), r * th.sin()]);
            }
            // Inner boundary: arc of the cutter circle (centre at (off, 0)).
            for i in 0..=steps {
                let ph = (std::f32::consts::PI + a) - 2.0 * a * i as f32 / steps as f32;
                pts.push([off + r * ph.cos(), r * ph.sin()]);
            }
            vec![pts]
        }
        "teardrop" => {
            let r = f(p, "radius", 100.0);
            let tail = f(p, "tail", 200.0).max(r + 1.0);
            let th0 = (r / tail).clamp(0.0, 1.0).asin();
            let mut pts = vec![[0.0, tail]];
            let steps = 64;
            for i in 0..=steps {
                let th = th0 + (std::f32::consts::PI - 2.0 * th0) * i as f32 / steps as f32;
                pts.push([r * th.cos(), r * th.sin()]);
            }
            vec![pts]
        }
        "stamp" => {
            // Ported from the reference `stamp.xml` script: rounded rectangle with
            // semicircular perforation notches along all four edges (even-odd holes).
            let s = v2(p, "size", [150.0, 150.0]);
            let (w, h) = (s[0].abs().max(1.0), s[1].abs().max(1.0));
            let r = f(p, "cornerRadius", 5.0).clamp(0.0, w.min(h));
            let perf = f(p, "perforationSize", 40.0).max(0.0);
            let sp = f(p, "perforationSpacing", 20.0).max(0.0);
            let mut out = Vec::new();
            // Rounded rectangle outline.
            let rr = |r: f32, w: f32, h: f32| -> Vec<[f32; 2]> {
                if r <= 0.01 {
                    return rect_points(w, h);
                }
                let mut pts = Vec::new();
                let corners = [
                    ([w - r, -h + r], -std::f32::consts::FRAC_PI_2),
                    ([w - r, h - r], 0.0),
                    ([-w + r, h - r], std::f32::consts::FRAC_PI_2),
                    ([-w + r, -h + r], std::f32::consts::PI),
                ];
                for (c, start) in corners {
                    for i in 0..=8 {
                        let a = start + std::f32::consts::FRAC_PI_2 * i as f32 / 8.0;
                        pts.push([c[0] + r * a.cos(), c[1] + r * a.sin()]);
                    }
                }
                pts
            };
            out.push(rr(r, w, h));
            if perf > 0.0 {
                let perf_dist = perf + sp;
                let perf_rad = perf / 2.0;
                let hspace = (w - r) * 2.0;
                let vspace = (h - r) * 2.0;
                let hcount = ((hspace - sp) / perf_dist).floor().max(0.0) as usize;
                let vcount = ((vspace - sp) / perf_dist).floor().max(0.0) as usize;
                let hspacing = if hcount > 0 { (hspace - hcount as f32 * perf) / (hcount as f32 + 1.0) } else { 0.0 };
                let vspacing = if vcount > 0 { (vspace - vcount as f32 * perf) / (vcount as f32 + 1.0) } else { 0.0 };
                let mut x = -w + r + hspacing;
                for _ in 0..hcount {
                    out.push(ellipse_points(x + perf_rad, -h + perf_rad, perf_rad, perf_rad, 20));
                    x += perf + hspacing;
                }
                x = w - r - hspacing;
                for _ in 0..hcount {
                    out.push(ellipse_points(x - perf_rad, h - perf_rad, perf_rad, perf_rad, 20));
                    x -= perf + hspacing;
                }
                let mut y = -h + r + vspacing;
                for _ in 0..vcount {
                    out.push(ellipse_points(w - perf_rad, y + perf_rad, perf_rad, perf_rad, 20));
                    y += perf + vspacing;
                }
                y = h - r - vspacing;
                for _ in 0..vcount {
                    out.push(ellipse_points(-w + perf_rad, y - perf_rad, perf_rad, perf_rad, 20));
                    y -= perf + vspacing;
                }
            }
            out
        }
        "testshape" => {
            // Reference `testshape.xml`: 5-point outline with an optional notch.
            let s = v2(p, "size", [100.0, 100.0]);
            let test = p.get("test").map(|v| v.as_bool()).unwrap_or(false);
            let (w, h) = (s[0], s[1]);
            vec![vec![
                [-w, -h],
                [w, -h],
                [w, h],
                [0.0, if test { 0.0 } else { h / 2.0 }],
                [-w, h],
            ]]
        }
        _ => {
            let s = v2(p, "size", [100.0, 100.0]);
            vec![rect_points(s[0], s[1])]
        }
    }
}

fn thick_line(a: [f32; 2], b: [f32; 2], width: f32) -> Vec<[f32; 2]> {
    let d = [b[0] - a[0], b[1] - a[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
    let n = [-d[1] / len * width * 0.5, d[0] / len * width * 0.5];
    vec![
        [a[0] + n[0], a[1] + n[1]],
        [b[0] + n[0], b[1] + n[1]],
        [b[0] - n[0], b[1] - n[1]],
        [a[0] - n[0], a[1] - n[1]],
    ]
}

/// Even-odd point-in-polygon test.
pub fn point_in_paths(paths: &[Vec<[f32; 2]>], p: [f32; 2]) -> bool {
    let mut inside = false;
    for poly in paths {
        let n = poly.len();
        if n < 3 {
            continue;
        }
        let mut j = n - 1;
        for i in 0..n {
            let (a, b) = (poly[i], poly[j]);
            let crosses = (a[1] > p[1]) != (b[1] > p[1]);
            if crosses {
                let x = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                if p[0] < x {
                    inside = !inside;
                }
            }
            j = i;
        }
    }
    inside
}

pub fn bbox(paths: &[Vec<[f32; 2]>]) -> Option<([f32; 2], [f32; 2])> {
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    let mut any = false;
    for poly in paths {
        for q in poly {
            any = true;
            min[0] = min[0].min(q[0]);
            min[1] = min[1].min(q[1]);
            max[0] = max[0].max(q[0]);
            max[1] = max[1].max(q[1]);
        }
    }
    if any {
        Some((min, max))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(pairs: &[(&str, Value)]) -> Params {
        pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
    }

    #[test]
    fn rect_and_circle_have_expected_bounds() {
        let p = params(&[]);
        let r = paths("rect", &p);
        let (min, max) = bbox(&r).unwrap();
        assert_eq!((min, max), ([-100.0, -100.0], [100.0, 100.0]));
        let c = paths("circle", &p);
        let (min, max) = bbox(&c).unwrap();
        assert!((min[0] + 100.0).abs() < 0.05 && (max[0] - 100.0).abs() < 0.05);
        assert!(point_in_paths(&c, [0.0, 0.0]));
        assert!(!point_in_paths(&c, [99.0, 99.0]));
    }

    #[test]
    fn star_alternates_radii() {
        let c = paths("star", &params(&[]))[0].clone();
        assert_eq!(c.len(), 10);
        let ro = (c[0][0].powi(2) + c[0][1].powi(2)).sqrt();
        let ri = (c[1][0].powi(2) + c[1][1].powi(2)).sqrt();
        assert!((ro - 100.0).abs() < 0.01);
        assert!((ri - 50.0).abs() < 0.01);
    }

    #[test]
    fn poly_respects_side_count_and_plus_is_cross_shaped() {
        let c = paths("poly", &params(&[("sideCount", Value::Float(3.0))]))[0].clone();
        assert_eq!(c.len(), 3);
        let plus = paths("plus", &params(&[]));
        assert!(point_in_paths(&plus, [0.0, 80.0]), "stem");
        assert!(point_in_paths(&plus, [80.0, 0.0]), "arm");
        assert!(!point_in_paths(&plus, [80.0, 80.0]), "corner is empty");
    }

    #[test]
    fn stamp_has_perforation_notches_and_testshape_has_notch() {
        // Default stamp: size 150x150, perforation 40, spacing 20 -> notches on the edges.
        let st = paths("stamp", &params(&[]));
        assert!(st.len() > 1, "rounded rect + perforation holes: {}", st.len());
        let (min, max) = bbox(&st).unwrap();
        assert!((min[0] + 150.0).abs() < 0.05 && (max[0] - 150.0).abs() < 0.05);
        // Centre is filled; a point just inside the top edge at a notch centre is not.
        assert!(point_in_paths(&st, [0.0, 0.0]));
        let wide = paths("stamp", &params(&[("size", Value::Vec2([100.0, 100.0])), ("perforationSize", Value::Float(40.0)), ("perforationSpacing", Value::Float(20.0))]));
        // Perforation circle centre: x = -100 + r + hspacing + perfRad.
        let (w, r, perf, sp) = (100.0f32, 5.0f32, 40.0f32, 20.0f32);
        let hspace = (w - r) * 2.0;
        let hcount = ((hspace - sp) / (perf + sp)).floor();
        let hspacing = (hspace - hcount * perf) / (hcount + 1.0);
        let cx = -w + r + hspacing + perf / 2.0;
        assert!(!point_in_paths(&wide, [cx, -w + 4.0]), "notch cuts into the top edge");
        assert!(point_in_paths(&wide, [cx, -w + 60.0]), "inside below the notch");
        // testshape: V notch apex at (0, h/2) when test=false, at (0, 0) when test=true.
        let a = paths("testshape", &params(&[]));
        assert!(point_in_paths(&a, [0.0, 25.0]), "above the h/2 notch point");
        assert!(!point_in_paths(&a, [0.0, 75.0]), "outside the V notch");
        assert!(point_in_paths(&a, [-50.0, 60.0]), "above the smaller notch edge");
        let b = paths("testshape", &params(&[("test", Value::Bool(true))]));
        assert!(!point_in_paths(&b, [-50.0, 60.0]), "test=true makes the notch deeper");
        assert!(point_in_paths(&b, [-60.0, 25.0]), "still inside left of the V");
    }

    #[test]
    fn moon_is_crescent() {
        let m = paths("moon", &params(&[("offset", Value::Float(100.0))]));
        assert!(point_in_paths(&m, [-50.0, 0.0]), "left side inside");
        assert!(!point_in_paths(&m, [40.0, 0.0]), "cutter area removed");
    }
}
