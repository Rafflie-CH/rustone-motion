//! Reader and writer for the Alight Motion scene / project XML (`<scene>` document).
//!
//! The format is documented in `PROJECT_FORMAT.md`. Unknown attributes and unknown
//! child elements are preserved verbatim so a load → save round-trip does not drop data.

use crate::blend::BlendMode;
use crate::color::Color;
use crate::easing::{fmt_num, Easing};
use crate::keyframe::{Keyframe, Track};
use crate::model::*;
use crate::transform::Transform;
use crate::value::{PropType, Value};
use roxmltree::Node;

// ---------------------------------------------------------------------------
// Reading
// ---------------------------------------------------------------------------

/// Parse a scene document. Unknown easings and unknown blend modes produce warnings
/// instead of errors so real projects still load.
pub fn parse_scene_report(xml: &str) -> Result<(Scene, Vec<String>), String> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| format!("XML parse error: {e}"))?;
    let root = doc.root_element();
    if root.tag_name().name() != "scene" {
        return Err(format!("root element is <{}>, expected <scene>", root.tag_name().name()));
    }
    let mut warnings = Vec::new();
    let scene = parse_scene_node(root, &mut warnings)?;
    Ok((scene, warnings))
}

pub fn parse_scene(xml: &str) -> Result<Scene, String> {
    parse_scene_report(xml).map(|(s, _)| s)
}

fn known_scene_attr(name: &str) -> bool {
    matches!(
        name,
        "title"
            | "width"
            | "height"
            | "exportWidth"
            | "exportHeight"
            | "bgcolor"
            | "totalTime"
            | "fps"
            | "modifiedTime"
            | "amver"
            | "ffver"
            | "am"
            | "amplatform"
            | "type"
            | "templateLink"
            | "retime"
            | "retimeIn"
            | "retimeOut"
            | "retimeAdaptFPS"
            | "thumbnailTime"
            | "precompose"
    )
}

fn parse_scene_node(node: Node, warnings: &mut Vec<String>) -> Result<Scene, String> {
    let a = |n: &str| node.attribute(n);
    let width = a("width").and_then(|v| v.parse().ok()).unwrap_or(1080);
    let height = a("height").and_then(|v| v.parse().ok()).unwrap_or(1080);
    let mut scene = Scene::new_project(
        a("title").unwrap_or("New Project"),
        width,
        height,
        a("totalTime").and_then(|v| v.parse().ok()).unwrap_or(0.0),
    );
    scene.export_width = a("exportWidth").and_then(|v| v.parse().ok()).unwrap_or(width);
    scene.export_height = a("exportHeight").and_then(|v| v.parse().ok()).unwrap_or(height);
    if let Some(bg) = a("bgcolor") {
        scene.bgcolor = Color::parse(bg)?;
    }
    if let Some(fps) = a("fps") {
        scene.fps = fps.to_string();
    }
    scene.modified_time = a("modifiedTime").and_then(|v| v.parse().ok()).unwrap_or(0);
    scene.amver = a("amver").and_then(|v| v.parse().ok()).unwrap_or(REFERENCE_AM_VER);
    scene.ffver = a("ffver").and_then(|v| v.parse().ok()).unwrap_or(PROJECT_FORMAT_VERSION);
    if let Some(am) = a("am") {
        scene.am = am.to_string();
    }
    if let Some(p) = a("amplatform") {
        scene.amplatform = p.to_string();
    }
    scene.scene_type = a("type").map(|s| s.to_string());
    scene.template_link = a("templateLink").map(|s| s.to_string());
    scene.retime = a("retime").map(|s| s.to_string());
    scene.retime_in = a("retimeIn").and_then(|v| v.parse().ok()).unwrap_or(0.0);
    scene.retime_out = a("retimeOut").and_then(|v| v.parse().ok()).unwrap_or(0.0);
    scene.retime_adapt_fps = a("retimeAdaptFPS").map(|v| v == "true").unwrap_or(false);
    scene.thumbnail_time = a("thumbnailTime").and_then(|v| v.parse().ok());
    scene.precompose = a("precompose").map(|s| s.to_string());
    for attr in node.attributes() {
        if !known_scene_attr(attr.name()) {
            scene.extra_attrs.push((attr.name().to_string(), attr.value().to_string()));
        }
    }

    for child in node.children().filter(|c| c.is_element()) {
        match child.tag_name().name() {
            "media" => scene.media.push(parse_media(child)),
            "bookmark" => scene.bookmarks.push(Bookmark {
                t: child.attribute("t").and_then(|v| v.parse().ok()).unwrap_or(0.0),
                audio: child.attribute("audio").map(|v| v == "1" || v == "true").unwrap_or(false),
            }),
            "shape" | "text" | "drawing" | "audio" | "camera" | "nullobj" | "embedScene" => {
                scene.elements.push(parse_element(child, warnings)?);
            }
            other => {
                warnings.push(format!("unknown scene child <{other}> preserved verbatim"));
                scene.extra_children.push(raw_xml(child));
            }
        }
    }
    Ok(scene)
}

fn raw_xml(node: Node) -> RawXml {
    let text = if node.children().any(|c| c.is_element()) { None } else { node.text().map(|t| t.to_string()) };
    RawXml {
        tag: node.tag_name().name().to_string(),
        attrs: node.attributes().map(|a| (a.name().to_string(), a.value().to_string())).collect(),
        text: text.filter(|t| !t.is_empty()),
        has_children: node.children().any(|c| c.is_element()),
    }
}

fn parse_media(node: Node) -> Media {
    let mut m = Media::new(node.attribute("uri").unwrap_or(""));
    for attr in node.attributes() {
        let v = attr.value();
        match attr.name() {
            "uri" => {}
            "filename" => m.filename = Some(v.to_string()),
            "title" => m.title = Some(v.to_string()),
            "type" => m.mime = Some(v.to_string()),
            "size" => m.size = v.parse().ok(),
            "duration" => m.duration = v.parse().ok(),
            "sig" => m.sig = Some(v.to_string()),
            "orientation" => m.orientation = v.parse().ok(),
            "width" => m.width = v.parse().ok(),
            "height" => m.height = v.parse().ok(),
            "infoUpdated" => m.info_updated = v.parse().ok(),
            name => m.extra_attrs.push((name.to_string(), v.to_string())),
        }
    }
    m
}

