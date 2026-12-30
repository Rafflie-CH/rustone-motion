# Test report — 2026-12-28 (session 1)

Environment: Ubuntu container, 2 vCPU, 4 GB RAM. Rust `rustc 1.101.0 (4fe83d837 2026-12-22)`,
`cargo 1.101.0 (6b5fa479c 2026-12-16)` installed via rustup at `~/.cargo/bin`. No JDK,
no Android SDK/NDK, no emulator (see PROGRESS.md Langkah 0).

## 1. Rust unit tests

Command:

```bash
cd engine && cargo test --workspace
```

Result (last run):

```
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out   (rusone-jni)
test result: ok. 53 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out  (rusone-core)
test result: ok. 0 passed; 0 failed ...                                       (rusone-core bin/doc)
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out  (rusone-render)
```

Total (session 1): **74 passed, 0 failed**. Session 2 adds 9 render tests → **83 passed, 0 failed** (see section 6).

Core test coverage (names):
- `color`: `parses_aarrggbb`, `parses_lowercase_and_short_form`
- `easing`: `cubic_bezier_reference_value` ((0.25,0.1,0.25,1.0) @ 0.5 = 0.8024),
  `cubic_bezier_endpoints_and_identity`, `cubic_bezier_monotone_and_symmetric`,
  `overshoot_bezier_is_allowed`, `parse_and_roundtrip`, `reversed_and_step_easings`
- `value`: `parses_each_type`, `roundtrips_through_xml_form`
- `keyframe`: `static_track_returns_value`, `linear_interpolation_and_clamping`,
  `easing_changes_the_interpolated_value`, `vec2_interpolates_per_component`,
  `add_edit_move_remove_keyframe`, `validate_accepts_unsorted_like_real_presets_and_evaluates_in_time_order`
- `transform`: `identity_matrix`, `translation_scale_rotation`, `pivot_is_fixed_point`,
  `invert_roundtrip`, `keyframed_opacity_evaluates_over_normalised_time`
- `blend`: `all_modes_have_stable_ids`, `separable_formulas`, `non_separable_modes`,
  `normal_compositing_is_plain_alpha_over`, `multiply_over_white_keeps_source`,
  `clipping_mask_restricts_to_backdrop_alpha`
- `model`: `new_project_uses_reference_defaults`, `ids_and_numbered_labels`,
  `validation_catches_bad_data`, `ffver_upgrades_for_speed_maps_and_presets`
- `catalog`: `catalog_counts_match_reference_assets` (315 effects, 20 shapes),
  `known_effects_and_params_are_present`, `effect_ids_are_unique`, `shapes_have_expected_templates`
- `eval`: `frame_times_cover_duration`, `visibility_respects_time_window`, `summary_json_lists_elements`
- `xml`: `parses_minimal_scene_from_reference_docs`, `parses_effects_keyframes_and_easing`,
  `write_then_parse_roundtrip`, `full_feature_roundtrip_is_stable`,
  `unknown_attributes_and_children_survive_roundtrip`, `errors_are_explicit`,
  `unknown_easing_falls_back_with_warning_and_unknown_blend_is_kept`,
  `nested_embed_scene_roundtrips`
- `edit`: `add_layers_and_assign_ids_and_labels`, `transform_edits_and_validation`,
  `keyframes_on_transform_effect_and_shape`, `effects_blending_timing_reorder_and_delete`,
  `ops_xml_roundtrip_through_project_format`
- `lib`: `project_file_save_and_load_roundtrip` (5 layer kinds, keyframes on each,
  effects on 2 layers, saved to disk, reloaded, compared equal), `normalize_is_idempotent`

Render test coverage (names):
- `effects`: `blur_spreads_alpha`, `brightness_and_contrast_change_pixels`,
  `mosaic_averages_blocks`, `unknown_effect_is_reported_not_ignored`
- `shapes`: `rect_and_circle_have_expected_bounds`, `star_alternates_radii`,
  `poly_respects_side_count_and_plus_is_cross_shaped`, `moon_is_crescent`
- `font`: `glyphs_exist_for_basic_text`, `text_layout_produces_pixels_and_wraps`
- `lib`: `renders_shape_at_transformed_position`, `keyframed_transform_and_opacity_reach_pixels`,
  `easing_curve_changes_rendered_position`, `z_order_and_blend_mode_affect_compositing`,
  `blur_effect_modifies_rendered_pixels`, `unimplemented_effect_is_reported`,
  `copy_background_masks_lift`, `parent_transform_moves_child`,
  `gradient_fill_and_text_render`, `png_output_has_valid_signature_and_size`,
  `export_pipeline_produces_expected_frame_count`

## 2. Native library build (host)

```bash
cd engine && cargo build --workspace --release
```

Result: `Finished release profile` — produced `target/release/librusone_jni.so` (1,465,904
bytes) and `target/release/rusone` (1,345,552 bytes). This is an x86_64 Linux build; the
Android `.so` files are built by CI with cargo-ndk (not run yet).

## 3. CLI end-to-end run

