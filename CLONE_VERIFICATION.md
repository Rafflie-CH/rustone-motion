# Clone Verification Matrix

Status: `JALAN` (works + tested with evidence), `SEBAGIAN`, `BELUM`, `BELUM DITES`,
`BLOCKED`. Evidence references are the automated tests in TEST_REPORT.md
(`cargo test --workspace --manifest-path engine/Cargo.toml`, 89 tests passing on
2026-12-28) or CLI runs. Android UI rows are `BELUM DITES` until CI builds and a device /
emulator run exists.

## Feature Verification

| No | Feature | Reference Verified | Implemented | UI Connected | Engine Working | Test Passing | Status |
|----|---------|-------------------|-------------|--------------|----------------|--------------|--------|
| 1 | Keyframe System | ✅ (XML docs + presets) | ✅ engine | partial (add/remove only) | ✅ | ✅ core 8 tests | JALAN (engine) / UI BELUM DITES |
| 2 | Graph Editor | ✅ (vendor help) | ✅ engine (`setKeyframeEasing`, `track_json`) + UI Graph tab code | code (BELUM DITES) | ✅ bezier changes interpolation (x 50 → 80.24) | ✅ core tests `easing_clipping_mask_and_speed_ops`, `track_json_lists_keyframes_with_easing`; render `easing_curve_changes_rendered_position` | SEBAGIAN (engine JALAN, UI compiled only) |
| 3 | Easing Functions | ✅ cubic bezier | ✅ | ❌ (fixed ease-in-out on new KF) | ✅ | ✅ 6 tests | SEBAGIAN |
| 4 | Timeline | ✅ (docs) | ✅ UI code | ✅ code | ✅ frame eval | ❌ UI untested | BELUM DITES |
| 5 | Layer Management | ✅ (7 layer tags) | ✅ parse/write + ops | ✅ code | ✅ ordering/parenting | ✅ | JALAN engine / UI BELUM DITES |
| 6 | Transform | ✅ (defaults/attrs) | ✅ | ✅ code | ✅ | ✅ 5 tests | JALAN engine / UI BELUM DITES |
| 7 | Masking | ✅ (clippingMask attr, mask blend ids) | ✅ clipping-mask layer + mask/clipping-mask/exclude alpha modes | code (BELUM DITES) | ✅ | ✅ render `clipping_mask_layer_clips_the_composite_below`, `mask_blend_modes_restrict_alpha_in_render` | SEBAGIAN (clipping layer masks JALAN engine; effect masks `maskblur`/`showMask`/`maskToLayer` and mask UI BELUM) |
| 8 | Blending | ✅ (29 ids) | ✅ ids + 26 formulas | ✅ code | ✅ | ✅ 6 tests | SEBAGIAN (soft-overlay approx.) |
| 9 | Effects | ✅ 315 in catalogue | 53 of 315 render (28 exact + 24 approx + lift) | ✅ browser code | 53 implemented | ✅ tests (catalogue default run + pixel math + new-effects math) | SEBAGIAN |
| 10 | Export MP4 | ✅ (vendor) | ✅ code `Mp4Exporter.kt` (MediaCodec H.264 + MediaMuxer) | code (Export MP4 button) | untested | ❌ never executed | BELUM DITES |
| 11 | Export PNG | ✅ | ✅ engine | ✅ code | ✅ | ✅ PNG valid, CLI 3 files | JALAN engine / UI BELUM DITES |
| 12 | Export GIF | ✅ | ✅ engine (GIF89a, 216 colours) | ✅ code (Export GIF button) | ✅ | ✅ 4 tests + Pillow decode of CLI output (20 frames, 100 ms, loop 0) | JALAN engine / UI BELUM DITES |
| 13 | Audio | ✅ (layer tag, gain) | parse/write only | ❌ | ❌ | ❌ | SEBAGIAN |
| 14 | Video import | ✅ | ❌ | ❌ | ❌ | ❌ | BELUM |
| 15 | Project save/load (XML) | ✅ (format docs) | ✅ | ✅ code | ✅ | ✅ round-trip tests | JALAN engine / UI BELUM DITES |
| 16 | Undo / Redo | ✅ (app behaviour) | ✅ XML stacks | ✅ code | ✅ | ❌ UI untested | BELUM DITES |
| 17 | Project dashboard | ✅ | ✅ code | ✅ code | n/a | ❌ | BELUM DITES |
| 18 | Shape templates | ✅ 20 templates | 18 native paths | ✅ code | ✅ | ✅ 4 tests | JALAN engine / UI BELUM DITES |
| 19 | Text layer | ✅ | bitmap font | ✅ code | partial | ✅ render test | SEBAGIAN |
| 20 | GPU shader pipeline | ✅ (stack) | ❌ | ❌ | ❌ | ❌ | BELUM |

