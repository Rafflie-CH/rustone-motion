f = "engine/crates/rusone-render/src/lib.rs"
s = open(f).read()

old = "pub mod effects;\npub mod font;\npub mod shapes;\n"
new = "pub mod effects;\npub mod font;\npub mod gif;\npub mod shapes;\n"
assert old in s
s = s.replace(old, new)

old = """/// Preview helper: evaluate a transform at time without rasterising."""
new = """/// Render every frame at `fps` and encode the result as an animated GIF89a.
pub fn render_gif(scene: &Scene, fps: f32, out_w: u32, out_h: u32) -> Result<(Vec<u8>, RenderReport), String> {
    let frames = render_all_frames(scene, fps, out_w, out_h);
    if frames.is_empty() {
        return Err("gif export: the scene produces no frames".to_string());
    }
    let report = frames[0].1.report.clone();
    let only: Vec<Frame> = frames.into_iter().map(|(_, f)| f).collect();
    let bytes = gif::encode_gif(&only, fps)?;
    Ok((bytes, report))
}

/// Preview helper: evaluate a transform at time without rasterising."""
assert old in s
s = s.replace(old, new)

old = """    #[test]
    fn export_pipeline_produces_expected_frame_count() {"""
new = """    #[test]
    fn fade_effect_uses_element_local_time() {
        let mut s = red_rect_scene();
        s.element_mut(1).unwrap().effects.push(
            EffectInstance::new("com.alightcreative.effects.fade")
                .with("inTime", PropType::Float, Value::Float(0.5))
                .with("outTime", PropType::Float, Value::Float(0.0)),
        );
        // Duration is 1000 ms, inTime 0.5 s: at t=0 alpha is 0, at t=250 ms alpha is 0.5,
        // at t=500 ms alpha is 1.
        let f0 = render_frame(&s, 0.0, 100, 100);
        let f250 = render_frame(&s, 250.0, 100, 100);
        let f500 = render_frame(&s, 500.0, 100, 100);
        assert_eq!(pixel(&f0, 50, 50), [0, 0, 0, 255], "fade in starts invisible");
        assert_eq!(pixel(&f250, 50, 50), [128, 0, 0, 255], "half faded red over black");
        assert_eq!(pixel(&f500, 50, 50), [255, 0, 0, 255], "fully visible");
        assert!(f500.report.unimplemented_effects.is_empty());
        assert!(f500.report.approximate_effects.is_empty());
    }

    #[test]
    fn hueshift_effect_rotates_hue_reported_as_applied() {
        let mut s = red_rect_scene();
        s.element_mut(1).unwrap().effects.push(
            EffectInstance::new("com.alightcreative.effects.hueshift")
                .with("hue", PropType::Float, Value::Float(1200.0)),
        );
        let f = render_frame(&s, 0.0, 100, 100);
        let p = pixel(&f, 50, 50);
        assert_eq!(p[0], 0, "red channel rotated away: {p:?}");
        assert!(p[1] > 250, "120 deg from red is green: {p:?}");
        assert!(f.report.unimplemented_effects.is_empty() && f.report.approximate_effects.is_empty());
    }

    #[test]
    fn gif_export_produces_animated_gif() {
        let s = red_rect_scene();
        let (gif, report) = render_gif(&s, 10.0, 32, 32).unwrap();
        assert_eq!(&gif[..6], b"GIF89a");
        assert_eq!(*gif.last().unwrap(), 0x3B);
        assert_eq!(u16::from_le_bytes([gif[6], gif[7]]), 32);
        assert_eq!(report.rendered_elements, 1);
        // 1000 ms at 10 fps -> 10 image descriptors (0x2C) at top level.
        let mut i = 13 + 768;
        let mut images = 0;
        while i < gif.len() {
            match gif[i] {
                0x21 => {
                    i += 2;
                    loop {
                        let n = gif[i] as usize;
                        i += 1 + n;
                        if n == 0 {
                            break;
                        }
                    }
                }
                0x2C => {
                    images += 1;
                    i += 11;
                    loop {
                        let n = gif[i] as usize;
                        i += 1 + n;
                        if n == 0 {
                            break;
                        }
                    }
                }
                0x3B => break,
                other => panic!("unexpected GIF block 0x{other:02X}"),
            }
        }
        assert_eq!(images, 10);
    }

    #[test]
    fn export_pipeline_produces_expected_frame_count() {"""
assert old in s
s = s.replace(old, new)
open(f, "w").write(s)

# ---- effects.rs tests ----
f = "engine/crates/rusone-render/src/effects.rs"
s = open(f).read()
old = """    #[test]
    fn unknown_effect_is_reported_not_ignored() {"""