```bash
R=engine/target/release/rusone
$R info examples/demo.xml
$R roundtrip examples/demo.xml examples/demo-roundtrip.xml
$R render examples/demo.xml 0    examples/render_0000.png 270 480
$R render examples/demo.xml 1000 examples/render_1000.png 270 480
$R render examples/demo.xml 2000 examples/render_2000.png 270 480
```

Observed output:

```
{"title":"Demo 5 Layers", ...,"elements":[5 elements: 3 shape, 1 text, 1 nullobj; 2 animated; 2 with effects]}
roundtrip ok: 3970 bytes, 5 elements
wrote examples/render_0000.png (19396 bytes, 270x480) rendered_elements=3 unimplemented=[] approximate=[] warnings=[]
wrote examples/render_1000.png (37332 bytes, 270x480) rendered_elements=4 unimplemented=[] approximate=[] warnings=["element 4: custom font 'googlefonts?name=Roboto&weight=400' not supported; using built-in bitmap font"]
wrote examples/render_2000.png (26071 bytes, 270x480) rendered_elements=4 unimplemented=[] approximate=[] warnings=[...]
```

PNG headers checked with Python: valid `\x89PNG\r\n\x1a\n` signature, IHDR 270x480 for
all three. `examples/render_1000.png` was opened and inspected: it shows the blue-grey
background, the blurred orange rotated rectangle, the radial-gradient red circle (child
of the null object), the cyan star and the bitmap text "RUSTONE MOTION".

`examples/demo.xml` contains 5 layers (rect with keyframed rotation + keyframed blur,
star with keyframed eased location + opacity + brightness/contrast, circle with radial
gradient parented to a null, text with fade-in, null object) — the validation scenario
from the brief at engine level.

## 4. NOT run (explicitly)

- Gradle build / Kotlin compile: no JDK, no Android SDK in this VM. Status: BELUM DITES.
- Android unit tests: none written.
- Instrumentation tests on Android 8 / latest emulator: not written, not run.
- APK signing / `apksigner verify` / SHA-256 of an APK: not run (no APK).
- GitHub Actions workflow: not run (repo not pushed).
- ~~Parsing the 13 real preset XML files~~ — RUN: see section 5.
- MP4 / GIF export validation: not implemented.
- Import of a real Alight Motion export: BLOCKED (no APK).

## 5. Reference corpus parse (real XML from the reference APK decompile)

```bash
R=engine/target/release/rusone
for f in reference/am-docs/decompiled_apk/assets/effects/presets/*.xml; do $R info "$f" >/dev/null; done
for f in reference/am-xml-schema/examples/scenes/*.xml; do $R info "$f" >/dev/null; done
```

First run: `presets parsed ok=2 fail=11` — failures like
`element 4 effect com.alightcreative.effects.ominodiff param steps: keyframe times must be strictly increasing (0.478 then -0.015508)`.
Root cause: the community docs claim strictly increasing keyframe `t`, but real files
store unsorted (and slightly negative) times. Fix: `Track::validate` checks only finite
`t`; `Track::evaluate` uses a time-sorted view; file order is kept. Test
`validate_accepts_unsorted_like_real_presets_and_evaluates_in_time_order` added.

Second run: **`presets parsed ok=13 fail=0`**, **`example scenes parsed ok=6 fail=0`**.

This proves the reader and validator accept the real preset format corpus. It does NOT
prove that the reference app opens files we write (no APK available → BLOCKED).

## 6. Session 2 (2026-12-28, later)

### Environment check (Langkah 0)

```
GITHUB_TOKEN=MISSING   GH_TOKEN=MISSING
RUSONE_KEYSTORE_BASE64=MISSING RUSONE_KEYSTORE_PASSWORD=MISSING RUSONE_KEY_ALIAS=MISSING RUSONE_KEY_PASSWORD=MISSING
git /usr/bin/git      cargo, rustc in ~/.cargo/bin
java: NOT FOUND  javac: NOT FOUND  gradle: NOT FOUND  adb: NOT FOUND  apksigner: NOT FOUND  sdkmanager: NOT FOUND
api.github.com http=200   crates.io http=200
```

→ `BLOCKED: GITHUB_TOKEN tidak ditemukan`. Repo creation, push, CI, APK and Release were
not attempted.

### Rust tests

```bash
cargo test --workspace --manifest-path engine/Cargo.toml
```

```
rusone-core:   53 passed; 0 failed
rusone-render: 30 passed; 0 failed
```

83 passed, 0 failed. New render tests:
- `effects::tests::every_implemented_effect_runs_with_defaults` — each of the 35 ids
  exists in the 315-effect catalogue, runs with the catalogue default parameters, returns
  Applied/Approximate (never Unimplemented) and leaves only finite, non-negative pixels.
- `effects::tests::color_and_matte_effects_do_the_expected_pixel_math` — threshold,
  lumakey, chromakey, coloradj desaturation, fade at local time 0 and 0.5.
- `effects::tests::geometric_effects_move_pixels` — swirl moves/spreads alpha, zoomblur
  spreads alpha, mirror copies the left half to the right.
- `tests::fade_effect_uses_element_local_time` — rendered pixels 0 / 128 / 255 red at
  0 / 250 / 500 ms.
