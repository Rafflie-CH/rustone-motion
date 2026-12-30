# Clone Verification Matrix

Status: `JALAN` (works + tested with evidence), `SEBAGIAN`, `BELUM`, `BELUM DITES`,
`BLOCKED`. Evidence references are the automated tests in TEST_REPORT.md
(`cargo test --workspace --manifest-path engine/Cargo.toml`, 102 tests passing:
58 core + 44 render; CI runs 52695996891/52696030820) or CLI runs. Android UI rows are
`BELUM DITES` until CI builds and a device / emulator run exists. Reference column:
since session 7 the original XAPK 5.0.273.1028433 is verified (`docs/REFERENCE_SOURCES.md`
row 7): catalogues 315/315 effects, 20/20 shapes, 26 GLSL shaders, and UI layout XML
decoded with apktool 2.11.1 (`UI_REFERENCE.md`).

## Feature Verification

| No | Feature | Reference Verified | Implemented | UI Connected | Engine Working | Test Passing | Status |
|----|---------|-------------------|-------------|--------------|----------------|--------------|--------|
| 1 | Keyframe System | ✅ (XML docs + presets) | ✅ engine | partial (add/remove only) | ✅ | ✅ core 8 tests | JALAN (engine) / UI BELUM DITES |
| 2 | Graph Editor | ✅ (vendor help) | ✅ engine (`setKeyframeEasing`, `track_json`) + UI Graph tab code | code (BELUM DITES) | ✅ bezier changes interpolation (x 50 → 80.24) | ✅ core tests `easing_clipping_mask_and_speed_ops`, `track_json_lists_keyframes_with_easing`; render `easing_curve_changes_rendered_position` | SEBAGIAN (engine JALAN, UI compiled only) |
| 3 | Easing Functions | ✅ cubic bezier | ✅ | ❌ (fixed ease-in-out on new KF) | ✅ | ✅ 6 tests | SEBAGIAN |
| 4 | Timeline | ✅ (docs) | ✅ UI code | ✅ code | ✅ frame eval | ❌ UI untested | BELUM DITES |
| 5 | Layer Management | ✅ (7 layer tags) | ✅ parse/write + ops | ✅ code | ✅ ordering/parenting | ✅ | JALAN engine / UI BELUM DITES |
| 6 | Transform | ✅ (defaults/attrs) | ✅ | ✅ code | ✅ | ✅ 5 tests | JALAN engine / UI BELUM DITES |
| 7 | Masking | ✅ (clippingMask attr, mask blend ids, maskblur/mattechoke catalogue params) | ✅ clipping-mask layer + mask/clipping-mask/exclude alpha modes + `maskblur` / `mattechoke` / `showMask` / `maskToLayer` | code (BELUM DITES) | ✅ | ✅ render `clipping_mask_layer_clips_the_composite_below`, `mask_blend_modes_restrict_alpha_in_render`; effects `mask_effects_and_parameters_work` | SEBAGIAN (effect-mask formulas UNVERIFIED; animated mask vertices + mask UI BELUM) |
| 8 | Blending | ✅ (29 ids + reference blend shaders) | ✅ ids + 26 formulas; soft-overlay / soft-light / vivid-light exact from reference shaders | ✅ code | ✅ | ✅ 7 tests incl. `soft_overlay_and_vivid_light_follow_reference_shaders` | SEBAGIAN (HSL-family modes differ from reference HSV/YUV shaders, UNVERIFIED) |
| 9 | Effects | ✅ 315 in catalogue + GLSL shaders in assets | 108 of 315 render (80 exact + 27 approx + lift); session 9 added 24 blend.* shader ports | ✅ browser code | 108 implemented | ✅ tests (catalogue default run + pixel math + new-effects math + mask/glow/shadow + session-6/8 shader ports) | SEBAGIAN |
| 10 | Export MP4 | ✅ (vendor) | ✅ code `Mp4Exporter.kt` (MediaCodec H.264 + MediaMuxer) | code (Export MP4 button) | untested | ❌ never executed | BELUM DITES |
| 11 | Export PNG | ✅ | ✅ engine | ✅ code | ✅ | ✅ PNG valid, CLI 3 files | JALAN engine / UI BELUM DITES |
| 12 | Export GIF | ✅ | ✅ engine (GIF89a, 216 colours) | ✅ code (Export GIF button) | ✅ | ✅ 4 tests + Pillow decode of CLI output (20 frames, 100 ms, loop 0) | JALAN engine / UI BELUM DITES |
| 13 | Audio | ✅ (layer tag, gain) | parse/write only | ❌ | ❌ | ❌ | SEBAGIAN |
| 14 | Video import | ✅ | ❌ | ❌ | ❌ | ❌ | BELUM |
| 15 | Project save/load (XML) | ✅ (format docs) | ✅ | ✅ code | ✅ | ✅ round-trip tests | JALAN engine / UI BELUM DITES |
| 16 | Undo / Redo | ✅ (app behaviour) | ✅ XML stacks | ✅ code | ✅ | ❌ UI untested | BELUM DITES |
| 17 | Project dashboard | ✅ | ✅ code | ✅ code | n/a | ❌ | BELUM DITES |
| 18 | Shape templates | ✅ 20 templates | 20 native paths (incl. stamp perforations, testshape notch) | ✅ code | ✅ | ✅ 5 tests | JALAN engine / UI BELUM DITES |
| 19 | Text layer | ✅ | TrueType via ab_glyph (bundled Lato / Archivo Black); 2 families only | ✅ code | ✅ wrap/align/AA | ✅ `ttf_text_renders_real_glyphs` + render test | SEBAGIAN (other families fall back to Lato) |
| 20 | GPU shader pipeline | ✅ (stack) | ❌ | ❌ | ❌ | ❌ | BELUM |

