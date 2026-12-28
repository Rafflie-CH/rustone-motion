# FITUR — Feature inventory and acceptance contract

Status values: `JALAN` (works + tested with evidence), `BELUM DITES` (implemented, not
executed/verified), `SEBAGIAN` (partly implemented), `BELUM` (not implemented),
`BLOCKED` (cannot be done in the current environment, reason given).

Evidence legend:
- **T-core** = `cargo test --workspace --manifest-path engine/Cargo.toml` (see TEST_REPORT.md)
- **T-cli** = `rusone` CLI commands in TEST_REPORT.md
- **T-none** = no test exists yet

Reference basis: `docs/REFERENCE_SOURCES.md`. Items known only from secondary sources are
marked `UNVERIFIED`.

## 1. Project system and file format

| # | Feature | Status | Implementation | Evidence | Notes |
|---|---------|--------|----------------|----------|-------|
| 1 | Project model (title, size, export size, bgcolor, totalTime, fps, modifiedTime, amver, ffver, am, amplatform) | JALAN | `rusone-core/src/model.rs` | T-core `model::tests::new_project_uses_reference_defaults` | Defaults from reference `docs/authoring.md` |
| 2 | Scene XML read (`<scene>`, media, bookmarks, 7 element tags) | JALAN | `rusone-core/src/xml.rs` | T-core `xml::tests::*` (9 tests), T-cli `info examples/demo.xml`; 13/13 preset XML files from the decompiled reference APK and 6/6 community example scenes parse with `rusone info` | Real presets forced a rule change: keyframe times may be unsorted (see PROJECT_FORMAT.md) |
| 3 | Scene XML write (attribute order, 6-decimal numbers, `ffver` 106/107/108 rules) | JALAN | `rusone-core/src/xml.rs::write_scene` | T-core `write_then_parse_roundtrip`, `full_feature_roundtrip_is_stable`, `nested_embed_scene_roundtrips` | Byte-stable on second serialisation |
| 4 | Unknown attributes / unknown children preserved (forward compatibility) | JALAN | `extra_attrs`, `extra_children` (`RawXml`) | T-core `unknown_attributes_and_children_survive_roundtrip` | Unknown *nested* children are preserved as empty elements only |
| 5 | Project save / load through files with full state | JALAN (engine) | `rusone-core::save_project_file` / `load_project_file` | T-core `tests::project_file_save_and_load_roundtrip` (5 layers, keyframes, 2 effects) | Android storage layer (`ProjectStore.kt`) BELUM DITES |
| 6 | Format versions 106 / 107 (preset) / 108 (multi-keyframe speedMap) | JALAN | `Scene::effective_ffver` | T-core `model::tests::ffver_upgrades_for_speed_maps_and_presets` | |
| 7 | Validation (ids unique, parent links, keyframe order, time window) | JALAN | `Scene::validate`, errors surfaced as Java exceptions | T-core `model::tests::validation_catches_bad_data`, `xml::tests::errors_are_explicit` | |
| 8 | Import a project exported by the real Alight Motion app | BLOCKED | — | — | Reference APK not obtainable (PROGRESS blocker 1). Format compatibility is "PARTIAL / UNVERIFIED" |

## 2. Layers

| # | Feature | Status | Implementation | Evidence | Notes |
|---|---------|--------|----------------|----------|-------|
| 9 | Shape layer (live template `s=".rect"`) | JALAN | `ElementKind::Shape`; 18 templates in `rusone-render/src/shapes.rs` | T-core `xml::tests::*`; T-core `shapes::tests::*`; T-cli render | `stamp`, `callout` use rectangle/rounded-rect approximation |
| 10 | Text layer (`size`, `font`, `wrapWidth`, `align`, `<content>`) | SEBAGIAN | Parse/write JALAN; render with built-in 5x7 bitmap font | T-core `font::tests::*`, `renders…` tests, T-cli render | Custom / Google Fonts not supported (warning emitted). Lowercase maps to uppercase |
| 11 | Null object layer + parenting | SEBAGIAN | Parse/write + parent matrix composition | T-core `parent_transform_moves_child` | Parent chain cycle-safe; no parent UI picker yet |
| 12 | Drawing layer (freehand strokes) | SEBAGIAN | Parse/write strokes; renders stroke quads | T-core roundtrip test | No drawing tool UI |
| 13 | Audio layer | SEBAGIAN | Parse/write (`src`, `gain`), `gain` track | T-core roundtrip test | No playback (BLOCKED on MediaCodec work) |
| 14 | Camera layer | SEBAGIAN | Parse/write all documented camera attributes | T-core roundtrip test | Not used by renderer (2D renderer) |
| 15 | Nested scene (`embedScene`) | SEBAGIAN | Parse/write recursively | T-core `nested_embed_scene_roundtrips` | Not rendered (warning emitted) |
| 16 | Layer order (z-order), reorder | JALAN | `elements` order; `reorder` op | T-core `edit::tests::effects_blending_timing_reorder_and_delete`, `z_order_and_blend_mode_affect_compositing` | UI drag-and-drop not implemented; Up/Down buttons in UI (BELUM DITES) |
| 17 | Layer timing (`startTime`, `endTime`), visibility window | JALAN | `Element::visible_at`, `local_time`, `setTiming` op | T-core `visibility_respects_time_window`, edit tests | Timeline bar drag-resize not implemented |
| 18 | Layer visibility (`hidden`), clipping mask attribute | JALAN (engine) | `hidden` respected in renderer; `clippingMask="true"` makes the layer clip the composite below it (the mask layer itself is not drawn); edit op `setClippingMask` | T-core roundtrip; T-render `clipping_mask_layer_clips_the_composite_below`; edit test `easing_clipping_mask_and_speed_ops` | Stacking rule of the reference app is UNVERIFIED (community docs only name the attribute); UI toggle BELUM DITES |
| 19 | Layer naming / numbered labels | JALAN | `Scene::numbered_label` | T-core `ids_and_numbered_labels`, edit tests | |