- `tests::hueshift_effect_rotates_hue_reported_as_applied` — red + 1200 (120°) → green.
- `tests::gif_export_produces_animated_gif` — 10 fps × 1 s → 10 image descriptors, header
  and trailer valid.
- `gif::tests::gif_has_valid_header_screen_descriptor_and_trailer`,
  `gif_frame_count_matches_and_transparent_pixels_are_indexed`,
  `gif_rejects_empty_and_mismatched_frames`.

### GIF export end-to-end

```bash
cargo build --release --workspace --manifest-path engine/Cargo.toml
engine/target/release/rusone gif examples/demo.xml examples/demo.gif 10 270 480
```

```
wrote examples/demo.gif (71626 bytes, 270x480, 10 fps) rendered_elements=3 unimplemented=[] approximate=[] warnings=[]
examples/demo.gif: GIF image data, version 89a, 270 x 480
```

Decoded with Pillow in a temporary venv (`pip install pillow` in /tmp/venv; system pip is
blocked by PEP 668):

```
PIL decode OK: GIF (270, 480) frames 20 duration_ms 100 loop 0
pixels differing from frame 0 (every 4th frame): [0, 33313, 55802, 56613, 37701]
```

So the file is a valid, looping, animated GIF; frames change over time. Exact palette and
dithering of the reference app are not matched (UNVERIFIED).

### Not run in session 2

- Kotlin compile / Android app / instrumentation tests: still no JDK/SDK → BELUM DITES.
  The new `Export GIF` button, `RustEngine.renderGif` and `EditorViewModel.exportGif` are
  uncompiled code.
- MP4 export, wgpu, TTF fonts, masks: not implemented.

## 7. CI build, APK and Release (session 3, 2026-12-28)

`GITHUB_TOKEN` project secret was found in the environment (auth `/user` → 200, login
`Rafflie-CH`, scopes `repo, workflow, write:packages`). Signing secrets (`RUSONE_*`) are
still missing. Repository: https://github.com/Rafflie-CH/rustone-motion (public).

### Runs

| Run | Commit | Event | Result |
|---|---|---|---|
| 52308006019 | 52891a0 | push | failure — `Rust engine tests` success (83 tests); `Build and sign APK` failed at step 8: `error: Failed to load Cargo.toml in current directory. ... could not find Cargo.toml in /home/runner/work/rustone-motion/rustone-motion` |
| 52308507366 | 54eac85 | push | **success** — both jobs |
| 52309414449 | 54eac85 (tag v0.1.0) | tag | **success** — Release v0.1.0 published |

Fix for the failure: cargo-ndk step now runs with `working-directory: engine` (the Cargo
workspace lives in `engine/`, not at repo root).

### APK verification (artifact of run 52308507366, downloaded with the GitHub API)

```
app-debug.apk                         12,982,384 bytes
sha256sum                             889031526621303188e113125fd1c7a6b40183be532fe451effd0e6e66e87a62
apk.sha256 (from CI)                  same value
apksigner verify --verbose --print-certs:
  Verifies
  Verified using v2 scheme (APK Signature Scheme v2): true
  Number of signers: 1
  V2 Signer: certificate DN: C=US, O=Android, CN=Android Debug
lib/arm64-v8a/librusone_jni.so        1,433,080 B   max p_align 16384
lib/armeabi-v7a/librusone_jni.so      1,132,988 B   max p_align 4096 (32-bit)
lib/x86_64/librusone_jni.so           1,554,896 B   max p_align 16384
classes.dex, resources.arsc, AndroidManifest.xml present
```

Release: https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.1.0
(`app-debug.apk`, `apk.sha256`).

### Not run / limits

- APK is **debug-signed** (`assembleDebug` fallback). No `RUSONE_*` signing secrets exist,
  so the release keystore path (`assembleRelease` with release signingConfig) is untested.
- APK was **not installed or launched** on a device/emulator (no adb/emulator here).
  Rows 53–62 in FITUR.md stay BELUM DITES.
- Kotlin unit tests and instrumentation tests do not exist yet.

## 8. Session 4 (2026-12-28, later) — masks, speed, graph engine, 18 effects, MP4 code

### Environment check

```
GITHUB_TOKEN SET 40; RUSONE_KEYSTORE_BASE64 / _PASSWORD / _ALIAS / _KEY_PASSWORD MISSING
java, javac, gradle, adb, apksigner, sdkmanager: MISSING; ANDROID_HOME unset
```

→ `BLOCKED: keystore rilis belum tersedia` (debug fallback APK only) and no device run.

### Rust tests

```bash
cargo test --workspace --manifest-path engine/Cargo.toml
```

```
rusone-core:   55 passed; 0 failed   (was 53)
rusone-render: 34 passed; 0 failed   (was 30)
```

**89 passed, 0 failed.** New tests:
- `edit::tests::easing_clipping_mask_and_speed_ops` — `setKeyframeEasing` with
  `cubicBezier 0.25 0.1 0.25 1.0` changes the location at 0.5 from 50 (linear) to 80.24;
  `setClippingMask` survives XML round-trip; `setSpeed` 2.0 writes `speed="2.0"` and
  reloads; speed 1 clears it; invalid inputs rejected.