fn parse_transform(node: Node, warnings: &mut Vec<String>) -> Result<Transform, String> {
    let mut tf = Transform::default();
    for attr in node.attributes() {
        match attr.name() {
            "lockAspectRatio" => tf.lock_aspect_ratio = attr.value() != "false",
            "orientation" => tf.orientation = attr.value().parse().unwrap_or(0.0),
            "size" => tf.size_scale = attr.value().parse().unwrap_or(1.0),
            other => warnings.push(format!("unknown <transform> attribute '{other}' ignored")),
        }
    }
    for child in node.children().filter(|c| c.is_element()) {
        let mut parsed = |ty: PropType| -> Result<Track, String> { parse_track(child, ty, warnings) };
        match child.tag_name().name() {
            "location" => tf.location = parsed(PropType::Vec3)?,
            "pivot" | "anchor" => tf.pivot = parsed(PropType::Vec2)?,
            "scale" => tf.scale = parsed(PropType::Vec2)?,
            "skew" => tf.skew = parsed(PropType::Vec2)?,
            "rotation" => tf.rotation = parsed(PropType::Float)?,
            "opacity" => tf.opacity = parsed(PropType::Float)?,
            other => {
                warnings.push(format!("unknown <transform> child <{other}> preserved verbatim"));
                tf.extra_children.push(raw_xml(child));
            }
        }
    }
    Ok(tf)
}

fn parse_track(node: Node, ty: PropType, warnings: &mut Vec<String>) -> Result<Track, String> {
    let name = node.tag_name().name();
    let kfs: Vec<Node> = node.children().filter(|c| c.is_element() && c.tag_name().name() == "kf").collect();
    if !kfs.is_empty() {
        if node.attribute("value").is_some() {
            warnings.push(format!("<{name}> has both value= and <kf> children; keyframes win"));
        }
        let mut keyframes = Vec::with_capacity(kfs.len());
        for kf in kfs {
            let t = kf
                .attribute("t")
                .and_then(|v| v.parse::<f32>().ok())
                .ok_or_else(|| format!("<kf> in <{name}> is missing a numeric t attribute"))?;
            let v = kf
                .attribute("v")
                .ok_or_else(|| format!("<kf t=\"{t}\"> in <{name}> is missing v"))?;
            let value = Value::parse(ty, v).map_err(|e| format!("<{name}> keyframe: {e}"))?;
            let easing = match kf.attribute("e") {
                Some(e) => match Easing::parse(e) {
                    Ok(easing) => easing,
                    Err(err) => {
                        warnings.push(format!("<{name}>: {err}; using linear"));
                        Easing::Linear
                    }
                },
                None => Easing::Linear,
            };
            if kf.attribute("s").is_some() {
                warnings.push(format!("<{name}>: smoothing attribute 's' is UNVERIFIED and ignored"));
            }
            keyframes.push(Keyframe { t, value, easing });
        }
        let value = keyframes[0].value.clone();
        Ok(Track { value, keyframes })
    } else if let Some(v) = node.attribute("value") {
        Ok(Track::fixed(Value::parse(ty, v).map_err(|e| format!("<{name}>: {e}"))?))
    } else {
        Err(format!("<{name}> has neither a value attribute nor <kf> children"))
    }
}

fn parse_property(child: Node, property_tag: &str, warnings: &mut Vec<String>) -> Result<Property, String> {
    let name = child.attribute("name").ok_or_else(|| format!("<{property_tag}> without name"))?;
    let ty = match child.attribute("type") {
        Some(t) => PropType::parse(t).unwrap_or_else(|e| {
            warnings.push(format!("property '{name}': {e}; assuming float"));
            PropType::Float
        }),
        None => {
            warnings.push(format!("property '{name}' has no type; assuming float"));
            PropType::Float
        }
    };
    let track = parse_track(child, ty, warnings).map_err(|e| format!("property '{name}': {e}"))?;
    Ok(Property { name: name.to_string(), ty, track })
}

fn parse_properties(node: Node, property_tag: &str, warnings: &mut Vec<String>) -> Result<Vec<Property>, String> {
    let mut out = Vec::new();
    for child in node.children().filter(|c| c.is_element() && c.tag_name().name() == property_tag) {
        out.push(parse_property(child, property_tag, warnings)?);
    }
    Ok(out)
}

fn parse_gradient(node: Node) -> Result<Gradient, String> {
    let mut g = Gradient::default();
    for attr in node.attributes() {
        let v = attr.value();
        match attr.name() {
            "type" => g.kind = v.to_string(),
            "startColor" => g.start_color = Color::parse(v)?,
            "endColor" => g.end_color = Color::parse(v)?,
            "start" => g.start = parse_vec2(v)?,
            "end" => g.end = parse_vec2(v)?,
            _ => {}
        }
    }
    for child in node.children().filter(|c| c.is_element() && c.tag_name().name() == "color") {
        let pos = child
            .attribute("pos")
            .or_else(|| child.attribute("p"))
            .or_else(|| child.attribute("t"))
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(0.0);
        if let Some(v) = child.attribute("value") {
            g.stops.push((pos, Color::parse(v)?));
        }
    }
    Ok(g)
}

fn parse_vec2(s: &str) -> Result<[f32; 2], String> {
    let v: Vec<&str> = s.split(',').collect();
    if v.len() < 2 {
        return Err(format!("expected 'x,y', got '{s}'"));
    }
    Ok([
        v[0].trim().parse().map_err(|_| format!("bad number in '{s}'"))?,
        v[1].trim().parse().map_err(|_| format!("bad number in '{s}'"))?,
    ])
}

const DECORATION_TAGS: [&str; 5] = ["border", "shadow", "glow", "path-stroke", "stroke"];