## 3. Animation

| # | Feature | Status | Implementation | Evidence | Notes |
|---|---------|--------|----------------|----------|-------|
| 20 | Keyframe storage (`<kf t v e>`), normalised time | JALAN | `keyframe.rs` | T-core keyframe tests | t normalised 0..1 per real preset evidence |
| 21 | Keyframe add / edit / delete / move | JALAN (engine) | `Track::set_keyframe`, `remove_keyframe`, `move_keyframe`; ops `keyframe`, `keyframeRemove` | T-core `add_edit_move_remove_keyframe`, edit tests | UI: add/remove at playhead (BELUM DITES); drag keyframe in UI BELUM |
| 22 | Linear + cubic bezier easing | JALAN | `easing.rs::cubic_bezier` | T-core: `cubic_bezier_reference_value` (0.25,0.1,0.25,1 @0.5 = 0.8024), monotone/symmetry/overshoot tests | Newton + bisection |
| 23 | Other easing classes (bounce, elasticStep, step, cyclic, reversed) | SEBAGIAN | Written from the documented class list; serialised forms UNVERIFIED | T-core `reversed_and_step_easings` | Untested against the real app |
| 24 | Easing changes rendered output | JALAN | — | T-core render `easing_curve_changes_rendered_position` | |
| 25 | Graph editor (curve editing UI) | SEBAGIAN | Engine: `setKeyframeEasing` op (any `cubicBezier x1 y1 x2 y2` on an existing keyframe), `eval::track_json` + JNI `nativeTrackJson`; UI: Graph tab with draggable Bezier handles, presets (Linear / Ease / Ease in-out), per-keyframe selection | T-core `easing_clipping_mask_and_speed_ops` (bezier(0.25,0.1,0.25,1) @0.5 → x = 80.24 vs linear 50), `track_json_lists_keyframes_with_easing`; T-render `easing_curve_changes_rendered_position` | UI Graph tab compiled in CI run 52332179005 (a84e01a), never run on a device → UI part BELUM DITES |
| 26 | Speed map / time remap (`speedMap`, `speed`, `ffver` 108) | JALAN (engine) | Parse/write incl. single `speed` attribute, ffver upgrade; `Element::local_time` remaps time by the normalised integral of speed (piecewise linear, 64 samples) | T-core `ffver_upgrades_for_speed_maps_and_presets`, `easing_clipping_mask_and_speed_ops`; T-render `speed_map_remaps_local_time_in_render` (ramp 0→1 maps u=0.5 to 0.25: keyframed x lands at 35 instead of 50) | Exact remap formula of the reference app is UNVERIFIED; Inspector speed field BELUM DITES |

## 4. Transform

| # | Feature | Status | Implementation | Evidence | Notes |
|---|---------|--------|----------------|----------|-------|
| 27 | location / pivot / scale / skew / rotation / opacity, each keyable | JALAN | `transform.rs`, `Edit` ops `setTransform` | T-core transform tests, `keyframed_transform_and_opacity_reach_pixels` | Matrix order is our own convention (UNVERIFIED vs reference) |
| 28 | 2D affine matrix, invert, pivot as fixed point | JALAN | `TransformValue::matrix`, `mat_mul`, `mat_invert` | T-core transform tests | |
| 29 | Rotation anchor / anchor point | JALAN | pivot | T-core `pivot_is_fixed_point` | |

