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
| 8 | Import a project exported by the real Alight Motion app | BLOCKED | — | — | The original XAPK 5.0.273.1028433 is now available and verified (session 7, `docs/REFERENCE_SOURCES.md` row 7), but no project exported by the real app exists yet (the app cannot be run here: no device/emulator). Format compatibility is "PARTIAL / UNVERIFIED" |

## 2. Layers

| # | Feature | Status | Implementation | Evidence | Notes |
|---|---------|--------|----------------|----------|-------|
| 9 | Shape layer (live template `s=".rect"`) | JALAN | `ElementKind::Shape`; 18 templates in `rusone-render/src/shapes.rs` | T-core `xml::tests::*`; T-core `shapes::tests::*`; T-cli render | `stamp`, `callout` use rectangle/rounded-rect approximation |
| 10 | Text layer (`size`, `font`, `wrapWidth`, `align`, `<content>`) | SEBAGIAN | Parse/write JALAN; **real TrueType glyph rendering** via `ab_glyph` with bundled OFL fonts `Lato-Regular.ttf` (default) and `ArchivoBlack-Regular.ttf` (when the `font` descriptor names Archivo, e.g. `googlefonts?name=Archivo Black`), word wrap, alignment, real lowercase | T-core `font::tests::ttf_text_renders_real_glyphs` (real glyph coverage, anti-aliased edges, wrap, Archivo≠Lato, lowercase≠uppercase), render `gradient_fill_and_text_render`; T-cli render | Only the 2 bundled families exist: any other Google Fonts family falls back to Lato (no download/picker UI). Bitmap 5x7 font kept only as fallback library |
| 11 | Null object layer + parenting | SEBAGIAN | Parse/write + parent matrix composition; edit op `setParent` (validates self-parent, missing id, cycles); Inspector parent picker (compiled only) | T-core `parent_transform_moves_child`, `move_keyframe_and_set_parent_ops` | Parent chain cycle-safe; parent UI is BELUM DITES (never run on device) |
| 12 | Drawing layer (freehand strokes) | SEBAGIAN | Parse/write strokes; renders stroke quads | T-core roundtrip test | No drawing tool UI |
| 13 | Audio layer | SEBAGIAN | Parse/write (`src`, `gain`), `gain` track | T-core roundtrip test | No playback (BLOCKED on MediaCodec work) |
| 14 | Camera layer | SEBAGIAN | Parse/write all documented camera attributes; visible camera layer now drives the render view: its inverse transform is applied to every layer's matrix | T-render `camera_layer_shifts_scene_view` (camera at x=+10 shifts the rect 30..70 to 20..60), T-core roundtrip test | 2D view shift only: perspective FOV, focus DOF/blur and fog are NOT applied (reference camera semantics UNVERIFIED) |
| 15 | Nested scene (`embedScene`) | JALAN (engine) | Parse/write recursively; renderer renders the nested scene at its own size, composites it through the layer matrix (centred on the layer origin) and merges its render report; recursion limited to 6 levels | T-core `nested_embed_scene_roundtrips`; T-render `nested_embed_scene_renders_through_layer_transform` | Centred coordinate mapping is our convention (reference mapping UNVERIFIED); audio/video inside the nested scene follow their own status |
| 16 | Layer order (z-order), reorder | JALAN | `elements` order; `reorder` op | T-core `edit::tests::effects_blending_timing_reorder_and_delete`, `z_order_and_blend_mode_affect_compositing` | UI drag-and-drop not implemented; Up/Down buttons in UI (BELUM DITES) |
| 17 | Layer timing (`startTime`, `endTime`), visibility window | JALAN | `Element::visible_at`, `local_time`, `setTiming` op | T-core `visibility_respects_time_window`, edit tests | Timeline bar drag-resize not implemented |
| 18 | Layer visibility (`hidden`), clipping mask attribute | JALAN (engine) | `hidden` respected in renderer; `clippingMask="true"` makes the layer clip the composite below it (the mask layer itself is not drawn); edit op `setClippingMask` | T-core roundtrip; T-render `clipping_mask_layer_clips_the_composite_below`; edit test `easing_clipping_mask_and_speed_ops` | Stacking rule of the reference app is UNVERIFIED (community docs only name the attribute); UI toggle BELUM DITES |
| 19 | Layer naming / numbered labels | JALAN | `Scene::numbered_label` | T-core `ids_and_numbered_labels`, edit tests | |