fn parse_element(node: Node, warnings: &mut Vec<String>) -> Result<Element, String> {
    let tag = node.tag_name().name().to_string();
    let id = node
        .attribute("id")
        .and_then(|v| v.parse::<i64>().ok())
        .ok_or_else(|| format!("<{tag}> element is missing a numeric id"))?;
    let start_time = node.attribute("startTime").and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let end_time = node.attribute("endTime").and_then(|v| v.parse().ok()).unwrap_or(start_time);

    // Type-specific kind skeleton first (attributes are read below).
    let kind = match tag.as_str() {
        "shape" => ElementKind::Shape(ShapeData::default()),
        "text" => ElementKind::Text(TextData::default()),
        "drawing" => ElementKind::Drawing(DrawingData::default()),
        "audio" => ElementKind::Audio,
        "camera" => ElementKind::Camera(CameraData::default()),
        "nullobj" => ElementKind::NullObj,
        "embedScene" => ElementKind::EmbedScene(EmbedSceneData { link: None, scene: Box::new(Scene::new_project("", 1080, 1080, 0.0)) }),
        other => return Err(format!("unsupported element tag <{other}>")),
    };
    let mut el = Element::new(id, "", kind, start_time, end_time);
    el.has_transform = false;
    el.fill_color = None;
    el.fill_type = None;

    let mut text = TextData::default();
    for attr in node.attributes() {
        let v = attr.value();
        match attr.name() {
            "id" | "startTime" | "endTime" => {}
            "link" if tag == "embedScene" => {}
            "tag" => el.tag_attr = Some(v.to_string()),
            "label" => el.label = Some(v.to_string()),
            "hidden" => el.hidden = v == "true",
            "clippingMask" => el.clipping_mask = v == "true",
            "fillType" => el.fill_type = Some(v.to_string()),
            "blending" => match BlendMode::parse(v) {
                Some(b) => el.blending = Some(b),
                None => {
                    warnings.push(format!("element {id}: unknown blending '{v}' preserved verbatim"));
                    el.blending = Some(BlendMode::Normal);
                    el.extra_attrs.push(("blending".into(), v.to_string()));
                }
            },
            "parent" => el.parent = v.parse().ok(),
            "speed" => {
                el.speed_map = Some(Track::fixed(crate::value::Value::Float(v.parse().unwrap_or(1.0))));
            }
            "s" => match &mut el.kind {
                ElementKind::Shape(s) => s.template = Some(v.to_string()),
                _ => el.extra_attrs.push(("s".into(), v.to_string())),
            },
            "size" if tag == "text" => text.size = v.parse().unwrap_or(18.0),
            "font" if tag == "text" => text.font = Some(v.to_string()),
            "wrapWidth" if tag == "text" => text.wrap_width = v.parse().unwrap_or(512.0),
            "align" if tag == "text" => text.align = v.to_string(),
            "type" if tag == "camera" => {
                if let ElementKind::Camera(c) = &mut el.kind {
                    c.camera_type = v.to_string();
                }
            }
            "fov" if tag == "camera" => {
                if let ElementKind::Camera(c) = &mut el.kind {
                    c.fov = v.parse().unwrap_or(60.0);
                }
            }
            "focusDistance" if tag == "camera" => {
                if let ElementKind::Camera(c) = &mut el.kind {
                    c.focus_distance = v.parse().unwrap_or(500.0);
                }
            }
            "focusDepthOfField" if tag == "camera" => {
                if let ElementKind::Camera(c) = &mut el.kind {
                    c.focus_dof = v.parse().unwrap_or(100.0);
                }
            }
            "focusBlurStrength" if tag == "camera" => {
                if let ElementKind::Camera(c) = &mut el.kind {
                    c.focus_blur = v.parse().unwrap_or(0.5);
                }
            }
            "fog" if tag == "camera" => {
                if let ElementKind::Camera(c) = &mut el.kind {
                    c.fog = v == "true";
                }
            }
            "fogColor" if tag == "camera" => {
                if let ElementKind::Camera(c) = &mut el.kind {
                    c.fog_color = Color::parse(v)?;
                }
            }
            "fogNearZ" if tag == "camera" => {
                if let ElementKind::Camera(c) = &mut el.kind {
                    c.fog_near_z = v.parse().unwrap_or(0.0);
                }
            }
            "fogFarZ" if tag == "camera" => {
                if let ElementKind::Camera(c) = &mut el.kind {
                    c.fog_far_z = v.parse().unwrap_or(500.0);
                }
            }
            name => el.extra_attrs.push((name.to_string(), v.to_string())),
        }
    }
    if tag == "text" {
        el.kind = ElementKind::Text(text);
    }

    for child in node.children().filter(|c| c.is_element()) {
        match child.tag_name().name() {
            "transform" => {
                el.transform = parse_transform(child, warnings)?;
                el.has_transform = true;
            }
            "fillColor" => el.fill_color = Some(parse_track(child, PropType::Color, warnings)?),
            "fillImage" => {
                let v = child.attribute("value").unwrap_or("");
                el.fill_media = Some(v.to_string());
            }
            "gradient" => el.gradient = Some(parse_gradient(child)?),
            "effect" => {
                let fx_id = child.attribute("id").ok_or_else(|| format!("element {id}: <effect> without id"))?;
                let mut fx = EffectInstance::new(fx_id);
                fx.hidden = child.attribute("hidden").map(|v| v == "true").unwrap_or(false);
                fx.locally_applied = child.attribute("locallyApplied").map(|v| v != "false").unwrap_or(true);
                fx.properties = parse_properties(child, "property", warnings)?;
                for attr in child.attributes() {
                    if !matches!(attr.name(), "id" | "hidden" | "locallyApplied") {
                        fx.extra_attrs.push((attr.name().to_string(), attr.value().to_string()));
                    }
                }
                el.effects.push(fx);
            }
            "gain" => el.gain = Some(parse_track(child, PropType::Float, warnings)?),
            "speedMap" => el.speed_map = Some(parse_track(child, PropType::Float, warnings)?),
            t if DECORATION_TAGS.contains(&t) => {
                if t == "stroke" && tag == "drawing" {
                    el.decorations.push(Decoration {
                        tag: t.to_string(),
                        attrs: child.attributes().map(|a| (a.name().to_string(), a.value().to_string())).collect(),
                    });
                } else {
                    el.decorations.push(Decoration {
                        tag: t.to_string(),
                        attrs: child.attributes().map(|a| (a.name().to_string(), a.value().to_string())).collect(),
                    });
                }
            }
            "property" => match &mut el.kind {
                ElementKind::Shape(s) => {
                    s.params.push(parse_property(child, "property", warnings)?);
                }
                _ => {
                    warnings.push(format!("element {id}: <property> outside a shape preserved verbatim"));
                    el.extra_children.push(raw_xml(child));
                }
            },
            "parameter" => {
                if let ElementKind::Shape(s) = &mut el.kind {
                    let contour = child.children().find(|c| c.is_element() && c.tag_name().name() == "contour");
                    let only_contour = child.children().filter(|c| c.is_element()).count() == 1
                        && contour.and_then(|c| c.attribute("d")).is_some();
                    if only_contour {
                        s.contour = contour.and_then(|c| c.attribute("d")).map(|d| d.to_string());
                    } else {
                        s.parameter_children.push(raw_xml(child));
                    }
                } else {
                    el.extra_children.push(raw_xml(child));
                }
            }
            "content" if tag == "text" => {
                if let ElementKind::Text(t) = &mut el.kind {
                    t.content = child.text().unwrap_or("").to_string();
                }
            }
            "scene" if tag == "embedScene" => {
                if let ElementKind::EmbedScene(e) = &mut el.kind {
                    e.scene = Box::new(parse_scene_node(child, warnings)?);
                }
            }
            other => {
                warnings.push(format!("element {id}: unknown child <{other}> preserved verbatim"));
                el.extra_children.push(raw_xml(child));
            }
        }
    }
    if tag == "embedScene" {
        if let ElementKind::EmbedScene(e) = &mut el.kind {
            e.link = node.attribute("link").map(|s| s.to_string());
        }
    }
    Ok(el)
}