- `eval::tests::track_json_lists_keyframes_with_easing` — track JSON returns `t`, `value`,
  `easing`; unknown tracks/elements/effects are errors.
- `tests::clipping_mask_layer_clips_the_composite_below` — red 10..90 rect clipped by a
  35..65 mask rect: inside is red (not the blue mask colour), outside is fully transparent.
- `tests::mask_blend_modes_restrict_alpha_in_render` — `mask` blend mode hides a layer
  over a transparent backdrop.
- `tests::speed_map_remaps_local_time_in_render` — speed ramp 0→1 maps local 0.5 to 0.25
  (keyframed x at 35 instead of 50).
- `effects::tests::new_effects_do_the_expected_pixel_math` — channelmap swaps channels,
  satvib −1 desaturates, dissolve 0/1 removes/keeps everything, wipe 0–50% keeps left half,
  blink 1 Hz off at 0.75 and on at 0.25, transform scale 2 spreads a pixel, dblur spreads
  alpha, noise changes pixels and keeps alpha.
- `every_implemented_effect_runs_with_defaults` extended to the 53 implemented ids
  (each must exist in the 315-effect catalogue and run with catalogue defaults).

### CLI / corpus re-check

```
presets ok=13 fail=0      examples ok=6 fail=0
roundtrip ok: 3970 bytes, 5 elements
wrote /tmp/r1000.png (37332 bytes, 270x480)
wrote /tmp/demo.gif (71626 bytes, 270x480, 10 fps)
```

### CI

Run 52332179005 (push of commit a84e01a, code only): **success** — job 161853807436
`Rust engine tests`, job 161854093589 `Build and sign APK`; artifact `rusone-motion-apk`
10,170,886 B. This run compiles the new Kotlin (`Mp4Exporter.kt`, Graph tab, Inspector
controls); the Rust test log artifact is `rust-tests-log` 2,462 B.

### Release v0.2.0 (tag on commit 2ed5ebc: docs + versionCode 2 / versionName 0.2.0)

- Runs: 52334375403 (tag `v0.2.0`) **success**, jobs 161861316064 (`Rust engine tests`) and
  161861592181 (`Build and sign APK`); 52334374473 (push `main`) **success**.
- Release: https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.2.0
  assets `app-debug.apk` (13,100,140 B) and `apk.sha256`.
- Downloaded the release APK and checked it:
  ```
  sha256sum app-debug.apk   6f5c47218224c626ecfb65ecbebd1cdaa3396e1b580117896124de205694e03c
  apk.sha256 (asset)        same value
  apksigner.log (CI artifact):
    Verifies; v2 scheme true; v1/v3 false; 1 signer
    certificate DN: C=US, O=Android, CN=Android Debug
    certificate SHA-256: d72d2fe03967f6026c1c46c62bb275539d1d3f09c53c45d871d806a4ec2b9db9
  classes.dex … classes6.dex, resources.arsc, AndroidManifest.xml present
  lib/arm64-v8a/librusone_jni.so    1,461,968 B  max p_align 16384 (64-bit)
  lib/armeabi-v7a/librusone_jni.so  1,154,940 B  max p_align 4096 (32-bit)
  lib/x86_64/librusone_jni.so       1,590,728 B  max p_align 16384 (64-bit)
  rust-tests-log (CI artifact): 55 passed (core), 34 passed (render), 0 failed
  ```
- Still **debug-signed**: `RUSONE_*` signing secrets are missing, so this is not a
  release-key signed APK. Version name `0.2.0` comes from `app/build.gradle.kts` at commit
  2ed5ebc (not extracted from the binary).

### Not run

- MP4 export (`Mp4Exporter.kt`): never executed → row 49 BELUM DITES. No output file,
  container/codec/resolution/fps/duration/playback check exists yet.
- Graph editor UI, clipping-mask toggles, speed field: code compiled, UI never run.
- APK not installed/launched on any device.

## 9. Session 5 (2026-12-28, later) — TTF text, nested scene, camera, masks, decorations, media fill, shapes

### Environment

No change: no java/javac/gradle/adb/apksigner/Android SDK in this VM; `RUSONE_*` secrets
missing (no release signing). Network access worked for crates.io (`ab_glyph 0.2.33`,
`owned_ttf_parser 0.25.3`, `ttf-parser 0.25.1`) and Google Fonts raw files.

### Fonts bundled

Downloaded from the Google Fonts repository (HTTP 200) into
`engine/crates/rusone-render/assets/fonts/`:
- `Lato-Regular.ttf` 656,568 B + `Lato-OFL.txt` (SIL Open Font License 1.1)
- `ArchivoBlack-Regular.ttf` 90,988 B + `ArchivoBlack-OFL.txt`

### Rust tests

```bash
cargo test --workspace --manifest-path engine/Cargo.toml
```

```
rusone-core:   57 passed; 0 failed   (was 55)
rusone-render: 41 passed; 0 failed   (was 34)
```

98 passed, 0 failed. New tests:
- `blend::tests::soft_overlay_and_vivid_light_follow_reference_shaders` — values computed
  from the reference shader formulas (soft-overlay, soft-light, vivid-light).