## 3. Animation

| # | Feature | Status | Implementation | Evidence | Notes |
|---|---------|--------|----------------|----------|-------|
| 20 | Keyframe storage (`<kf t v e>`), normalised time | JALAN | `keyframe.rs` | T-core keyframe tests | t normalised 0..1 per real preset evidence |
| 21 | Keyframe add / edit / delete / move | JALAN (engine) | `Track::set_keyframe`, `remove_keyframe`, `move_keyframe`; ops `keyframe`, `keyframeRemove`, `moveKeyframe` (single track or `transformAll` for the timeline); Timeline drag-a-keyframe-marker code (compiled only) | T-core `add_edit_move_remove_keyframe`, `move_keyframe_and_set_parent_ops` (move 0.0→0.25, reject move onto existing keyframe, reject missing) | Inspector add/remove and Timeline drag UI are BELUM DITES (never run on device) |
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
| 32 | Blend mode pixel formulas | SEBAGIAN | 26 colour modes at pixel level. Soft-overlay, soft-light and vivid-light are now ported **exactly from the reference shaders** (`blend-soft-overlay.xml`, `blend-soft-light.xml`, `blend-vivid-light.xml` in the decompiled reference assets); other separable modes use the W3C formulas (cross-checked against the reference shader source: overlay, hard-light, color-burn, color-dodge, divide, subtract, linear-burn, linear-light, pin-light, diff, exclusion, lighten, darken, linear-dodge, multiply, screen) | T-core `separable_formulas`, `soft_overlay_and_vivid_light_follow_reference_shaders`, `non_separable_modes`, render `z_order_and_blend_mode…`, render `mask_blend_modes_restrict_alpha_in_render` | HSL-family modes (hue/saturation/color/luminance) use W3C HSL while the reference shaders use HSV/YUV formulas (difference UNVERIFIED); mask/clipping/exclude handled as alpha restriction only |
| 33 | Copy Background (`lift`, adjustment layers) | SEBAGIAN | `fill=0` path implemented in renderer; `fill` nonzero approximate | T-core `copy_background_masks_lift` | |
| 34 | Masks (layer masks, clipping) | SEBAGIAN | Clipping mask layer (`clippingMask="true"`): its coverage multiplies the alpha of the composite below and zeroes fully covered-out pixels; mask/clipping-mask/exclude blend modes restrict alpha; **effect-based masks**: `maskblur` (blurs the selected mask channel into alpha), `mattechoke` (choke/feather/invert matte), shared `showMask=true` (shows alpha as grey) and `maskToLayer=false` (keeps layer alpha) parameters on every effect | T-render `clipping_mask_layer_clips_the_composite_below`, `mask_blend_modes_restrict_alpha_in_render`; T-render effects `mask_effects_and_parameters_work` | `maskblur` channel mapping and `mattechoke`/`maskToLayer` formulas are UNVERIFIED approximations; animated mask vertices and mask shape UI BELUM |

## 6. Shapes and fills

