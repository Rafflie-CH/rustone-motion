# Changelog

## Unreleased — 2026-12-30 (session 10, 24 more effects → 132/315, media/audio/group/templates, UI parity batch, v0.6.0)

### Added

- 24 effects ported from `reference/am-docs/decompiled_apk/assets/effects/*.xml`:
  stripes, checker, checker2, grid, grid2, tunnel, zoomblur3, spinblur2,
  stretchsegment, tileshift, tileshift2, checkerdissolve, checkerdissolve2,
  halftonelines, pixelate2, noise2, swirl2, swirl3, swirl4, wavewarp2, polar,
  vortexblur, pinchbulgeinside (exact) + glowscan (approximate) → **132 of 315**
  (103 exact + 28 approximate + `lift`).
- Rust edit ops: `addImage`, `setFillMedia`, `addAudio`, `group`, `duplicate`,
  `applyTemplate` (title, lower_third, color_pop).
- `rusone-render`: `render_png_with_assets`, `render_gif_with_assets`,
  `render_layer_png`; JNI `nativeRenderPngWithAssets`, `nativeRenderFrameWithAssets`,
  `nativeRenderGifWithAssets`, `nativeRenderLayerPng`.
- App: image/audio import from the Android picker (copied to `filesDir/media/`,
  decoded to RGBA8 and rendered through the engine), Add popup tabs Shape / Media /
  Audio / Object / Templates, long-press multi-select with 42dp `#ff00ffa8` select
  bar (Group / Duplicate / Delete / Cancel), timeline thumbnail strip + vertical
  scroll, blend cells 60x80dp with icon, Export Project Package (zip `project.xml`
  + `media/`).
- Version 0.6.0 (versionCode 7).

### Verified

- `cargo test --workspace --manifest-path engine/Cargo.toml`: 60 core + 47 render =
  107 passed, 0 failed.
- `gradle :app:compileDebugKotlin`: exit 0.
- Local release build: `app-release.apk` 14,092,023 B, SHA-256
  `7f0047b51c7109f89f180b320eb0e8c3a2e04ae8bc31245d4cb7f10dc20bb5c0`, apksigner
  Verifies, 3 ABIs 16 KB aligned, versionCode 7 / versionName 0.6.0.
- CI: main run 52712614964 and tag run 52712640851 (b3b91ea) success. Release
  https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.6.0 : `app-release.apk`
  14,091,559 B, SHA-256 `effac1925320463cdb20744fb5ec76be06ddf8eef427922b53b616862bb2e7c4`
  (= `apk.sha256`), apksigner Verifies v2 true, cert CN=RustOne, 3 ABIs 16 KB aligned.

### Not done

- Audio playback/mixdown (row 52 SEBAGIAN: import only), video import (51), wgpu (46).
- No on-device run; UI changes are compiled only, not visually verified.
- 183 of 315 effects remain.

## Unreleased — 2026-12-30 (session 9, 24 blend effects, logo icon, v0.5.0)

### Added

- The 24 `com.alightcreative.blend.*` effects (colorburn, colordodge, colormultiply,
  color, darken, darkercolor, diff, divide, exclusion, hardlight, hue, lighten,
  lightercolor, linearburn, lineardodge, linearlight, luminance, overlay, pinlight,
  saturation, softlight, softoverlay, subtract, vividlight) ported line-by-line from
  `reference/am-docs/decompiled_apk/assets/effects/blend-*.xml` → **108 of 315**.
- `effects::apply_with_comp`: effect application receives the composite below the layer
  as the `comp` texture; `render_frame` passes the canvas. `effects::apply` keeps the
  old signature (no composite).
- App icon: RustOne logo (user-supplied `rustone_logo.jpg`, 2560x2560) converted to
  PNG mipmaps mdpi–xxxhdpi (`ic_launcher.png`, `ic_launcher_round.png`); adaptive-icon
  XMLs removed.
- Version 0.5.0 (versionCode 6).

### Verified

- Rust tests: 102 passed, 0 failed (58 core + 44 render), including
  `session9_blend_effect_shaders_match_reference_math`.