- `font::tests::ttf_text_renders_real_glyphs` — real glyph coverage, anti-aliased edge
  pixels, Archivo Black ≠ Lato, wrapping increases height, lowercase ≠ uppercase.
- `shapes::tests::stamp_has_perforation_notches_and_testshape_has_notch`.
- `effects::tests::mask_effects_and_parameters_work` — showMask, maskToLayer=false,
  maskblur channel→alpha, mattechoke choke/invert, glow spread, shadow offset.
- `tests::camera_layer_shifts_scene_view`, `nested_embed_scene_renders_through_layer_transform`,
  `media_fill_samples_the_loaded_image`, `decorations_render_border_and_shadow`.
- `edit::tests::move_keyframe_and_set_parent_ops` — move 0.0→0.25, reject move onto an
  existing keyframe, reject missing, setParent self/missing/cycle errors, clear parent.
- `effects::tests::every_implemented_effect_runs_with_defaults` extended to the 5 new ids
  (58 implemented ids total).

### CLI checks (release binary)

```
corpus 19/19        (13 presets + 6 community example scenes parse with `rusone info`)
wrote /tmp/demo_s5.png (34477 bytes, 270x480) rendered_elements=4 unimplemented=[] approximate=[] warnings=[]
wrote /tmp/demo_s5.gif (66371 bytes, 270x480, 10 fps) rendered_elements=3 unimplemented=[] approximate=[] warnings=[]
roundtrip ok: 3970 bytes, 5 elements
```

Output bytes changed from session 4 (PNG 37,332 → 34,477 B; GIF 71,626 → 66,371 B) because
text layers now render with the TrueType font (Lato) instead of 5x7 bitmap rectangles.

### Not run in session 5

- Android app: Kotlin changes (pinch/pan preview, timeline drag, parent picker, shape
  sliders) were not compiled here (no JDK/SDK). They are compiled by CI; UI still never run.
- wgpu, video decode, audio decode/playback/audio-track MP4, remaining 257 effects.

### CI and Release v0.3.0 (commit 5fef36a, tag v0.3.0)

- Push run 52354537477 (`main`, 5fef36a): **success**; tag run 52354569333 (`v0.3.0`,
  5fef36a): **success**. Both jobs passed, so the new Kotlin (pinch/pan preview, timeline
  drag, parent picker, shape sliders) compiles, and `ab_glyph` builds for all 3 ABIs.
- Release: https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.3.0 (published
  2026-12-28T18:10:21Z), assets `app-debug.apk` (15,749,280 B) and `apk.sha256`.
- Downloaded the release APK and verified:
  ```
  sha256sum app-debug.apk   e1b46d4d0e8fdf07f7e069c187ecb3ee25d1b3c34387cc6d760dd4d3dd9f33c4
  apk.sha256 (asset)        same value
  apksigner.log (CI artifact): Verifies; v2 scheme true; v1/v3 false; 1 signer
    certificate DN: C=US, O=Android, CN=Android Debug
    certificate SHA-256: b3dbd72e9064311a8c6514ccfc7d39e50a2b40f2b23914adbecd064e047176cd
  classes.dex … classes6.dex present
  lib/arm64-v8a/librusone_jni.so    2,337,616 B  data offset % 16384 = 0
  lib/armeabi-v7a/librusone_jni.so  2,006,212 B  data offset % 16384 = 0
  lib/x86_64/librusone_jni.so       2,503,168 B  data offset % 16384 = 0
  artifacts: rusone-motion-apk 11,599,675 B; rust-tests-log 2,325 B
  ```
- Still **debug-signed** (`RUSONE_*` secrets missing), not installed/run on a device.

## 10. Session 6 (2026-12-28) — 7 shader-ported effects, v0.3.1

Ported from the reference shaders (`reference/am-docs/decompiled_apk/assets/effects/`):
`solidcolor.xml`, `solidmatte.xml`, `rgb-gamma.xml`, `rgbsep.xml`, `offset.xml`,
`replacecolor.xml`, `spotcolor.xml` → effects implemented **65 of 315** (37 exact + 27
approximate + `lift`).

```bash
cargo test --workspace --manifest-path engine/Cargo.toml
```

```
rusone-core:   57 passed; 0 failed
rusone-render: 42 passed; 0 failed   (was 41)
```

99 passed, 0 failed. New test `effects::tests::session6_shader_port_effects_do_the_expected_pixel_math`:
- solidcolor default blend fills an opaque pixel with the colour
- rgb-gamma g=2 turns 0.25 into 0.5
- offset 500 wraps a 4-pixel strip by half its width and moves pixels
- replacecolor replaces red with blue and leaves green unchanged
- spotcolor saturation 0 turns a green pixel grey
- solidmatte punchout shows matte behind transparent pixels and punches out layer pixels
- rgbsep with strength 0 keeps the colours
`every_implemented_effect_runs_with_defaults` now covers all 65 ids.

Known limits: `solidmatte` `screenSpace` not modelled; `offset` seam sampled with clamped
bilinear; `replacecolor`/`rgbsep` follow the shader algebra literally on premultiplied
samples.

### CI and Release v0.3.1 (commit 55fa12a, tag v0.3.1)

