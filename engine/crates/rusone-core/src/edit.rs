//! Editing operations on a `Scene`.
//!
//! The Android UI talks to the engine through these operations, serialised as JSON:
//! `apply_op(&mut scene, &json!({ "op": "setTransform", "id": 1, ... }))`. Keeping scene
//! mutation on the Rust side means the UI never re-implements scene logic and every
//! operation is covered by Rust tests.

use crate::blend::BlendMode;
use crate::catalog;
use crate::color::Color;
use crate::easing::Easing;
use crate::keyframe::{Keyframe, Track};
use crate::model::*;
use crate::transform::Transform;
use crate::value::{PropType, Value};
use serde_json::Value as Json;

fn jstr(j: &Json, key: &str) -> Option<String> {
    match j.get(key) {
        Some(Json::String(s)) => Some(s.clone()),
        Some(Json::Number(n)) => Some(n.to_string()),
        Some(Json::Bool(b)) => Some(b.to_string()),
        _ => None,
    }
}

fn jf32(j: &Json, key: &str) -> Option<f32> {
    match j.get(key) {
        Some(Json::Number(n)) => n.as_f64().map(|v| v as f32),
        Some(Json::String(s)) => s.parse::<f32>().ok(),
        _ => None,
    }
}

fn jid(j: &Json) -> Result<i64, String> {
    match j.get("id") {
        Some(Json::Number(n)) => n.as_i64().ok_or_else(|| "id must be an integer".to_string()),
        Some(Json::String(s)) => s.parse::<i64>().map_err(|_| format!("invalid id '{s}'")),
        _ => Err("missing id".to_string()),
    }
}

fn parse_value(ty: PropType, raw: &str) -> Result<Value, String> {
    Value::parse(ty, raw)
}

/// Type of an effect parameter, from the catalogue definition.
fn effect_param_type(effect_id: &str, param: &str) -> PropType {
    if let Some(def) = catalog::effect(effect_id) {
        if let Some(p) = def.param(param) {
            return match p.tag.as_str() {
                "switch" => PropType::Bool,
                "color" => PropType::Color,
                "point" | "hue-disc" => PropType::Vec2,
                "xyz" => PropType::Vec3,
                "orient" => PropType::Quat,
                "texture" | "tip" => PropType::String,
                _ => PropType::Float,
            };
        }
    }
    PropType::Float
}

fn shape_param_type(template: &str, param: &str) -> PropType {
    let slug = template.trim_start_matches('.');
    if let Some(def) = catalog::shape(slug) {
        if let Some(p) = def.param(param) {
            return match p.tag.as_str() {
                "point" | "size" => PropType::Vec2,
                "switch" => PropType::Bool,
                _ => PropType::Float,
            };
        }
    }
    PropType::Float
}

fn transform_track<'a>(tf: &'a mut Transform, prop: &str) -> Result<(&'a mut Track, PropType), String> {
    Ok(match prop {
        "location" => (&mut tf.location, PropType::Vec3),
        "pivot" | "anchor" => (&mut tf.pivot, PropType::Vec2),
        "scale" => (&mut tf.scale, PropType::Vec2),
        "skew" => (&mut tf.skew, PropType::Vec2),
        "rotation" => (&mut tf.rotation, PropType::Float),
        "opacity" => (&mut tf.opacity, PropType::Float),
        other => return Err(format!("unknown transform property '{other}'")),
    })
}