## 5. Compositing, blending

| # | Feature | Status | Implementation | Evidence | Notes |
|---|---------|--------|----------------|----------|-------|
| 30 | Alpha compositing (source-over), opacity | JALAN | `blend::composite`, `Layer::composite_over` | T-core blend/render tests | Straight-alpha buffers |
| 31 | 29 blend mode ids parsed / written | JALAN | `blend.rs::BlendMode` | T-core `all_modes_have_stable_ids` | |
| 32 | Blend mode pixel formulas | SEBAGIAN | W3C separable + non-separable formulas; 26 modes at pixel level | T-core `separable_formulas`, `non_separable_modes`, render `z_order_and_blend_mode…`, render `mask_blend_modes_restrict_alpha_in_render` | `soft-overlay` is an approximation (UNVERIFIED); mask/clipping/exclude handled as alpha restriction only |
| 33 | Copy Background (`lift`, adjustment layers) | SEBAGIAN | `fill=0` path implemented in renderer; `fill` nonzero approximate | T-core `copy_background_masks_lift` | |
| 34 | Masks (layer masks, clipping) | SEBAGIAN | Clipping mask layer (`clippingMask="true"`): its coverage multiplies the alpha of the composite below and zeroes fully covered-out pixels; mask/clipping-mask/exclude blend modes restrict alpha | T-render `clipping_mask_layer_clips_the_composite_below`, `mask_blend_modes_restrict_alpha_in_render` | Effect-based masks (`maskblur`, `showMask`, `maskToLayer`), animated mask vertices and mask shape UI BELUM |

## 6. Shapes and fills

| # | Feature | Status | Implementation | Evidence | Notes |
|---|---------|--------|----------------|----------|-------|
| 35 | Shape template catalogue (20 from reference assets) | JALAN | `data/shape_catalog.json`, `catalog.rs` | T-core `catalog_counts_match_reference_assets`, `shapes_have_expected_templates` | |
| 36 | Shape path generation | SEBAGIAN | 18 templates in `shapes.rs` (rect, roundrect+callout tail, circle, triangle, quad, penta, poly, star, multifoil, plus, line, wideline, arrow, pie, arc, moon, teardrop, stamp) | T-core `shapes::tests::*` | `stamp` perforations not modelled; `testshape` → rect |
| 37 | Fill: solid color | JALAN | `fill_color` track | T-core render tests | |
| 38 | Fill: gradient (linear/radial/sweep, optional stops) | JALAN (our mapping) | `GradientEval` | T-core `gradient_fill_and_text_render` | Gradient coordinate space is UNVERIFIED; multi-stop attribute names guessed from community notes |
| 39 | Fill: media (image/video) | BELUM | — | — | |
| 40 | Border / shadow / glow / path-stroke decorations | SEBAGIAN | Parse/write (attribute bag) | T-core roundtrip | Not rendered |
| 41 | Shape parameters editable / animatable | JALAN (engine) | `shapeParam`, `keyframe {kind:"shape"}` | T-core edit tests | UI slider for shape params BELUM |

## 7. Effects and shaders

| # | Feature | Status | Implementation | Evidence | Notes |
|---|---------|--------|----------------|----------|-------|
| 42 | Effect catalogue (315 ids, categories, parameter definitions) | JALAN | `data/effect_catalog.json` (generated from decompiled assets) | T-core `catalog::tests::*` | Only metadata; no shader code |
| 43 | Add / remove effect, set parameter, keyframe parameter (engine) | JALAN | `effectAdd`, `effectRemove`, `effectParam`, `keyframe {kind:"effect"}` | T-core edit tests | |
| 44 | Effect execution in renderer | SEBAGIAN | **28 exact** (gaussianblur, boxblur, boxblur2, boxblur3, fastboxblur, brightcont, brightcont2, invert, exposure, mosaic, pixelate, sharpen, unsharpmask, noise3, vignette, coloradj, hueshift, threshold, fade, lumakey, chromakey, highlightshadow, wavewarp, swirl, zoomblur, channelmap, dblur, feather) + `lift` (special) + **24 approximate** (softglow, colortemperature, colortune, colorbalance, colortint, colorize, palettemap, mirror, tile, findedges, satvib, channelmaphsv, dissolve, wipe, wipe2, flicker, flicker2, blink, blink2, transform, colorhot, colorhot2, flip, noise) | T-core `every_implemented_effect_runs_with_defaults` (each id exists in the catalogue and runs with catalogue defaults), `color_and_matte_effects_do_the_expected_pixel_math`, `geometric_effects_move_pixels`, `new_effects_do_the_expected_pixel_math`, render tests | **53 of 315**. Remaining 262 are reported in `unimplemented_effects` (never silently ignored). Parameter ids/types/defaults come from the embedded catalogue; exact reference formulas for the 24 approximate effects are UNVERIFIED |
| 45 | Parameter metadata for all effects | JALAN | `catalog.rs` | T-core | Defaults/ranges/tags available to UI |
| 46 | Shader (GLSL/wgpu) pipeline | BELUM | — | — | CPU renderer only |