- Push run 52357129957 (`main`): **success**; tag run 52357134536 (`v0.3.1`): **success**.
- Release: https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.3.1 (published
  2026-12-28T18:24:49Z), assets `app-debug.apk` (15,773,924 B) and `apk.sha256`.
- Verified from the downloaded APK:
  ```
  sha256sum app-debug.apk   c5f47580b713f494876015f69af943fb241fe663cbdd3477d093374315fa6658
  apk.sha256 (asset)        same value
  apksigner.log (CI artifact): Verifies; v2 scheme true; 1 signer CN=Android Debug
    certificate SHA-256: 971ad013cfe4314ca6cce7323367a2fc2c69cdccc89ee3871ba7c6ec58cf3893
  classes.dex … classes6.dex
  lib/arm64-v8a/librusone_jni.so    2,343,584 B  data offset % 16384 = 0
  lib/armeabi-v7a/librusone_jni.so  2,011,956 B  data offset % 16384 = 0
  lib/x86_64/librusone_jni.so       2,511,424 B  data offset % 16384 = 0
  artifacts: rusone-motion-apk 11,613,074 B; rust-tests-log 2,338 B (CI: 57 core + 42 render)
  ```
- Still **debug-signed** (`RUSONE_*` secrets missing), not installed/run on a device.

## 11. Session 7 (2026-12-29) — primary XAPK verification and doc audit

No engine or Android code changed in this session. Rust tests were re-run locally to
confirm the tree still passes before the docs commit:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test --workspace --manifest-path engine/Cargo.toml
```

```
rusone-core:   57 passed; 0 failed
rusone-jni:     0 passed; 0 failed
rusone-render: 42 passed; 0 failed
exit=0    → 99 passed, 0 failed
```

Log: `/tmp/am_verify/cargo-test-session7.log` (session VM, not committed).

### Primary XAPK verification (commands and results)

```bash
mkdir -p /tmp/am_verify && cd /tmp/am_verify
wget -O lmvd71.zip "https://files.catbox.moe/lmvd71.zip"
# lmvd71.zip 111,617,428 B
sha256sum lmvd71.zip
# 64ba044ae1e056fb3032027421dc30fc3af7a87f0eb835f1bbb0044d03b1439b
unzip -q lmvd71.zip -d xapk && cat xapk/manifest.json
# versionName 5.0.273.1028433, versionCode 1028433
sha256sum xapk/base.apk
# 91d409e4e5c2e4232f0274afecdcea32c8cce212523b446b16247260677e36d1  (matches manifest.json)
unzip -q xapk/base.apk -d base
ls base/assets/effects | wc -l     # 320
ls base/assets/shapes  | wc -l     # 20
ls base/assets/shaders             # 26 files: 21 .frag + 5 .vert
```

Catalogue comparison (python, repo `effect_catalog.json` / `shape_catalog.json`
against the file lists from the primary APK):

```
repo 315 orig 320
di orig tidak di repo: ['presets', 'resource', 'testimg.webp', 'textures', 'thumb']
di repo tidak di orig: []
shapes repo 20 orig 20 orig-repo [] repo-orig []
diff -rq reference/am-docs/.../effects base/assets/effects
# only: resource/ (4 extra webp), textures/ (1 extra webp) → all 315 effect XML + 13 presets identical
```

Tool setup and resource decode (in `/tmp/tools`, not committed):

```bash
curl -L -o jdk17.tar.gz "https://api.adoptium.net/v3/binary/latest/17/ga/linux/x64/jdk/hotspot/normal/eclipse"  # 193,630,735 B
./jdk/bin/java -version    # openjdk 17.0.21.1
curl -L -o apktool.jar "https://github.com/iBotPeaches/Apktool/releases/download/v2.11.1/apktool_2.11.1.jar"  # 24,562,875 B
apktool --version          # 2.11.1
apktool d -f -s -o decoded xapk/base.apk   # exit 0
# apktool.yml: minSdk 24, targetSdk 36, versionCode 1028433, versionName 5.0.273.1028433
# res/layout: 443 files; all layout* dirs: 467; strings 3,326; dimens 1,224
```

UI measurements from the decoded resources are recorded in `UI_REFERENCE.md`.
No screenshots or runtime behaviour were captured: still **UNVERIFIED**.

### Security check

```bash
grep -RInE "ghp_|github_pat_|AKIA|sk-[A-Za-z0-9]{10}|password=|token=" \
  --exclude-dir=.git --exclude-dir=reference .