| # | Feature | Status | Implementation | Evidence | Notes |
|---|---------|--------|----------------|----------|-------|
| 35 | Shape template catalogue (20 from reference assets) | JALAN | `data/shape_catalog.json`, `catalog.rs` | T-core `catalog_counts_match_reference_assets`, `shapes_have_expected_templates`; session 7: original XAPK `assets/shapes` 20/20 match, 0 missing on either side | |
| 36 | Shape path generation | JALAN (engine) | All 20 catalogue templates in `shapes.rs`: rect, roundrect (+ callout tail), circle, triangle, quad, penta, poly, star, multifoil, plus, line, wideline, arrow, pie, arc, moon, teardrop, **stamp** (rounded rect with edge perforation notches ported from the reference `stamp.xml` script), **testshape** (5-point outline with `test` notch, from `testshape.xml`) | T-core `shapes::tests::*` incl. `stamp_has_perforation_notches_and_testshape_has_notch` | `stamp` notches are modelled as even-odd circular cut-outs at the script's perforation centres (Bezier rounding of the notches not reproduced); `testshape` is deprecated in the reference |
| 37 | Fill: solid color | JALAN | `fill_color` track | T-core render tests | |
| 38 | Fill: gradient (linear/radial/sweep, optional stops) | JALAN (our mapping) | `GradientEval` | T-core `gradient_fill_and_text_render` | Gradient coordinate space is UNVERIFIED; multi-stop attribute names guessed from community notes |
| 39 | Fill: media (image/video) | JALAN (engine, still images) | `<fillImage value="uri"/>` parsed/written (`Element::fill_media`); `assets::load_png` decodes PNG to RGBA; `assets::load_assets` resolves scene media files; `render_frame_with_assets` samples the image into the shape bbox for `fillType="media"` (bilinear, clamped edges); CLI `render`/`gif` load assets relative to the XML file; missing asset warns and falls back to fill colour | T-core roundtrip; T-render `media_fill_samples_the_loaded_image` (left half red pixel, right half blue pixel, missing asset warns) | App: image picked with Android GetContent is copied to `filesDir/media/` and decoded by BitmapFactory (PNG/JPEG/GIF first frame/WebP) to RGBA8, passed through JNI `nativeRenderPngWithAssets` / `nativeRenderFrameWithAssets` / `nativeRenderGifWithAssets`; project package export zips `project.xml` + `media/` (all compiled into v0.6.0, not run on device). PNG still images only in the Rust CLI; JPEG and video fills are not decoded; `mediaFillMode` other than stretch UNVERIFIED/not implemented; Android UI does not yet load device media |
| 40 | Border / shadow / glow / path-stroke decorations | JALAN (engine) | Parse/write; renderer draws them as real pixel operations: shadow + glow composited behind the layer (mask shifted by `offset`, blurred, `hardness` powers the falloff, colour × `opacity`); border + path-stroke drawn on top using supersampled distance-to-edge coverage with `direction` inside/outside/centered and `enabled=false` respected; `size` scaled by the layer matrix | T-core roundtrip; T-render `decorations_render_border_and_shadow` (white inside border at the edge, red centre; shadow darkens the area below the rect) | Exact reference `hardness`/`size`/warp formula is UNVERIFIED (community docs list the attributes only); decorations apply to shape/text-path layers (not to embedded scenes or TTF text masks) |
| 41 | Shape parameters editable / animatable | JALAN (engine) | `shapeParam`, `keyframe {kind:"shape"}` | T-core edit tests | UI slider for shape params BELUM |

## 7. Effects and shaders