/// Apply one JSON edit operation in place.
///
/// Supported `op` values:
/// `addShape`, `addText`, `addNull`, `delete`, `rename`, `setTransform`,
/// `setBlending`, `setTiming`, `reorder`, `keyframe`, `keyframeRemove`,
/// `effectAdd`, `effectRemove`, `effectParam`, `shapeParam`, `setFillColor`,
/// `setHidden`, `setProjectTitle`, `setTextContent`.
pub fn apply_op(scene: &mut Scene, op: &Json) -> Result<String, String> {
    let kind = op.get("op").and_then(|v| v.as_str()).ok_or_else(|| "missing 'op'".to_string())?;
    match kind {
        "addShape" => {
            let template = jstr(op, "template").unwrap_or_else(|| ".rect".into());
            let template = if template.starts_with('.') { template } else { format!(".{template}") };
            let base = jstr(op, "baseName").unwrap_or_else(|| {
                let slug = template.trim_start_matches('.');
                let mut chars = slug.chars();
                match chars.next() {
                    Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
                    None => "Shape".into(),
                }
            });
            let label = scene.numbered_label(&base);
            let id = scene.next_id();
            let mut el = Element::shape(id, &label, &template, 0.0, scene.total_time);
            // Centre new shapes on the canvas.
            el.transform.location.value = Value::Vec3([scene.width as f32 / 2.0, scene.height as f32 / 2.0, 0.0]);
            // Catalogue defaults for template params.
            if let Some(def) = catalog::shape(template.trim_start_matches('.')) {
                if let ElementKind::Shape(sh) = &mut el.kind {
                    for p in &def.params {
                        if let Some(d) = &p.default {
                            let ty = shape_param_type(&template, &p.id);
                            if let Ok(v) = Value::parse(ty, d) {
                                sh.params.push(Property::fixed(&p.id, ty, v));
                            }
                        }
                    }
                }
            }
            let id = scene.add_element(el);
            Ok(id.to_string())
        }
        "addText" => {
            let content = jstr(op, "content").unwrap_or_else(|| "Text".into());
            let label = match jstr(op, "label") {
                Some(l) => l,
                None => scene.numbered_label("Text"),
            };
            let id = scene.next_id();
            let mut el = Element::text(id, &label, &content, 0.0, scene.total_time);
            el.transform.location.value = Value::Vec3([scene.width as f32 / 2.0, scene.height as f32 / 2.0, 0.0]);
            if let ElementKind::Text(t) = &mut el.kind {
                if let Some(sz) = jf32(op, "size") {
                    t.size = sz;
                }
            }
            let id = scene.add_element(el);
            Ok(id.to_string())
        }
        "addNull" => {
            let label = scene.numbered_label("Null");
            let id = scene.next_id();
            let el = Element::null_object(id, &label, 0.0, scene.total_time);
            Ok(scene.add_element(el).to_string())
        }
        "addImage" => {
            let src = jstr(op, "src").ok_or_else(|| "missing src".to_string())?;
            let label = match jstr(op, "label") {
                Some(l) => l,
                None => scene.numbered_label("Image"),
            };
            let id = scene.next_id();
            let mut el = Element::shape(id, &label, ".rect", 0.0, scene.total_time);
            el.fill_type = Some("media".into());
            el.fill_media = Some(src);
            el.fill_color = None;
            el.transform.location.value = Value::Vec3([scene.width as f32 / 2.0, scene.height as f32 / 2.0, 0.0]);
            Ok(scene.add_element(el).to_string())
        }
        "setFillMedia" => {
            let id = jid(op)?;
            let src = jstr(op, "src").ok_or_else(|| "missing src".to_string())?;
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            el.fill_type = Some("media".into());
            el.fill_media = Some(src);
            Ok("ok".into())
        }
        "addAudio" => {
            let src = jstr(op, "src").ok_or_else(|| "missing src".to_string())?;
            let label = match jstr(op, "label") {
                Some(l) => l,
                None => scene.numbered_label("Audio"),
            };
            let id = scene.next_id();
            let mut el = Element::new(id, &label, ElementKind::Audio, 0.0, scene.total_time);
            el.has_transform = false;
            el.set_attr("src", src);
            Ok(scene.add_element(el).to_string())
        }
        "group" => {
            let ids: Vec<i64> = op
                .get("ids")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_i64()).collect())
                .unwrap_or_default();
            if ids.is_empty() {
                return Err("group needs at least one id".to_string());
            }
            for id in &ids {
                if scene.element(*id).is_none() {
                    return Err(format!("no element with id {id}"));
                }
            }
            let label = scene.numbered_label("Group");
            let gid = scene.next_id();
            // Group origin at canvas (0,0) so the children keep their world transforms.
            let mut group = Element::null_object(gid, &label, 0.0, scene.total_time);
            group.transform.location.value = Value::Vec3([0.0, 0.0, 0.0]);
            let gid = scene.add_element(group);
            for id in ids {
                if let Some(el) = scene.element_mut(id) {
                    el.parent = Some(gid);
                }
            }
            Ok(gid.to_string())
        }
        "duplicate" => {
            let id = jid(op)?;
            let src_el = scene.element(id).ok_or_else(|| format!("no element with id {id}"))?.clone();
            let base = src_el
                .label
                .clone()
                .unwrap_or_else(|| "Layer".into())
                .trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ')
                .trim()
                .to_string();
            let base = if base.is_empty() { "Layer".to_string() } else { base };
            let label = scene.numbered_label(&base);
            let mut el = src_el.clone();
            el.id = scene.next_id();
            el.label = Some(label);
            let new_id = scene.add_element(el);
            Ok(new_id.to_string())
        }
        "applyTemplate" => {
            let name = jstr(op, "name").ok_or_else(|| "missing name".to_string())?;
            let dur = scene.total_time;
            let (w, h) = (scene.width as f32, scene.height as f32);
            let ease = Easing::parse("cubicBezier 0.42 0.0 0.58 1.0").unwrap_or(Easing::Linear);
            match name.as_str() {
                "title" => {
                    let label = scene.numbered_label("Title");
                    let id = scene.next_id();
                    let mut t = Element::text(id, &label, "Title", 0.0, dur);
                    t.transform.location.value = Value::Vec3([w / 2.0, h / 2.0, 0.0]);
                    if let ElementKind::Text(td) = &mut t.kind {
                        td.size = 16.0;
                        td.align = "center".into();
                    }
                    t.transform.opacity = Track::animated(vec![
                        Keyframe { t: 0.0, value: Value::Float(0.0), easing: ease.clone() },
                        Keyframe { t: 0.25, value: Value::Float(1.0), easing: Easing::Linear },
                    ]);
                    t.transform.scale = Track::animated(vec![
                        Keyframe { t: 0.0, value: Value::Vec2([0.6, 0.6]), easing: ease.clone() },
                        Keyframe { t: 0.3, value: Value::Vec2([1.0, 1.0]), easing: Easing::Linear },
                    ]);
                    let id = scene.add_element(t);
                    Ok(id.to_string())
                }
                "lower_third" => {
                    let gid = scene.next_id();
                    let mut group = Element::null_object(gid, &scene.numbered_label("Lower Third"), 0.0, dur);
                    group.transform.location = Track::animated(vec![
                        Keyframe { t: 0.0, value: Value::Vec3([-w * 0.6, 0.0, 0.0]), easing: ease.clone() },
                        Keyframe { t: 0.2, value: Value::Vec3([0.0, 0.0, 0.0]), easing: Easing::Linear },
                    ]);
                    let gid = scene.add_element(group);
                    let bar_id = scene.next_id();
                    let mut bar = Element::shape(bar_id, &scene.numbered_label("Bar"), ".rect", 0.0, dur);
                    bar.parent = Some(gid);
                    bar.transform.location.value = Value::Vec3([w * 0.5, h * 0.82, 0.0]);
                    bar.transform.scale.value = Value::Vec2([0.7, 0.12]);
                    bar.fill_color = Some(Track::fixed(Value::Color(Color::rgba(0.0, 1.0, 0.66, 1.0))));
                    scene.add_element(bar);
                    let cap_id = scene.next_id();
                    let mut cap = Element::text(cap_id, &scene.numbered_label("Caption"), "Caption", 0.0, dur);
                    cap.parent = Some(gid);
                    cap.transform.location.value = Value::Vec3([w * 0.5, h * 0.82, 0.0]);
                    if let ElementKind::Text(td) = &mut cap.kind {
                        td.size = 6.0;
                        td.align = "center".into();
                    }
                    cap.fill_color = Some(Track::fixed(Value::Color(Color::rgba(0.07, 0.07, 0.1, 1.0))));
                    scene.add_element(cap);
                    Ok(gid.to_string())
                }
                "color_pop" => {
                    let label = scene.numbered_label("Pop");
                    let id = scene.next_id();
                    let mut c = Element::shape(id, &label, ".circle", 0.0, dur);
                    c.transform.location.value = Value::Vec3([w / 2.0, h / 2.0, 0.0]);
                    c.transform.scale = Track::animated(vec![
                        Keyframe { t: 0.0, value: Value::Vec2([0.0, 0.0]), easing: ease.clone() },
                        Keyframe { t: 0.3, value: Value::Vec2([1.0, 1.0]), easing: Easing::Linear },
                        Keyframe { t: 0.6, value: Value::Vec2([0.8, 0.8]), easing: Easing::Linear },
                        Keyframe { t: 1.0, value: Value::Vec2([1.0, 1.0]), easing: Easing::Linear },
                    ]);
                    c.fill_color = Some(Track::fixed(Value::Color(Color::parse("#FF00FFA8").unwrap())));
                    let id = scene.add_element(c);
                    Ok(id.to_string())
                }
                other => Err(format!("unknown template '{other}'")),
            }
        }
        "delete" => {
            let id = jid(op)?;
            if scene.remove_element(id) {
                Ok("ok".into())
            } else {
                Err(format!("no element with id {id}"))
            }
        }
        "rename" => {
            let id = jid(op)?;
            let label = jstr(op, "label").ok_or_else(|| "missing label".to_string())?;
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            el.label = Some(label);
            Ok("ok".into())
        }
        "setHidden" => {
            let id = jid(op)?;
            let hidden = op.get("hidden").and_then(|v| v.as_bool()).ok_or_else(|| "missing hidden".to_string())?;
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            el.hidden = hidden;
            Ok("ok".into())
        }
        "setProjectTitle" => {
            let title = jstr(op, "title").ok_or_else(|| "missing title".to_string())?;
            if title.trim().is_empty() {
                return Err("title must not be empty".into());
            }
            scene.title = title;
            Ok("ok".into())
        }
        "setTextContent" => {
            let id = jid(op)?;
            let content = jstr(op, "content").ok_or_else(|| "missing content".to_string())?;
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            match &mut el.kind {
                ElementKind::Text(t) => {
                    t.content = content;
                    Ok("ok".into())
                }
                _ => Err(format!("element {id} is not a text layer")),
            }
        }
        "setTransform" => {
            let id = jid(op)?;
            let prop = jstr(op, "prop").ok_or_else(|| "missing prop".to_string())?;
            let raw = jstr(op, "value").ok_or_else(|| "missing value".to_string())?;
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            let (track, ty) = transform_track(&mut el.transform, &prop)?;
            let v = parse_value(ty, &raw)?;
            track.value = v;
            Ok("ok".into())
        }
        "setFillColor" => {
            let id = jid(op)?;
            let raw = jstr(op, "value").ok_or_else(|| "missing value".to_string())?;
            let c = Color::parse(&raw)?;
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            match &mut el.fill_color {
                Some(t) => t.value = Value::Color(c),
                None => el.fill_color = Some(Track::fixed(Value::Color(c))),
            }
            Ok("ok".into())
        }
        "setBlending" => {
            let id = jid(op)?;
            let raw = jstr(op, "mode").unwrap_or_else(|| "normal".into());
            let mode = BlendMode::parse(&raw).ok_or_else(|| format!("unknown blend mode '{raw}'"))?;
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            el.blending = if mode == BlendMode::Normal { None } else { Some(mode) };
            Ok("ok".into())
        }
        "setTiming" => {
            let id = jid(op)?;
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            if let Some(s) = jf32(op, "startTime") {
                el.start_time = s;
            }
            if let Some(e) = jf32(op, "endTime") {
                el.end_time = e;
            }
            if el.end_time <= el.start_time {
                return Err("endTime must be greater than startTime".into());
            }
            Ok("ok".into())
        }
        "reorder" => {
            let id = jid(op)?;
            let to = jf32(op, "toIndex").ok_or_else(|| "missing toIndex".to_string())? as usize;
            let from = scene
                .elements
                .iter()
                .position(|e| e.id == id)
                .ok_or_else(|| format!("no element with id {id}"))?;
            let el = scene.elements.remove(from);
            let to = to.min(scene.elements.len());
            scene.elements.insert(to, el);
            Ok(to.to_string())
        }
        "keyframe" => {
            let id = jid(op)?;
            let t = jf32(op, "t").ok_or_else(|| "missing keyframe time t".to_string())?;
            if !(0.0..=1.0).contains(&t) {
                return Err(format!("keyframe time t={t} out of range 0..1"));
            }
            let raw = jstr(op, "value").ok_or_else(|| "missing value".to_string())?;
            let easing = match jstr(op, "easing") {
                Some(e) => Easing::parse(&e)?,
                None => Easing::Linear,
            };
            let target = op.get("target").ok_or_else(|| "missing target".to_string())?;
            let kind = target.get("kind").and_then(|v| v.as_str()).unwrap_or("transform");
            let param = target.get("param").and_then(|v| v.as_str()).ok_or_else(|| "missing target.param".to_string())?;
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            match kind {
                "transform" => {
                    let (track, ty) = transform_track(&mut el.transform, param)?;
                    let v = parse_value(ty, &raw)?;
                    track.set_keyframe(t, v, easing);
                }
                "effect" => {
                    let fx_id = target.get("effect").and_then(|v| v.as_str()).ok_or_else(|| "missing target.effect".to_string())?;
                    let fx = el
                        .effects
                        .iter_mut()
                        .find(|f| f.id == fx_id)
                        .ok_or_else(|| format!("element {id} has no effect {fx_id}"))?;
                    let ty = fx
                        .param(param)
                        .map(|p| p.ty)
                        .unwrap_or_else(|| effect_param_type(fx_id, param));
                    let v = parse_value(ty, &raw)?;
                    match fx.properties.iter_mut().find(|p| p.name == param) {
                        Some(p) => p.track.set_keyframe(t, v, easing),
                        None => {
                            let mut track = Track::fixed(v.clone());
                            track.set_keyframe(t, v, easing);
                            fx.properties.push(Property { name: param.to_string(), ty, track });
                        }
                    }
                }
                "shape" => {
                    let template = match &el.kind {
                        ElementKind::Shape(sh) => sh.template.clone().unwrap_or_default(),
                        _ => String::new(),
                    };
                    match &mut el.kind {
                        ElementKind::Shape(sh) => {
                            let ty = sh
                                .params
                                .iter()
                                .find(|p| p.name == param)
                                .map(|p| p.ty)
                                .unwrap_or_else(|| shape_param_type(&template, param));
                            let v = parse_value(ty, &raw)?;
                            match sh.params.iter_mut().find(|p| p.name == param) {
                                Some(p) => p.track.set_keyframe(t, v, easing),
                                None => {
                                    let mut track = Track::fixed(v.clone());
                                    track.set_keyframe(t, v, easing);
                                    sh.params.push(Property { name: param.to_string(), ty, track });
                                }
                            }
                        }
                        _ => return Err(format!("element {id} is not a shape")),
                    }
                }
                other => return Err(format!("unknown keyframe target kind '{other}'")),
            }
            Ok("ok".into())
        }
        "keyframeRemove" => {
            let id = jid(op)?;
            let t = jf32(op, "t").ok_or_else(|| "missing keyframe time t".to_string())?;
            let target = op.get("target").ok_or_else(|| "missing target".to_string())?;
            let kind = target.get("kind").and_then(|v| v.as_str()).unwrap_or("transform");
            let param = target.get("param").and_then(|v| v.as_str()).ok_or_else(|| "missing target.param".to_string())?;
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            let track = match kind {
                "transform" => transform_track(&mut el.transform, param)?.0,
                "effect" => {
                    let fx_id = target.get("effect").and_then(|v| v.as_str()).ok_or_else(|| "missing target.effect".to_string())?;
                    let fx = el.effects.iter_mut().find(|f| f.id == fx_id).ok_or_else(|| format!("element {id} has no effect {fx_id}"))?;
                    &mut fx
                        .properties
                        .iter_mut()
                        .find(|p| p.name == param)
                        .ok_or_else(|| format!("effect {fx_id} has no param {param}"))?
                        .track
                }
                "shape" => match &mut el.kind {
                    ElementKind::Shape(sh) => &mut sh
                        .params
                        .iter_mut()
                        .find(|p| p.name == param)
                        .ok_or_else(|| format!("shape has no param {param}"))?
                        .track,
                    _ => return Err(format!("element {id} is not a shape")),
                },
                other => return Err(format!("unknown keyframe target kind '{other}'")),
            };
            if track.remove_keyframe(t) {
                Ok("ok".into())
            } else {
                Err(format!("no keyframe at t={t}"))
            }
        }
        "setKeyframeEasing" => {
            let id = jid(op)?;
            let t = jf32(op, "t").ok_or_else(|| "missing keyframe time t".to_string())?;
            let raw = jstr(op, "easing").ok_or_else(|| "missing easing".to_string())?;
            let easing = Easing::parse(&raw)?;
            let target = op.get("target").ok_or_else(|| "missing target".to_string())?;
            let kind = target.get("kind").and_then(|v| v.as_str()).unwrap_or("transform");
            let param = target.get("param").and_then(|v| v.as_str()).ok_or_else(|| "missing target.param".to_string())?;
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            let track = match kind {
                "transform" => transform_track(&mut el.transform, param)?.0,
                "effect" => {
                    let fx_id = target.get("effect").and_then(|v| v.as_str()).ok_or_else(|| "missing target.effect".to_string())?;
                    let fx = el.effects.iter_mut().find(|f| f.id == fx_id).ok_or_else(|| format!("element {id} has no effect {fx_id}"))?;
                    &mut fx
                        .properties
                        .iter_mut()
                        .find(|p| p.name == param)
                        .ok_or_else(|| format!("effect {fx_id} has no param {param}"))?
                        .track
                }
                "shape" => match &mut el.kind {
                    ElementKind::Shape(sh) => &mut sh
                        .params
                        .iter_mut()
                        .find(|p| p.name == param)
                        .ok_or_else(|| format!("shape has no param {param}"))?
                        .track,
                    _ => return Err(format!("element {id} is not a shape")),
                },
                other => return Err(format!("unknown keyframe target kind '{other}'")),
            };
            let kf = track
                .keyframes
                .iter_mut()
                .find(|k| (k.t - t).abs() < 1e-6)
                .ok_or_else(|| format!("no keyframe at t={t}"))?;
            kf.easing = easing;
            Ok("ok".into())
        }
        "setClippingMask" => {
            let id = jid(op)?;
            let on = match op.get("enabled") {
                Some(Json::Bool(b)) => *b,
                Some(Json::String(s)) => s == "true",
                Some(Json::Number(n)) => n.as_f64().unwrap_or(0.0) != 0.0,
                _ => return Err("missing enabled (bool)".to_string()),
            };
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            el.clipping_mask = on;
            Ok("ok".into())
        }
        "setSpeed" => {
            let id = jid(op)?;
            let speed = jf32(op, "speed").ok_or_else(|| "missing speed".to_string())?;
            if !speed.is_finite() || speed < 0.0 {
                return Err(format!("speed {speed} must be a finite number >= 0"));
            }
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            if (speed - 1.0).abs() < 1e-6 && op.get("keepKeyframes").map(|v| v != &Json::Bool(true)).unwrap_or(true) {
                el.speed_map = None;
            } else {
                el.speed_map = Some(Track::fixed(Value::Float(speed)));
            }
            Ok("ok".into())
        }
        "effectAdd" => {
            let id = jid(op)?;
            let fx_id = jstr(op, "effect").ok_or_else(|| "missing effect id".to_string())?;
            let def = catalog::effect(&fx_id).ok_or_else(|| format!("unknown effect '{fx_id}'"))?;
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            if el.effects.iter().any(|f| f.id == fx_id) {
                return Err(format!("effect {fx_id} is already on element {id}"));
            }
            let mut fx = EffectInstance::new(fx_id.clone());
            for p in &def.params {
                if let Some(d) = &p.default {
                    let ty = effect_param_type(&fx_id, &p.id);
                    if let Ok(v) = Value::parse(ty, d) {
                        fx.properties.push(Property::fixed(&p.id, ty, v));
                    }
                }
            }
            el.effects.push(fx);
            Ok("ok".into())
        }
        "effectRemove" => {
            let id = jid(op)?;
            let fx_id = jstr(op, "effect").ok_or_else(|| "missing effect id".to_string())?;
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            let before = el.effects.len();
            el.effects.retain(|f| f.id != fx_id);
            if el.effects.len() == before {
                return Err(format!("element {id} has no effect {fx_id}"));
            }
            Ok("ok".into())
        }
        "effectParam" => {
            let id = jid(op)?;
            let fx_id = jstr(op, "effect").ok_or_else(|| "missing effect id".to_string())?;
            let param = jstr(op, "param").ok_or_else(|| "missing param".to_string())?;
            let raw = jstr(op, "value").ok_or_else(|| "missing value".to_string())?;
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            let fx = el.effects.iter_mut().find(|f| f.id == fx_id).ok_or_else(|| format!("element {id} has no effect {fx_id}"))?;
            let ty = fx.param(&param).map(|p| p.ty).unwrap_or_else(|| effect_param_type(&fx_id, &param));
            let v = parse_value(ty, &raw)?;
            match fx.properties.iter_mut().find(|p| p.name == param) {
                Some(p) => p.track.value = v,
                None => fx.properties.push(Property::fixed(&param, ty, v)),
            }
            Ok("ok".into())
        }
        "shapeParam" => {
            let id = jid(op)?;
            let param = jstr(op, "param").ok_or_else(|| "missing param".to_string())?;
            let raw = jstr(op, "value").ok_or_else(|| "missing value".to_string())?;
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            let template = match &el.kind {
                ElementKind::Shape(sh) => sh.template.clone().unwrap_or_default(),
                _ => return Err(format!("element {id} is not a shape")),
            };
            let ty = shape_param_type(&template, &param);
            let v = parse_value(ty, &raw)?;
            if let ElementKind::Shape(sh) = &mut el.kind {
                match sh.params.iter_mut().find(|p| p.name == param) {
                    Some(p) => p.track.value = v,
                    None => sh.params.push(Property::fixed(&param, ty, v)),
                }
            }
            Ok("ok".into())
        }
        "moveKeyframe" => {
            let id = jid(op)?;
            let from = jf32(op, "from").ok_or_else(|| "missing from time".to_string())?;
            let to = jf32(op, "to").ok_or_else(|| "missing to time".to_string())?;
            if !(0.0..=1.0).contains(&to) {
                return Err(format!("keyframe time to={to} out of range 0..1"));
            }
            let target = op.get("target").ok_or_else(|| "missing target".to_string())?;
            let kind = target.get("kind").and_then(|v| v.as_str()).unwrap_or("transform");
            let param = target.get("param").and_then(|v| v.as_str()).unwrap_or("");
            let el = scene.element_mut(id).ok_or_else(|| format!("no element with id {id}"))?;
            let mut moved = 0usize;
            fn move_in_track(track: &mut Track, from: f32, to: f32, moved: &mut usize) -> Result<(), String> {
                let has_from = track.keyframes.iter().any(|k| (k.t - from).abs() < 1e-6);
                if !has_from {
                    return Ok(());
                }
                let dup = track.keyframes.iter().any(|k| (k.t - to).abs() < 1e-6);
                if dup && (from - to).abs() >= 1e-6 {
                    return Err(format!("a keyframe already exists at t={to}"));
                }
                if let Some(kf) = track.keyframes.iter_mut().find(|k| (k.t - from).abs() < 1e-6) {
                    kf.t = to;
                }
                *moved += 1;
                Ok(())
            }
            if kind == "transformAll" {
                for name in ["location", "pivot", "scale", "skew", "rotation", "opacity"] {
                    let t = transform_track(&mut el.transform, name)?.0;
                    move_in_track(t, from, to, &mut moved)?;
                }
            } else {
                let track = match kind {
                    "transform" => transform_track(&mut el.transform, param)?.0,
                    "effect" => {
                        let fx_id = target.get("effect").and_then(|v| v.as_str()).ok_or_else(|| "missing target.effect".to_string())?;
                        let fx = el.effects.iter_mut().find(|f| f.id == fx_id).ok_or_else(|| format!("element {id} has no effect {fx_id}"))?;
                        &mut fx
                            .properties
                            .iter_mut()
                            .find(|p| p.name == param)
                            .ok_or_else(|| format!("effect {fx_id} has no param {param}"))?
                            .track
                    }
                    "shape" => match &mut el.kind {
                        ElementKind::Shape(sh) => &mut sh
                            .params
                            .iter_mut()
                            .find(|p| p.name == param)
                            .ok_or_else(|| format!("shape has no param {param}"))?
                            .track,
                        _ => return Err(format!("element {id} is not a shape")),
                    },
                    other => return Err(format!("unknown keyframe target kind '{other}'")),
                };
                move_in_track(track, from, to, &mut moved)?;
            }
            if moved == 0 {
                return Err(format!("no keyframe at t={from}"));
            }
            Ok("ok".into())
        }
        "setParent" => {
            let id = jid(op)?;
            let parent = match op.get("parent") {
                None | Some(Json::Null) => None,
                Some(Json::Number(n)) => Some(n.as_i64().ok_or_else(|| "parent must be an integer".to_string())?),
                Some(Json::String(s)) if s.is_empty() => None,
                Some(Json::String(s)) => Some(s.parse::<i64>().map_err(|_| format!("invalid parent id '{s}'"))?),
                _ => return Err("parent must be an id or null".to_string()),
            };
            if scene.element(id).is_none() {
                return Err(format!("no element with id {id}"));
            }
            if let Some(pid) = parent {
                if pid == id {
                    return Err("an element cannot be its own parent".into());
                }
                if scene.element(pid).is_none() {
                    return Err(format!("no element with id {pid}"));
                }
                let mut cur = Some(pid);
                let mut guard = 0;
                while let Some(cid) = cur {
                    if cid == id {
                        return Err(format!("parent {pid} would create a cycle through {id}"));
                    }
                    cur = scene.element(cid).and_then(|e| e.parent);
                    guard += 1;
                    if guard > 1000 {
                        return Err("parent chain too deep".into());
                    }
                }
            }
            scene.element_mut(id).unwrap().parent = parent;
            Ok("ok".into())
        }
        other => Err(format!("unknown op '{other}'")),
    }
}