- Local `gradle :app:assembleRelease` BUILD SUCCESSFUL; local APK 13,811,647 B signed
  with a throwaway local key (`CN=RustOne Local Build`), 16 KB aligned.
- CI run 52695996891 (main, 05b76a6) success; tag run 52696030820 success.
- Release v0.5.0: `app-release.apk` 13,811,199 B, SHA-256
  `7333327875b32ed5908567e3d49282b620ca86bb426f442df5c786f6b2408213` (= `apk.sha256`),
  `apksigner` Verifies v2 true cert CN=RustOne (cert SHA-256 `018d1f88…`), 3 ABIs,
  16 KB aligned, versionCode 6 / 0.5.0.

### Not done

- 207 of 315 effects remain; app still never installed/run (rows 49, 53–62 BELUM
  DITES); wgpu, video/audio import, select bar/multi-select/group, remaining reference
  fragments, project package export. FITUR counter unchanged at 38/66 = 57.6% JALAN.

## Unreleased — 2026-12-29 (session 8, UI rebuild + 19 effects + release signing, v0.4.0)

### Added

- Android UI rewritten from the decoded primary reference resources: reference colours
  (A10 `#191B27`, A9 `#202332`, A11 `#141620`, A3 `#242636`, Y1 `#00FFA8`, E1 `#29E59C`),
  editor nav bar 42dp, action bar 42dp (Undo / Redo / Play / Add / Close), play bar 46dp
  with 2dp playback meter and frame step, timeline 280dp (70dp header, 42dp ruler,
  28dp rows, 100dp/s, frame/half-second/second ticks, 1.5dp playhead, 30dp trim grips,
  keyframe drag, trim drag, bar-drag scroll, visibility toggle), 200dp panel with 10
  fragments (Elements, Transform, Color, Effects, Blending, Graph, Speed, Timing, Text,
  Shape), 73dp floating add button, 251dp add popup with 48dp shape cells + Text/Null,
  29 blend cells, export dialog (MP4, GIF, PNG Sequence, JPEG Sequence, XML Embedded,
  Current Frame PNG), dashboard rows 80dp with 64dp engine-rendered thumbnails and
  create/rename/duplicate/delete.
- Engine ops `setHidden`, `setProjectTitle`, `setTextContent`; summary JSON gains
  `fillColor`, `clippingMask`, `text`.
- 19 effects ported from the reference GLSL shaders: `posterize`, `rgb-mixer`,
  `gradientmap`, `cartoon`, `lumastamper`, `lumakey2`, `lumakey3`, `stretch`,
  `stretch2`, `lensblur`, `lensblur2`, `zoomblur2`, `circularripple`,
  `circularripple2`, `pinchbulge`, `pinchbulge2`, `kaleidoscope`, `squeeze`,
  `spinblur` → **84 of 315** (56 exact + 27 approximate + lift).
- Release signing: RSA-2048 keystore (alias `rusone`, DN `CN=RustOne, OU=Dev, O=RustOne,
  L=ID, ST=ID, C=ID`) stored only as GitHub Actions repo secrets
  (`RUSONE_KEYSTORE_BASE64`, `RUSONE_KEYSTORE_PASSWORD`, `RUSONE_KEY_ALIAS`,
  `RUSONE_KEY_PASSWORD`). CI now builds `assembleRelease` and signs with the release key.

### Verified

- Rust tests: 101 passed, 0 failed (58 core + 43 render).
- Local `gradle :app:assembleRelease` BUILD SUCCESSFUL; local APK 13,599,155 B,
  SHA-256 `c7b931ccecc2b3c13738fa816e4cb50c79b25cddf5f144146eb8dfdb3526e12e`,
  apksigner Verifies v2 true cert CN=RustOne, 16 KB aligned.
- CI run 52582188584 (main, 04c2f89) success; tag run 52583225941 success.
- Release v0.4.0: `app-release.apk` 13,582,323 B, SHA-256
  `5852be6a4a2b946c210234d9bcda55bd1e66fb4d4837f686dbbc93707dcfc45f` (matches
  `apk.sha256`), apksigner Verifies, v2 true, CN=RustOne, 3 ABIs, 16 KB aligned.