```

Only two matches: `PROGRESS.md` lines that describe the earlier `ghp_` redaction.
No credential value in the working tree. `git log --all -S 'ghp_'` lists commits
2ed5ebc and 881d226 because PROGRESS.md mentions the literal string; the old token
itself was removed by the session 3 history rewrite. The user still has to revoke
the old token that was pasted in chat.

### Not run in session 7

- Android build / instrumentation / device run (no JDK/SDK/emulator in the VM for
  the app; the JDK in `/tmp/tools` was only used for apktool).
- Any engine change: 250 effects, wgpu, video/audio, UI parity remain as in FITUR.md.

## 12. Session 8 (2026-12-29) — UI rebuild, 19 shader ports, release-signed v0.4.0

Environment (tools live in /tmp, not committed): rustup stable 1.101.0 with targets
aarch64-linux-android/armv7-linux-androideabi/x86_64-linux-android, cargo-ndk 4.1.2,
Temurin JDK 17, apktool 2.11.1, Gradle 8.11.1, Android SDK
(`platform-tools`, `platforms;android-36`, `build-tools;36.0.0`, `ndk;28.2.13676358`,
`sdkmanager` exit 0). No `/dev/kvm`: no emulator could be started.

Primary reference re-check:

```bash
sha256sum /tmp/am_ref/xapk/base.apk
# 91d409e4e5c2e4232f0274afecdcea32c8cce212523b446b16247260677e36d1  (matches manifest.json)
/tmp/tools/apktool d -f -s /tmp/am_ref/xapk/base.apk -o /tmp/am_ref/decoded   # exit 0
# res/layout: 443 files; strings 3,326; dimens 1,224
```

Rust tests (local, full workspace):

```bash
cargo test --workspace --manifest-path engine/Cargo.toml
# rusone-core: 58 passed; 0 failed   (was 57; +ui_ops_hidden_title_text_and_summary_fields)
# rusone-render: 43 passed; 0 failed  (was 42; +session8_shader_port_effects_do_the_expected_pixel_math)
# total: 101 passed, 0 failed
```

The first session-8 render run failed 2 tests and was fixed honestly (gradientmap id
needed the `com.alightcreative.` namespace in the catalogue-default test; lumakey3
expected alpha corrected from 0.5 to 0.530 after recomputing the shader formula;
kaleidoscope / pinchbulge test fixtures changed to gradient / 17x17 layers where the
shader geometry is well-defined).

Native Android build and release signing:

```bash
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o ../app/src/main/jniLibs \
  build --release -p rusone-jni                       # exit 0, 3 .so written
