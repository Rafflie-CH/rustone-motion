//! Scene evaluation helpers shared by the renderer and the JNI facade.

use crate::model::{Element, EffectInstance, Scene};
use crate::value::Value;

/// Evaluate an effect instance's parameters at normalised local time `t`.
pub fn eval_effect_params(fx: &EffectInstance, t: f32) -> Vec<(String, Value)> {
    fx.properties
        .iter()
        .map(|p| (p.name.clone(), p.track.evaluate(t)))
        .collect()
}

/// Every element visible at `scene_time_ms` (in z-order, first = back), with the
/// local normalised time used to evaluate its tracks.
pub fn visible_elements(scene: &Scene, scene_time_ms: f32) -> Vec<(&Element, f32)> {
    scene
        .elements
        .iter()
        .filter(|e| e.visible_at(scene_time_ms))
        .map(|e| (e, e.local_time(scene_time_ms)))
        .collect()
}

/// Ordered list of `(render_time, layer_id)` samples for an export at `fps` over the
/// scene duration. The final partial frame is included when it lands before `total_time`.
pub fn frame_times(scene: &Scene, fps: f32) -> Vec<f32> {
    let fps = if fps.is_finite() && fps > 0.0 { fps } else { 30.0 };
    let step = 1000.0 / fps;
    let mut out = Vec::new();
    let mut t = 0.0f32;
    while t < scene.total_time - 1e-3 {
        out.push(t);
        t += step;
    }
    if out.is_empty() {
        out.push(0.0);
    }
    out
}

/// Short machine-readable summary used by the Kotlin layer and the CLI, evaluated at t=0.
pub fn summary_json(scene: &Scene) -> String {
    summary_json_at(scene, 0.0)
}

/// Summary with transform values evaluated at `time_ms` (for the inspector).
pub fn summary_json_at(scene: &Scene, time_ms: f32) -> String {
    let escaped = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let mut out = String::new();
    out.push('{');
    out.push_str(&format!("\"title\":\"{}\",", escaped(&scene.title)));
    out.push_str(&format!("\"width\":{},\"height\":{},", scene.width, scene.height));
    out.push_str(&format!(
        "\"exportWidth\":{},\"exportHeight\":{},",
        scene.export_width, scene.export_height
    ));
    out.push_str(&format!("\"totalTime\":{},", scene.total_time));
    out.push_str(&format!("\"fps\":\"{}\",", escaped(&scene.fps)));
    out.push_str(&format!("\"ffver\":{},", scene.effective_ffver()));
    out.push_str(&format!("\"bgcolor\":\"{}\",", scene.bgcolor.to_hex()));
    out.push_str(&format!("\"mediaCount\":{},", scene.media.len()));
    out.push_str(&format!("\"bookmarkCount\":{},", scene.bookmarks.len()));
    out.push_str(&format!("\"elements\":["));
    for (i, el) in scene.elements.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let kf_times = transform_keyframe_times(el);
        let kf_json: Vec<String> = kf_times.iter().map(|t| format!("{:.4}", t)).collect();
        let tv = el.transform.evaluate(el.local_time(time_ms));
        let fx_ids: Vec<String> = el
            .effects
            .iter()
            .map(|f| format!("\"{}\"", escaped(&f.id)))
            .collect();
        let shape_params_json: Vec<String> = match &el.kind {
            crate::model::ElementKind::Shape(sh) => {
                sh.params
                .iter()
                .map(|p| {
                    let ty = match p.ty {
                        crate::value::PropType::Vec2 => "vec2",
                        crate::value::PropType::Bool => "bool",
                        _ => "float",
                    };
                    format!(
                        "{{\"name\":\"{}\",\"type\":\"{}\",\"value\":\"{}\"}}",
                        escaped(&p.name),
                        ty,
                        escaped(&p.track.evaluate(el.local_time(time_ms)).to_xml())
                    )
                })
                .collect()
            }
            _ => Vec::new(),
        };
        let fill_hex = el
            .fill_color
            .as_ref()
            .map(|t| t.evaluate(el.local_time(time_ms)).as_color().to_hex())
            .unwrap_or_default();
        let text_content = match &el.kind {
            crate::model::ElementKind::Text(t) => t.content.clone(),
            _ => String::new(),
        };
        out.push_str(&format!(
            "{{\"id\":{},\"tag\":\"{}\",\"label\":\"{}\",\"startTime\":{},\"endTime\":{},\"hidden\":{},\"effects\":{},\"animated\":{},\"kfTimes\":[{}],\"location\":[{},{},{}],\"scale\":[{},{}],\"rotation\":{},\"opacity\":{},\"blending\":\"{}\",\"effectIds\":[{}],\"template\":\"{}\",\"shapeParams\":[{}],\"fillColor\":\"{}\",\"clippingMask\":{},\"text\":\"{}\",\"parent\":{}}}",
            el.id,
            el.kind.xml_tag(),
            escaped(el.label.as_deref().unwrap_or("")),
            el.start_time,
            el.end_time,
            el.hidden,
            el.effects.len(),
            element_is_animated(el),
            kf_json.join(","),
            tv.location[0], tv.location[1], tv.location[2],
            tv.scale[0], tv.scale[1],
            tv.rotation, tv.opacity,
            el.blending.unwrap_or_default().id(),
            fx_ids.join(","),
            match &el.kind {
                crate::model::ElementKind::Shape(sh) => sh.template.clone().unwrap_or_default(),
                _ => String::new(),
            },
            shape_params_json.join(","),
            escaped(&fill_hex),
            el.clipping_mask,
            escaped(&text_content),
            el.parent.map(|p| p.to_string()).unwrap_or_else(|| "null".into())
        ));
    }
    out.push_str("]}");
    out
}