// ---------------------------------------------------------------------------
// Writing
// ---------------------------------------------------------------------------

fn esc_attr(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\n' => o.push_str("&#10;"),
            '\r' => {}
            c => o.push(c),
        }
    }
    o
}

fn esc_text(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            c => o.push(c),
        }
    }
    o
}

/// Six-decimal float, the form AM writes for transform/fill/property values.
fn f6(v: f32) -> String {
    if !v.is_finite() {
        return "0.000000".into();
    }
    let s = format!("{v:.6}");
    if s == "-0.000000" {
        "0.000000".into()
    } else {
        s
    }
}

fn int_attr(v: f32) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else {
        fmt_num(v)
    }
}

struct Tag {
    name: String,
    attrs: Vec<(String, String)>,
}

impl Tag {
    fn new(name: &str) -> Self {
        Tag { name: name.to_string(), attrs: Vec::new() }
    }
    fn attr(mut self, k: &str, v: impl Into<String>) -> Self {
        self.attrs.push((k.to_string(), v.into()));
        self
    }
    fn attr_opt(self, k: &str, v: Option<String>) -> Self {
        match v {
            Some(v) => self.attr(k, v),
            None => self,
        }
    }
    fn attr_bool(self, k: &str, v: bool) -> Self {
        if v {
            self.attr(k, "true")
        } else {
            self
        }
    }
    fn open(&self, indent: usize, out: &mut String) {
        out.push_str(&"  ".repeat(indent));
        out.push('<');
        out.push_str(&self.name);
        for (k, v) in &self.attrs {
            out.push(' ');
            out.push_str(k);
            out.push_str("=\"");
            out.push_str(&esc_attr(v));
            out.push('"');
        }
        out.push('>');
    }
    fn empty(&self, indent: usize, out: &mut String) {
        out.push_str(&"  ".repeat(indent));
        out.push('<');
        out.push_str(&self.name);
        for (k, v) in &self.attrs {
            out.push(' ');
            out.push_str(k);
            out.push_str("=\"");
            out.push_str(&esc_attr(v));
            out.push('"');
        }
        out.push_str("/>");
    }
    fn close(&self, indent: usize, out: &mut String) {
        out.push_str(&"  ".repeat(indent));
        out.push_str("</");
        out.push_str(&self.name);
        out.push('>');
    }
}

fn write_raw(raw: &RawXml, indent: usize, out: &mut String) {
    let mut t = Tag::new(&raw.tag);
    for (k, v) in &raw.attrs {
        t = t.attr(k, v.clone());
    }
    if raw.has_children {
        // We cannot reconstruct nested children; emit an empty element rather than lie.
        t.empty(indent, out);
    } else if let Some(text) = &raw.text {
        t.open(indent, out);
        out.push_str(&esc_text(text));
        out.push_str(&format!("</{}>", raw.tag));
    } else {
        t.empty(indent, out);
    }
    out.push('\n');
}

/// Serialise a scene to the project XML format.
pub fn write_scene(scene: &Scene) -> String {
    let mut out = String::with_capacity(4096);
    out.push_str("<?xml version='1.0' encoding='UTF-8' ?>\n");
    write_scene_body(scene, 0, &mut out);
    out
}

fn scene_tag(scene: &Scene) -> Tag {
    let mut t = Tag::new("scene")
        .attr("title", scene.title.clone())
        .attr("width", scene.width.to_string())
        .attr("height", scene.height.to_string())
        .attr("exportWidth", scene.export_width.to_string())
        .attr("exportHeight", scene.export_height.to_string())
        .attr("bgcolor", scene.bgcolor.to_hex())
        .attr("totalTime", int_attr(scene.total_time))
        .attr("fps", scene.fps.clone())
        .attr("modifiedTime", scene.modified_time.to_string());
    if let Some(ty) = &scene.scene_type {
        t = t.attr("type", ty.clone());
    }
    if let Some(link) = &scene.template_link {
        t = t.attr("templateLink", link.clone());
    }
    t = t
        .attr("amver", scene.amver.to_string())
        .attr("ffver", scene.effective_ffver().to_string())
        .attr("am", scene.am.clone())
        .attr("amplatform", scene.amplatform.clone());
    if let Some(r) = &scene.retime {
        if r != "off" {
            t = t.attr("retime", r.clone());
        }
    }
    if scene.retime_in != 0.0 {
        t = t.attr("retimeIn", int_attr(scene.retime_in));
    }
    if scene.retime_out != 0.0 {
        t = t.attr("retimeOut", int_attr(scene.retime_out));
    }
    if scene.retime_adapt_fps {
        t = t.attr("retimeAdaptFPS", "true");
    }
    if let Some(tt) = scene.thumbnail_time {
        if tt >= 0.0 {
            t = t.attr("thumbnailTime", int_attr(tt));
        }
    }
    if let Some(p) = &scene.precompose {
        if p != "dynamicResolution" {
            t = t.attr("precompose", p.clone());
        }
    }
    for (k, v) in &scene.extra_attrs {
        t = t.attr(k, v.clone());
    }
    t
}