| # | Feature | Status | Implementation | Evidence | Notes |
|---|---------|--------|----------------|----------|-------|
| 42 | Effect catalogue (315 ids, categories, parameter definitions) | JALAN | `data/effect_catalog.json` (generated from decompiled assets) | T-core `catalog::tests::*`; session 7: original XAPK `assets/effects` 320 entries = 315 effect XML + 5 non-effect entries, 315/315 match the repo catalogue; 13 preset XML byte-identical to the community copy | Only metadata; no shader code. Original APK also ships 26 GLSL shader files (`assets/shaders/`, 21 `.frag` + 5 `.vert`) not used by the repo |
| 43 | Add / remove effect, set parameter, keyframe parameter (engine) | JALAN | `effectAdd`, `effectRemove`, `effectParam`, `keyframe {kind:"effect"}` | T-core edit tests | |
| 44 | Effect execution in renderer | SEBAGIAN | **56 exact** (posterize, rgb-mixer, com.alightcreative.gradientmap, cartoon, lumastamper, lumakey2, lumakey3, stretch, stretch2, lensblur, lensblur2, zoomblur2, circularripple, circularripple2, pinchbulge, pinchbulge2, kaleidoscope, squeeze, spinblur — the last 19 ported line-by-line from their reference GLSL shaders in session 8; gaussianblur, boxblur, boxblur2, boxblur3, fastboxblur, brightcont, brightcont2, invert, exposure, mosaic, pixelate, sharpen, unsharpmask, noise3, vignette, coloradj, hueshift, threshold, fade, lumakey, chromakey, highlightshadow, wavewarp, swirl, zoomblur, channelmap, dblur, feather, glow, inner-glow, solidcolor, solidmatte, rgb-gamma, rgbsep, offset, replacecolor, spotcolor — the last 7 ported line-by-line from their reference GLSL shaders in session 6) + `lift` (special) + **27 approximate** (softglow, colortemperature, colortune, colorbalance, colortint, colorize, palettemap, mirror, tile, findedges, satvib, channelmaphsv, dissolve, wipe, wipe2, flicker, flicker2, blink, blink2, transform, colorhot, colorhot2, flip, noise, maskblur, mattechoke, shadow) | T-core `every_implemented_effect_runs_with_defaults` (each id exists in the catalogue and runs with catalogue defaults), `color_and_matte_effects_do_the_expected_pixel_math`, `geometric_effects_move_pixels`, `new_effects_do_the_expected_pixel_math`, `mask_effects_and_parameters_work`, `session6_shader_port_effects_do_the_expected_pixel_math`, `session8_shader_port_effects_do_the_expected_pixel_math` (19 new ports: pixel math, geometric remaps, impulse spreading), render tests | **132 of 315** (103 exact + 28 approximate + `lift`; session 10 added 24 more ported from their reference GLSL shaders: stripes, checker, checker2, grid, grid2, tunnel, zoomblur3, spinblur2, stretchsegment, tileshift, tileshift2, checkerdissolve, checkerdissolve2, halftonelines, pixelate2, noise2, swirl2, swirl3, swirl4, wavewarp2, polar, vortexblur, pinchbulgeinside (exact) + glowscan (approximate), test `session10_pattern_and_geometry_effects_match_reference_math`; session 9 added the 24 `com.alightcreative.blend.*` effects ported line-by-line from `reference/am-docs/decompiled_apk/assets/effects/blend-*.xml`, with `effects::apply_with_comp` passing the composite below as the `comp` texture, test `session9_blend_effect_shaders_match_reference_math`). Remaining 183 are reported in `unimplemented_effects` (never silently ignored). Reference GLSL shaders exist for 139 of the remaining effects and 40 are shaderless host-side effects; exact formulas for the 27 approximate effects are UNVERIFIED |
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
| 52 | Audio import / playback / export | SEBAGIAN | Import: edit op `addAudio` (ElementKind::Audio with `src` attr, gain track, timeline row) + app `importMedia(uri, "audio")` copies the picked file into `filesDir/media/`, Add ▸ Audio ▸ Import Audio; the file is also bundled by project package export. T-core `media_audio_group_and_duplicate_ops` | **Playback and audio mixdown/export are not implemented** (no decoder, no PCM mix in MP4/GIF export); UI code compiled into v0.6.0, not run on device |

## 9. Android app (Kotlin + Compose)

All rows stay **BELUM DITES**: code exists in `app/`, and since session 3 CI compiles it
successfully into a signed APK (`app-debug.apk`, classes.dex + resources + 3 ABIs present),
but the app has never been installed or run on a device/emulator, so no behaviour is verified.
Session 4 adds the Graph tab (Bezier curve editor), clipping-mask and speed controls,
more blend-mode buttons and an "Export MP4" button; CI run 52332179005 (commit a84e01a)
compiled them into the APK, but nothing was run on a device. Session 5 adds pinch/pan
preview, timeline drag for keyframes and layer edges, parent picker, shape-parameter
sliders (from the new `shapeParams` summary JSON), `setParent`/`moveKeyframe` view-model
calls and real TTF fonts in engine text; these are compiled by CI only and are still
**BELUM DITES**. Session 8 rewrites the dashboard, editor, timeline, panels, add popup,
blend grid and export dialog from the decoded reference resources (colours, dimens,
strings) and adds hide/title/text/fill/sequence-export actions; the app is built
locally as a release-signed APK (`gradle :app:assembleRelease`) and by CI, but is still
never installed or run on a device, so all rows 53–62 and 49 stay **BELUM DITES**.

