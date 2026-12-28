//! JNI facade for the Android app (Kotlin class `com.rusone.motion.engine.RustEngine`).
//!
//! Every entry point converts inputs, runs the engine, and throws a Java
//! `IllegalArgumentException` with the real error message on failure instead of returning
//! silent defaults. Functions are panic-safe: a Rust panic becomes a Java
//! `IllegalStateException`.

use jni::objects::{JClass, JString};
use jni::sys::{jbyteArray, jfloat, jint, jlong, jstring};
use jni::JNIEnv;
use std::panic::{catch_unwind, AssertUnwindSafe};

use rusone_core::Scene;
use rusone_render::{render_frame, render_png};

const CLASS: &str = "com/rusone/motion/engine/RustEngineError";

fn read_string(env: &mut JNIEnv, s: &JString) -> Result<String, String> {
    env.get_string(s)
        .map(|js| js.into())
        .map_err(|e| format!("invalid Java string: {e}"))
}

fn throw(env: &mut JNIEnv, msg: &str) {
    let _ = env.throw_new(CLASS, msg);
}

fn string_result(env: &mut JNIEnv, res: Result<String, String>) -> jstring {
    match res {
        Ok(s) => match env.new_string(s) {
            Ok(js) => js.into_raw(),
            Err(e) => {
                throw(env, &format!("cannot allocate Java string: {e}"));
                std::ptr::null_mut()
            }
        },
        Err(e) => {
            throw(env, &e);
            std::ptr::null_mut()
        }
    }
}

fn bytes_result(env: &mut JNIEnv, res: Result<Vec<u8>, String>) -> jbyteArray {
    match res {
        Ok(bytes) => match env.byte_array_from_slice(&bytes) {
            Ok(arr) => arr.into_raw(),
            Err(e) => {
                throw(env, &format!("cannot allocate Java byte array: {e}"));
                std::ptr::null_mut()
            }
        },
        Err(e) => {
            throw(env, &e);
            std::ptr::null_mut()
        }
    }
}

fn parse(xml: &str) -> Result<Scene, String> {
    let scene = rusone_core::xml::parse_scene(xml)?;
    scene.validate()?;
    Ok(scene)
}

fn guard<T>(env: &mut JNIEnv, default: T, f: impl FnOnce(&mut JNIEnv) -> T) -> T {
    match catch_unwind(AssertUnwindSafe(|| f(env))) {
        Ok(v) => v,
        Err(payload) => {
            let msg = if let Some(s) = payload.downcast_ref::<&str>() {
                (*s).to_string()
            } else if let Some(s) = payload.downcast_ref::<String>() {
                s.clone()
            } else {
                "unknown panic in native engine".to_string()
            };
            throw(env, &format!("native engine panic: {msg}"));
            default
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_rusone_motion_engine_RustEngine_nativeVersion<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    guard(&mut env, std::ptr::null_mut(), |env| {
        string_result(env, Ok(format!("rusone-core {} / rusone-render 0.1.0", rusone_core::ENGINE_VERSION)))
    })
}

/// Parse and re-serialise a scene XML. Throws on invalid XML or validation errors.
#[no_mangle]
pub extern "system" fn Java_com_rusone_motion_engine_RustEngine_nativeNormalizeSceneXml<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    xml: JString<'local>,
) -> jstring {
    guard(&mut env, std::ptr::null_mut(), |env| {
        let res = (|| {
            let text = read_string(env, &xml)?;
            rusone_core::normalize_scene_xml(&text)
        })();
        string_result(env, res)
    })
}

/// JSON summary: title, size, duration, fps and the element list.
#[no_mangle]
pub extern "system" fn Java_com_rusone_motion_engine_RustEngine_nativeSceneSummary<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    xml: JString<'local>,
) -> jstring {
    guard(&mut env, std::ptr::null_mut(), |env| {
        let res = (|| {
            let text = read_string(env, &xml)?;
            let scene = parse(&text)?;
            Ok(rusone_core::eval::summary_json(&scene))
        })();
        string_result(env, res)
    })
}

/// JSON summary with transform values evaluated at `time_ms` (inspector state).
#[no_mangle]
pub extern "system" fn Java_com_rusone_motion_engine_RustEngine_nativeSceneSummaryAt<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    xml: JString<'local>,
    time_ms: jfloat,
) -> jstring {
    guard(&mut env, std::ptr::null_mut(), |env| {
        let res = (|| {
            let text = read_string(env, &xml)?;
            let scene = parse(&text)?;
            Ok(rusone_core::eval::summary_json_at(&scene, time_ms))
        })();
        string_result(env, res)
    })
}

/// Effect + shape catalogue as JSON (ids, categories, parameter definitions).
#[no_mangle]
pub extern "system" fn Java_com_rusone_motion_engine_RustEngine_nativeCatalogJson<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    guard(&mut env, std::ptr::null_mut(), |env| {
        let res = serde_json::to_string(rusone_core::catalog::effects())
            .map_err(|e| format!("catalog serialisation failed: {e}"));
        string_result(env, res)
    })
}