fn write_scene_body(scene: &Scene, indent: usize, out: &mut String) {
    let t = scene_tag(scene);
    let has_children = !scene.media.is_empty()
        || !scene.bookmarks.is_empty()
        || !scene.elements.is_empty()
        || !scene.extra_children.is_empty();
    if !has_children {
        t.empty(indent, out);
        out.push('\n');
        return;
    }
    t.open(indent, out);
    out.push('\n');
    let ci = indent + 1;
    for m in &scene.media {
        let mut mt = Tag::new("media").attr("uri", m.uri.clone());
        mt = mt
            .attr_opt("filename", m.filename.clone())
            .attr_opt("title", m.title.clone())
            .attr_opt("type", m.mime.clone())
            .attr_opt("size", m.size.map(|v| v.to_string()))
            .attr_opt("duration", m.duration.map(int_attr))
            .attr_opt("sig", m.sig.clone())
            .attr_opt("orientation", m.orientation.map(|v| v.to_string()))
            .attr_opt("width", m.width.map(|v| v.to_string()))
            .attr_opt("height", m.height.map(|v| v.to_string()))
            .attr_opt("infoUpdated", m.info_updated.map(|v| v.to_string()));
        for (k, v) in &m.extra_attrs {
            mt = mt.attr(k, v.clone());
        }
        mt.empty(ci, out);
        out.push('\n');
    }
    for b in &scene.bookmarks {
        let mut bt = Tag::new("bookmark").attr("t", int_attr(b.t));
        if b.audio {
            bt = bt.attr("audio", "1");
        }
        bt.empty(ci, out);
        out.push('\n');
    }
    for el in &scene.elements {
        write_element(el, ci, out);
    }
    for raw in &scene.extra_children {
        write_raw(raw, ci, out);
    }
    t.close(indent, out);
    out.push('\n');
}

fn element_tag(el: &Element) -> Tag {
    let mut t = Tag::new(el.kind.xml_tag()).attr("id", el.id.to_string());
    if let Some(tag) = &el.tag_attr {
        t = t.attr("tag", tag.clone());
    }
    if let Some(label) = &el.label {
        if !label.is_empty() {
            t = t.attr("label", label.clone());
        }
    }
    t = t
        .attr_bool("hidden", el.hidden)
        .attr("startTime", int_attr(el.start_time))
        .attr("endTime", int_attr(el.end_time))
        .attr_bool("clippingMask", el.clipping_mask)
        .attr_opt("fillType", el.fill_type.clone());
    if let Some(b) = el.blending {
        if b != BlendMode::Normal {
            t = t.attr("blending", b.id());
        }
    }
    match &el.kind {
        ElementKind::Shape(s) => {
            if let Some(tpl) = &s.template {
                t = t.attr("s", tpl.clone());
            }
        }
        ElementKind::Text(tx) => {
            t = t.attr("size", int_attr(tx.size));
            if let Some(f) = &tx.font {
                t = t.attr("font", f.clone());
            }
            t = t.attr("wrapWidth", int_attr(tx.wrap_width)).attr("align", tx.align.clone());
        }
        ElementKind::Camera(c) => {
            t = t.attr("type", c.camera_type.clone());
            t = t.attr("fov", fmt_num(c.fov));
            t = t.attr("focusDistance", fmt_num(c.focus_distance));
            t = t.attr("focusDepthOfField", fmt_num(c.focus_dof));
            t = t.attr("focusBlurStrength", fmt_num(c.focus_blur));
            if c.fog {
                t = t.attr("fog", "true").attr("fogColor", c.fog_color.to_hex());
                t = t.attr("fogNearZ", fmt_num(c.fog_near_z)).attr("fogFarZ", fmt_num(c.fog_far_z));
            }
        }
        ElementKind::EmbedScene(e) => {
            if let Some(l) = &e.link {
                t = t.attr("link", l.clone());
            }
        }
        _ => {}
    }
    if let Some(p) = el.parent {
        t = t.attr("parent", p.to_string());
    }
    if let Some(sm) = &el.speed_map {
        if sm.keyframes.len() <= 1 {
            let v = sm.keyframes.first().map(|k| k.value.as_f32()).unwrap_or_else(|| sm.value.as_f32());
            if (v - 1.0).abs() > 1e-6 {
                t = t.attr("speed", fmt_num(v));
            }
        }
    }
    for (k, v) in &el.extra_attrs {
        t = t.attr(k, v.clone());
    }
    t
}

fn track_to_tag(name: &str, track: &Track, indent: usize, out: &mut String) {
    if track.is_animated() {
        let t = Tag::new(name);
        t.open(indent, out);
        out.push('\n');
        for kf in &track.keyframes {
            let mut k = Tag::new("kf").attr("t", f6(kf.t)).attr("v", kf.value.to_xml());
            if let Some(e) = kf.easing.to_attr() {
                k = k.attr("e", e);
            }
            k.empty(indent + 1, out);
            out.push('\n');
        }
        t.close(indent, out);
        out.push('\n');
    } else {
        let t = Tag::new(name).attr("value", track.value.to_xml());
        t.empty(indent, out);
        out.push('\n');
    }
}