## UI Verification

| Component | Position | Size | Spacing | State | Animation | Connected | Status |
|-----------|----------|------|---------|-------|-----------|-----------|--------|
| Timeline | reference measured from XML (280dp panel, 28dp rows, 70dp header, canvas 100dp/s); ours not compared | ref ✅ / ours ❌ | ref ✅ / ours ❌ | code | ❌ | code | BELUM DITES |
| Toolbar | reference navBar 42dp, action bar, select bar 42dp, play/info bar 46dp; ours not compared | ref ✅ / ours ❌ | ❌ | code | ❌ | code | BELUM DITES |
| Inspector | reference 25 fragments with dp sizes (see UI_REFERENCE.md); ours not compared | ref ✅ / ours ❌ | ❌ | code | ❌ | code | BELUM DITES |
| Preview | reference SurfaceView + pixel/grid/solo/camera modes; ours not compared | ref ✅ / ours ❌ | ❌ | code | ❌ | code | BELUM DITES |
| Effects browser | reference `effect_browser_activity` + typed setting rows + 60x80dp blend cells; ours not compared | ref ✅ / ours ❌ | ❌ | code | ❌ | code | BELUM DITES |

Reference layout values are now measured from the primary APK resources (session 7).
No screenshots, runtime states or transition timings exist for the reference app, and our
own app has never been rendered on a device → pixel parity is NOT claimed and row 64 in
FITUR.md stays BELUM. When an emulator is available, both apps must be captured and
compared.

## Behavioral Verification

| Interaction | Expected | Actual | Verified | Status |
|-------------|----------|--------|----------|--------|
| Click layer (select, inspector shows it) | select layer | code path exists | ❌ UI not run | BELUM DITES |
| Drag playhead → time + preview update | scrub | engine `summary_json_at` + render at time | engine ✅ (`keyframed_transform_and_opacity_reach_pixels`), UI ❌ | SEBAGIAN |
| Change opacity → canvas updates | pixel alpha | 0.5 opacity over black = [128,0,0] | ✅ engine test | JALAN engine |
| Change position/rotation/scale | moves object | render tests | ✅ engine | JALAN engine |
| Move keyframe → animation time changes | reorder segment | `move_keyframe` + collision error | ✅ core test | JALAN engine |
| Change easing → different curve | eased value | 0.8024 reference + render test | ✅ | JALAN engine |
| Reorder layers → composite order changes | z-order | render test | ✅ engine | JALAN engine |
| Resize layer duration → visible window | clip | `visible_at`, `local_time` | ✅ core test | JALAN engine |
| Save project → reload identical | full state | file round-trip test | ✅ core test | JALAN engine |
| Undo / Redo | restore previous XML | code only | ❌ | BELUM DITES |
| Clipping mask layer clips the composite below | alpha clip | render test: red inside mask, transparent outside | ✅ engine | JALAN engine |
| Speed map retimes the layer | remap u | render test: ramp 0→1 maps 0.5 → 0.25, x 35 not 50 | ✅ engine | JALAN engine |
| Edit easing curve (graph edit) | different interpolation | edit test: 50 → 80.24; UI Graph tab compiled only | ✅ engine / ❌ UI | SEBAGIAN |
| Export MP4 | playable H.264 file | code compiled in CI, never run | ❌ | BELUM DITES |
| Drag keyframe in timeline (UI) | move KF | engine `moveKeyframe` tested (`move_keyframe_and_set_parent_ops`); Timeline drag code compiled only | engine ✅ / UI ❌ | SEBAGIAN |
| Pinch zoom / pan canvas (UI) | view transform | PreviewArea gesture code compiled only | ❌ UI not run | BELUM DITES |
| Nested scene renders through its layer transform | nested content visible | render test `nested_embed_scene_renders_through_layer_transform`: green nested scene 20x20 at centre | ✅ engine | JALAN engine |
| Camera layer shifts the 2D view | shifted content | render test `camera_layer_shifts_scene_view`: rect 30..70 → 20..60 | ✅ engine | SEBAGIAN (2D only) |
| Media fill samples a loaded image | image pixels inside shape | render test `media_fill_samples_the_loaded_image` (red left / blue right / missing asset warns) | ✅ engine | JALAN engine (PNG) |
| Border / shadow decorations render | border on edge, shadow below | render test `decorations_render_border_and_shadow` | ✅ engine | JALAN engine |
| Move keyframe op / setParent op | move KF, cycle-safe parent | edit test `move_keyframe_and_set_parent_ops` | ✅ engine | JALAN engine |
| Effects: add, set param, output changes | pixel change | blur spreads alpha, brightness test, edit ops test; 35 ids run with catalogue defaults | ✅ engine | JALAN engine / UI BELUM DITES |
| Effects: fade in/out by element time | alpha ramp | `fade_effect_uses_element_local_time`: 0 / 0.5 / 1 at 0 / 250 / 500 ms | ✅ engine | JALAN engine |
| Export GIF | playable animation | `gif_export_produces_animated_gif`, CLI → `examples/demo.gif`, Pillow decoded 20 frames | ✅ engine | JALAN engine / UI BELUM DITES |
| Copy Background + invert grade | invert composite | render test | ✅ engine | JALAN engine |
| Parenting moves child | composed matrix | render test | ✅ engine | JALAN engine |