## 8. Export, media

| # | Feature | Status | Implementation | Evidence | Notes |
|---|---------|--------|----------------|----------|-------|
| 47 | PNG frame export | JALAN (engine) | `render_png` | T-core `png_output_has_valid_signature_and_size`, T-cli `render` → 3 real PNGs | Android "Export PNG" button BELUM DITES |
| 48 | Frame sequence generation at fps | JALAN (engine) | `render_all_frames`, `eval::frame_times` | T-core `frame_times_cover_duration`, `export_pipeline_produces_expected_frame_count` | |
| 49 | MP4 export (MediaCodec + MediaMuxer) | BELUM DITES | `engine/Mp4Exporter.kt` (H.264 via MediaCodec, `COLOR_FormatYUV420Flexible` input Image, RGBA→I420 BT.601 conversion, even-dimension padding, MediaMuxer MP4, EOS drain, partial file deleted on error), `EditorViewModel.exportMp4` (Dispatchers.IO), "Export MP4" button | Compiled into the APK in CI run 52332179005 (a84e01a); never executed on a device/emulator, so the output file (container, codec, resolution, fps, duration, playback) is NOT validated | Bitrate ≈ 0.15 bit/pixel/frame, clamped 1–40 Mbit/s; no audio track yet |
| 50 | GIF export | JALAN (engine) | `rusone-render/src/gif.rs` (pure-Rust GIF89a: 216-colour cube, LZW, disposal 2, NETSCAPE loop), `render_gif`, JNI `nativeRenderGif`, CLI `gif` | T-core 3 gif tests + `gif_export_produces_animated_gif` (10 frames at 10 fps); T-cli `rusone gif examples/demo.xml examples/demo.gif 10 270 480` → 71,626 bytes; Pillow decodes it: GIF 270x480, 20 frames, 100 ms, loop 0, frames differ (33k–56k px vs frame 0) | Android "Export GIF" button BELUM DITES (never compiled). Exact AM palette/dither behaviour UNVERIFIED |
| 51 | Video import / decode / trim / sync | BELUM | — | — | |
| 52 | Audio import / playback / export | BELUM | — | — | |

## 9. Android app (Kotlin + Compose)

All rows stay **BELUM DITES**: code exists in `app/`, and since session 3 CI compiles it
successfully into a signed APK (`app-debug.apk`, classes.dex + resources + 3 ABIs present),
but the app has never been installed or run on a device/emulator, so no behaviour is verified.
Session 4 adds the Graph tab (Bezier curve editor), clipping-mask and speed controls,
more blend-mode buttons and an "Export MP4" button; CI run 52332179005 (commit a84e01a)
compiled them into the APK, but nothing was run on a device.

| # | Feature | Status | Implementation | Evidence | Notes |
|---|---------|--------|----------------|----------|-------|
| 53 | App shell, Material3 dark theme, navigation dashboard ↔ editor | BELUM DITES | `MainActivity.kt` | T-none | |
| 54 | Project dashboard (create with name/size/duration/fps, open, delete) | BELUM DITES | `ui/DashboardScreen.kt` | T-none | |
| 55 | Editor: preview, play/pause, time readout, undo/redo, save, export PNG / GIF / MP4 | BELUM DITES | `ui/EditorScreen.kt`, `EditorViewModel.kt`, `engine/Mp4Exporter.kt` | T-none | MP4/GIF export code compiled, never executed |
| 56 | Timeline (layer bars, keyframe markers, playhead scrub) | BELUM DITES | `ui/EditorScreen.kt::Timeline` | T-none | Drag keyframe / resize layer / drag reorder BELUM |
| 57 | Layers tab (add rect/circle/star/triangle/plus/text/null, select, reorder, delete) | BELUM DITES | `ui/EditorScreen.kt::LayersTab` | T-none | |
| 58 | Inspector (position, opacity, scale, rotation sliders, keyframe buttons, timing, speed, blend modes incl. mask/clipping-mask/exclude, clipping-mask toggle) | BELUM DITES | `ui/EditorScreen.kt::InspectorTab` | T-none | |
| 59 | Effects tab (add from 315 catalogue with search, params, remove, keyframe param) | BELUM DITES | `ui/EditorScreen.kt::EffectsTab` | T-none | |
| 60 | JNI bridge Kotlin ↔ Rust | BELUM DITES | `engine/RustEngine.kt`, `crates/rusone-jni` (incl. `nativeTrackJson` for the graph editor) | JNI crate compiles on host (`cargo build --release -p rusone-jni`); no JVM call executed | |
| 61 | App icon (original, inspired by supplied logo) | BELUM DITES | `res/drawable/ic_launcher_foreground.xml`, adaptive icon | Not rendered/viewed (no Android tooling) | |
| 62 | Project storage on device (`ProjectStore`) | BELUM DITES | `engine/ProjectStore.kt` | T-none | |