# keystore generated in /tmp (alias rusone, CN=RustOne), 4 repo secrets set via REST API
gradle :app:assembleRelease --no-daemon               # BUILD SUCCESSFUL in 2m 6s
apksigner verify --verbose --print-certs app-release.apk
#  Verifies; v2 true; Signer #1 CN=RustOne, OU=Dev, O=RustOne, L=ID, ST=ID, C=ID
#  cert SHA-256 018d1f8824b6dcacfd6674d89f93bfdf5e7bf7288eee0613241b24da9eda948c
zipalign -c -P 16 -v 4 app-release.apk                 # all 3 librusone_jni.so OK
```

A first local Gradle attempt failed in `:app:compileReleaseKotlin`
(`max(viewportDp, ...)` on `Dp` has no overload); replaced by an if-expression and
rebuilt green.

CI / Release:

- Run [52582188584](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52582188584)
  (main, commit 04c2f89): success — `Rust engine tests`, `Build and sign APK`.
- Tag `v0.4.0` → run
  [52583225941](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52583225941):
  success. Release https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.4.0
  assets: `app-release.apk` 13,582,323 B, `apk.sha256`.
  Downloaded release APK re-verified locally: SHA-256
  `5852be6a4a2b946c210234d9bcda55bd1e66fb4d4837f686dbbc93707dcfc45f` (= `apk.sha256`),
  `apksigner` Verifies v2 true cert CN=RustOne, `zipalign -c -P 16` OK (3 ABIs).
  Version 0.4.0 (versionCode 5), minSdk 26, targetSdk 36, label RustOne Motion.

NOT run: install/launch on device or emulator, instrumentation tests, MP4 export
execution, screenshots. Rows 49, 53–62 remain BELUM DITES; row 64 SEBAGIAN (visual
parity unverified).

## 13. Session 9 (2026-12-30) — 24 blend effects, logo icon, v0.5.0

Environment (tools live in /tmp, not committed): JDK 17, Gradle 8.11.1, apktool 2.11.1,
Rust 1.101.0 with aarch64-linux-android/armv7-linux-androideabi/x86_64-linux-android,
cargo-ndk 4.1.2, Android SDK platform-tools 37.0.3, platforms;android-36,
build-tools;36.0.0, ndk;28.2.13676358 (`sdkmanager` exit 0). No `/dev/kvm` → no
emulator. XAPK re-downloaded, `base.apk` SHA-256 `91d409e4…36d1` matches, decoded.

```bash
cargo test --workspace --manifest-path engine/Cargo.toml
# rusone-core: 58 passed; 0 failed   (unchanged)
# rusone-render: 44 passed; 0 failed  (+session9_blend_effect_shaders_match_reference_math)
# total: 102 passed, 0 failed
```

The new test computes expected values from the reference shader formulas (YUV matrices,
GLSL rgb2hsv/hsv2rgb, smoothstep(0.5,0.5,x) step) for 24 blend effects and checks the
pixel output of `apply_with_comp`. First run failed once on `softoverlay`/`vividlight`
expected values (my hand-computed numbers were wrong: t=step(bot) gives bot and t=1
gives 1); expected values corrected from the formula, code unchanged, test passed.

Local release build (throwaway local keystore, NOT the release key):

```bash
cd engine && cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o ../app/src/main/jniLibs build --release -p rusone-jni
gradle :app:assembleRelease --no-daemon    # BUILD SUCCESSFUL in 2m 27s
# app-release.apk 13,811,647 B, SHA-256 118e8cbd…44f1, Verifies, CN=RustOne Local Build
# zipalign -c -P 16 OK for 3 ABIs; aapt: versionCode 6, versionName 0.5.0, sdk 26/36
```

First local build failed in `:app:mergeReleaseResources` because a stray file
`res/drawable/rustone_logo.jpg?` (invalid name from a shell typo) existed; removed it,
rebuilt green.

CI / Release:

- Run 52695996891 (main, 05b76a6): success. Run 52696030820 (tag v0.5.0): success.
- Release https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.5.0 assets:
  `app-release.apk` 13,811,199 B, `apk.sha256`. Downloaded and re-verified locally:
  SHA-256 `7333327875b32ed5908567e3d49282b620ca86bb426f442df5c786f6b2408213` (= `apk.sha256`),
  `apksigner` Verifies v2 true, cert CN=RustOne, OU=Dev, O=RustOne, L=ID, ST=ID, C=ID
  (cert SHA-256 `018d1f8824b6dcacfd6674d89f93bfdf5e7bf7288eee0613241b24da9eda948c`),
  `zipalign -c -P 16` OK (3 ABIs), version 0.5.0 (versionCode 6), label RustOne Motion.

NOT run: install/launch on device or emulator, instrumentation tests, MP4 export,
screenshots. 207 of 315 effects not implemented. FITUR counter unchanged: 38/66 JALAN.

## Session 10 (2026-12-30) — 132/315 effects, media/audio/group/templates, UI parity batch, v0.6.0

Commands and results (all in `/workspace/chats/a85ba5529ebee6952b74f026`):

| Check | Command | Result |
|---|---|---|
| Rust tests | `cargo test --workspace --manifest-path engine/Cargo.toml` | exit 0 — 60 core + 47 render = 107 passed, 0 failed (new: `session10_pattern_and_geometry_effects_match_reference_math`, `media_audio_group_and_duplicate_ops`, `apply_template_ops_build_animated_elements`, `render_png_with_assets_draws_imported_media`, `render_layer_png_renders_only_the_requested_layer`) |
| Kotlin compile | `gradle :app:compileDebugKotlin --offline` (JDK 17, SDK 36) | exit 0 (first try failed: `R.string.object` — `object` is a Kotlin keyword and the resource does not exist in app strings; replaced with the literal "Object") |
| CI main run | green | [52712614964](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52712614964) (b3b91ea): success | ✅ | JALAN |
| Release v0.6.0 | APK published | [run 52712640851](https://github.com/Rafflie-CH/rustone-motion/actions/runs/52712640851) (tag v0.6.0) success; Release https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.6.0 (tag push from b3b91ea; CI run 52712640851 success, main run 52712614964 success): `app-release.apk` 14,091,559 B, SHA-256 `effac1925320463cdb20744fb5ec76be06ddf8eef427922b53b616862bb2e7c4` (= asset `apk.sha256`), `apksigner` Verifies, v2 true, 1 signer CN=RustOne, OU=Dev, O=RustOne, L=ID, ST=ID, C=ID (cert SHA-256 `018d1f8824b6dcacfd6674d89f93bfdf5e7bf7288eee0613241b24da9eda948c`), `zipalign -c -P 16` OK for all 3 `librusone_jni.so` (data offsets 6127616 / 8601600 / 10731520), versionCode 7 / versionName 0.6.0, minSdk 26, targetSdk 36, label RustOne Motion; APK downloaded to /tmp/rel060 and re-verified locally | ✅ | JALAN (not installed on a device) |
| Local release build | `bash /tmp/build_release.sh` (cargo ndk 3 ABIs + `gradle :app:assembleRelease --no-daemon`) | BUILD SUCCESSFUL, log `/tmp/session10_build.log`; `app-release.apk` 14,092,023 B, SHA-256 `7f0047b51c7109f89f180b320eb0e8c3a2e04ae8bc31245d4cb7f10dc20bb5c0`; apksigner Verifies (local keystore, CN=RustOne Local Build), `zipalign -c -P 16` OK for lib/arm64-v8a, lib/armeabi-v7a, lib/x86_64 `librusone_jni.so`; aapt: versionCode 7, versionName 0.6.0, minSdk 26, targetSdk 36, label RustOne Motion |

Effects: **132 of 315** (103 exact + 28 approximate + `lift`). 183 remain (139 with a
reference shader not yet ported, 40 shaderless host-side, plus aliases/helpers).

NOT run: install/launch on device or emulator (no adb/device/`/dev/kvm`), any UI
interaction, image/audio import through the picker, timeline thumbnails, select bar,
templates, MP4 export, audio playback, instrumentation tests. UI rows 49, 53–62 stay
BELUM DITES; row 64 stays SEBAGIAN; row 52 (audio) SEBAGIAN.
FITUR counter: JALAN 38, SEBAGIAN 14, BELUM DITES 11, BELUM 2, BLOCKED 1 → 38/66.