fn write_element(el: &Element, indent: usize, out: &mut String) {
    let t = element_tag(el);
    let mut body = String::new();
    let ci = indent + 1;
    if el.has_transform {
        let tf = &el.transform;
        let has_tf_children = true;
        let open = Tag::new("transform");
        open.open(ci, &mut body);
        body.push('\n');
        track_to_tag("location", &tf.location, ci + 1, &mut body);
        track_to_tag("pivot", &tf.pivot, ci + 1, &mut body);
        track_to_tag("scale", &tf.scale, ci + 1, &mut body);
        track_to_tag("skew", &tf.skew, ci + 1, &mut body);
        track_to_tag("rotation", &tf.rotation, ci + 1, &mut body);
        track_to_tag("opacity", &tf.opacity, ci + 1, &mut body);
        for raw in &tf.extra_children {
            write_raw(raw, ci + 1, &mut body);
        }
        let _ = has_tf_children;
        open.close(ci, &mut body);
        body.push('\n');
    }
    if let Some(fc) = &el.fill_color {
        track_to_tag("fillColor", fc, ci, &mut body);
    }
    if let Some(fm) = &el.fill_media {
        Tag::new("fillImage").attr("value", fm.clone()).empty(ci, &mut body);
        body.push('\n');
    }
    if let Some(g) = &el.gradient {
        if !g.is_default() {
            let gt = Tag::new("gradient")
                .attr("type", g.kind.clone())
                .attr("startColor", g.start_color.to_hex())
                .attr("endColor", g.end_color.to_hex())
                .attr("start", format!("{},{}", f6(g.start[0]), f6(g.start[1])))
                .attr("end", format!("{},{}", f6(g.end[0]), f6(g.end[1])));
            if g.stops.is_empty() {
                gt.empty(ci, &mut body);
                body.push('\n');
            } else {
                gt.open(ci, &mut body);
                body.push('\n');
                for (pos, c) in &g.stops {
                    Tag::new("color").attr("pos", f6(*pos)).attr("value", c.to_hex()).empty(ci + 1, &mut body);
                    body.push('\n');
                }
                gt.close(ci, &mut body);
                body.push('\n');
            }
        }
    }
    for fx in &el.effects {
        write_effect(fx, ci, &mut body);
    }
    if let Some(gain) = &el.gain {
        track_to_tag("gain", gain, ci, &mut body);
    }
    if let Some(sm) = &el.speed_map {
        if sm.keyframes.len() > 1 {
            track_to_tag("speedMap", sm, ci, &mut body);
        }
    }
    for d in &el.decorations {
        let mut dt = Tag::new(&d.tag);
        if d.tag == "stroke" && matches!(el.kind, ElementKind::Drawing(_)) {
            // Freehand strokes are written after type-specific children below.
            continue;
        }
        for (k, v) in &d.attrs {
            dt = dt.attr(k, v.clone());
        }
        dt.empty(ci, &mut body);
        body.push('\n');
    }
    match &el.kind {
        ElementKind::Shape(s) => {
            for p in &s.params {
                write_property(p, ci, &mut body);
            }
            if let Some(d) = &s.contour {
                let pt = Tag::new("parameter");
                pt.open(ci, &mut body);
                body.push('\n');
                Tag::new("contour").attr("d", d.clone()).empty(ci + 1, &mut body);
                body.push('\n');
                pt.close(ci, &mut body);
                body.push('\n');
            }
            for raw in &s.parameter_children {
                write_raw(raw, ci, &mut body);
            }
        }
        ElementKind::Text(tx) => {
            let ct = Tag::new("content");
            ct.open(ci, &mut body);
            body.push_str(&esc_text(&tx.content));
            body.push_str("</content>\n");
        }
        ElementKind::Drawing(_) => {
            for d in el.decorations.iter().filter(|d| d.tag == "stroke") {
                let mut dt = Tag::new("stroke");
                for (k, v) in &d.attrs {
                    dt = dt.attr(k, v.clone());
                }
                dt.empty(ci, &mut body);
                body.push('\n');
            }
        }
        ElementKind::EmbedScene(e) => {
            write_scene_body(&e.scene, ci, &mut body);
        }
        ElementKind::Audio | ElementKind::Camera(_) | ElementKind::NullObj => {}
    }
    for raw in &el.extra_children {
        write_raw(raw, ci, &mut body);
    }

    if body.is_empty() {
        t.empty(indent, out);
        out.push('\n');
    } else {
        t.open(indent, out);
        out.push('\n');
        out.push_str(&body);
        t.close(indent, out);
        out.push('\n');
    }
}

fn write_property(p: &Property, indent: usize, out: &mut String) {
    if p.track.is_animated() {
        let t = Tag::new("property").attr("name", p.name.clone()).attr("type", p.ty.as_xml());
        t.open(indent, out);
        out.push('\n');
        for kf in &p.track.keyframes {
            let mut k = Tag::new("kf").attr("t", f6(kf.t)).attr("v", kf.value.to_xml());
            if let Some(e) = kf.easing.to_attr() {
                k = k.attr("e", e);
            }
            k.empty(indent + 1, out);
            out.push('\n');
        }
        t.close(indent, out);
        out.push('\n');
    } else {
        let t = Tag::new("property")
            .attr("name", p.name.clone())
            .attr("type", p.ty.as_xml())
            .attr("value", p.track.value.to_xml());
        t.empty(indent, out);
        out.push('\n');
    }
}