- FITUR counter: JALAN 38, SEBAGIAN 13, BELUM DITES 11, BELUM 3, BLOCKED 1 →
  **38/66 = 57.6% JALAN**.

### Not done

- App never installed/launched (no /dev/kvm → no emulator): rows 49, 53–62 stay
  BELUM DITES; visual parity unverified.
- 231 of 315 effects, wgpu shader pipeline, video/audio import, project package export,
  select bar/multi-select/group, 15 of the 25 reference fragments.

## Unreleased — 2026-12-29 (session 7, docs + primary verification only)

### Verified

- Original Alight Motion XAPK 5.0.273.1028433 (`lmvd71.zip`, 111,617,428 B, sha256
  `64ba044a…`) downloaded; `base.apk` SHA-256 `91d409e4e5c2e4232f0274afecdcea32c8cce212523b446b16247260677e36d1`
  matches `manifest.json`.
- Primary APK vs repo catalogues: 315/315 effects, 20/20 shapes; 13 preset XML
  byte-identical to the community copy; 26 GLSL shader files in `assets/shaders/`
  (21 `.frag`, 5 `.vert`) not used by the repo yet.
- UI resources decoded with apktool 2.11.1 (Temurin JDK 17): 467 layout files,
  3,326 strings, 1,224 dimens; `UI_REFERENCE.md` rewritten with measured values.
- Rust tests re-run: 99 passed, 0 failed (57 core + 42 render).

### Changed

- Docs: `UI_REFERENCE.md`, `docs/REFERENCE_SOURCES.md` (new primary source row 7),
  `PROGRESS.md` (session 7 + gap audit), `FITUR.md` (rows 8, 35, 42, 63 evidence),
  `CLONE_VERIFICATION.md` (primary reference data, UI table), `TEST_REPORT.md` §11,
  `README.md` (stale v0.2.0/89-test/53-effect text corrected to v0.3.1/99/65).
- No code change, no version bump. FITUR counter unchanged: 37/66 JALAN (56.1%).

## 0.3.1 (APK v0.3.1) — 2026-12-28 (session 6)

### Added

- Effects ported from the reference GLSL shaders: `solidcolor`, `solidmatte`,
  `rgb-gamma`, `rgbsep`, `offset`, `replacecolor`, `spotcolor` → **65 of 315**
  effects (37 exact + 27 approximate + `lift`).
- Test `session6_shader_port_effects_do_the_expected_pixel_math`; **99 Rust tests**
  (57 core + 42 render).
- Version 0.3.1 (versionCode 4).

### Known limits in this batch

- `solidmatte` `screenSpace` option is not modelled (layer buffer = layer bounds).
- `offset` wrap-around uses clamped bilinear sampling at the seam.
- `replacecolor` locking uses the shader's YUV inverse; blending is done on straight RGB.

## 0.3.0 (APK v0.3.0) — 2026-12-28 (session 5)

### Added

- Renderer: real TrueType text via `ab_glyph` with bundled OFL fonts Lato Regular and
  Archivo Black (word wrap, alignment, anti-aliased glyph coverage, lowercase).
- Renderer: nested `<embedScene>` rendering (nested scene composited through the layer
  matrix, report merged, recursion limit 6).
- Renderer: camera layer view (2D): inverse camera transform shifts all layers.
- Renderer: media fill (`fillType="media"`, `<fillImage value>`); PNG asset loading
  (`assets.rs`), bilinear sampling into the shape bbox, CLI loads assets next to the XML.
- Renderer: border / shadow / glow / path-stroke decorations drawn as pixel operations
  (distance-to-edge coverage, blurred masks, offset, opacity, hardness, direction).
- Renderer: shape templates `stamp` (perforation notches from the reference script) and
  `testshape` (V notch), completing all 20 catalogue templates.
- Effects: `maskblur`, `mattechoke`, `glow`, `inner-glow`, `shadow`; shared `showMask` and
  `maskToLayer` parameter handling → **58 of 315** effects implemented.
- Blend modes: `soft-overlay`, `soft-light`, `vivid-light` ported exactly from the
  reference GLSL shaders.
- Engine ops: `moveKeyframe` (single track or `transformAll`) and `setParent` (cycle-safe);
  summary JSON now includes `template`, `shapeParams` and `parent`.