## UI Verification

| Component | Position | Size | Spacing | State | Animation | Connected | Status |
|-----------|----------|------|---------|-------|-----------|-----------|--------|
| Timeline | ❌ unverified | ❌ | ❌ | code | ❌ | code | BELUM DITES |
| Toolbar | ❌ | ❌ | ❌ | code | ❌ | code | BELUM DITES |
| Inspector | ❌ | ❌ | ❌ | code | ❌ | code | BELUM DITES |
| Preview | ❌ | ❌ | ❌ | code | ❌ | code | BELUM DITES |
| Effects browser | ❌ | ❌ | ❌ | code | ❌ | code | BELUM DITES |

No reference pixel measurements exist (no screenshots/runtime access to the reference
app). When the APK is available, this section must be filled from real captures.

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
| Drag keyframe in timeline (UI) | move KF | not implemented | ❌ | BELUM |
| Pinch zoom / pan canvas (UI) | view transform | not implemented | ❌ | BELUM |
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
| Import real Alight Motion export | data intact | — | ❌ no APK | BLOCKED |
| Import our XML into Alight Motion | app opens file | — | ❌ no APK | BLOCKED |
| Parse preset XML shipped in reference APK | no errors | 13/13 presets + 6/6 community example scenes accepted by `rusone info` (after removing the strict keyframe-order rule that real files break) | ✅ | JALAN (read-only parse) |

## Android / release verification

| Test | Expected | Actual | Verified | Status |
|------|----------|--------|----------|--------|
| Gradle assembleRelease / assembleDebug | APK built | CI run 52308507366 job 161773097467 success (Gradle `assembleDebug`, because no release keystore secret was set); artifact 12,982,384 B | ✅ | JALAN (debug fallback) |
| apksigner verify | valid signature | CI step output: `Verifies`, v2 scheme true, 1 signer CN=Android Debug; log in artifact `apksigner.log`; SHA-256 `889031526621303188e113125fd1c7a6b40183be532fe451effd0e6e66e87a62` matches recomputed hash | ✅ | JALAN (debug-signed, not release-signed) |
| GitHub Release | APK published | https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.1.0 (run 52309414449 success) with `app-debug.apk` and `apk.sha256` | ✅ | JALAN (debug-signed APK) |
| Release signing with project keystore | signed with release key | secrets `RUSONE_KEYSTORE_BASE64`, `RUSONE_KEYSTORE_PASSWORD`, `RUSONE_KEY_ALIAS`, `RUSONE_KEY_PASSWORD` not set → debug fallback used | ❌ | BLOCKED (secrets missing) |
| Install + launch on device/emulator | opens to dashboard | not run (no emulator/adb here) | ❌ | BELUM DITES |
| Instrumentation tests | pass | not written | ❌ | BELUM |
| Session 4 build (masks/speed/graph/MP4 code) | APK built | run 52332179005 success (commit a84e01a), artifact `rusone-motion-apk` 10,170,886 B; Rust tests 89 in CI | ✅ | JALAN (compiles; features not run) |
| On-device MP4 export / Graph tab / MP4 playback | works on device | not run (no emulator/adb) | ❌ | BELUM DITES |
| Release v0.2.0 (tag, commit 2ed5ebc) | APK released | run 52334375403 success; https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.2.0 ; `app-debug.apk` 13,100,140 B, SHA-256 `6f5c47218224c626ecfb65ecbebd1cdaa3396e1b580117896124de205694e03c` (matches asset `apk.sha256`); `apksigner` Verifies, v2 true, cert CN=Android Debug; 3 ABIs, 64-bit p_align 16384 | ✅ | JALAN (debug-signed APK, not run on device) |

## CI runs

| Run | Commit | Event | Result |
|---|---|---|---|
| [52308006019](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52308006019) | 52891a0 | push | failure: cargo-ndk ran at repo root (`could not find Cargo.toml`); rust-tests job passed |
| [52308507366](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52308507366) | 54eac85 | push | success (rust-tests + build-apk with debug-signed APK, apksigner, sha256, artifact) |
| [52309414449](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52309414449) | 54eac85 | tag v0.1.0 | success; Release v0.1.0 published |
| [52332179005](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52332179005) | a84e01a | push | success: jobs 161853807436 (`Rust engine tests`) and 161854093589 (`Build and sign APK`); artifact 10,170,886 B |
| [52334374473](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52334374473) | 2ed5ebc | push main | success (docs + version 0.2.0) |
| [52334375403](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52334375403) | 2ed5ebc | tag v0.2.0 | success; Release v0.2.0 published |
