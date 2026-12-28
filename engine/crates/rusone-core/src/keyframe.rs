//! Keyframes and animated tracks.
//!
//! Project XML: `<kf t="0.000000" v="..." [e="cubicBezier ..."]/>` children of a
//! `<property>` / transform child. `t` is normalised over the element's
//! `startTime`..`endTime` window. The easing on a keyframe applies to the segment that
//! starts at that keyframe.

use crate::easing::Easing;
use crate::value::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Keyframe {
    pub t: f32,
    pub value: Value,
    pub easing: Easing,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    /// Static value; used when `keyframes` is empty, and as the default when editing.
    pub value: Value,
    pub keyframes: Vec<Keyframe>,
}

impl Track {
    pub fn fixed(value: Value) -> Self {
        Track { value, keyframes: Vec::new() }
    }

    pub fn animated(keyframes: Vec<Keyframe>) -> Self {
        let value = keyframes
            .first()
            .map(|k| k.value.clone())
            .unwrap_or_else(|| Value::Float(0.0));
        let mut t = Track { value, keyframes };
        t.sort();
        t
    }

    pub fn is_animated(&self) -> bool {
        !self.keyframes.is_empty()
    }

    pub fn sort(&mut self) {
        self.keyframes.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
    }

    /// Validate keyframes. Finite times are required. Strictly increasing order is NOT
    /// required: real Alight Motion preset files (assets/effects/presets/*.xml in the
    /// decompiled reference) contain unsorted keyframe times, e.g. 0.983992 followed by 0.
    /// Evaluation always uses a time-sorted view; file order is preserved on disk.
    pub fn validate(&self) -> Result<(), String> {
        for (i, k) in self.keyframes.iter().enumerate() {
            if !k.t.is_finite() {
                return Err(format!("keyframe {i} has non-finite time"));
            }
        }
        Ok(())
    }

    /// True when keyframe times are strictly increasing in file order.
    pub fn is_sorted(&self) -> bool {
        self.keyframes.windows(2).all(|w| w[1].t > w[0].t)
    }

    /// Whether any easing in this track is non-linear (used by tests/diagnostics).
    pub fn has_easing(&self) -> bool {
        self.keyframes.iter().any(|k| k.easing != Easing::Linear)
    }

    /// Value of the track at normalised time `t` (0 = element start, 1 = element end).
    /// Keyframes are evaluated in time order even when the file stores them unsorted.
    pub fn evaluate(&self, t: f32) -> Value {
        let kfs = &self.keyframes;
        if kfs.is_empty() {
            return self.value.clone();
        }
        if kfs.len() == 1 {
            return kfs[0].value.clone();
        }
        // Sorted index view (file order is kept untouched).
        let mut order: Vec<usize> = (0..kfs.len()).collect();
        if !self.is_sorted() {
            order.sort_by(|&a, &b| kfs[a].t.partial_cmp(&kfs[b].t).unwrap_or(std::cmp::Ordering::Equal));
        }
        let first = &kfs[order[0]];
        if t <= first.t {
            return first.value.clone();
        }
        let last = &kfs[*order.last().unwrap()];
        if t >= last.t {
            return last.value.clone();
        }
        // Find the last keyframe (in time order) with t_i <= t.
        let mut idx = 0usize;
        for (pos, &i) in order.iter().enumerate() {
            if kfs[i].t <= t {
                idx = pos;
            } else {
                break;
            }
        }
        let a = &kfs[order[idx]];
        let b = &kfs[order[(idx + 1).min(order.len() - 1)]];
        let span = b.t - a.t;
        if span <= f32::EPSILON {
            return b.value.clone();
        }
        let u = ((t - a.t) / span).clamp(0.0, 1.0);
        let eased = a.easing.apply(u);
        a.value.lerp(&b.value, eased)
    }

    /// Insert or replace a keyframe at normalised time `t`.
    pub fn set_keyframe(&mut self, t: f32, value: Value, easing: Easing) {
        if let Some(k) = self.keyframes.iter_mut().find(|k| (k.t - t).abs() < 1e-6) {
            k.value = value;
            k.easing = easing;
        } else {
            self.keyframes.push(Keyframe { t, value, easing });
            self.sort();
        }
    }

    /// Remove the keyframe at (or within 1e-6 of) `t`. Returns true when one was removed.
    pub fn remove_keyframe(&mut self, t: f32) -> bool {
        let before = self.keyframes.len();
        self.keyframes.retain(|k| (k.t - t).abs() >= 1e-6);
        before != self.keyframes.len()
    }