| # | Feature | Status | Implementation | Evidence | Notes |
|---|---------|--------|----------------|----------|-------|
| 53 | App shell, Material3 dark theme, navigation dashboard ↔ editor | BELUM DITES | `MainActivity.kt` | T-none | |
| 54 | Project dashboard (create with name/size/duration/fps, open, delete) | BELUM DITES | `ui/DashboardScreen.kt` | T-none | |
| 55 | Editor: preview, play/pause, time readout, undo/redo, save, export PNG / GIF / MP4 | BELUM DITES | `ui/EditorScreen.kt`, `EditorViewModel.kt`, `engine/Mp4Exporter.kt` | T-none | MP4/GIF export code compiled, never executed |
| 56 | Timeline (layer bars, keyframe markers, playhead scrub) | BELUM DITES | `ui/EditorScreen.kt::Timeline` (scrub, drag keyframe marker → `moveKeyframe`, drag selected bar edge → `setTiming`), `EditorViewModel.moveLayerKeyframe`/`setLayerTiming` | T-none | Drag-reorder of layer rows still BELUM (Up/Down buttons only); UI never run |
| 57 | Layers tab (add rect/circle/star/triangle/plus/text/null, select, reorder, delete) | BELUM DITES | `ui/EditorScreen.kt::ElementsTab`: tap select, long-press multi-select with check marks, select bar 42dp Y1 `#ff00ffa8` (Group / Duplicate / Delete / Cancel, backed by Rust ops `group`, `duplicate`, `delete`), Add popup tabs Shape / Media / Audio / Object / Templates (`applyTemplate` title, lower_third, color_pop) | T-core `media_audio_group_and_duplicate_ops`, `apply_template_ops_build_animated_elements`; UI compiled into v0.6.0, never run on device | |
| 58 | Inspector (position, opacity, scale, rotation sliders, keyframe buttons, timing, speed, blend modes incl. mask/clipping-mask/exclude, clipping-mask toggle) | BELUM DITES | `ui/EditorScreen.kt::InspectorTab` + parent picker (`setParent`) + shape-parameter sliders (`shapeParam`) | T-none | Preview pinch/pan zoom in `PreviewArea` (compiled only) |
| 59 | Effects tab (add from 315 catalogue with search, params, remove, keyframe param) | BELUM DITES | `ui/EditorScreen.kt::EffectsTab` | T-none | |
| 60 | JNI bridge Kotlin ↔ Rust | BELUM DITES | `engine/RustEngine.kt`, `crates/rusone-jni` (incl. `nativeTrackJson`, session 10: `nativeRenderPngWithAssets`, `nativeRenderFrameWithAssets`, `nativeRenderGifWithAssets`, `nativeRenderLayerPng`) | Session 10 release `.so` built for 3 ABIs and packaged; JNI crate unit tests pass on host; no JVM/device call executed | |
| 61 | App icon (original, inspired by supplied logo) | BELUM DITES | `res/drawable/ic_launcher_foreground.xml`, adaptive icon | Not rendered/viewed (no Android tooling) | |
| 62 | Project storage on device (`ProjectStore`) | BELUM DITES | `engine/ProjectStore.kt` | T-none | |

## 10. UI parity