fn track_animated(t: &crate::keyframe::Track) -> bool {
    t.is_animated()
}

/// Normalised keyframe times of the six transform tracks, sorted and de-duplicated.
/// Used by the timeline to draw keyframe markers.
pub fn transform_keyframe_times(el: &Element) -> Vec<f32> {
    let tf = &el.transform;
    let mut out: Vec<f32> = Vec::new();
    for t in [&tf.location, &tf.pivot, &tf.scale, &tf.skew, &tf.rotation, &tf.opacity] {
        for k in &t.keyframes {
            if !out.iter().any(|v| (v - k.t).abs() < 1e-4) {
                out.push(k.t);
            }
        }
    }
    out.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    out
}

/// JSON list of the keyframes of one track: `[{"t":0.0,"value":"...","easing":"..."}]`.
/// `kind` is `transform`, `effect` (with `effect` id) or `shape`. Used by the graph
/// editor UI to show and edit the curve of each keyframe.
pub fn track_json(scene: &Scene, id: i64, kind: &str, param: &str, effect: Option<&str>) -> Result<String, String> {
    let el = scene.element(id).ok_or_else(|| format!("no element with id {id}"))?;
    let track = match kind {
        "transform" => match param {
            "location" => &el.transform.location,
            "pivot" | "anchor" => &el.transform.pivot,
            "scale" => &el.transform.scale,
            "skew" => &el.transform.skew,
            "rotation" => &el.transform.rotation,
            "opacity" => &el.transform.opacity,
            other => return Err(format!("unknown transform property '{other}'")),
        },
        "effect" => {
            let fx_id = effect.ok_or_else(|| "missing effect id".to_string())?;
            let fx = el.effects.iter().find(|f| f.id == fx_id).ok_or_else(|| format!("element {id} has no effect {fx_id}"))?;
            &fx.param(param).ok_or_else(|| format!("effect {fx_id} has no param {param}"))?.track
        }
        "shape" => match &el.kind {
            crate::model::ElementKind::Shape(sh) => &sh
                .params
                .iter()
                .find(|p| p.name == param)
                .ok_or_else(|| format!("shape has no param {param}"))?
                .track,
            _ => return Err(format!("element {id} is not a shape")),
        },
        other => return Err(format!("unknown target kind '{other}'")),
    };
    let mut sorted = track.keyframes.clone();
    sorted.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
    let items: Vec<serde_json::Value> = sorted
        .iter()
        .map(|k| {
            serde_json::json!({
                "t": k.t,
                "value": k.value.to_xml(),
                "easing": k.easing.to_string(),
            })
        })
        .collect();
    Ok(serde_json::Value::Array(items).to_string())
}