fn write_effect(fx: &EffectInstance, indent: usize, out: &mut String) {
    let has_children = !fx.properties.is_empty();
    let mut t = Tag::new("effect").attr("id", fx.id.clone());
    if fx.hidden {
        t = t.attr("hidden", "true");
    }
    t = t.attr("locallyApplied", if fx.locally_applied { "true" } else { "false" });
    for (k, v) in &fx.extra_attrs {
        t = t.attr(k, v.clone());
    }
    if !has_children {
        t.empty(indent, out);
        out.push('\n');
        return;
    }
    t.open(indent, out);
    out.push('\n');
    for p in &fx.properties {
        write_property(p, indent + 1, out);
    }
    t.close(indent, out);
    out.push('\n');
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL_AM_XML: &str = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Minimal" width="1080" height="1920" bgcolor="#FF000000" totalTime="2000" fps="30" amver="106" ffver="101" am="com.alightcreative.motion/5.0.0" amplatform="android">
  <shape id="1" label="Hello" startTime="0" endTime="2000" fillType="color" s=".rect">
    <transform>
      <location value="540.000000,960.000000" />
    </transform>
    <fillColor value="#FFFF8800" />
  </shape>
</scene>"##;

    #[test]
    fn parses_minimal_scene_from_reference_docs() {
        let s = parse_scene(MINIMAL_AM_XML).unwrap();
        assert_eq!(s.title, "Minimal");
        assert_eq!(s.width, 1080);
        assert_eq!(s.height, 1920);
        assert_eq!(s.total_time, 2000.0);
        assert_eq!(s.elements.len(), 1);
        let el = &s.elements[0];
        assert_eq!(el.id, 1);
        assert_eq!(el.label.as_deref(), Some("Hello"));
        assert_eq!(el.transform.location.value, Value::Vec3([540.0, 960.0, 0.0]));
        assert_eq!(el.fill_color.as_ref().unwrap().value.as_color().to_hex(), "#FFFF8800");
        match &el.kind {
            ElementKind::Shape(sh) => assert_eq!(sh.template.as_deref(), Some(".rect")),
            _ => panic!("expected shape"),
        }
    }

    #[test]
    fn parses_effects_keyframes_and_easing() {
        let xml = r##"<scene title="T" width="1080" height="1080" bgcolor="#FFD8D8D8" totalTime="3000" fps="30" modifiedTime="1" amver="1028425" ffver="106" am="com.alightcreative.motion/5.0.273.1028425" amplatform="android">
  <media uri="am-internal:///ABC.png" filename="ABC.PNG" title="pic" type="image/png" size="1234" sig="ABC" infoUpdated="99"/>
  <bookmark t="1500"/>
  <text id="1" label="Text 1" startTime="0" endTime="3000" fillType="color" size="72" font="googlefonts?name=Archivo Black&amp;weight=400" wrapWidth="512" align="center">
    <transform>
      <location value="540.000000,540.000000,0.000000"/>
      <pivot value="0.000000,0.000000"/>
      <scale value="1.000000,1.000000"/>
      <skew value="0.000000,0.000000"/>
      <rotation value="0.000000"/>
      <opacity>
        <kf t="0.000000" v="0.000000"/>
        <kf t="0.500000" v="1.000000" e="cubicBezier 0.42 0.0 0.58 1.0"/>
        <kf t="1.000000" v="0.000000"/>
      </opacity>
    </transform>
    <fillColor value="#FFFFFFFF"/>
    <effect id="com.alightcreative.effects.box" locallyApplied="true">
      <property name="height" type="float" value="0.500000"/>
    </effect>
    <content>Hello &lt;world&gt;</content>
  </text>
  <shape id="2" label="Rect" startTime="0" endTime="3000" fillType="color" blending="multiply" s=".rect">
    <transform><location value="10.000000,20.000000"/></transform>
    <fillColor value="#FF00FF00"/>
    <effect id="com.alightcreative.effects.gaussianblur" locallyApplied="true">
      <property name="strength" type="float"><kf t="0.0" v="0.0" e="cubicBezier 0.25 0.1 0.25 1.0"/><kf t="1.0" v="4.0"/></property>
    </effect>
    <property name="size" type="vec2" value="360.000000,360.000000"/>
  </shape>
</scene>"##;
        let (s, warnings) = parse_scene_report(xml).unwrap();
        assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
        assert_eq!(s.media.len(), 1);
        assert_eq!(s.media[0].title.as_deref(), Some("pic"));
        assert_eq!(s.bookmarks.len(), 1);
        assert_eq!(s.elements.len(), 2);
        let text = &s.elements[0];
        match &text.kind {
            ElementKind::Text(t) => {
                assert_eq!(t.content, "Hello <world>");
                assert_eq!(t.size, 72.0);
                assert_eq!(t.align, "center");
                assert_eq!(t.font.as_deref(), Some("googlefonts?name=Archivo Black&weight=400"));
            }
            _ => panic!("expected text"),
        }
        assert_eq!(text.transform.opacity.keyframes.len(), 3);
        assert_eq!(text.transform.opacity.keyframes[1].easing, Easing::CubicBezier(0.42, 0.0, 0.58, 1.0));
        assert_eq!(text.effects[0].id, "com.alightcreative.effects.box");
        let rect = &s.elements[1];
        assert_eq!(rect.blending, Some(BlendMode::Multiply));
        let fx = &rect.effects[0];
        let mid = fx.properties[0].track.evaluate(0.5).as_f32();
        assert!((mid - 4.0 * 0.8024).abs() < 0.002, "eased blur strength {mid}");
        s.validate().unwrap();
    }

    #[test]
    fn write_then_parse_roundtrip() {
        let (scene, _) = parse_scene_report(MINIMAL_AM_XML).unwrap();
        let xml = write_scene(&scene);
        let again = parse_scene(&xml).unwrap();
        assert_eq!(scene, again, "\n--- written ---\n{xml}");
        // Attribute order and formatting follow the reference examples.
        assert!(xml.contains("<shape id=\"1\" label=\"Hello\" startTime=\"0\" endTime=\"2000\" fillType=\"color\" s=\".rect\">"), "{xml}");
        assert!(xml.contains("<location value=\"540.000000,960.000000,0.000000\"/>"), "{xml}");
        assert!(xml.contains("<fillColor value=\"#FFFF8800\"/>"), "{xml}");
        assert!(xml.contains("ffver=\"101\""), "{xml}");
    }

    #[test]
    fn full_feature_roundtrip_is_stable() {
        let xml = r##"<scene title="Round" width="1920" height="1080" exportWidth="1280" exportHeight="720" bgcolor="#FF000000" totalTime="5000" fps="29.97" modifiedTime="1700000000000" amver="1028425" ffver="106" am="com.alightcreative.motion/5.0.273.1028425" amplatform="android">
  <media uri="am-internal:///SIG.jpg" filename="SIG.JPG" title="photo" type="image/jpeg" size="48213" sig="SIG" width="800" height="600"/>
  <bookmark t="5000" audio="1"/>
  <shape id="1" label="Rectangle 1" startTime="0" endTime="5000" fillType="color" s=".rect">
    <transform>
      <location><kf t="0.000000" v="0.000000,0.000000,0.000000"/><kf t="1.000000" v="540.000000,540.000000,0.000000" e="cubicBezier 0.42 0.0 0.58 1.0"/></location>
      <scale value="2.000000,2.000000"/>
      <rotation value="15.000000"/>
      <opacity value="0.500000"/>
    </transform>
    <fillColor value="#FFE3914C"/>
    <gradient type="radial" startColor="#FFFF8C42" endColor="#FF000000" start="0.500000,0.450000" end="1.000000,1.000000"/>
    <effect id="com.alightcreative.effects.box" locallyApplied="true">
      <property name="height" type="float" value="0.500000"/>
      <property name="scale" type="float"><kf t="0.000000" v="1.000000"/><kf t="1.000000" v="2.000000"/></property>
    </effect>
    <property name="size" type="vec2" value="360.000000,360.000000"/>
    <property name="cornerRadius" type="float" value="12.000000"/>
    <border direction="inside" color="#ffffffff" size="4.000000"/>
    <shadow direction="outside" color="#000000" opacity="0.500000" size="12.000000" hardness="0.400000" offset="0.000000,8.000000"/>
  </shape>
  <text id="2" label="Caption" startTime="1000" endTime="4000" fillType="color" size="48" font="googlefonts?name=Roboto&amp;weight=400" wrapWidth="512" align="left">
    <transform><location value="100.000000,200.000000"/></transform>
    <fillColor value="#FFFFFFFF"/>
    <content>Line one
Line two</content>
  </text>
  <nullobj id="3" label="Null 1" startTime="0" endTime="5000"/>
  <audio id="4" label="Audio 1" startTime="0" endTime="5000" src="am-internal:///SND.m4a">
    <gain value="0.800000"/>
  </audio>
  <camera id="5" label="Camera 1" startTime="0" endTime="5000" type="perspective" fov="60" focusDistance="500" focusDepthOfField="100" focusBlurStrength="0.5"/>
  <drawing id="6" label="Drawing 1" startTime="0" endTime="5000" fillType="color">
    <transform><location value="0.000000,0.000000"/></transform>
    <stroke color="#ff000000" width="4.000000" type="pen" points="0.000000,0.000000,1.000000;120.000000,80.000000,1.000000"/>
  </drawing>
  <shape id="7" label="Imported" startTime="0" endTime="5000" fillType="color" parent="3">
    <parameter><contour d="M0,0 L100,0 L100,100 Z"/></parameter>
  </shape>
</scene>"##;
        let (scene, warnings) = parse_scene_report(xml).unwrap();
        assert!(warnings.is_empty(), "warnings: {warnings:?}");
        scene.validate().unwrap();
        let out1 = write_scene(&scene);
        let scene2 = parse_scene(&out1).unwrap();
        scene2.validate().unwrap();
        assert_eq!(scene, scene2, "second roundtrip differs\n{out1}");
        let out2 = write_scene(&scene2);
        assert_eq!(out1, out2, "serialisation is not stable");
        assert!(out1.contains("fps=\"29.97\""));
        assert!(out1.contains("ffver=\"106\""));
    }

    #[test]
    fn unknown_attributes_and_children_survive_roundtrip() {
        let xml = r##"<scene title="X" width="100" height="100" bgcolor="#FF000000" totalTime="1000" fps="30" amver="1028425" ffver="106" am="a/b" amplatform="android" futureAttr="keep">
  <shape id="1" label="A" startTime="0" endTime="1000" fillType="color" s=".rect" mystery="42">
    <weirdChild foo="bar">text</weirdChild>
  </shape>
  <futureElement a="1"/>
</scene>"##;
        let (scene, warnings) = parse_scene_report(xml).unwrap();
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        let out = write_scene(&scene);
        assert!(out.contains("futureAttr=\"keep\""), "{out}");
        assert!(out.contains("mystery=\"42\""), "{out}");
        let (scene2, _) = parse_scene_report(&out).unwrap();
        assert_eq!(scene.extra_attrs, scene2.extra_attrs);
        assert_eq!(scene.elements[0].extra_attrs, scene2.elements[0].extra_attrs);
    }

    #[test]
    fn errors_are_explicit() {
        assert!(parse_scene("<notscene/>").is_err());
        assert!(parse_scene("<scene").is_err());
        let missing_id = r##"<scene width="10" height="10" totalTime="10"><shape label="x" startTime="0" endTime="10"/></scene>"##;
        assert!(parse_scene(missing_id).unwrap_err().contains("missing a numeric id"));
        // <opacity> outside <transform> is unknown, so it is kept with a warning.
        let stray = r##"<scene width="10" height="10" totalTime="10"><shape id="1" label="x" startTime="0" endTime="10"><opacity value="1"/></shape></scene>"##;
        let (_, warnings) = parse_scene_report(stray).unwrap();
        assert_eq!(warnings.len(), 1);
    }

    #[test]
    fn unknown_easing_falls_back_with_warning_and_unknown_blend_is_kept() {
        let xml = r##"<scene title="W" width="100" height="100" bgcolor="#FF000000" totalTime="1000" fps="30" amver="1028425" ffver="106" am="a/b" amplatform="android">
  <shape id="1" label="A" startTime="0" endTime="1000" fillType="color" blending="future-mode" s=".rect">
    <transform><rotation><kf t="0.0" v="0.0" e="quantum 1 2"/><kf t="1.0" v="90"/></rotation></transform>
  </shape>
</scene>"##;
        let (scene, warnings) = parse_scene_report(xml).unwrap();
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        assert_eq!(scene.elements[0].transform.rotation.keyframes[0].easing, Easing::Linear);
        let out = write_scene(&scene);
        assert!(out.contains("blending=\"future-mode\""), "{out}");
    }

    #[test]
    fn nested_embed_scene_roundtrips() {
        let xml = r##"<scene title="Outer" width="1080" height="1080" bgcolor="#FF000000" totalTime="5000" fps="30" amver="1028425" ffver="106" am="a/b" amplatform="android">
  <embedScene id="4" label="Scene 1" startTime="0" endTime="5000" link="00000000-0000-0000-0000-000000000000">
    <transform><location value="540.000000,540.000000"/></transform>
    <scene title="Scene 1" width="1080" height="1080" exportWidth="1080" exportHeight="1080" bgcolor="#00000000" totalTime="5000" fps="30" amver="1028425" ffver="106" am="a/b" amplatform="android">
      <shape id="1" label="Inner" startTime="0" endTime="5000" fillType="color" s=".circle"><fillColor value="#FFFF0000"/></shape>
    </scene>
  </embedScene>
</scene>"##;
        let s = parse_scene(xml).unwrap();
        match &s.elements[0].kind {
            ElementKind::EmbedScene(e) => {
                assert_eq!(e.scene.elements.len(), 1);
                assert_eq!(e.scene.title, "Scene 1");
            }
            _ => panic!("expected embedScene"),
        }
        let out = write_scene(&s);
        let s2 = parse_scene(&out).unwrap();
        assert_eq!(s, s2);
    }
}