| # | Feature | Status | Evidence | Notes |
|---|---------|--------|----------|-------|
| 63 | Reference UI layout analysis | SEBAGIAN | `UI_REFERENCE.md` | Session 7 (2026-12-29): original XAPK 5.0.273.1028433 decoded with apktool 2.11.1 on Temurin JDK 17 → 467 layout files (443 in `res/layout`), 3,326 strings, 1,224 dimens; main screens, ids, dp sizes, colours, 25 editor fragments and export strings recorded in `UI_REFERENCE.md`. Remaining gap: no screenshots/runtime states/transition timings; Compose home content not visible in XML |
| 64 | UI matching reference layout/spacing/animation | SEBAGIAN | Session 8 rewrote `DashboardScreen.kt`, `EditorScreen.kt`, `MainActivity.kt` (theme) and `strings.xml` from the decoded reference resources: colours A10 `#191B27`, A9 `#202332`, A11 `#141620`, A3 `#242636`, Y1 `#00FFA8`, E1 `#29E59C`; editor navBar 42dp + 40dp back, action bar 42dp (Undo/Redo/Play/Add/Close), play bar 46dp with 2dp meter, timeline 280dp with 70dp header, 42dp ruler (frame 5dp / half-second 12dp / second 18dp ticks), 28dp rows at 100dp/s, 1.5dp playhead, 30dp trim grips, panel 200dp with 10 tabs, add button 73dp, add popup 251dp with 48dp shape cells; dashboard rows 80dp with 64dp engine-rendered thumbs (5dp radius), 16sp/13sp text; blend cells 60x80dp for all 29 modes; export dialog with reference strings (Video, GIF, PNG/JPEG Sequence, XML Embedded, Current Frame PNG). Session 10 added: select bar 42dp Y1 `#ff00ffa8` (multi-select), blend cells 60x80dp with icon, timeline thumbnail strip per bar (engine-rendered `nativeRenderLayerPng` at mid time) + vertical scroll shared with the header column, Add popup tabs Shape / Media / Audio / Object / Templates, Project Package export. Compiled into the release-signed v0.6.0 APK (local `gradle :app:assembleRelease` exit 0) | Not visually verified (no device/emulator in this VM, no `/dev/kvm`); no screenshots, transition timings or runtime states; several reference fragments (border/shadow, camera, drawings, 3D/perspective) are not built yet; pixel parity NOT claimed |

## Build / release

| # | Feature | Status | Evidence | Notes |
|---|---------|--------|----------|-------|
| 65 | CI workflow (Rust tests, cargo-ndk, Gradle, apksigner, sha256, artifact, release) | JALAN | `.github/workflows/android.yml` | Run 52308507366 (push 54eac85) success: job `Rust engine tests` ok, job `Build and sign APK` ok; run 52309414449 (tag v0.1.0) success and published Release v0.1.0; run 52332179005 (push a84e01a, session 4 engine+Kotlin changes) success: jobs 161853807436 and 161854093589 both ok | First run 52308006019 failed at cargo-ndk (`could not find Cargo.toml` at repo root) → fixed with `working-directory: engine`; see TEST_REPORT.md §7–§8 |
| 66 | APK build + signing + Release | JALAN | CI build-apk job; Release `v0.6.0` (session 10, release-signed), `v0.5.0`, `v0.4.0` (session 8, release-signed), `v0.3.1` (session 6), `v0.3.0`, `v0.2.0`, `v0.1.0` | Session 10: Release https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.6.0 (tag push from b3b91ea; CI run 52712640851 success, main run 52712614964 success): `app-release.apk` 14,091,559 B, SHA-256 `effac1925320463cdb20744fb5ec76be06ddf8eef427922b53b616862bb2e7c4` (= asset `apk.sha256`), `apksigner` Verifies, v2 true, 1 signer CN=RustOne, OU=Dev, O=RustOne, L=ID, ST=ID, C=ID (cert SHA-256 `018d1f8824b6dcacfd6674d89f93bfdf5e7bf7288eee0613241b24da9eda948c`), `zipalign -c -P 16` OK for all 3 `librusone_jni.so` (data offsets 6127616 / 8601600 / 10731520), versionCode 7 / versionName 0.6.0, minSdk 26, targetSdk 36, label RustOne Motion; APK downloaded to /tmp/rel060 and re-verified locally. v0.3.1 (commit 55fa12a, runs 52357129957/52357134536 success): https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.3.1 — `app-debug.apk` 15,773,924 B, SHA-256 `c5f47580b713f494876015f69af943fb241fe663cbdd3477d093374315fa6658` (matches `apk.sha256`), `apksigner` Verifies, v2 true, cert CN=Android Debug; 3 ABIs (arm64-v8a, armeabi-v7a, x86_64), all `.so` data offsets 16 KB aligned. v0.3.0 / v0.2.0 / v0.1.0 evidence in TEST_REPORT.md §8–§10 | Session 8: release keystore secrets (`RUSONE_KEYSTORE_BASE64`, `RUSONE_KEYSTORE_PASSWORD`, `RUSONE_KEY_ALIAS`, `RUSONE_KEY_PASSWORD`) are set on the repo. Local `gradle :app:assembleRelease` (JDK 17, SDK 36, NDK r28c) exit 0 → 13,599,155 B, SHA-256 `c7b931cc…` (local build). CI run 52582188584 (main, 04c2f89) success; tag run 52583225941 success → Release https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.4.0 : `app-release.apk` 13,582,323 B, SHA-256 `5852be6a4a2b946c210234d9bcda55bd1e66fb4d4837f686dbbc93707dcfc45f` (= `apk.sha256`), `apksigner` Verifies, v2 true, cert CN=RustOne, OU=Dev, O=RustOne, L=ID, ST=ID, C=ID (cert SHA-256 `018d1f88…`), 3 ABIs (arm64-v8a, armeabi-v7a, x86_64) all `.so` 16 KB aligned (`zipalign -c -P 16` OK). APK not installed/launched on any device yet |