## Project Compatibility Verification

| Test | Expected | Actual | Verified | Status |
|------|----------|--------|----------|--------|
| Save project (engine, 5 layers + KFs + effects) | file created | `project_file_save_and_load_roundtrip` passes | ✅ | JALAN engine |
| Load project | data restored | loaded scene equals saved scene | ✅ | JALAN engine |
| Export XML | stable serialisation | two round-trips byte-identical | ✅ | JALAN engine |
| Import reference example XML (docs) | parsed correctly | `parses_minimal_scene_from_reference_docs`, `parses_effects_keyframes_and_easing` | ✅ | JALAN |
| Import real Alight Motion export | data intact | — | ❌ original XAPK now available, but no real exported project exists (no device run) | BLOCKED |
| Import our XML into Alight Motion | app opens file | — | ❌ no device/emulator run | BLOCKED |
| Parse preset XML shipped in reference APK | no errors | 13/13 presets + 6/6 community example scenes accepted by `rusone info` (after removing the strict keyframe-order rule that real files break); session 7: 13 preset XML in the primary APK are byte-identical to those parsed | ✅ | JALAN (read-only parse) |
| Reference asset catalogues match primary APK | 315 effects, 20 shapes | session 7: primary `assets/effects` 315 effect XML (+5 non-effect), `assets/shapes` 20; 0 missing on either side; `assets/shaders` 26 GLSL files (not used by repo) | ✅ | JALAN (verified) |

## Android / release verification

