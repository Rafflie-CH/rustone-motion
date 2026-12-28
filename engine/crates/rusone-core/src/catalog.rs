//! Effect and shape catalogues.
//!
//! Generated from the schema-level metadata of the reference APK assets by
//! `tools/extract_catalog.py`: effect ids, categories, parameter ids/types/defaults and
//! shape templates. No shader code or localised strings are stored.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const EFFECT_JSON: &str = include_str!("../data/effect_catalog.json");
const SHAPE_JSON: &str = include_str!("../data/shape_catalog.json");

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ChoiceDef {
    pub value: String,
    #[serde(default)]
    pub id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ParamDef {
    pub tag: String,
    pub id: String,
    #[serde(default)]
    pub default: Option<String>,
    #[serde(default)]
    pub min: Option<String>,
    #[serde(default)]
    pub max: Option<String>,
    #[serde(default)]
    pub step: Option<String>,
    #[serde(rename = "type", default)]
    pub param_type: Option<String>,
    #[serde(default)]
    pub choices: Vec<ChoiceDef>,
}

impl ParamDef {
    pub fn default_f32(&self) -> Option<f32> {
        self.default.as_ref().and_then(|d| d.parse::<f32>().ok())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EffectDef {
    #[serde(default)]
    pub file: String,
    pub id: String,
    #[serde(default)]
    pub name_key: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub params: Vec<ParamDef>,
}

impl EffectDef {
    pub fn is_members_only(&self) -> bool {
        self.tags.iter().any(|t| t == "membersOnly")
    }
    pub fn is_experimental(&self) -> bool {
        self.tags.iter().any(|t| t == "experimental")
    }
    pub fn param(&self, id: &str) -> Option<&ParamDef> {
        self.params.iter().find(|p| p.id == id)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ShapeDef {
    #[serde(default)]
    pub file: String,
    pub id: String,
    pub slug: String,
    #[serde(default)]
    pub name_key: String,
    #[serde(default)]
    pub params: Vec<ParamDef>,
}

impl ShapeDef {
    pub fn param(&self, id: &str) -> Option<&ParamDef> {
        self.params.iter().find(|p| p.id == id)
    }
}

#[derive(Deserialize)]
struct EffectFile {
    effects: Vec<EffectDef>,
}

#[derive(Deserialize)]
struct ShapeFile {
    shapes: Vec<ShapeDef>,
}

static EFFECTS: OnceLock<Vec<EffectDef>> = OnceLock::new();
static SHAPES: OnceLock<Vec<ShapeDef>> = OnceLock::new();

pub fn effects() -> &'static [EffectDef] {
    EFFECTS.get_or_init(|| {
        serde_json::from_str::<EffectFile>(EFFECT_JSON)
            .expect("embedded effect_catalog.json is valid")
            .effects
    })
}

pub fn shapes() -> &'static [ShapeDef] {
    SHAPES.get_or_init(|| {
        serde_json::from_str::<ShapeFile>(SHAPE_JSON)
            .expect("embedded shape_catalog.json is valid")
            .shapes
    })
}

pub fn effect(id: &str) -> Option<&'static EffectDef> {
    effects().iter().find(|e| e.id == id)
}

/// Shape template by slug as written in the `s` attribute without the dot (`.rect` -> `rect`).
pub fn shape(slug: &str) -> Option<&'static ShapeDef> {
    shapes().iter().find(|s| s.slug == slug)
}

/// Categories in the order the reference lists them.
pub fn categories() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for e in effects() {
        let c = if e.category.is_empty() { "" } else { e.category.as_str() };
        if !out.contains(&c) {
            out.push(c);
        }
    }
    out.sort_unstable();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_counts_match_reference_assets() {
        assert_eq!(effects().len(), 315);
        assert_eq!(shapes().len(), 20);
    }

    #[test]
    fn known_effects_and_params_are_present() {
        let box_fx = effect("com.alightcreative.effects.box").expect("box effect exists");
        assert_eq!(box_fx.category, "3d");
        let height = box_fx.param("height").expect("height param");
        assert_eq!(height.default_f32(), Some(3.0), "s3d-box height default");
        assert_eq!(height.min.as_deref(), Some("0.01"));
        assert_eq!(height.max.as_deref(), Some("10"));
        assert!(box_fx.is_members_only());

        let blur = effect("com.alightcreative.effects.gaussianblur").expect("gaussian blur");
        assert_eq!(blur.category, "blur");
        assert!(!blur.params.is_empty());

        let lift = effect("com.alightcreative.effects.lift").expect("copy background");
        assert!(lift.param("fill").is_some());
    }

    #[test]
    fn effect_ids_are_unique() {
        let mut ids: Vec<&str> = effects().iter().map(|e| e.id.as_str()).collect();
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(before, ids.len(), "duplicate effect ids in catalog");
    }

    #[test]
    fn shapes_have_expected_templates() {
        for slug in ["rect", "circle", "star", "triangle", "poly", "plus", "roundrect", "pie", "arc"] {
            assert!(shape(slug).is_some(), "missing shape {slug}");
        }
        let star = shape("star").unwrap();
        assert_eq!(star.param("pointCount").unwrap().default.as_deref(), Some("5"));
        assert_eq!(star.param("outerRadius").unwrap().default.as_deref(), Some("100"));
    }
}