## Counter

Total tracked rows: 66.
- **JALAN: 38** — rows 1, 2, 3, 4, 5, 6, 7, 9, 15, 16, 17, 18, 19, 20, 21, 22, 24, 26, 27, 28, 29, 30, 31, 35, 36, 37, 38, 39, 40, 41, 42, 43, 45, 47, 48, 50, 65, 66
- **SEBAGIAN: 14** — rows 10, 11, 12, 13, 14, 23, 25, 32, 33, 34, 44, 52, 63, 64
- **BELUM DITES: 11** — rows 49, 53–62 (MP4 export and Android UI/app rows: compiled into APK, never run on a device)
- **BELUM: 2** — rows 46, 51
- **BLOCKED: 1** — row 8

38 + 14 + 11 + 2 + 1 = 66. Progress: **38/66 = 57.6% JALAN** (engine-level features count
as JALAN only where a passing test or CLI run exists; Android UI rows are BELUM DITES
until the app is actually run on a device). Session 2: GIF export row 50 moved BELUM →
JALAN (engine). Session 3: row 65 moved BELUM DITES → JALAN (CI run 52308507366 success);
row 66 moved BLOCKED → SEBAGIAN (APK built, debug-signed, verified and released as v0.1.0;
release-key signing and on-device run still missing). Session 4: row 18 clipping mask
rendering and row 26 speed-map evaluation moved SEBAGIAN → JALAN (engine, tests);
row 25 graph editor and row 34 masks moved BELUM → SEBAGIAN (engine + compiled UI, UI
untested on device); row 49 MP4 export moved BELUM → BELUM DITES (MediaCodec/MediaMuxer
code compiled in CI run 52332179005, never executed); row 44 effects 35 → 53 of 315.
Session 5: row 15 nested scene, row 36 shape templates (stamp/testshape), row 39 media
fill (PNG) and row 40 border/shadow/glow/path-stroke moved to JALAN (engine) with render
tests; row 14 camera now renders a 2D view matrix; row 10 text uses real TTF glyphs;
row 21 adds `moveKeyframe`; row 32 soft-overlay/soft-light/vivid-light ported exactly
from reference shaders; row 34 adds `maskblur`/`mattechoke`/`showMask`/`maskToLayer`;
row 44 effects 53 → 58 of 315. Android UI rows 53–62 stay BELUM DITES (CI compile only).
Session 6: row 44 effects 58 → 65 of 315 — `solidcolor`, `solidmatte`, `rgb-gamma`,
`rgbsep`, `offset`, `replacecolor`, `spotcolor` ported from their reference shaders
(`solidmatte` `screenSpace` not modelled; `offset` wrap uses clamped bilinear at the
seam), test `session6_shader_port_effects_do_the_expected_pixel_math`; 99 Rust tests.
Session 7 (2026-12-29, docs + primary verification only): original XAPK 5.0.273.1028433
verified, 315/315 effects and 20/20 shapes confirmed against the primary APK, UI layout
XML decoded for row 63 evidence; no status changed. Counter remains JALAN 37, SEBAGIAN
13, BELUM DITES 11, BELUM 4, BLOCKED 1 → **37/66 = 56.1% JALAN**.
Session 8 (2026-12-29): row 44 effects 65 → 84 of 315 (19 shader ports); row 64 UI
parity BELUM → SEBAGIAN (editor/dashboard rewritten from primary resources, compiled
and release-signed, not visually verified); row 66 APK build + signing + Release
SEBAGIAN → JALAN (release-signed v0.4.0 APK verified with apksigner cert CN=RustOne,
16 KB aligned, GitHub Release published; on-device run is tracked in rows 49/53–62).
Counter: JALAN 38, SEBAGIAN 13, BELUM DITES 11, BELUM 3, BLOCKED 1 → **38/66 = 57.6% JALAN**.