| Test | Expected | Actual | Verified | Status |
|------|----------|--------|----------|--------|
| Gradle assembleRelease / assembleDebug | APK built | CI run 52308507366 job 161773097467 success (Gradle `assembleDebug`, because no release keystore secret was set); artifact 12,982,384 B | ✅ | JALAN (debug fallback) |
| apksigner verify | valid signature | CI step output: `Verifies`, v2 scheme true, 1 signer CN=Android Debug; log in artifact `apksigner.log`; SHA-256 `889031526621303188e113125fd1c7a6b40183be532fe451effd0e6e66e87a62` matches recomputed hash | ✅ | JALAN (debug-signed, not release-signed) |
| GitHub Release | APK published | https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.1.0 (run 52309414449 success) with `app-debug.apk` and `apk.sha256` | ✅ | JALAN (debug-signed APK) |
| Release signing with project keystore | signed with release key | session 8: keystore secrets `RUSONE_KEYSTORE_BASE64`, `RUSONE_KEYSTORE_PASSWORD`, `RUSONE_KEY_ALIAS`, `RUSONE_KEY_PASSWORD` set on the repo; Release v0.4.0 `app-release.apk` 13,582,323 B, SHA-256 `5852be6a4a2b946c210234d9bcda55bd1e66fb4d4837f686dbbc93707dcfc45f` (= `apk.sha256`), `apksigner` Verifies, v2 true, cert CN=RustOne, OU=Dev, O=RustOne, L=ID, ST=ID, C=ID (cert SHA-256 `018d1f8824b6dcacfd6674d89f93bfdf5e7bf7288eee0613241b24da9eda948c`); all 3 `.so` 16 KB aligned | ✅ | JALAN (release-signed; APK not run on device) |
| Install + launch on device/emulator | opens to dashboard | not run (no emulator/adb here) | ❌ | BELUM DITES |
| Instrumentation tests | pass | not written | ❌ | BELUM |
| Session 4 build (masks/speed/graph/MP4 code) | APK built | run 52332179005 success (commit a84e01a), artifact `rusone-motion-apk` 10,170,886 B; Rust tests 89 in CI | ✅ | JALAN (compiles; features not run) |
| On-device MP4 export / Graph tab / MP4 playback | works on device | not run (no emulator/adb) | ❌ | BELUM DITES |
| Release v0.2.0 (tag, commit 2ed5ebc) | APK released | run 52334375403 success; https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.2.0 ; `app-debug.apk` 13,100,140 B, SHA-256 `6f5c47218224c626ecfb65ecbebd1cdaa3396e1b580117896124de205694e03c` (matches asset `apk.sha256`); `apksigner` Verifies, v2 true, cert CN=Android Debug; 3 ABIs, 64-bit p_align 16384 | ✅ | JALAN (debug-signed APK, not run on device) |
| Release v0.3.1 (tag, commit 55fa12a) | APK released | runs 52357129957 (main) and 52357134536 (tag) success; https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.3.1 ; `app-debug.apk` 15,773,924 B, SHA-256 `c5f47580b713f494876015f69af943fb241fe663cbdd3477d093374315fa6658` (matches asset `apk.sha256`); `apksigner` Verifies, v2 true, cert CN=Android Debug; 3 ABIs, all `librusone_jni.so` data offsets 16 KB aligned; CI rust log 57 core + 42 render | ✅ | JALAN (debug-signed APK, not run on device) |
| Release v0.3.0 (tag, commit 5fef36a) | APK released + new Kotlin compiles | runs 52354569333 (tag) and 52354537477 (main) success; https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.3.0 ; `app-debug.apk` 15,749,280 B, SHA-256 `e1b46d4d0e8fdf07f7e069c187ecb3ee25d1b3c34387cc6d760dd4d3dd9f33c4` (matches asset `apk.sha256`); `apksigner` Verifies, v2 true, cert CN=Android Debug (SHA-256 `b3dbd72e…`); 3 ABIs, all `librusone_jni.so` data offsets 16 KB aligned; classes.dex…classes6.dex | ✅ | JALAN (debug-signed APK, not run on device) |

## CI runs

| Run | Commit | Event | Result |
|---|---|---|---|
| [52308006019](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52308006019) | 52891a0 | push | failure: cargo-ndk ran at repo root (`could not find Cargo.toml`); rust-tests job passed |
| [52308507366](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52308507366) | 54eac85 | push | success (rust-tests + build-apk with debug-signed APK, apksigner, sha256, artifact) |
| [52309414449](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52309414449) | 54eac85 | tag v0.1.0 | success; Release v0.1.0 published |
| [52332179005](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52332179005) | a84e01a | push | success: jobs 161853807436 (`Rust engine tests`) and 161854093589 (`Build and sign APK`); artifact 10,170,886 B |
| [52334374473](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52334374473) | 2ed5ebc | push main | success (docs + version 0.2.0) |
| [52334375403](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52334375403) | 2ed5ebc | tag v0.2.0 | success; Release v0.2.0 published |
| [52354537477](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52354537477) | 5fef36a | push main | success (session 5 engine + Kotlin, 98 Rust tests in CI) |
| [52354569333](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52354569333) | 5fef36a | tag v0.3.0 | success; Release v0.3.0 published (artifact 11,599,675 B, apksigner Verifies v2 true) |
| [52357129957](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52357129957) | 55fa12a | push main | success (99 Rust tests) |
| [52357134536](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52357134536) | 55fa12a | tag v0.3.1 | success; Release v0.3.1 published (artifact 11,613,074 B, apksigner Verifies v2 true) |
| [52357972403](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52357972403) | 4b7fb16 | push main | success (docs v0.3.1 release evidence; not recorded in the table until session 7) |
| [52507796409](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52507796409) | 55000b0 | push main | success (session 7 docs: primary XAPK verification, UI decode, doc audit) |

## Session 8 (2026-12-29) — release-signed v0.4.0, UI rebuild, 84/315 effects