new = """    #[test]
    fn every_implemented_effect_runs_with_defaults() {
        // Ids handled by effects::apply (checked against the embedded catalogue).
        let implemented = [
            "gaussianblur", "boxblur", "boxblur2", "fastboxblur", "brightcont", "brightcont2",
            "invert", "exposure", "mosaic", "pixelate", "sharpen", "unsharpmask", "noise3",
            "vignette", "coloradj", "hueshift", "threshold", "fade", "lumakey", "chromakey",
            "highlightshadow", "wavewarp", "swirl", "zoomblur", "softglow", "colortemperature",
            "colortune", "colorbalance", "colortint", "colorize", "palettemap", "mirror",
            "tile", "findedges",
        ];
        for short in implemented {
            let id = format!("com.alightcreative.effects.{short}");
            assert!(
                rusone_core::catalog::effect(&id).is_some(),
                "{id} must exist in the 315-effect catalogue"
            );
            let mut l = Layer::filled(8, 8, [0.2, 0.4, 0.6, 1.0]);
            l.px[20] = [0.9, 0.1, 0.1, 1.0];
            // Defaults come from the catalogue, like the reference does for missing params.
            let def = rusone_core::catalog::effect(&id).unwrap();
            let params: Vec<(String, Value)> = def
                .params
                .iter()
                .filter_map(|p| {
                    let d = p.default.as_ref()?;
                    let v = match p.tag.as_str() {
                        "switch" => Value::Bool(d == "true"),
                        "color" => Value::Color(rusone_core::Color::parse(d).ok()?),
                        "point" => Value::Vec2([0.0, 0.0]),
                        _ => Value::Float(d.parse().ok()?),
                    };
                    Some((p.id.clone(), v))
                })
                .collect();
            let out = apply(&id, &params, &mut l, 1080, 500.0, 0.5, 1000.0);
            assert_ne!(out, Outcome::Unimplemented, "{short} must be implemented");
            assert!(l.px.iter().all(|p| p.iter().all(|v| v.is_finite() && *v >= 0.0)), "{short} produced invalid pixels");
        }
    }

    #[test]
    fn color_and_matte_effects_do_the_expected_pixel_math() {
        // threshold
        let mut l = Layer::filled(1, 1, [0.9, 0.9, 0.9, 1.0]);
        assert_eq!(apply("com.alightcreative.effects.threshold", &[("threshold".into(), Value::Float(0.4))], &mut l, 1080, 0.0, 0.0, 1000.0), Outcome::Applied);
        assert_eq!(l.px[0], [1.0, 1.0, 1.0, 1.0]);
        // lumakey removes dark pixels
        let mut l = Layer::filled(1, 1, [0.1, 0.1, 0.1, 1.0]);
        apply("com.alightcreative.effects.lumakey", &[("threshold".into(), Value::Float(0.5)), ("feather".into(), Value::Float(0.05))], &mut l, 1080, 0.0, 0.0, 1000.0);
        assert!(l.px[0][3] < 0.01, "dark pixel keyed out: {:?}", l.px[0]);
        // chromakey removes the key colour only
        let mut l = Layer::filled(2, 1, [0.0, 1.0, 0.0, 1.0]);
        l.px[1] = [1.0, 0.0, 0.0, 1.0];
        apply("com.alightcreative.effects.chromakey", &[("keyColor".into(), Value::Color(rusone_core::Color::rgba(0.0, 1.0, 0.0, 1.0)))], &mut l, 1080, 0.0, 0.0, 1000.0);
        assert!(l.px[0][3] < 0.01, "green keyed out");
        assert_eq!(l.px[1][3], 1.0, "red kept");
        // coloradj brightness + saturation -1 makes grey
        let mut l = Layer::filled(1, 1, [1.0, 0.0, 0.0, 1.0]);
        apply("com.alightcreative.effects.coloradj", &[("brightness".into(), Value::Float(0.0)), ("contrast".into(), Value::Float(0.0)), ("saturation".into(), Value::Float(-1.0)), ("vib".into(), Value::Float(1.0))], &mut l, 1080, 0.0, 0.0, 1000.0);
        assert!((l.px[0][0] - l.px[0][1]).abs() < 1e-4 && (l.px[0][1] - l.px[0][2]).abs() < 1e-4, "desaturated: {:?}", l.px[0]);
        // fade at local time 0 with inTime 0.5 s on a 1 s element -> alpha 0
        let mut l = Layer::filled(1, 1, [1.0, 0.0, 0.0, 1.0]);
        apply("com.alightcreative.effects.fade", &[("inTime".into(), Value::Float(0.5)), ("outTime".into(), Value::Float(0.5))], &mut l, 1080, 0.0, 0.0, 1000.0);
        assert_eq!(l.px[0][3], 0.0);
        let mut l = Layer::filled(1, 1, [1.0, 0.0, 0.0, 1.0]);
        apply("com.alightcreative.effects.fade", &[("inTime".into(), Value::Float(0.5)), ("outTime".into(), Value::Float(0.5))], &mut l, 1080, 500.0, 0.5, 1000.0);
        assert!((l.px[0][3] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn geometric_effects_move_pixels() {
        // swirl: a pixel off-centre must move; total alpha is conserved approximately.
        let mut l = Layer::new(64, 64);
        l.px[32 * 64 + 40] = [1.0, 0.0, 0.0, 1.0];
        let before = l.px.clone();
        let out = apply("com.alightcreative.effects.swirl", &[("strength".into(), Value::Float(0.3)), ("radius".into(), Value::Float(0.45))], &mut l, 64 * 1080 / 64, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        assert_ne!(l.px, before, "swirl moved the pixel");
        let sum_a: f32 = l.px.iter().map(|p| p[3]).sum();
        assert!((sum_a - 1.0).abs() < 0.05, "alpha conserved: {sum_a}");
        // zoomblur: spreads alpha radially
        let mut l = Layer::new(48, 48);
        l.px[24 * 48 + 12] = [0.0, 1.0, 0.0, 1.0];
        let out = apply("com.alightcreative.effects.zoomblur", &[("strength".into(), Value::Float(0.4)), ("cx".into(), Value::Float(0.5)), ("cy".into(), Value::Float(0.5))], &mut l, 48 * 1080 / 48, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Applied);
        let lit = l.px.iter().filter(|p| p[3] > 0.01).count();
        assert!(lit > 5, "zoom blur spreads alpha: {lit}");
        // mirror: right half gets the mirrored left half
        let mut l = Layer::filled(16, 16, [0.0, 0.0, 0.0, 1.0]);
        for y in 0..16 {
            l.px[y * 16 + 3] = [1.0, 1.0, 1.0, 1.0];
        }
        let out = apply("com.alightcreative.effects.mirror", &[("type".into(), Value::Float(0.0))], &mut l, 16 * 1080 / 16, 0.0, 0.0, 1000.0);
        assert_eq!(out, Outcome::Approximate);
        assert_eq!(l.px[3][0], 1.0);
        assert_eq!(l.px[12][0], 1.0, "mirrored column x=12 = 15-3");
    }

    #[test]
    fn unknown_effect_is_reported_not_ignored() {"""