    /// Move a keyframe from time `from` to `to`, keeping order valid.
    pub fn move_keyframe(&mut self, from: f32, to: f32) -> Result<(), String> {
        let idx = self
            .keyframes
            .iter()
            .position(|k| (k.t - from).abs() < 1e-6)
            .ok_or_else(|| format!("no keyframe at t={from}"))?;
        let mut kfs = self.keyframes.clone();
        kfs[idx].t = to;
        kfs.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
        for w in kfs.windows(2) {
            if (w[1].t - w[0].t).abs() < 1e-6 {
                return Err(format!("moving keyframe to t={to} collides with another keyframe"));
            }
        }
        self.keyframes = kfs;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::Value;

    fn kf(t: f32, v: f32) -> Keyframe {
        Keyframe { t, value: Value::Float(v), easing: Easing::Linear }
    }

    #[test]
    fn static_track_returns_value() {
        let tr = Track::fixed(Value::Float(3.0));
        assert!(!tr.is_animated());
        assert_eq!(tr.evaluate(0.42), Value::Float(3.0));
    }

    #[test]
    fn linear_interpolation_and_clamping() {
        let tr = Track::animated(vec![kf(0.0, 0.0), kf(0.5, 10.0), kf(1.0, 20.0)]);
        assert_eq!(tr.evaluate(-1.0), Value::Float(0.0));
        assert_eq!(tr.evaluate(0.25), Value::Float(5.0));
        assert_eq!(tr.evaluate(0.75), Value::Float(15.0));
        assert_eq!(tr.evaluate(2.0), Value::Float(20.0));
    }

    #[test]
    fn easing_changes_the_interpolated_value() {
        let linear = Track::animated(vec![
            Keyframe { t: 0.0, value: Value::Float(0.0), easing: Easing::Linear },
            kf(1.0, 100.0),
        ]);
        let eased = Track::animated(vec![
            Keyframe {
                t: 0.0,
                value: Value::Float(0.0),
                easing: Easing::CubicBezier(0.25, 0.1, 0.25, 1.0),
            },
            kf(1.0, 100.0),
        ]);
        let a = linear.evaluate(0.5).as_f32();
        let b = eased.evaluate(0.5).as_f32();
        assert!((a - 50.0).abs() < 1e-4);
        assert!((b - 80.24).abs() < 0.2, "eased mid value {b}");
        assert!(b > a + 25.0);
    }

    #[test]
    fn vec2_interpolates_per_component() {
        let tr = Track::animated(vec![
            Keyframe { t: 0.0, value: Value::Vec2([0.0, 100.0]), easing: Easing::Linear },
            Keyframe { t: 1.0, value: Value::Vec2([100.0, 200.0]), easing: Easing::Linear },
        ]);
        assert_eq!(tr.evaluate(0.5), Value::Vec2([50.0, 150.0]));
    }

    #[test]
    fn add_edit_move_remove_keyframe() {
        let mut tr = Track::fixed(Value::Float(0.0));
        tr.set_keyframe(0.0, Value::Float(0.0), Easing::Linear);
        tr.set_keyframe(1.0, Value::Float(1.0), Easing::Linear);
        tr.set_keyframe(0.5, Value::Float(0.5), Easing::CUBIC_DEFAULT_EASE_IN_OUT);
        assert_eq!(tr.keyframes.len(), 3);
        assert_eq!(tr.evaluate(0.5), Value::Float(0.5));
        tr.set_keyframe(0.5, Value::Float(0.8), Easing::CUBIC_DEFAULT_EASE_IN_OUT);
        assert_eq!(tr.keyframes.len(), 3);
        assert_eq!(tr.evaluate(0.5), Value::Float(0.8));
        tr.move_keyframe(0.5, 0.75).unwrap();
        assert!((tr.keyframes[1].t - 0.75).abs() < 1e-6);
        assert!(tr.keyframes[0].t < tr.keyframes[1].t && tr.keyframes[1].t < tr.keyframes[2].t);
        assert!(tr.move_keyframe(0.75, 1.0).is_err(), "collision must fail");
        assert!(tr.remove_keyframe(0.75));
        assert!(!tr.remove_keyframe(0.75));
        assert_eq!(tr.keyframes.len(), 2);
        tr.validate().unwrap();
    }

    #[test]
    fn validate_accepts_unsorted_like_real_presets_and_evaluates_in_time_order() {
        // Real reference presets contain e.g. keyframes 0.983992 then 0 inside one property.
        // Constructed directly (like the XML parser does) to keep file order.
        let tr = Track {
            value: Value::Float(0.0),
            keyframes: vec![kf(0.75, 30.0), kf(0.0, 0.0), kf(0.5, 10.0)],
        };
        assert!(tr.validate().is_ok(), "unsorted keyframes are legal in real files");
        assert!(!tr.is_sorted());
        assert_eq!(tr.evaluate(0.0), Value::Float(0.0));
        assert_eq!(tr.evaluate(0.25), Value::Float(5.0));
        assert_eq!(tr.evaluate(0.5), Value::Float(10.0));
        assert_eq!(tr.evaluate(0.625), Value::Float(20.0));
        assert_eq!(tr.keyframes[0].t, 0.75, "file order preserved");
        assert!(tr.validate().is_ok());
        let nan = Track::animated(vec![Keyframe { t: f32::NAN, value: Value::Float(0.0), easing: Easing::Linear }]);
        assert!(nan.validate().is_err());
    }
}