## 10. UI parity

| # | Feature | Status | Evidence | Notes |
|---|---------|--------|----------|-------|
| 63 | Reference UI layout analysis | SEBAGIAN | `UI_REFERENCE.md` | Based on vendor/community docs; no screenshots or runtime access → coordinates UNVERIFIED |
| 64 | UI matching reference layout/spacing/animation | BELUM | — | Needs reference APK + device testing |

## Build / release

| # | Feature | Status | Evidence | Notes |
|---|---------|--------|----------|-------|
| 65 | CI workflow (Rust tests, cargo-ndk, Gradle, apksigner, sha256, artifact, release) | JALAN | `.github/workflows/android.yml` | Run 52308507366 (push 54eac85) success: job `Rust engine tests` ok, job `Build and sign APK` ok; run 52309414449 (tag v0.1.0) success and published Release v0.1.0; run 52332179005 (push a84e01a, session 4 engine+Kotlin changes) success: jobs 161853807436 and 161854093589 both ok | First run 52308006019 failed at cargo-ndk (`could not find Cargo.toml` at repo root) → fixed with `working-directory: engine`; see TEST_REPORT.md §7–§8 |
| 66 | APK build + signing + Release | SEBAGIAN | CI build-apk job; Release `v0.1.0` (and `v0.2.0` from session 4) | v0.1.0: `app-debug.apk` 12,982,384 B, SHA-256 `889031526621303188e113125fd1c7a6b40183be532fe451effd0e6e66e87a62`; `apksigner verify` → Verifies, v2 true, cert CN=Android Debug; 3 ABIs (arm64-v8a, armeabi-v7a, x86_64), 64-bit `.so` p_align 16384. Session 4 build (run 52332179005, commit a84e01a) also success; see TEST_REPORT.md §8 for the v0.2.0 APK evidence | Signed with the debug key because release keystore secrets (`RUSONE_KEYSTORE_BASE64`, `RUSONE_KEYSTORE_PASSWORD`, `RUSONE_KEY_ALIAS`, `RUSONE_KEY_PASSWORD`) are not configured. APK not installed/launched on any device yet |

## Counter

Total tracked rows: 66.
- **JALAN: 33** — rows 1, 2, 3, 4, 5, 6, 7, 9, 16, 17, 18, 19, 20, 21, 22, 24, 26, 27, 28, 29, 30, 31, 35, 37, 38, 41, 42, 43, 45, 47, 48, 50, 65
- **SEBAGIAN: 16** — rows 10, 11, 12, 13, 14, 15, 23, 25, 32, 33, 34, 36, 40, 44, 63, 66
- **BELUM DITES: 11** — rows 49, 53–62 (MP4 export and Android UI/app rows: compiled into APK, never run on a device)
- **BELUM: 5** — rows 39, 46, 51, 52, 64
- **BLOCKED: 1** — row 8

33 + 16 + 11 + 5 + 1 = 66. Progress: **33/66 = 50.0% JALAN** (engine-level features count
as JALAN only where a passing test or CLI run exists; Android UI rows are BELUM DITES
until the app is actually run on a device). Session 2: GIF export row 50 moved BELUM →
JALAN (engine). Session 3: row 65 moved BELUM DITES → JALAN (CI run 52308507366 success);
row 66 moved BLOCKED → SEBAGIAN (APK built, debug-signed, verified and released as v0.1.0;
release-key signing and on-device run still missing). Session 4: row 18 clipping mask
rendering and row 26 speed-map evaluation moved SEBAGIAN → JALAN (engine, tests);
row 25 graph editor and row 34 masks moved BELUM → SEBAGIAN (engine + compiled UI, UI
untested on device); row 49 MP4 export moved BELUM → BELUM DITES (MediaCodec/MediaMuxer
code compiled in CI run 52332179005, never executed); row 44 effects 35 → 53 of 315.
