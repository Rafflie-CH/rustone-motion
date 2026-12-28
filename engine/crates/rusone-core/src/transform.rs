//! Layer transform: location, pivot, scale, skew, rotation, opacity.
//!
//! Defaults (reference `docs/authoring.md`): location `0,0,0`, pivot `0,0`,
//! scale `1,1`, skew `0,0`, rotation `0`, opacity `1`.
//!
//! Matrix convention used by the renderer (our own; the exact matrix order inside
//! Alight Motion is `UNVERIFIED`):
//!   p' = T(location.xy) * R(rotation) * K(skew) * S(scale) * T(-pivot) * p
//! where skew is in radians and `K = [[1, tan(skew.x)], [tan(skew.y), 1]]`.

use crate::keyframe::Track;
use crate::value::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Transform {
    pub location: Track,
    pub pivot: Track,
    pub scale: Track,
    pub skew: Track,
    pub rotation: Track,
    pub opacity: Track,
    pub lock_aspect_ratio: bool,
    pub orientation: f32,
    pub size_scale: f32,
    /// Unknown `<transform>` children kept verbatim for round-trips.
    pub extra_children: Vec<crate::model::RawXml>,
}

impl Default for Transform {
    fn default() -> Self {
        Transform {
            location: Track::fixed(Value::Vec3([0.0, 0.0, 0.0])),
            pivot: Track::fixed(Value::Vec2([0.0, 0.0])),
            scale: Track::fixed(Value::Vec2([1.0, 1.0])),
            skew: Track::fixed(Value::Vec2([0.0, 0.0])),
            rotation: Track::fixed(Value::Float(0.0)),
            opacity: Track::fixed(Value::Float(1.0)),
            lock_aspect_ratio: true,
            orientation: 0.0,
            size_scale: 1.0,
            extra_children: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformValue {
    pub location: [f32; 3],
    pub pivot: [f32; 2],
    pub scale: [f32; 2],
    pub skew: [f32; 2],
    /// Degrees.
    pub rotation: f32,
    pub opacity: f32,
}

impl TransformValue {
    pub fn identity() -> Self {
        TransformValue {
            location: [0.0, 0.0, 0.0],
            pivot: [0.0, 0.0],
            scale: [1.0, 1.0],
            skew: [0.0, 0.0],
            rotation: 0.0,
            opacity: 1.0,
        }
    }

    /// 2D affine matrix `[a, b, c, d, tx, ty]`: x' = a*x + c*y + tx, y' = b*x + d*y + ty.
    pub fn matrix(&self) -> [f32; 6] {
        let rot = self.rotation.to_radians();
        let (sin, cos) = rot.sin_cos();
        let sx = self.scale[0];
        let sy = self.scale[1];
        let kx = self.skew[0].tan();
        let ky = self.skew[1].tan();
        // R * K
        let a0 = cos - sin * ky;
        let b0 = sin + cos * ky;
        let c0 = cos * kx - sin;
        let d0 = sin * kx + cos;
        // (R * K) * S
        let a1 = a0 * sx;
        let b1 = b0 * sx;
        let c1 = c0 * sy;
        let d1 = d0 * sy;
        // Translation so that the pivot maps to location.
        let px = self.pivot[0];
        let py = self.pivot[1];
        let tx = self.location[0] - (a1 * px + c1 * py);
        let ty = self.location[1] - (b1 * px + d1 * py);
        [a1, b1, c1, d1, tx, ty]
    }
}

impl Transform {
    pub fn evaluate(&self, t: f32) -> TransformValue {
        TransformValue {
            location: self.location.evaluate(t).as_vec3(),
            pivot: self.pivot.evaluate(t).as_vec2(),
            scale: self.scale.evaluate(t).as_vec2(),
            skew: self.skew.evaluate(t).as_vec2(),
            rotation: self.rotation.evaluate(t).as_f32(),
            opacity: self.opacity.evaluate(t).as_f32(),
        }
    }
}

/// Compose two affine matrices: result applies `first` then `second`.
pub fn mat_mul(second: &[f32; 6], first: &[f32; 6]) -> [f32; 6] {
    let [a1, b1, c1, d1, tx1, ty1] = *first;
    let [a2, b2, c2, d2, tx2, ty2] = *second;
    [
        a2 * a1 + c2 * b1,
        b2 * a1 + d2 * b1,
        a2 * c1 + c2 * d1,
        b2 * c1 + d2 * d1,
        a2 * tx1 + c2 * ty1 + tx2,
        b2 * tx1 + d2 * ty1 + ty2,
    ]
}

pub fn mat_apply(m: &[f32; 6], p: [f32; 2]) -> [f32; 2] {
    [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]]
}

pub fn mat_invert(m: &[f32; 6]) -> Option<[f32; 6]> {
    let [a, b, c, d, tx, ty] = *m;
    let det = a * d - b * c;
    if det.abs() < 1e-12 {
        return None;
    }
    let id = 1.0 / det;
    let ia = d * id;
    let ib = -b * id;
    let ic = -c * id;
    let id_ = a * id;
    Some([ia, ib, ic, id_, -(ia * tx + ic * ty), -(ib * tx + id_ * ty)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::easing::Easing;
    use crate::keyframe::Keyframe;

    #[test]
    fn identity_matrix() {
        let m = TransformValue::identity().matrix();
        assert_eq!(m, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn translation_scale_rotation() {
        let mut tv = TransformValue::identity();
        tv.location = [540.0, 960.0, 0.0];
        let m = tv.matrix();
        assert_eq!(mat_apply(&m, [0.0, 0.0]), [540.0, 960.0]);

        let mut tv = TransformValue::identity();
        tv.scale = [2.0, 3.0];
        tv.location = [10.0, 20.0, 0.0];
        let m = tv.matrix();
        assert_eq!(mat_apply(&m, [5.0, 5.0]), [20.0, 35.0]);

        let mut tv = TransformValue::identity();
        tv.rotation = 90.0;
        tv.location = [100.0, 100.0, 0.0];
        let m = tv.matrix();
        let p = mat_apply(&m, [10.0, 0.0]);
        assert!((p[0] - 100.0).abs() < 1e-4 && (p[1] - 110.0).abs() < 1e-4, "{p:?}");
    }

    #[test]
    fn pivot_is_fixed_point() {
        let mut tv = TransformValue::identity();
        tv.location = [200.0, 300.0, 0.0];
        tv.pivot = [50.0, -25.0];
        tv.scale = [2.5, 0.5];
        tv.rotation = 33.0;
        let m = tv.matrix();
        let p = mat_apply(&m, tv.pivot);
        assert!((p[0] - 200.0).abs() < 1e-3 && (p[1] - 300.0).abs() < 1e-3, "{p:?}");
    }

    #[test]
    fn invert_roundtrip() {
        let m = TransformValue {
            location: [12.0, -7.0, 0.0],
            pivot: [1.0, 2.0],
            scale: [1.5, -0.75],
            skew: [0.2, 0.1],
            rotation: 41.0,
            opacity: 1.0,
        }
        .matrix();
        let inv = mat_invert(&m).unwrap();
        let p = [3.0, 4.0];
        let back = mat_apply(&inv, mat_apply(&m, p));
        assert!((back[0] - p[0]).abs() < 1e-3 && (back[1] - p[1]).abs() < 1e-3);
    }

    #[test]
    fn keyframed_opacity_evaluates_over_normalised_time() {
        let mut tr = Transform::default();
        tr.opacity = Track::animated(vec![
            Keyframe { t: 0.0, value: Value::Float(0.0), easing: Easing::Linear },
            Keyframe { t: 1.0, value: Value::Float(1.0), easing: Easing::Linear },
        ]);
        assert!((tr.evaluate(0.25).opacity - 0.25).abs() < 1e-5);
        assert_eq!(tr.evaluate(0.0).scale, [1.0, 1.0]);
    }
}
