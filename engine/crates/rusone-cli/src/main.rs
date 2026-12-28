//! Command-line front end for the engine (used for local verification and CI checks).
//!
//!   rusone info <scene.xml>
//!   rusone roundtrip <in.xml> <out.xml>
//!   rusone render <scene.xml> <time_ms> <out.png> [width height]
//!   rusone gif <scene.xml> <out.gif> <fps> [width height]
//!   rusone catalog

use std::process::ExitCode;

fn usage() -> ExitCode {
    eprintln!("usage:\n  rusone info <scene.xml>\n  rusone roundtrip <in.xml> <out.xml>\n  rusone render <scene.xml> <time_ms> <out.png> [width height]\n  rusone gif <scene.xml> <out.gif> <fps> [width height]\n  rusone catalog");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return usage();
    }
    let result: Result<(), String> = match args[0].as_str() {
        "info" => (|| {
            let scene = rusone_core::load_project_file(std::path::Path::new(&args[1]))?;
            println!("{}", rusone_core::eval::summary_json(&scene));
            Ok(())
        })(),
        "roundtrip" => (|| {
            let scene = rusone_core::load_project_file(std::path::Path::new(&args[1]))?;
            let xml = rusone_core::xml::write_scene(&scene);
            std::fs::write(&args[2], &xml).map_err(|e| e.to_string())?;
            let again = rusone_core::xml::parse_scene(&xml)?;
            if again != scene {
                return Err("roundtrip changed the scene".into());
            }
            println!("roundtrip ok: {} bytes, {} elements", xml.len(), scene.elements.len());
            Ok(())
        })(),
        "render" => (|| {
            let scene = rusone_core::load_project_file(std::path::Path::new(&args[1]))?;
            let time_ms: f32 = args[2].parse().map_err(|_| "time_ms must be a number".to_string())?;
            let w: u32 = args.get(4).and_then(|v| v.parse().ok()).unwrap_or(scene.export_width.max(1) as u32);
            let h: u32 = args.get(5).and_then(|v| v.parse().ok()).unwrap_or(scene.export_height.max(1) as u32);
            let base = std::path::Path::new(&args[1]).parent().unwrap_or_else(|| std::path::Path::new("."));
            let assets = rusone_render::assets::load_assets(&scene, base);
            let frame = rusone_render::render_frame_with_assets(&scene, time_ms, w, h, &assets);
            let report = frame.report.clone();
            let png = frame.to_png()?;
            std::fs::write(&args[3], &png).map_err(|e| e.to_string())?;
            println!(
                "wrote {} ({} bytes, {}x{}) rendered_elements={} unimplemented={:?} approximate={:?} warnings={:?}",
                args[3], png.len(), w, h, report.rendered_elements, report.unimplemented_effects, report.approximate_effects, report.warnings
            );
            Ok(())
        })(),
        "gif" => (|| {
            let scene = rusone_core::load_project_file(std::path::Path::new(&args[1]))?;
            let fps: f32 = args[3].parse().map_err(|_| "fps must be a number".to_string())?;
            let w: u32 = args.get(4).and_then(|v| v.parse().ok()).unwrap_or(scene.export_width.max(1) as u32);
            let h: u32 = args.get(5).and_then(|v| v.parse().ok()).unwrap_or(scene.export_height.max(1) as u32);
            let base = std::path::Path::new(&args[1]).parent().unwrap_or_else(|| std::path::Path::new("."));
            let assets = rusone_render::assets::load_assets(&scene, base);
            let frames = rusone_core::eval::frame_times(&scene, fps)
                .into_iter()
                .map(|t| (t, rusone_render::render_frame_with_assets(&scene, t, w, h, &assets)))
                .collect::<Vec<_>>();
            if frames.is_empty() {
                return Err("gif export: the scene produces no frames".into());
            }
            let report = frames[0].1.report.clone();
            let only: Vec<rusone_render::Frame> = frames.into_iter().map(|(_, f)| f).collect();
            let gif = rusone_render::gif::encode_gif(&only, fps)?;
            std::fs::write(&args[2], &gif).map_err(|e| e.to_string())?;
            println!(
                "wrote {} ({} bytes, {}x{}, {} fps) rendered_elements={} unimplemented={:?} approximate={:?} warnings={:?}",
                args[2], gif.len(), w, h, fps, report.rendered_elements, report.unimplemented_effects, report.approximate_effects, report.warnings
            );
            Ok(())
        })(),
        "catalog" => (|| {
            println!("effects={} shapes={}", rusone_core::catalog::effects().len(), rusone_core::catalog::shapes().len());
            Ok(())
        })(),
        _ => return usage(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
