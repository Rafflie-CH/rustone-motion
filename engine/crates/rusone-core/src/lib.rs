//! RustOne Motion core engine: project model, keyframes/easing, transform, blend modes,
//! effect/shape catalogues and the Alight Motion-compatible scene XML reader/writer.

pub mod blend;
pub mod catalog;
pub mod color;
pub mod easing;
pub mod edit;
pub mod eval;
pub mod keyframe;
pub mod model;
pub mod transform;
pub mod value;
pub mod xml;

pub use blend::BlendMode;
pub use color::Color;
pub use easing::Easing;
pub use keyframe::{Keyframe, Track};
pub use model::*;
pub use transform::Transform;
pub use value::{PropType, Value};

pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Parse then serialise a scene document. Used by JNI and CLI round-trip checks.
pub fn normalize_scene_xml(xml: &str) -> Result<String, String> {
    let scene = xml::parse_scene(xml)?;
    scene.validate()?;
    Ok(xml::write_scene(&scene))
}

/// Current wall-clock time in epoch milliseconds (no external crate needed).
pub fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Save a scene as a project XML file, updating `modifiedTime` unless `keep_modified`.
pub fn save_project_file(path: &std::path::Path, scene: &Scene, keep_modified: bool) -> Result<(), String> {
    scene.validate()?;
    let mut s = scene.clone();
    if !keep_modified {
        s.modified_time = now_millis();
    }
    let xml = xml::write_scene(&s);
    std::fs::write(path, xml).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Load a project XML file.
pub fn load_project_file(path: &std::path::Path) -> Result<Scene, String> {
    let xml = std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let scene = xml::parse_scene(&xml)?;
    scene.validate()?;
    Ok(scene)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_file_save_and_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("rusone-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("project.xml");

        let mut scene = Scene::new_project("Save Test", 1080, 1920, 4000.0);
        // 5 layers of different kinds, keyframes on each, effects on 2.
        let mut rect = Element::shape(1, "Rectangle 1", ".rect", 0.0, 4000.0);
        rect.transform.location = Track::animated(vec![
            Keyframe { t: 0.0, value: Value::Vec3([100.0, 100.0, 0.0]), easing: Easing::CUBIC_DEFAULT_EASE_IN_OUT },
            Keyframe { t: 1.0, value: Value::Vec3([900.0, 800.0, 0.0]), easing: Easing::Linear },
        ]);
        rect.effects.push(
            EffectInstance::new("com.alightcreative.effects.gaussianblur")
                .with("strength", PropType::Float, Value::Float(2.5)),
        );
        rect.fill_color = Some(Track::fixed(Value::Color(Color::parse("#FFE3914C").unwrap())));
        scene.add_element(rect);

        let mut circle = Element::shape(2, "Circle 1", ".circle", 500.0, 3500.0);
        circle.transform.opacity = Track::animated(vec![
            Keyframe { t: 0.0, value: Value::Float(0.0), easing: Easing::CUBIC_DEFAULT_EASE_OUT },
            Keyframe { t: 0.5, value: Value::Float(1.0), easing: Easing::Linear },
            Keyframe { t: 1.0, value: Value::Float(0.0), easing: Easing::Linear },
        ]);
        circle
            .effects
            .push(EffectInstance::new("com.alightcreative.effects.brightcont2").with("brightness", PropType::Float, Value::Float(0.2)));
        scene.add_element(circle);

        let mut text = Element::text(3, "Text 1", "RustOne", 0.0, 4000.0);
        text.transform.scale = Track::animated(vec![
            Keyframe { t: 0.0, value: Value::Vec2([0.5, 0.5]), easing: Easing::CUBIC_DEFAULT_EASE_OUT },
            Keyframe { t: 1.0, value: Value::Vec2([1.5, 1.5]), easing: Easing::Linear },
        ]);
        scene.add_element(text);

        let mut null = Element::null_object(4, "Null 1", 0.0, 4000.0);
        null.transform.rotation = Track::animated(vec![
            Keyframe { t: 0.0, value: Value::Float(0.0), easing: Easing::CUBIC_DEFAULT_EASE_IN_OUT },
            Keyframe { t: 1.0, value: Value::Float(360.0), easing: Easing::Linear },
        ]);
        scene.add_element(null);

        let mut star = Element::shape(5, "Star 1", ".star", 0.0, 4000.0);
        star.parent = Some(4);
        star.blending = Some(BlendMode::Screen);
        star.decorations.push(Decoration {
            tag: "shadow".into(),
            attrs: vec![("direction".into(), "outside".into()), ("size".into(), "12".into())],
        });
        scene.add_element(star);

        scene.validate().unwrap();
        save_project_file(&path, &scene, true).unwrap();
        let on_disk = std::fs::read_to_string(&path).unwrap();
        assert!(on_disk.starts_with("<?xml version='1.0' encoding='UTF-8' ?>"));
        let loaded = load_project_file(&path).unwrap();
        assert_eq!(loaded, scene, "loaded project differs from the saved one");
        assert_eq!(loaded.elements.len(), 5);
        assert_eq!(loaded.elements[0].effects.len(), 1);
        assert_eq!(loaded.elements[1].effects.len(), 1);
        assert_eq!(loaded.elements[0].transform.location.keyframes.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn normalize_is_idempotent() {
        let xml = r##"<scene title="N" width="100" height="100" bgcolor="#FF000000" totalTime="1000" fps="30" amver="1028425" ffver="106" am="a/b" amplatform="android"><shape id="1" label="A" startTime="0" endTime="1000" fillType="color" s=".rect"/></scene>"##;
        let once = normalize_scene_xml(xml).unwrap();
        let twice = normalize_scene_xml(&once).unwrap();
        assert_eq!(once, twice);
    }
}