/// Apply a batch of operations. Stops at the first error and reports which one failed.
pub fn apply_ops(scene: &mut Scene, ops: &[Json]) -> Result<(), String> {
    for (i, op) in ops.iter().enumerate() {
        apply_op(scene, op).map_err(|e| format!("op #{i}: {e}"))?;
    }
    Ok(())
}

/// Apply a JSON array of operations to a project XML document, returning the new XML.
pub fn apply_ops_xml(xml: &str, ops_json: &str) -> Result<String, String> {
    let mut scene = crate::xml::parse_scene(xml)?;
    let ops: Json = serde_json::from_str(ops_json).map_err(|e| format!("invalid ops JSON: {e}"))?;
    let list = match ops {
        Json::Array(a) => a,
        obj @ Json::Object(_) => vec![obj],
        _ => return Err("ops JSON must be an object or an array of objects".into()),
    };
    apply_ops(&mut scene, &list)?;
    scene.validate()?;
    Ok(crate::xml::write_scene(&scene))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn scene() -> Scene {
        Scene::new_project("Edit Test", 1080, 1920, 4000.0)
    }

    #[test]
    fn add_layers_and_assign_ids_and_labels() {
        let mut s = scene();
        assert_eq!(apply_op(&mut s, &json!({"op":"addShape","template":".rect"})).unwrap(), "1");
        assert_eq!(apply_op(&mut s, &json!({"op":"addShape","template":"circle"})).unwrap(), "2");
        assert_eq!(apply_op(&mut s, &json!({"op":"addText","content":"Hello"})).unwrap(), "3");
        assert_eq!(apply_op(&mut s, &json!({"op":"addNull"})).unwrap(), "4");
        let labels: Vec<&str> = s.elements.iter().map(|e| e.label.as_deref().unwrap()).collect();
        assert_eq!(labels, vec!["Rect 1", "Circle 1", "Text 1", "Null 1"]);
        assert_eq!(s.elements[0].transform.location.value, Value::Vec3([540.0, 960.0, 0.0]));
        // Shape template defaults come from the catalog (rect size 100,100).
        match &s.elements[0].kind {
            ElementKind::Shape(sh) => {
                assert_eq!(sh.params.iter().find(|p| p.name == "size").unwrap().track.value, Value::Vec2([100.0, 100.0]));
            }
            _ => panic!(),
        }
        s.validate().unwrap();
    }

    #[test]
    fn transform_edits_and_validation() {
        let mut s = scene();
        let id = apply_op(&mut s, &json!({"op":"addShape","template":".rect"})).unwrap().parse::<i64>().unwrap();
        apply_op(&mut s, &json!({"op":"setTransform","id":id,"prop":"location","value":"120,340,0"})).unwrap();
        apply_op(&mut s, &json!({"op":"setTransform","id":id,"prop":"opacity","value":"0.5"})).unwrap();
        apply_op(&mut s, &json!({"op":"setTransform","id":id,"prop":"scale","value":"2,2"})).unwrap();
        apply_op(&mut s, &json!({"op":"setTransform","id":id,"prop":"rotation","value":"45"})).unwrap();
        let el = s.element(id).unwrap();
        assert_eq!(el.transform.location.value, Value::Vec3([120.0, 340.0, 0.0]));
        assert_eq!(el.transform.opacity.value, Value::Float(0.5));
        assert!(apply_op(&mut s, &json!({"op":"setTransform","id":id,"prop":"location","value":"bad"})).is_err());
        assert!(apply_op(&mut s, &json!({"op":"setTransform","id":id,"prop":"colour","value":"1"})).is_err());
        assert!(apply_op(&mut s, &json!({"op":"setTransform","id":99,"prop":"opacity","value":"1"})).is_err());
    }

    #[test]
    fn keyframes_on_transform_effect_and_shape() {
        let mut s = scene();
        let id = apply_op(&mut s, &json!({"op":"addShape","template":".star"})).unwrap().parse::<i64>().unwrap();
        apply_op(&mut s, &json!({"op":"effectAdd","id":id,"effect":"com.alightcreative.effects.gaussianblur"})).unwrap();
        // Easing on a keyframe controls the segment INTO the next keyframe.
        apply_op(&mut s, &json!({"op":"keyframe","id":id,"target":{"kind":"transform","param":"location"},"t":0.0,"value":"100,100,0","easing":"cubicBezier 0.42 0.0 0.58 1.0"})).unwrap();
        apply_op(&mut s, &json!({"op":"keyframe","id":id,"target":{"kind":"transform","param":"location"},"t":1.0,"value":"900,900,0","easing":"linear"})).unwrap();
        apply_op(&mut s, &json!({"op":"keyframe","id":id,"target":{"kind":"effect","effect":"com.alightcreative.effects.gaussianblur","param":"strength"},"t":0.5,"value":"0.5"})).unwrap();
        apply_op(&mut s, &json!({"op":"keyframe","id":id,"target":{"kind":"shape","param":"outerRadius"},"t":0.0,"value":"100"})).unwrap();
        apply_op(&mut s, &json!({"op":"keyframe","id":id,"target":{"kind":"shape","param":"outerRadius"},"t":1.0,"value":"200"})).unwrap();
        let el = s.element(id).unwrap();
        assert_eq!(el.transform.location.keyframes.len(), 2);
        assert_eq!(el.transform.location.keyframes[0].easing, Easing::CubicBezier(0.42, 0.0, 0.58, 1.0));
        assert_eq!(el.effects[0].param("strength").unwrap().track.evaluate(0.5).as_f32(), 0.5);
        // Ease-in-out at 0.5 gives 0.5 progress for a symmetric curve.
        let mid = el.transform.location.evaluate(0.5).as_vec3();
        assert!((mid[0] - 500.0).abs() < 1.0, "{mid:?}");
        apply_op(&mut s, &json!({"op":"keyframeRemove","id":id,"target":{"kind":"shape","param":"outerRadius"},"t":1.0})).unwrap();
        match &s.element(id).unwrap().kind {
            ElementKind::Shape(sh) => {
                assert_eq!(sh.params.iter().find(|p| p.name == "outerRadius").unwrap().track.keyframes.len(), 1)
            }
            _ => panic!(),
        }
        assert!(apply_op(&mut s, &json!({"op":"keyframe","id":id,"target":{"kind":"transform","param":"location"},"t":2.0,"value":"0,0,0"})).is_err());
        s.validate().unwrap();
    }

    #[test]
    fn effects_blending_timing_reorder_and_delete() {
        let mut s = scene();
        let a = apply_op(&mut s, &json!({"op":"addShape","template":".rect"})).unwrap().parse::<i64>().unwrap();
        let b = apply_op(&mut s, &json!({"op":"addShape","template":".circle"})).unwrap().parse::<i64>().unwrap();
        apply_op(&mut s, &json!({"op":"effectAdd","id":a,"effect":"com.alightcreative.effects.brightcont2"})).unwrap();
        assert!(apply_op(&mut s, &json!({"op":"effectAdd","id":a,"effect":"com.alightcreative.effects.brightcont2"})).is_err(), "duplicate effect");
        assert!(apply_op(&mut s, &json!({"op":"effectAdd","id":a,"effect":"com.alightcreative.nope"})).is_err());
        apply_op(&mut s, &json!({"op":"effectParam","id":a,"effect":"com.alightcreative.effects.brightcont2","param":"brightness","value":"0.3"})).unwrap();
        assert_eq!(s.element(a).unwrap().effects[0].param("brightness").unwrap().track.value, Value::Float(0.3));
        apply_op(&mut s, &json!({"op":"effectRemove","id":a,"effect":"com.alightcreative.effects.brightcont2"})).unwrap();
        assert!(s.element(a).unwrap().effects.is_empty());

        apply_op(&mut s, &json!({"op":"setBlending","id":b,"mode":"screen"})).unwrap();
        assert_eq!(s.element(b).unwrap().blending, Some(BlendMode::Screen));
        assert!(apply_op(&mut s, &json!({"op":"setBlending","id":b,"mode":"nope"})).is_err());

        apply_op(&mut s, &json!({"op":"setTiming","id":b,"startTime":500,"endTime":1500})).unwrap();
        assert_eq!(s.element(b).unwrap().start_time, 500.0);
        assert!(apply_op(&mut s, &json!({"op":"setTiming","id":b,"startTime":2000,"endTime":1500})).is_err());

        apply_op(&mut s, &json!({"op":"reorder","id":a,"toIndex":1})).unwrap();
        assert_eq!(s.elements[0].id, b);
        assert_eq!(s.elements[1].id, a);

        apply_op(&mut s, &json!({"op":"delete","id":b})).unwrap();
        assert_eq!(s.elements.len(), 1);
        assert!(apply_op(&mut s, &json!({"op":"delete","id":b})).is_err());
    }

    #[test]
    fn easing_clipping_mask_and_speed_ops() {
        let mut s = scene();
        let id = apply_op(&mut s, &json!({"op":"addShape","template":".rect"})).unwrap().parse::<i64>().unwrap();
        // Graph editor: change the easing of an existing keyframe (the curve into the next one).
        apply_op(&mut s, &json!({"op":"keyframe","id":id,"target":{"kind":"transform","param":"location"},"t":0.0,"value":"0,0,0","easing":"linear"})).unwrap();
        apply_op(&mut s, &json!({"op":"keyframe","id":id,"target":{"kind":"transform","param":"location"},"t":1.0,"value":"100,0,0","easing":"linear"})).unwrap();
        let linear_mid = s.element(id).unwrap().transform.location.evaluate(0.5).as_vec3()[0];
        assert!((linear_mid - 50.0).abs() < 0.5, "{linear_mid}");
        apply_op(&mut s, &json!({"op":"setKeyframeEasing","id":id,"target":{"kind":"transform","param":"location"},"t":0.0,"easing":"cubicBezier 0.25 0.1 0.25 1.0"})).unwrap();
        let eased_mid = s.element(id).unwrap().transform.location.evaluate(0.5).as_vec3()[0];
        assert!((eased_mid - 80.24).abs() < 0.5, "bezier(0.25,0.1,0.25,1) @0.5 = 0.8024 -> {eased_mid}");
        assert!(apply_op(&mut s, &json!({"op":"setKeyframeEasing","id":id,"target":{"kind":"transform","param":"location"},"t":0.3,"easing":"linear"})).is_err(), "no keyframe at 0.3");
        assert!(apply_op(&mut s, &json!({"op":"setKeyframeEasing","id":id,"target":{"kind":"transform","param":"location"},"t":0.0,"easing":"nope"})).is_err());

        // Clipping mask toggle survives XML round-trip.
        apply_op(&mut s, &json!({"op":"setClippingMask","id":id,"enabled":true})).unwrap();
        assert!(s.element(id).unwrap().clipping_mask);
        let xml = crate::xml::write_scene(&s);
        assert!(xml.contains("clippingMask=\"true\""), "{xml}");
        assert!(crate::xml::parse_scene(&xml).unwrap().element(id).unwrap().clipping_mask);
        apply_op(&mut s, &json!({"op":"setClippingMask","id":id,"enabled":false})).unwrap();
        assert!(!s.element(id).unwrap().clipping_mask);
        assert!(apply_op(&mut s, &json!({"op":"setClippingMask","id":id})).is_err());

        // Speed: constant speed written as attribute, speed 1 clears it.
        apply_op(&mut s, &json!({"op":"setSpeed","id":id,"speed":2.0})).unwrap();
        let xml = crate::xml::write_scene(&s);
        assert!(xml.contains("speed=\"2.0\""), "{xml}");
        let parsed = crate::xml::parse_scene(&xml).unwrap();
        assert_eq!(parsed.element(id).unwrap().speed_map.as_ref().unwrap().value, Value::Float(2.0));
        assert!((parsed.element(id).unwrap().local_time(1000.0) - 0.25).abs() < 1e-4, "constant speed keeps normalised time (1000 of 4000 ms)");
        apply_op(&mut s, &json!({"op":"setSpeed","id":id,"speed":1.0})).unwrap();
        assert!(s.element(id).unwrap().speed_map.is_none());
        assert!(apply_op(&mut s, &json!({"op":"setSpeed","id":id,"speed":-1.0})).is_err());
        s.validate().unwrap();
    }

    #[test]
    fn ops_xml_roundtrip_through_project_format() {
        let xml = crate::xml::write_scene(&scene());
        let ops = json!([
            {"op":"addShape","template":".star"},
            {"op":"addText","content":"Hi"},
            {"op":"setFillColor","id":1,"value":"#FF00FF00"},
            {"op":"effectAdd","id":1,"effect":"com.alightcreative.effects.gaussianblur"}
        ]);
        let out = apply_ops_xml(&xml, &ops.to_string()).unwrap();
        let parsed = crate::xml::parse_scene(&out).unwrap();
        assert_eq!(parsed.elements.len(), 2);
        assert_eq!(parsed.elements[0].fill_color.as_ref().unwrap().value.as_color().to_hex(), "#FF00FF00");
        assert_eq!(parsed.elements[0].effects[0].id, "com.alightcreative.effects.gaussianblur");
        assert!(apply_ops_xml(&xml, "[{\"op\":\"delete\",\"id\":42}]").is_err());
        assert!(apply_ops_xml("not xml", "[]").is_err());
    }

    #[test]
    fn move_keyframe_and_set_parent_ops() {
        let mut s = scene();
        let id = apply_op(&mut s, &json!({"op":"addShape","template":".rect"})).unwrap().parse::<i64>().unwrap();
        let parent_id = apply_op(&mut s, &json!({"op":"addNull"})).unwrap().parse::<i64>().unwrap();
        apply_op(&mut s, &json!({"op":"keyframe","id":id,"target":{"kind":"transform","param":"location"},"t":0.0,"value":"100,100,0","easing":"linear"})).unwrap();
        apply_op(&mut s, &json!({"op":"keyframe","id":id,"target":{"kind":"transform","param":"location"},"t":1.0,"value":"900,100,0","easing":"linear"})).unwrap();
        // Drag the first keyframe from t=0 to t=0.25.
        apply_op(&mut s, &json!({"op":"moveKeyframe","id":id,"target":{"kind":"transform","param":"location"},"from":0.0,"to":0.25})).unwrap();
        let ts: Vec<f32> = s.element(id).unwrap().transform.location.keyframes.iter().map(|k| k.t).collect();
        assert!(ts.contains(&0.25) && !ts.contains(&0.0), "{ts:?}");
        // Moving onto an existing keyframe is an error.
        assert!(apply_op(&mut s, &json!({"op":"moveKeyframe","id":id,"target":{"kind":"transform","param":"location"},"from":0.25,"to":1.0})).is_err());
        assert!(apply_op(&mut s, &json!({"op":"moveKeyframe","id":id,"target":{"kind":"transform","param":"location"},"from":0.5,"to":0.6})).is_err());
        // Parenting: set, reject self, reject cycles, clear.
        apply_op(&mut s, &json!({"op":"setParent","id":id,"parent":parent_id})).unwrap();
        assert_eq!(s.element(id).unwrap().parent, Some(parent_id));
        assert!(apply_op(&mut s, &json!({"op":"setParent","id":id,"parent":id})).is_err());
        assert!(apply_op(&mut s, &json!({"op":"setParent","id":parent_id,"parent":id})).is_err());
        assert!(apply_op(&mut s, &json!({"op":"setParent","id":id,"parent":999})).is_err());
        apply_op(&mut s, &json!({"op":"setParent","id":id,"parent":null})).unwrap();
        assert_eq!(s.element(id).unwrap().parent, None);
        s.validate().unwrap();
    }

    #[test]
    fn ui_ops_hidden_title_text_and_summary_fields() {
        let mut s = scene();
        let shape = apply_op(&mut s, &json!({"op":"addShape","template":".rect"})).unwrap().parse::<i64>().unwrap();
        let text = apply_op(&mut s, &json!({"op":"addText","content":"Old"})).unwrap().parse::<i64>().unwrap();
        apply_op(&mut s, &json!({"op":"setHidden","id":shape,"hidden":true})).unwrap();
        assert!(s.element(shape).unwrap().hidden);
        assert!(apply_op(&mut s, &json!({"op":"setHidden","id":shape})).is_err());
        apply_op(&mut s, &json!({"op":"setProjectTitle","title":"Renamed Project"})).unwrap();
        assert_eq!(s.title, "Renamed Project");
        assert!(apply_op(&mut s, &json!({"op":"setProjectTitle","title":"  "})).is_err());
        apply_op(&mut s, &json!({"op":"setTextContent","id":text,"content":"New \"text\""})).unwrap();
        match &s.element(text).unwrap().kind {
            ElementKind::Text(t) => assert_eq!(t.content, "New \"text\""),
            other => panic!("expected text layer, got {other:?}"),
        }
        assert!(apply_op(&mut s, &json!({"op":"setTextContent","id":shape,"content":"x"})).is_err());
        apply_op(&mut s, &json!({"op":"setFillColor","id":shape,"value":"#FF112233"})).unwrap();
        apply_op(&mut s, &json!({"op":"setClippingMask","id":shape,"enabled":true})).unwrap();
        let j = crate::eval::summary_json(&s);
        assert!(j.contains("\"fillColor\":\"#FF112233\""), "{j}");
        assert!(j.contains("\"clippingMask\":true"), "{j}");
        assert!(j.contains("\"text\":\"New \\\"text\\\"\""), "{j}");
        assert!(j.contains("\"hidden\":true"), "{j}");
    }

    #[test]
    fn media_audio_group_and_duplicate_ops() {
        let mut s = scene();
        let img = apply_op(&mut s, &json!({"op":"addImage","src":"media/photo.png","label":"Photo"}))
            .unwrap()
            .parse::<i64>()
            .unwrap();
        let el = s.element(img).unwrap();
        assert_eq!(el.fill_type.as_deref(), Some("media"));
        assert_eq!(el.fill_media.as_deref(), Some("media/photo.png"));
        assert_eq!(el.label.as_deref(), Some("Photo"));
        let shape = apply_op(&mut s, &json!({"op":"addShape","template":"circle"}))
            .unwrap()
            .parse::<i64>()
            .unwrap();
        apply_op(&mut s, &json!({"op":"setFillMedia","id":shape,"src":"media/a.png"})).unwrap();
        assert_eq!(s.element(shape).unwrap().fill_media.as_deref(), Some("media/a.png"));
        assert!(apply_op(&mut s, &json!({"op":"setFillMedia","id":9999,"src":"x"})).is_err());
        let audio = apply_op(&mut s, &json!({"op":"addAudio","src":"media/song.m4a"}))
            .unwrap()
            .parse::<i64>()
            .unwrap();
        assert!(matches!(s.element(audio).unwrap().kind, ElementKind::Audio));
        assert!(s.element(audio).unwrap().has_transform == false);
        let xml = crate::xml::write_scene(&s);
        let back = crate::xml::parse_scene(&xml).unwrap();
        assert_eq!(back.element(audio).unwrap().attr("src"), Some("media/song.m4a"));
        assert_eq!(back.element(img).unwrap().fill_media.as_deref(), Some("media/photo.png"));
        // group: creates a null group layer and parents every member.
        let gid = apply_op(&mut s, &json!({"op":"group","ids":[img, shape]}))
            .unwrap()
            .parse::<i64>()
            .unwrap();
        assert!(matches!(s.element(gid).unwrap().kind, ElementKind::NullObj));
        assert_eq!(s.element(img).unwrap().parent, Some(gid));
        assert_eq!(s.element(shape).unwrap().parent, Some(gid));
        assert_eq!(s.element(gid).unwrap().label.as_deref(), Some("Group 1"));
        assert!(apply_op(&mut s, &json!({"op":"group","ids":[]})).is_err());
        assert!(apply_op(&mut s, &json!({"op":"group","ids":[12345]})).is_err());
        // duplicate: new id, numbered label, same fill/effects/parent, original untouched.
        apply_op(&mut s, &json!({"op":"effectAdd","id":img,"effect":"com.alightcreative.effects.invert"})).unwrap();
        let dup = apply_op(&mut s, &json!({"op":"duplicate","id":img}))
            .unwrap()
            .parse::<i64>()
            .unwrap();
        assert_ne!(dup, img);
        let d = s.element(dup).unwrap();
        assert_eq!(d.fill_media, s.element(img).unwrap().fill_media);
        assert_eq!(d.parent, Some(gid));
        assert_eq!(d.effects.len(), 1);
        assert_ne!(d.label, s.element(img).unwrap().label);
        assert_eq!(s.elements.len(), 5);
        assert!(apply_op(&mut s, &json!({"op":"duplicate","id":9999})).is_err());
        s.validate().unwrap();
    }

    #[test]
    fn apply_template_ops_build_animated_elements() {
        let mut s = scene();
        let t = apply_op(&mut s, &json!({"op":"applyTemplate","name":"title"}))
            .unwrap()
            .parse::<i64>()
            .unwrap();
        let el = s.element(t).unwrap();
        assert!(matches!(el.kind, ElementKind::Text(_)));
        assert!(el.transform.opacity.is_animated());
        assert_eq!(el.transform.opacity.keyframes.len(), 2);
        assert_eq!(el.transform.scale.keyframes.len(), 2);
        let g = apply_op(&mut s, &json!({"op":"applyTemplate","name":"lower_third"}))
            .unwrap()
            .parse::<i64>()
            .unwrap();
        assert!(matches!(s.element(g).unwrap().kind, ElementKind::NullObj));
        assert_eq!(s.elements.iter().filter(|e| e.parent == Some(g)).count(), 2);
        assert!(s.element(g).unwrap().transform.location.is_animated());
        let c = apply_op(&mut s, &json!({"op":"applyTemplate","name":"color_pop"}))
            .unwrap()
            .parse::<i64>()
            .unwrap();
        assert_eq!(s.element(c).unwrap().transform.scale.keyframes.len(), 4);
        assert!(apply_op(&mut s, &json!({"op":"applyTemplate","name":"nope"})).is_err());
        s.validate().unwrap();
    }
}