pub fn element_is_animated(el: &Element) -> bool {
    let tf = &el.transform;
    track_animated(&tf.location)
        || track_animated(&tf.pivot)
        || track_animated(&tf.scale)
        || track_animated(&tf.skew)
        || track_animated(&tf.rotation)
        || track_animated(&tf.opacity)
        || el.fill_color.as_ref().map(track_animated).unwrap_or(false)
        || el.effects.iter().any(|fx| fx.properties.iter().any(|p| p.track.is_animated()))
        || match &el.kind {
            crate::model::ElementKind::Shape(s) => s.params.iter().any(|p| p.track.is_animated()),
            _ => false,
        }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Element;

    #[test]
    fn frame_times_cover_duration() {
        let s = Scene::new_project("t", 100, 100, 1000.0);
        let ft = frame_times(&s, 30.0);
        assert_eq!(ft.len(), 30);
        assert_eq!(ft[0], 0.0);
        assert!((ft[29] - 966.6667).abs() < 0.01);
        let ft = frame_times(&s, 10.0);
        assert_eq!(ft.len(), 10);
    }

    #[test]
    fn visibility_respects_time_window() {
        let mut s = Scene::new_project("t", 100, 100, 3000.0);
        let mut a = Element::shape(1, "A", ".rect", 500.0, 1500.0);
        a.transform.location.value = Value::Vec3([10.0, 20.0, 0.0]);
        s.add_element(a);
        assert!(visible_elements(&s, 100.0).is_empty());
        assert_eq!(visible_elements(&s, 500.0).len(), 1);
        let (_, lt) = visible_elements(&s, 1000.0)[0];
        assert!((lt - 0.5).abs() < 1e-5);
        assert!(visible_elements(&s, 1501.0).is_empty());
    }

    #[test]
    fn track_json_lists_keyframes_with_easing() {
        use crate::easing::Easing;
        use crate::keyframe::{Keyframe, Track};
        let mut s = Scene::new_project("t", 100, 100, 1000.0);
        let mut el = Element::shape(1, "A", ".rect", 0.0, 1000.0);
        el.transform.opacity = Track::animated(vec![
            Keyframe { t: 0.0, value: Value::Float(0.0), easing: Easing::CubicBezier(0.42, 0.0, 0.58, 1.0) },
            Keyframe { t: 1.0, value: Value::Float(1.0), easing: Easing::Linear },
        ]);
        s.add_element(el);
        let j = track_json(&s, 1, "transform", "opacity", None).unwrap();
        let v: serde_json::Value = serde_json::from_str(&j).unwrap();
        assert_eq!(v.as_array().unwrap().len(), 2);
        assert_eq!(v[0]["easing"], "cubicBezier 0.42 0.0 0.58 1.0");
        assert_eq!(v[1]["value"], "1.000000");
        assert!(track_json(&s, 1, "transform", "nope", None).is_err());
        assert!(track_json(&s, 99, "transform", "opacity", None).is_err());
        assert!(track_json(&s, 1, "effect", "strength", Some("com.alightcreative.effects.invert")).is_err());
    }

    #[test]
    fn summary_json_lists_elements() {
        let mut s = Scene::new_project("My \"test\"", 1080, 1920, 3000.0);
        s.add_element(Element::shape(1, "Rectangle 1", ".rect", 0.0, 3000.0));
        let j = summary_json(&s);
        assert!(j.contains("\"title\":\"My \\\"test\\\"\""), "{j}");
        assert!(j.contains("\"id\":1"), "{j}");
        assert!(j.contains("\"animated\":false"), "{j}");
        let mut animated = Element::shape(2, "Anim", ".rect", 0.0, 1000.0);
        animated.transform.opacity = crate::keyframe::Track::animated(vec![
            crate::keyframe::Keyframe { t: 0.0, value: Value::Float(0.0), easing: crate::easing::Easing::Linear },
            crate::keyframe::Keyframe { t: 1.0, value: Value::Float(1.0), easing: crate::easing::Easing::Linear },
        ]);
        assert_eq!(transform_keyframe_times(&animated), vec![0.0, 1.0]);
    }
}
