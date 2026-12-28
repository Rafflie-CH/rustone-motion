//! Scene / project data model.
//!
//! Field names, defaults and serialisation rules follow `PROJECT_FORMAT.md`
//! (reconstructed from the community reverse-engineering notes plus spot checks of real
//! preset files shipped in the reference APK). Anything in the XML we do not model is
//! kept in `extra_attrs` / `extra_children` so a load → save round-trip does not lose it.

use crate::blend::BlendMode;
use crate::color::Color;
use crate::keyframe::Track;
use crate::transform::Transform;
use crate::value::PropType;

pub const PROJECT_FORMAT_VERSION: u32 = 106;
pub const PRESET_FORMAT_VERSION: u32 = 107;
pub const TIME_REMAPPING_VERSION: u32 = 108;
pub const REFERENCE_AM_VERSION: &str = "5.0.273.1028425";
pub const REFERENCE_AM_VER: u32 = 1028425;

/// Default background (`Light Grey`).
pub const DEFAULT_BGCOLOR: &str = "#FFD8D8D8";

#[derive(Clone, Debug, PartialEq)]
pub struct RawXml {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub text: Option<String>,
    /// True when the element had child elements we did not parse.
    pub has_children: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Media {
    pub uri: String,
    pub filename: Option<String>,
    pub title: Option<String>,
    pub mime: Option<String>,
    pub size: Option<u64>,
    pub duration: Option<f32>,
    pub sig: Option<String>,
    pub orientation: Option<i32>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub info_updated: Option<i64>,
    pub extra_attrs: Vec<(String, String)>,
}

impl Media {
    pub fn new(uri: impl Into<String>) -> Self {
        Media {
            uri: uri.into(),
            filename: None,
            title: None,
            mime: None,
            size: None,
            duration: None,
            sig: None,
            orientation: None,
            width: None,
            height: None,
            info_updated: None,
            extra_attrs: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bookmark {
    pub t: f32,
    pub audio: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Property {
    pub name: String,
    pub ty: PropType,
    pub track: Track,
}

impl Property {
    pub fn fixed(name: &str, ty: PropType, value: crate::value::Value) -> Self {
        Property { name: name.to_string(), ty, track: Track::fixed(value) }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EffectInstance {
    pub id: String,
    pub hidden: bool,
    pub locally_applied: bool,
    pub properties: Vec<Property>,
    pub extra_attrs: Vec<(String, String)>,
}

impl EffectInstance {
    pub fn new(id: impl Into<String>) -> Self {
        EffectInstance {
            id: id.into(),
            hidden: false,
            locally_applied: true,
            properties: Vec::new(),
            extra_attrs: Vec::new(),
        }
    }

    pub fn with(mut self, name: &str, ty: PropType, value: crate::value::Value) -> Self {
        self.properties.push(Property::fixed(name, ty, value));
        self
    }

    pub fn param(&self, name: &str) -> Option<&Property> {
        self.properties.iter().find(|p| p.name == name)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Gradient {
    /// `linear`, `radial` or `sweep`.
    pub kind: String,
    pub start_color: Color,
    pub end_color: Color,
    pub start: [f32; 2],
    pub end: [f32; 2],
    /// Optional multi-stop colours: `(position 0..1, colour)`.
    pub stops: Vec<(f32, Color)>,
}

impl Default for Gradient {
    fn default() -> Self {
        Gradient {
            kind: "linear".into(),
            start_color: Color::rgba(0.0, 0.0, 0.0, 1.0),
            end_color: Color::rgba(1.0, 1.0, 1.0, 1.0),
            start: [0.0, 0.0],
            end: [1.0, 1.0],
            stops: Vec::new(),
        }
    }
}

impl Gradient {
    pub fn is_default(&self) -> bool {
        self.kind == "linear"
            && self.start_color == Color::rgba(0.0, 0.0, 0.0, 1.0)
            && self.end_color == Color::rgba(1.0, 1.0, 1.0, 1.0)
            && self.start == [0.0, 0.0]
            && self.end == [1.0, 1.0]
            && self.stops.is_empty()
    }
}

/// Border, shadow, glow, path-stroke or freehand stroke. Kept as an attribute bag so
/// every attribute survives a round-trip; the renderer reads the fields it supports.
#[derive(Clone, Debug, PartialEq)]
pub struct Decoration {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
}

impl Decoration {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    pub fn set(&mut self, name: &str, value: impl Into<String>) {
        let value = value.into();
        if let Some(slot) = self.attrs.iter_mut().find(|(k, _)| k == name) {
            slot.1 = value;
        } else {
            self.attrs.push((name.to_string(), value));
        }
    }

    pub fn enabled(&self) -> bool {
        self.attr("enabled").map(|v| v != "false").unwrap_or(true)
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct ShapeData {
    /// Live template reference, e.g. `.rect` (tail of `com.alightcreative.shapes.rect`).
    pub template: Option<String>,
    pub params: Vec<Property>,
    /// Static SVG path for imported (non-live) shapes.
    pub contour: Option<String>,
    /// Raw `<parameter>` children (knot contours etc.) preserved verbatim.
    pub parameter_children: Vec<RawXml>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextData {
    pub size: f32,
    pub font: Option<String>,
    pub wrap_width: f32,
    pub align: String,
    pub content: String,
}

impl Default for TextData {
    fn default() -> Self {
        TextData { size: 18.0, font: None, wrap_width: 512.0, align: "left".into(), content: String::new() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StrokeDef {
    pub color: Color,
    pub width: f32,
    pub kind: String,
    /// `x, y, pressure` triples.
    pub points: Vec<[f32; 3]>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct DrawingData {
    pub strokes: Vec<StrokeDef>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CameraData {
    /// `perspective` or `orthographic`.
    pub camera_type: String,
    pub fov: f32,
    pub focus_distance: f32,
    pub focus_dof: f32,
    pub focus_blur: f32,
    pub fog: bool,
    pub fog_color: Color,
    pub fog_near_z: f32,
    pub fog_far_z: f32,
}

impl Default for CameraData {
    fn default() -> Self {
        CameraData {
            camera_type: "perspective".into(),
            fov: 60.0,
            focus_distance: 500.0,
            focus_dof: 100.0,
            focus_blur: 0.5,
            fog: false,
            fog_color: Color::rgba(1.0, 1.0, 1.0, 1.0),
            fog_near_z: 0.0,
            fog_far_z: 500.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EmbedSceneData {
    pub link: Option<String>,
    pub scene: Box<Scene>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ElementKind {
    Shape(ShapeData),
    Text(TextData),
    Drawing(DrawingData),
    Audio,
    Camera(CameraData),
    NullObj,
    EmbedScene(EmbedSceneData),
}

impl ElementKind {
    pub fn xml_tag(&self) -> &'static str {
        match self {
            ElementKind::Shape(_) => "shape",
            ElementKind::Text(_) => "text",
            ElementKind::Drawing(_) => "drawing",
            ElementKind::Audio => "audio",
            ElementKind::Camera(_) => "camera",
            ElementKind::NullObj => "nullobj",
            ElementKind::EmbedScene(_) => "embedScene",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    pub id: i64,
    pub tag_attr: Option<String>,
    pub label: Option<String>,
    pub hidden: bool,
    pub start_time: f32,
    pub end_time: f32,
    pub clipping_mask: bool,
    pub fill_type: Option<String>,
    pub blending: Option<BlendMode>,
    pub parent: Option<i64>,
    pub extra_attrs: Vec<(String, String)>,
    pub transform: Transform,
    pub has_transform: bool,
    pub fill_color: Option<Track>,
    /// `<fillImage value="uri"/>`: media reference used when `fillType="media"`.
    pub fill_media: Option<String>,
    pub gradient: Option<Gradient>,
    pub effects: Vec<EffectInstance>,
    pub gain: Option<Track>,
    pub speed_map: Option<Track>,
    pub decorations: Vec<Decoration>,
    pub kind: ElementKind,
    pub extra_children: Vec<RawXml>,
}

impl Element {
    pub fn new(id: i64, label: &str, kind: ElementKind, start_time: f32, end_time: f32) -> Self {
        Element {
            id,
            tag_attr: None,
            label: Some(label.to_string()),
            hidden: false,
            start_time,
            end_time,
            clipping_mask: false,
            fill_type: match kind {
                ElementKind::Shape(_) | ElementKind::Text(_) | ElementKind::Drawing(_) => {
                    Some("color".into())
                }
                _ => None,
            },
            blending: None,
            parent: None,
            extra_attrs: Vec::new(),
            transform: Transform::default(),
            has_transform: true,
            fill_color: None,
            fill_media: None,
            gradient: None,
            effects: Vec::new(),
            gain: None,
            speed_map: None,
            decorations: Vec::new(),
            kind,
            extra_children: Vec::new(),
        }
    }

    pub fn shape(id: i64, label: &str, template: &str, start_time: f32, end_time: f32) -> Self {
        let mut el = Element::new(
            id,
            label,
            ElementKind::Shape(ShapeData { template: Some(template.to_string()), ..Default::default() }),
            start_time,
            end_time,
        );
        el.fill_color = Some(Track::fixed(crate::value::Value::Color(Color::rgba(1.0, 1.0, 1.0, 1.0))));
        el
    }

    pub fn text(id: i64, label: &str, content: &str, start_time: f32, end_time: f32) -> Self {
        let mut el = Element::new(
            id,
            label,
            ElementKind::Text(TextData { content: content.to_string(), ..Default::default() }),
            start_time,
            end_time,
        );
        el.fill_color = Some(Track::fixed(crate::value::Value::Color(Color::rgba(1.0, 1.0, 1.0, 1.0))));
        el
    }

    pub fn null_object(id: i64, label: &str, start_time: f32, end_time: f32) -> Self {
        Element::new(id, label, ElementKind::NullObj, start_time, end_time)
    }

    pub fn set_attr(&mut self, name: &str, value: impl Into<String>) {
        let value = value.into();
        if let Some(slot) = self.extra_attrs.iter_mut().find(|(k, _)| k == name) {
            slot.1 = value;
        } else {
            self.extra_attrs.push((name.to_string(), value));
        }
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.extra_attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    pub fn duration(&self) -> f32 {
        (self.end_time - self.start_time).max(1.0)
    }

    /// Normalised local time in `[0,1]` for a scene time in milliseconds, after applying
    /// the layer speed (single `speed` attribute or `<speedMap>` keyframes).
    pub fn local_time(&self, scene_time: f32) -> f32 {
        let u = ((scene_time - self.start_time) / self.duration()).clamp(0.0, 1.0);
        self.remapped_time(u)
    }

    /// Speed remap of a linear local time `u` in `[0,1]`.
    ///
    /// The speed track gives a speed multiplier over local time. The content time is the
    /// normalised integral of speed: `f(u) = integral_0^u speed(t) dt / integral_0^1 speed(t) dt`.
    /// Speed 1 everywhere (or no speed track) is the identity. A speed of 2 everywhere is
    /// also the identity for the whole layer (the clip simply covers twice the source),
    /// while a ramp (0 -> 1) maps `u = 0.5` to `0.25`.
    /// Reference semantics of the real app are UNVERIFIED (community docs only name the
    /// `speed` / `speedMap` fields).
    pub fn remapped_time(&self, u: f32) -> f32 {
        let Some(sm) = &self.speed_map else {
            return u;
        };
        if sm.keyframes.is_empty() && (sm.value.as_f32() - 1.0).abs() < 1e-6 {
            return u;
        }
        let speed_at = |t: f32| -> f32 { sm.evaluate(t).as_f32().max(0.0) };
        // Trapezoid integration with 64 samples (piecewise-linear speed is not smooth at
        // keyframe times, but 64 steps keep the error below 1e-3 for typical maps).
        const N: usize = 64;
        let integrate = |end: f32| -> f32 {
            let mut acc = 0.0f32;
            let mut prev = speed_at(0.0);
            for i in 1..=N {
                let t = end * i as f32 / N as f32;
                let s = speed_at(t);
                acc += 0.5 * (prev + s) * (end / N as f32);
                prev = s;
            }
            acc
        };
        let total = integrate(1.0);
        if total <= 1e-6 {
            return u;
        }
        (integrate(u) / total).clamp(0.0, 1.0)
    }

    pub fn visible_at(&self, scene_time: f32) -> bool {
        !self.hidden && scene_time >= self.start_time && scene_time <= self.end_time
    }

    pub fn has_multi_kf_speed_map(&self) -> bool {
        self.speed_map.as_ref().map(|t| t.keyframes.len() > 1).unwrap_or(false)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub title: String,
    pub width: i32,
    pub height: i32,
    pub export_width: i32,
    pub export_height: i32,
    pub bgcolor: Color,
    /// Total duration in milliseconds.
    pub total_time: f32,
    /// Frame rate kept as a string so `29.97` survives.
    pub fps: String,
    /// Unix epoch milliseconds.
    pub modified_time: i64,
    pub amver: u32,
    pub ffver: u32,
    pub am: String,
    pub amplatform: String,
    pub scene_type: Option<String>,
    pub template_link: Option<String>,
    pub retime: Option<String>,
    pub retime_in: f32,
    pub retime_out: f32,
    pub retime_adapt_fps: bool,
    pub thumbnail_time: Option<f32>,
    pub precompose: Option<String>,
    pub media: Vec<Media>,
    pub bookmarks: Vec<Bookmark>,
    pub elements: Vec<Element>,
    pub extra_attrs: Vec<(String, String)>,
    pub extra_children: Vec<RawXml>,
}

impl Scene {
    /// A new project with the reference defaults (30 fps, light grey background, 106).
    pub fn new_project(title: &str, width: i32, height: i32, total_time: f32) -> Self {
        Scene {
            title: title.to_string(),
            width,
            height,
            export_width: width,
            export_height: height,
            bgcolor: Color::parse(DEFAULT_BGCOLOR).unwrap(),
            total_time,
            fps: "30".into(),
            modified_time: 0,
            amver: REFERENCE_AM_VER,
            ffver: PROJECT_FORMAT_VERSION,
            am: format!("com.alightcreative.motion/{REFERENCE_AM_VERSION}"),
            amplatform: "android".into(),
            scene_type: None,
            template_link: None,
            retime: None,
            retime_in: 0.0,
            retime_out: 0.0,
            retime_adapt_fps: false,
            thumbnail_time: None,
            precompose: None,
            media: Vec::new(),
            bookmarks: Vec::new(),
            elements: Vec::new(),
            extra_attrs: Vec::new(),
            extra_children: Vec::new(),
        }
    }

    pub fn fps_value(&self) -> f32 {
        self.fps.parse::<f32>().unwrap_or(30.0)
    }

    pub fn is_preset(&self) -> bool {
        self.scene_type.as_deref() == Some("preset")
    }

    /// `max(lastUsedId, max(element.id)) + 1`.
    pub fn next_id(&self) -> i64 {
        self.elements.iter().map(|e| e.id).max().unwrap_or(0) + 1
    }

    pub fn element(&self, id: i64) -> Option<&Element> {
        self.elements.iter().find(|e| e.id == id)
    }

    pub fn element_mut(&mut self, id: i64) -> Option<&mut Element> {
        self.elements.iter_mut().find(|e| e.id == id)
    }

    pub fn add_element(&mut self, el: Element) -> i64 {
        let id = if el.id > 0 && self.element(el.id).is_none() { el.id } else { self.next_id() };
        let mut el = el;
        el.id = id;
        self.elements.push(el);
        id
    }

    pub fn remove_element(&mut self, id: i64) -> bool {
        let before = self.elements.len();
        self.elements.retain(|e| e.id != id);
        for el in self.elements.iter_mut() {
            if el.parent == Some(id) {
                el.parent = None;
            }
        }
        before != self.elements.len()
    }

    /// First unused `"<base> <n>"` starting at 1 (reference `makeNumberedLabel`).
    pub fn numbered_label(&self, base: &str) -> String {
        let mut n = 1;
        loop {
            let cand = format!("{base} {n}");
            if !self.elements.iter().any(|e| e.label.as_deref() == Some(cand.as_str())) {
                return cand;
            }
            n += 1;
        }
    }

    /// The `ffver` to write for this scene.
    pub fn effective_ffver(&self) -> u32 {
        let nested_speed = self.elements.iter().any(|e| {
            e.has_multi_kf_speed_map()
                || matches!(&e.kind, ElementKind::EmbedScene(s) if s.scene.effective_ffver() == TIME_REMAPPING_VERSION)
        });
        if self.is_preset() {
            PRESET_FORMAT_VERSION
        } else if nested_speed {
            TIME_REMAPPING_VERSION
        } else if self.ffver == TIME_REMAPPING_VERSION || self.ffver == PRESET_FORMAT_VERSION {
            PROJECT_FORMAT_VERSION
        } else {
            self.ffver
        }
    }

    /// Validate ids, keyframe times and parent links.
    pub fn validate(&self) -> Result<(), String> {
        let mut ids = std::collections::HashSet::new();
        for el in &self.elements {
            if el.id <= 0 {
                return Err(format!("element '{}' has non-positive id {}", el.label.as_deref().unwrap_or(""), el.id));
            }
            if !ids.insert(el.id) {
                return Err(format!("duplicate element id {}", el.id));
            }
            if el.end_time <= el.start_time {
                return Err(format!("element {} has endTime <= startTime", el.id));
            }
            for track in [
                &el.transform.location,
                &el.transform.pivot,
                &el.transform.scale,
                &el.transform.skew,
                &el.transform.rotation,
                &el.transform.opacity,
            ] {
                track.validate().map_err(|e| format!("element {} transform: {e}", el.id))?;
            }
            if let Some(t) = &el.fill_color {
                t.validate().map_err(|e| format!("element {} fillColor: {e}", el.id))?;
            }
            if let Some(t) = &el.gain {
                t.validate().map_err(|e| format!("element {} gain: {e}", el.id))?;
            }
            for fx in &el.effects {
                for p in &fx.properties {
                    p.track
                        .validate()
                        .map_err(|e| format!("element {} effect {} param {}: {e}", el.id, fx.id, p.name))?;
                }
            }
            if let ElementKind::Shape(s) = &el.kind {
                for p in &s.params {
                    p.track
                        .validate()
                        .map_err(|e| format!("element {} shape param {}: {e}", el.id, p.name))?;
                }
            }
        }
        for el in &self.elements {
            if let Some(p) = el.parent {
                if !ids.contains(&p) {
                    return Err(format!("element {} references missing parent {}", el.id, p));
                }
                if p == el.id {
                    return Err(format!("element {} is its own parent", el.id));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_project_uses_reference_defaults() {
        let s = Scene::new_project("New Project", 1080, 1080, 5000.0);
        assert_eq!(s.bgcolor.to_hex(), "#FFD8D8D8");
        assert_eq!(s.fps, "30");
        assert_eq!(s.ffver, 106);
        assert_eq!(s.amver, 1028425);
        assert_eq!(s.am, "com.alightcreative.motion/5.0.273.1028425");
        assert_eq!(s.amplatform, "android");
        assert!(s.validate().is_ok());
    }

    #[test]
    fn ids_and_numbered_labels() {
        let mut s = Scene::new_project("t", 1080, 1920, 3000.0);
        assert_eq!(s.numbered_label("Rectangle"), "Rectangle 1");
        let id1 = s.add_element(Element::shape(0, "Rectangle 1", ".rect", 0.0, 3000.0));
        assert_eq!(id1, 1);
        assert_eq!(s.numbered_label("Rectangle"), "Rectangle 2");
        let id2 = s.add_element(Element::shape(0, "Rectangle 2", ".rect", 0.0, 3000.0));
        assert_eq!(id2, 2);
        assert_eq!(s.next_id(), 3);
        assert!(s.remove_element(1));
        assert_eq!(s.element(1), None);
    }

    #[test]
    fn validation_catches_bad_data() {
        let mut s = Scene::new_project("t", 1080, 1920, 3000.0);
        s.add_element(Element::shape(1, "A", ".rect", 0.0, 1000.0));
        s.add_element(Element::shape(2, "B", ".rect", 0.0, 1000.0));
        assert!(s.validate().is_ok());
        s.elements[1].id = 1;
        assert!(s.validate().is_err(), "duplicate ids");
        s.elements[1].id = 3;
        assert!(s.validate().is_ok());
        s.elements[1].parent = Some(99);
        assert!(s.validate().is_err(), "missing parent");
        s.elements[1].parent = Some(3);
        assert!(s.validate().is_err(), "self parent");
    }

    #[test]
    fn ffver_upgrades_for_speed_maps_and_presets() {
        let mut s = Scene::new_project("t", 1080, 1920, 3000.0);
        assert_eq!(s.effective_ffver(), 106);
        let mut el = Element::shape(1, "A", ".rect", 0.0, 1000.0);
        el.speed_map = Some(Track::animated(vec![
            crate::keyframe::Keyframe { t: 0.0, value: crate::value::Value::Float(0.5), easing: crate::easing::Easing::Linear },
            crate::keyframe::Keyframe { t: 1.0, value: crate::value::Value::Float(2.0), easing: crate::easing::Easing::Linear },
        ]));
        s.add_element(el);
        assert_eq!(s.effective_ffver(), 108);
        s.scene_type = Some("preset".into());
        assert_eq!(s.effective_ffver(), 107);
    }
}