Session 9 (2026-12-30): row 44 effects 84 → 108 of 315 — the 24
`com.alightcreative.blend.*` effects (colorburn, colordodge, colormultiply, color,
darken, darkercolor, diff, divide, exclusion, hardlight, hue, lighten, lightercolor,
linearburn, lineardodge, linearlight, luminance, overlay, pinlight, saturation,
softlight, softoverlay, subtract, vividlight) ported line-by-line from
`blend-*.xml`; the renderer now passes the composite below to effects
(`effects::apply_with_comp`, used from `render_frame`), test
`session9_blend_effect_shaders_match_reference_math` (44 render tests, 102 total).
Counting rule: implemented dispatch matches 110 catalogue ids by short name; 108 is
the session-8 convention (80 exact + 27 approximate + `lift`; the alias ids
`com.alightcreative.effects.diff` and `com.alightcreative.mattechoke` share formulas
with their `blend.diff` / `effects.mattechoke` twins). App icon replaced with the
user-supplied RustOne logo (`rustone_logo.jpg` 2560x2560, SHA-256
`5af5e9ca75be79250abddc75ec270edfc2df7745c88fe49c7277b7be3ca0345c`) converted to PNG
mipmaps mdpi–xxxhdpi (ic_launcher / ic_launcher_round); adaptive-icon XML removed.
Version 0.5.0 (versionCode 6). UI rows 53–62, 49 stay BELUM DITES; rows 46, 51, 52,
8 unchanged; 207 effects still remain. Counter unchanged: JALAN 38, SEBAGIAN 13,
BELUM DITES 11, BELUM 3, BLOCKED 1 → **38/66 = 57.6% JALAN**.

Session 10 (2026-12-30): row 44 effects 108 → **132 of 315** — 24 more ported from
the reference shaders in `assets/effects/*.xml` (stripes, checker, checker2, grid,
grid2, tunnel, zoomblur3, spinblur2, stretchsegment, tileshift, tileshift2,
checkerdissolve, checkerdissolve2, halftonelines, pixelate2, noise2, swirl2, swirl3,
swirl4, wavewarp2, polar, vortexblur, pinchbulgeinside exact; glowscan approximate),
test `session10_pattern_and_geometry_effects_match_reference_math`. 103 exact +
28 approximate + `lift` = 132. Row 52 Audio moved BELUM → SEBAGIAN: audio import as a
layer exists (`addAudio` op; app copies the picked file into `filesDir/media/`), but
playback and audio mixdown/export are NOT implemented. New Rust ops `addImage`,
`setFillMedia`, `group`, `duplicate`, `applyTemplate`; render `render_png_with_assets`,
`render_gif_with_assets`, `render_layer_png`; JNI `nativeRenderPngWithAssets`,
`nativeRenderFrameWithAssets`, `nativeRenderGifWithAssets`, `nativeRenderLayerPng`;
106 → 107 Rust tests (60 core + 47 render). App: select bar 42dp `#ff00ffa8`,
blend cells 60x80dp, timeline thumbnails + vertical scroll, Add popup 5 tabs with
GetContent image/audio pickers, project package zip export; Kotlin compiles, local
release APK 14,092,023 B SHA-256 `7f0047b51c7109f89f180b320eb0e8c3a2e04ae8bc31245d4cb7f10dc20bb5c0`
v0.6.0 (versionCode 7). Counter: JALAN 38, SEBAGIAN 14, BELUM DITES 11, BELUM 2,
BLOCKED 1 → **38/66 = 57.6% JALAN** (target 66/66 and 315/315 NOT reached). CI main run 52712614964 and tag run 52712640851 (b3b91ea) both success; Release v0.6.0 published (APK 14,091,559 B, SHA-256 `effac192…7c4`), downloaded and re-verified locally.