| Check | Expected | Actual | Verified | Status |
|---|---|---|---|---|
| Rust tests (local) | pass | `cargo test --workspace --manifest-path engine/Cargo.toml` → 58 core + 43 render = 101 passed, 0 failed (log `/tmp/logs/cargo-test-session8.log` during the session; CI rust log in run 52582188584) | ✅ | JALAN |
| Local release build | APK built | `gradle :app:assembleRelease --no-daemon` (JDK 17, SDK 36, NDK r28c, keystore from /tmp env) → BUILD SUCCESSFUL, `app/build/outputs/apk/release/app-release.apk` 13,599,155 B | ✅ | JALAN |
| CI main run | green | [52582188584](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52582188584) commit 04c2f89: `Rust engine tests` success, `Build and sign APK` success (release-signed) | ✅ | JALAN |
| Release v0.4.0 | APK published | [run 52583225941](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52583225941) success; https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.4.0 : `app-release.apk` 13,582,323 B, SHA-256 `5852be6a4a2b946c210234d9bcda55bd1e66fb4d4837f686dbbc93707dcfc45f` (= asset `apk.sha256`); `apksigner` Verifies, v2 true, 1 signer CN=RustOne, OU=Dev, O=RustOne, L=ID, ST=ID, C=ID (cert SHA-256 `018d1f8824b6dcacfd6674d89f93bfdf5e7bf7288eee0613241b24da9eda948c`); `zipalign -c -P 16` OK for all 3 `librusone_jni.so`; 3 ABIs; versionCode 5 / versionName 0.4.0 | ✅ | JALAN (release-signed; not installed on a device) |
| UI from reference resources | compiled | `EditorScreen.kt` / `DashboardScreen.kt` / `MainActivity.kt` / `strings.xml` rewritten from decoded resources; no device run → visual parity unverified | ✅ compile only | SEBAGIAN |
| Effects | 84/315 | 19 new reference-shader ports, test `session8_shader_port_effects_do_the_expected_pixel_math` | ✅ | SEBAGIAN |

## Session 10 (2026-12-30) — 132/315 effects, media/audio/group/templates, UI parity batch, v0.6.0

| Check | Expected | Actual | Verified | Status |
|---|---|---|---|---|
| Rust tests (local) | pass | `cargo test --workspace --manifest-path engine/Cargo.toml` → 60 core + 47 render = 107 passed, 0 failed | ✅ | JALAN |
| Kotlin compile | compiles | `gradle :app:compileDebugKotlin --offline` exit 0 (after fixing `R.string.object`) | ✅ compile only | BELUM DITES |
| Local release build | APK built + signed | `bash /tmp/build_release.sh` → BUILD SUCCESSFUL; `app-release.apk` 14,092,023 B, SHA-256 `7f0047b51c7109f89f180b320eb0e8c3a2e04ae8bc31245d4cb7f10dc20bb5c0`; apksigner Verifies (local keystore CN=RustOne Local Build); `zipalign -c -P 16` OK for 3 ABIs; versionCode 7 / versionName 0.6.0 | ✅ | JALAN (local build only; not installed) |
| Effects | 132/315 | 24 new ports, test `session10_pattern_and_geometry_effects_match_reference_math` | ✅ | SEBAGIAN |
| CI main run | green | [52712614964](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52712614964) (b3b91ea) success | ✅ | JALAN |
| Release v0.6.0 | APK published | [run 52712640851](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52712640851) success; Release https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.6.0 (tag push from b3b91ea; CI run 52712640851 success, main run 52712614964 success): `app-release.apk` 14,091,559 B, SHA-256 `effac1925320463cdb20744fb5ec76be06ddf8eef427922b53b616862bb2e7c4` (= asset `apk.sha256`), `apksigner` Verifies, v2 true, 1 signer CN=RustOne, OU=Dev, O=RustOne, L=ID, ST=ID, C=ID (cert SHA-256 `018d1f8824b6dcacfd6674d89f93bfdf5e7bf7288eee0613241b24da9eda948c`), `zipalign -c -P 16` OK for all 3 `librusone_jni.so` (data offsets 6127616 / 8601600 / 10731520), versionCode 7 / versionName 0.6.0, minSdk 26, targetSdk 36, label RustOne Motion; APK downloaded to /tmp/rel060 and re-verified locally | ✅ | JALAN (not installed on a device) |
| UI additions | compiled | select bar 42dp `#ff00ffa8`, blend cells 60x80dp, timeline thumbnails + vertical scroll, Add popup 5 tabs, project package export — not run on device | ✅ compile only | SEBAGIAN |