assert old in s
s = s.replace(old, new)
open(f, "w").write(s)

# ---- CLI ----
f = "engine/crates/rusone-cli/src/main.rs"
s = open(f).read()
s = s.replace('//!   rusone catalog\n', '//!   rusone gif <scene.xml> <out.gif> <fps> [width height]\n//!   rusone catalog\n')
s = s.replace('rusone render <scene.xml> <time_ms> <out.png> [width height]\\n  rusone catalog', 'rusone render <scene.xml> <time_ms> <out.png> [width height]\\n  rusone gif <scene.xml> <out.gif> <fps> [width height]\\n  rusone catalog')
old = '''        "catalog" => (|| {'''
new = '''        "gif" => (|| {
            let scene = rusone_core::load_project_file(std::path::Path::new(&args[1]))?;
            let fps: f32 = args[3].parse().map_err(|_| "fps must be a number".to_string())?;
            let w: u32 = args.get(4).and_then(|v| v.parse().ok()).unwrap_or(scene.export_width.max(1) as u32);
            let h: u32 = args.get(5).and_then(|v| v.parse().ok()).unwrap_or(scene.export_height.max(1) as u32);
            let (gif, report) = rusone_render::render_gif(&scene, fps, w, h)?;
            std::fs::write(&args[2], &gif).map_err(|e| e.to_string())?;
            println!(
                "wrote {} ({} bytes, {}x{}, {} fps) rendered_elements={} unimplemented={:?} approximate={:?} warnings={:?}",
                args[2], gif.len(), w, h, fps, report.rendered_elements, report.unimplemented_effects, report.approximate_effects, report.warnings
            );
            Ok(())
        })(),
        "catalog" => (|| {'''
assert old in s
s = s.replace(old, new)
open(f, "w").write(s)

# ---- JNI ----
f = "engine/crates/rusone-jni/src/lib.rs"
s = open(f).read()
old = '''/// JSON render report: rendered elements, effects that are not implemented / approximate,'''
new = '''/// Render the whole scene at `fps` and return animated GIF89a bytes.
#[no_mangle]
pub extern "system" fn Java_com_rusone_motion_engine_RustEngine_nativeRenderGif<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    xml: JString<'local>,
    fps: jfloat,
    width: jint,
    height: jint,
) -> jbyteArray {
    guard(&mut env, std::ptr::null_mut(), |env| {
        let res = (|| {
            if width <= 0 || height <= 0 || width > 4096 || height > 4096 {
                return Err(format!("invalid gif size {width}x{height}"));
            }
            if !(fps.is_finite() && fps > 0.0 && fps <= 60.0) {
                return Err(format!("invalid gif frame rate {fps}"));
            }
            let text = read_string(env, &xml)?;
            let scene = parse(&text)?;
            rusone_render::render_gif(&scene, fps, width as u32, height as u32).map(|(gif, _)| gif)
        })();
        bytes_result(env, res)
    })
}

/// JSON render report: rendered elements, effects that are not implemented / approximate,'''
assert old in s
s = s.replace(old, new)
open(f, "w").write(s)
print("ok")