- Android (compiled only, never run): preview pinch/pan zoom; timeline drag of keyframe
  markers and layer-bar edges; parent picker; shape-parameter sliders.
- Tests: **98 Rust tests** (57 core + 41 render), up from 89; corpus 19/19 parses;
  CLI roundtrip 3970 B, PNG 34,477 B, GIF 66,371 B.
- Version 0.3.0 (versionCode 3).

### Still not done

- wgpu GPU renderer (row 46), video import (51), audio import/playback/export (52),
  Android on-device runs (rows 49, 53–62), remaining 257 effects, release keystore
  signing, reference APK import (row 8).

## 0.2.0 (APK v0.2.0) — 2026-12-28 (session 4)

### Added

- Engine: clipping-mask layer rendering (`clippingMask="true"` clips the composite below),
  `setClippingMask` op; mask / clipping-mask / exclude blend modes verified at render level.
- Engine: speed-map evaluation — `Element::local_time` remaps time by the normalised
  integral of speed; single `speed` attribute parse/write; `setSpeed` op.
- Engine: graph-editor support — `setKeyframeEasing` op (any `cubicBezier x1 y1 x2 y2` on
  an existing keyframe), `eval::track_json`, JNI `nativeTrackJson`.
- Engine: 18 more effects → 53 of 315 implemented (28 exact + 24 approximate + `lift`):
  satvib, channelmap, channelmaphsv, dissolve, wipe, wipe2, dblur, boxblur3, feather,
  flicker, flicker2, blink, blink2, transform, colorhot, colorhot2, flip, noise.
- Android (compiled only, never run): `engine/Mp4Exporter.kt` (MediaCodec H.264 +
  MediaMuxer MP4, RGBA→I420 conversion, EOS drain, partial file cleanup),
  `EditorViewModel.exportMp4`, "Export MP4" button; Graph tab with draggable cubic Bezier
  handles + presets wired to `setKeyframeEasing`; Inspector speed field, clipping-mask
  toggles, more blend-mode buttons (`mask`, `clipping-mask`, `exclude`, `difference`,
  `hardlight`, `softlight`).
- Tests: 89 Rust tests (55 core + 34 render), up from 83.
- Release v0.2.0: https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.2.0 —
  `app-debug.apk` 13,100,140 B, SHA-256
  `6f5c47218224c626ecfb65ecbebd1cdaa3396e1b580117896124de205694e03c`, `apksigner`
  Verifies (v2 true, cert CN=Android Debug), 3 ABIs (64-bit `p_align` 16384).
  Built by CI run 52334375403 (tag on commit 2ed5ebc).

### Changed

- App version 0.2.0 (versionCode 2).
- FITUR.md counter: JALAN 33, SEBAGIAN 16, BELUM DITES 11, BELUM 5, BLOCKED 1 →
  **33/66 = 50.0% JALAN**.

### Blocked / not verified

- Release keystore secrets still MISSING → APK remains debug-signed.
- MP4 export, Graph tab and new Inspector controls were compiled in CI but never run on
  a device/emulator (no adb/emulator in the VM).
- wgpu/GPU, TTF fonts, video/audio import, effect-based masks, remaining 262 effects and
  UI parity remain unimplemented.

## 0.1.0 (APK v0.1.0) — 2026-12-28 (session 3)

### Added

- Public repository https://github.com/Rafflie-CH/rustone-motion (branch `main`).
- First successful CI build (run 52308507366): Rust tests + cargo-ndk for arm64-v8a,
  armeabi-v7a, x86_64 + Gradle `assembleDebug` + `apksigner verify` + SHA-256 + artifact.
- Release v0.1.0 with `app-debug.apk` (12,982,384 B, SHA-256
  `889031526621303188e113125fd1c7a6b40183be532fe451effd0e6e66e87a62`) and `apk.sha256`.

### Changed

- CI: keystore check now uses `secrets.RUSONE_KEYSTORE_BASE64`; when no release keystore
  is configured, the workflow builds the debug APK (signed with the Android debug key)
  instead of failing on an unsigned release APK.