/// Render one raw RGBA8 frame (width * height * 4 bytes) at `time_ms`.
#[no_mangle]
pub extern "system" fn Java_com_rusone_motion_engine_RustEngine_nativeRenderFrame<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    xml: JString<'local>,
    time_ms: jfloat,
    width: jint,
    height: jint,
) -> jbyteArray {
    guard(&mut env, std::ptr::null_mut(), |env| {
        let res = (|| {
            if width <= 0 || height <= 0 || width > 8192 || height > 8192 {
                return Err(format!("invalid frame size {width}x{height}"));
            }
            let text = read_string(env, &xml)?;
            let scene = parse(&text)?;
            let frame = render_frame(&scene, time_ms, width as u32, height as u32);
            Ok(frame.rgba)
        })();
        bytes_result(env, res)
    })
}

/// Render one frame and return encoded PNG bytes.
#[no_mangle]
pub extern "system" fn Java_com_rusone_motion_engine_RustEngine_nativeRenderPng<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    xml: JString<'local>,
    time_ms: jfloat,
    width: jint,
    height: jint,
) -> jbyteArray {
    guard(&mut env, std::ptr::null_mut(), |env| {
        let res = (|| {
            if width <= 0 || height <= 0 || width > 8192 || height > 8192 {
                return Err(format!("invalid frame size {width}x{height}"));
            }
            let text = read_string(env, &xml)?;
            let scene = parse(&text)?;
            render_png(&scene, time_ms, width as u32, height as u32).map(|(png, _)| png)
        })();
        bytes_result(env, res)
    })
}

/// Render the whole scene at `fps` and return animated GIF89a bytes.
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

/// JSON render report: rendered elements, effects that are not implemented / approximate,
/// and warnings. Lets the UI show real limitations instead of hiding them.
#[no_mangle]
pub extern "system" fn Java_com_rusone_motion_engine_RustEngine_nativeRenderReportJson<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    xml: JString<'local>,
    time_ms: jfloat,
    width: jint,
    height: jint,
) -> jstring {
    guard(&mut env, std::ptr::null_mut(), |env| {
        let res = (|| {
            if width <= 0 || height <= 0 || width > 8192 || height > 8192 {
                return Err(format!("invalid frame size {width}x{height}"));
            }
            let text = read_string(env, &xml)?;
            let scene = parse(&text)?;
            let frame = render_frame(&scene, time_ms, width as u32, height as u32);
            let r = &frame.report;
            let j = serde_json::json!({
                "renderedElements": r.rendered_elements,
                "unimplementedEffects": r.unimplemented_effects,
                "approximateEffects": r.approximate_effects,
                "warnings": r.warnings,
            });
            Ok(j.to_string())
        })();
        string_result(env, res)
    })
}

/// Create a new empty project (reference defaults) and return its scene XML.
#[no_mangle]
pub extern "system" fn Java_com_rusone_motion_engine_RustEngine_nativeNewProject<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    title: JString<'local>,
    width: jint,
    height: jint,
    total_time_ms: jfloat,
    fps: jfloat,
) -> jstring {
    guard(&mut env, std::ptr::null_mut(), |env| {
        let res = (|| {
            if width <= 0 || height <= 0 || width > 8192 || height > 8192 {
                return Err(format!("invalid canvas size {width}x{height}"));
            }
            if !(total_time_ms.is_finite() && total_time_ms > 0.0) {
                return Err(format!("invalid duration {total_time_ms} ms"));
            }
            if !(fps.is_finite() && fps > 0.0 && fps <= 240.0) {
                return Err(format!("invalid frame rate {fps}"));
            }
            let title = read_string(env, &title)?;
            let mut scene = Scene::new_project(&title, width, height, total_time_ms);
            scene.fps = format!("{}", fps as f64);
            scene.modified_time = rusone_core::now_millis();
            Ok(rusone_core::xml::write_scene(&scene))
        })();
        string_result(env, res)
    })
}

/// Keyframes of one track for the graph editor: JSON array of `{t, value, easing}`.
/// `kind` is `transform`, `effect` (with non-empty `effect` id) or `shape`.
#[no_mangle]
pub extern "system" fn Java_com_rusone_motion_engine_RustEngine_nativeTrackJson<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    xml: JString<'local>,
    id: jlong,
    kind: JString<'local>,
    param: JString<'local>,
    effect: JString<'local>,
) -> jstring {
    guard(&mut env, std::ptr::null_mut(), |env| {
        let res = (|| {
            let text = read_string(env, &xml)?;
            let scene = parse(&text)?;
            let kind = read_string(env, &kind)?;
            let param = read_string(env, &param)?;
            let eff = read_string(env, &effect)?;
            let effect = if eff.trim().is_empty() { None } else { Some(eff.as_str()) };
            rusone_core::eval::track_json(&scene, id, &kind, &param, effect)
        })();
        string_result(env, res)
    })
}

/// Apply a JSON edit operation (object or array of objects) to a scene XML and return
/// the updated XML. Throws with the engine error message when the operation is invalid.
#[no_mangle]
pub extern "system" fn Java_com_rusone_motion_engine_RustEngine_nativeApplyEdits<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    xml: JString<'local>,
    ops_json: JString<'local>,
) -> jstring {
    guard(&mut env, std::ptr::null_mut(), |env| {
        let res = (|| {
            let xml = read_string(env, &xml)?;
            let ops = read_string(env, &ops_json)?;
            rusone_core::edit::apply_ops_xml(&xml, &ops)
        })();
        string_result(env, res)
    })
}