- CI: cargo-ndk step runs inside `engine/` (`working-directory: engine`).
- `AGENTS.md`: pasted token redacted; history rewritten so no commit contains it.

### Notes

- APK is debug-signed. Release-key signing needs the `RUSONE_*` secrets.
- APK not installed/launched on a device or emulator yet.

## 0.2.0 — 2026-12-28 (session 2, still no APK)

### Added

- 25 more CPU effect ids, total 35 of 315 (24 exact + 10 approximate + `lift`):
  boxblur, boxblur2, fastboxblur, brightcont, unsharpmask, coloradj, hueshift, threshold,
  fade, lumakey, chromakey, highlightshadow, wavewarp, swirl, zoomblur (exact);
  colortemperature, colortune, colorbalance, colortint, colorize, palettemap, mirror,
  tile, findedges (approximate, formula UNVERIFIED). Parameter ids, types and defaults
  come from the embedded reference catalogue.
- `effects::apply` now receives the element-local time and duration (used by `fade`).
- Animated GIF export: `rusone-render/src/gif.rs` (GIF89a, LZW, 216-colour cube,
  transparency, disposal 2, infinite loop), `render_gif`, JNI `nativeRenderGif`,
  CLI `rusone gif`, Android `Export GIF` button (untested UI code).
- Tests: 83 Rust tests (53 core + 30 render), up from 74.
- Verified GIF output with Pillow: `examples/demo.gif` 270x480, 20 frames, 100 ms, loop 0.

### Blocked

- `GITHUB_TOKEN` is not set in the environment → repo, push, CI, APK and Release remain
  blocked (reported in PROGRESS.md).

## 0.1.0 — 2026-12-28 (work in progress, no APK yet)

### Added

- Rust workspace `engine/` with `rusone-core`, `rusone-render`, `rusone-jni`, `rusone-cli`.
- Alight Motion-compatible scene XML reader/writer (ffver 106/107/108, 7 element types,
  transforms, keyframes, easing, effects, gradient, decorations, media, bookmarks,
  nested scenes) with unknown attribute/child preservation.
- Keyframe and easing engine: linear, cubic bezier (Newton + bisection), bounce,
  elasticStep, step, cyclic, reversed.
- Transform 2D affine matrix (location, pivot, scale, skew, rotation, opacity).
- 29 blend mode ids with W3C blend formulas (26 pixel modes, `soft-overlay` approximate)
  and source-over compositing.
- Effect/shape catalogues generated from decompiled reference assets: 315 effects,
  20 shapes (`tools/extract_catalog.py`).
- JSON edit operations (`apply_op`): addShape, addText, addNull, delete, rename,
  setTransform, setFillColor, setBlending, setTiming, reorder, keyframe, keyframeRemove,
  effectAdd, effectRemove, effectParam, shapeParam; batch `apply_ops_xml`.
- CPU software renderer: 18 shape templates, bitmap text, gradients, 4x4 supersampled
  fill, opacity, blend modes, Copy Background, 11 effects (9 exact implementations,
  softglow approximate, lift special-cased), PNG encoder, frame-sequence helper.
- JNI facade with panic guard and Java `RustEngineError` exception mapping.
- CLI `rusone` (info, roundtrip, render, catalog).
- Android app sources: Compose UI (dashboard, editor, timeline, layers/inspector/effects
  tabs), EditorViewModel with undo/redo and playback, ProjectStore, RustEngine JNI wrapper,
  original adaptive icon. Not compiled yet.
- GitHub Actions workflow: Rust tests, cargo-ndk build for 3 ABIs, Gradle release build,
  apksigner verification, SHA-256, artifact upload, release on tags.
- Documentation: README, PROGRESS, FITUR, UI_REFERENCE, ARCHITECTURE, PROJECT_FORMAT,
  CLONE_VERIFICATION, TEST_REPORT, docs/REFERENCE_SOURCES.

### Notes

- Reference APK download blocked (HTTP 403). Analysis is based on community decompile
  repos; those findings are marked as secondary / UNVERIFIED where they affect behaviour.
- No APK has been produced yet. GitHub repository, CI run and Release are pending
  GitHub credentials (see PROGRESS.md blockers).
