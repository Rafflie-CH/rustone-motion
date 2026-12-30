# PROGRESS

Last updated: 2026-12-30 (session 10). Read this file first in every session.


## Session 10 (2026-12-30) — 24 more effects (132/315), media/audio/group/template ops, UI parity batch, v0.6.0

- **Engine (`cargo test --workspace` → 60 core + 47 render = 107 passed, 0 failed):**
  - 24 effects ported from `reference/am-docs/decompiled_apk/assets/effects/*.xml`:
    stripes, checker, checker2, grid, grid2, tunnel, zoomblur3, spinblur2,
    stretchsegment, tileshift, tileshift2, checkerdissolve, checkerdissolve2,
    halftonelines, pixelate2, noise2, swirl2, swirl3, swirl4, wavewarp2, polar,
    vortexblur, pinchbulgeinside (exact) + glowscan (approximate); helpers `gl_mod`,
    `gl_fract`, `gl_mix`, `gl_rand`, `ss_or_one`; test
    `session10_pattern_and_geometry_effects_match_reference_math`. Total **132/315**
    (103 exact + 28 approximate + `lift`).
  - `edit.rs`: ops `addImage` (media-filled shape), `setFillMedia`, `addAudio`
    (ElementKind::Audio + src), `group` (Null "Group N", parent set, world transform
    kept), `duplicate`; test `media_audio_group_and_duplicate_ops`.
  - `edit.rs`: op `applyTemplate` (title, lower_third, color_pop) building real
    elements + keyframes; test `apply_template_ops_build_animated_elements`.
  - `rusone-render`: `render_png_with_assets`, `render_gif_with_assets`,
    `render_layer_png` (single layer on transparent bg for thumbnails); tests
    `render_png_with_assets_draws_imported_media`,
    `render_layer_png_renders_only_the_requested_layer`.
  - `rusone-jni`: `nativeRenderPngWithAssets`, `nativeRenderFrameWithAssets`,
    `nativeRenderGifWithAssets`, `nativeRenderLayerPng` (helper `read_assets`).
- **App (Kotlin compiles with `gradle :app:compileDebugKotlin`; never run on a device):**
  - `RustEngine.kt`: wrappers for the four new JNI calls + `AssetRaster`.
  - `EditorViewModel.kt`: `multiSelect`/`selectedIds`/`layerThumbs` state; select-bar
    actions `enterMultiSelect`, `toggleMultiSelect`, `selectAllLayers`,
    `clearMultiSelect`, `groupSelected`, `deleteMultiSelected`,
    `duplicateMultiSelected`, `duplicateSelected`; `addImage`, `addAudio`,
    `setFillMedia`, `applyTemplate`, `importMedia(uri, kind)` (copy to
    `filesDir/media/`), `exportProjectPackage(dir)` (zip project.xml + media/);
    `loadAssets` decodes `<fillImage>` files with BitmapFactory → RGBA8; preview,
    PNG, GIF, MP4 and sequence export route through the asset-aware calls;
    `renderThumbs` renders 64px layer PNGs at each layer's mid time.
  - `EditorScreen.kt`: select bar 42dp Y1 `#ff00ffa8` (Group/Duplicate/Delete/Cancel);
    blend cells 60x80dp with icon; timeline thumbnail strip tiled in each bar and
    vertical scroll shared with the header column; long-press multi-select in the
    Layers tab with check marks; Add popup tabs Shape / Media / Audio / Object /
    Templates (GetContent pickers for image and audio; templates title / lower_third /
    color_pop); Export Project Package row.
- **Build:** local `bash /tmp/build_release.sh` → `app-release.apk` 14,092,023 B,
  SHA-256 `7f0047b51c7109f89f180b320eb0e8c3a2e04ae8bc31245d4cb7f10dc20bb5c0`,
  apksigner Verifies (local keystore CN=RustOne Local Build), `zipalign -c -P 16` OK
  for 3 ABIs, version 0.6.0 (versionCode 7), minSdk 26 / targetSdk 36. Log
  `/tmp/session10_build.log`.
- **Release:** pushed main `b3b91ea`; CI run 52712614964 (main) and 52712640851 (tag v0.6.0) success. Release https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.6.0 : `app-release.apk` 14,091,559 B, SHA-256 `effac1925320463cdb20744fb5ec76be06ddf8eef427922b53b616862bb2e7c4` (= `apk.sha256`), apksigner Verifies v2 true, cert CN=RustOne (SHA-256 `018d1f88…948c`), `zipalign -c -P 16` OK 3 ABIs, versionCode 7 / 0.6.0; downloaded to /tmp/rel060 and re-verified.
- **Not done:** wgpu (row 46), video import (row 51), audio playback/mixdown (row 52
  SEBAGIAN only), 183 effects remain, no device/emulator run (rows 49, 53–62 stay
  BELUM DITES), 66/66 and 315/315 NOT reached.

## Session 9 (2026-12-30) — 24 blend effects ported (108/315), RustOne logo icon, release-signed v0.5.0

- **Tools re-installed in /tmp again (VM /tmp wiped):** Temurin JDK 17, Gradle 8.11.1,
  apktool 2.11.1, Rust 1.101.0 + 3 Android targets, cargo-ndk 4.1.2, Android SDK
  (cmdline-tools, platform-tools 37.0.3, platforms;android-36, build-tools;36.0.0,
  ndk;28.2.13676358, `SDK_EXIT=0`). No `/dev/kvm` → still no emulator/device run.
  Primary XAPK re-downloaded (`base.apk` SHA-256 `91d409e4…36d1` match) and decoded.
- **Engine (cargo test --workspace → 58 core + 44 render = 102 passed, 0 failed):**
  - `effects::apply_with_comp(id, params, layer, comp: Option<&Layer>, …)` receives the
    composite already painted below the layer; `render_frame` passes `Some(&canvas)`.
    Old `effects::apply` delegates with `None`.
  - 24 `com.alightcreative.blend.*` effects ported line-by-line from
    `reference/am-docs/decompiled_apk/assets/effects/blend-*.xml`: colorburn,
    colordodge, colormultiply, color, darken, darkercolor, diff, divide, exclusion,
    hardlight, hue, lighten, lightercolor, linearburn, lineardodge, linearlight,
    luminance, overlay, pinlight, saturation, softlight, softoverlay, subtract,
    vividlight. Reference YUV matrices, GLSL rgb2hsv/hsv2rgb and smoothstep(0.5,0.5,x)
    step copied literally. Test `session9_blend_effect_shaders_match_reference_math`.
  - Effects: **108/315** (80 exact + 27 approximate + lift). Remaining 207 = 139 with
    a reference shader (some need screen/layer uniforms or host support) + 40
    shaderless host-side effects + 28 others (ids whose reference XML differs /
    internal helpers).
- **App icon:** user logo `https://files.catbox.moe/plhbom.jpg` → 2560x2560, 880,447 B,
  SHA-256 `5af5e9ca75be79250abddc75ec270edfc2df7745c88fe49c7277b7be3ca0345c`; converted
  with JDK ImageIO to PNG mipmaps mdpi 48 / hdpi 72 / xhdpi 96 / xxhdpi 144 /
  xxxhdpi 192 (`ic_launcher.png`, `ic_launcher_round.png` clipped to a circle); the
  `mipmap-anydpi-v26` adaptive XMLs were removed.
- **Version:** 0.5.0 (versionCode 6). Local `gradle :app:assembleRelease` BUILD
  SUCCESSFUL (13,811,647 B, SHA-256 `118e8cbd…44f1`, signed with a throwaway local
  keystore `CN=RustOne Local Build` — NOT the release key; 16 KB aligned; aapt:
  versionCode 6, 0.5.0, sdk 26/36, 3 ABIs).
- **CI / Release:** run 52695996891 (main, 05b76a6) success; tag run 52696030820
  success. Release https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.5.0 :
  `app-release.apk` 13,811,199 B, SHA-256
  `7333327875b32ed5908567e3d49282b620ca86bb426f442df5c786f6b2408213` (= `apk.sha256`),
  `apksigner` Verifies, v2 true, cert CN=RustOne, OU=Dev, O=RustOne, L=ID, ST=ID, C=ID,
  cert SHA-256 `018d1f8824b6dcacfd6674d89f93bfdf5e7bf7288eee0613241b24da9eda948c`
  (repo-secret keystore from session 8), 3 ABIs 16 KB aligned.
- **FITUR counter unchanged:** JALAN 38, SEBAGIAN 13, BELUM DITES 11, BELUM 3,
  BLOCKED 1 → **38/66 = 57.6% JALAN**; row 44 is still SEBAGIAN (108/315).
- **Still open:** rows 49, 53–62 (no device run); wgpu GPU pipeline (46); video/audio
  import (51, 52); release project package; select bar/multi-select/group; 15 of the 25
  reference fragments; add-popup Media/Audio/Templates tabs; timeline thumbnails and
  vertical scroll; 207 effects. Target of 66/66 JALAN and 315/315 is NOT reached.

## Session 8 (2026-12-29) — UI rebuilt from reference resources, 19 shader ports, release-signed v0.4.0

- **Tools re-prepared in /tmp (VM /tmp was wiped):** rustup + targets
  aarch64-linux-android/armv7-linux-androideabi/x86_64-linux-android, cargo-ndk 4.1.2,
  Temurin JDK 17, apktool 2.11.1, Gradle 8.11.1, Android SDK cmdline-tools, platform-tools,
  platforms;android-36, build-tools;36.0.0, ndk;28.2.13676358 (`sdkmanager` exit 0).
  No `/dev/kvm` → no emulator possible; app still never run on a device.
- **Primary XAPK re-verified:** `base.apk` SHA-256
  `91d409e4e5c2e4232f0274afecdcea32c8cce212523b446b16247260677e36d1` matches; decoded again
  with apktool (`res/layout` 443 files, 3,326 strings, 1,224 dimens) and used as the
  source for the UI rewrite.
- **Engine (`cargo test --workspace --manifest-path engine/Cargo.toml` → 101 passed, 0 failed:
  58 core + 43 render; was 99):**
  - New ops: `setHidden`, `setProjectTitle`, `setTextContent`; summary JSON gains
    `fillColor`, `clippingMask`, `text`. Test `ui_ops_hidden_title_text_and_summary_fields`.
  - 19 effects ported line-by-line from the reference GLSL shaders in
    `reference/am-docs/decompiled_apk/assets/effects/*.xml`: posterize, rgb-mixer,
    gradientmap, cartoon, lumastamper, lumakey2, lumakey3, stretch, stretch2, lensblur,
    lensblur2, zoomblur2, circularripple, circularripple2, pinchbulge, pinchbulge2,
    kaleidoscope, squeeze, spinblur → **84 of 315** (56 exact + 27 approximate + `lift`).
    Test `session8_shader_port_effects_do_the_expected_pixel_math`.
- **Android UI rewritten** (compiled into the release APK, never run on a device):
  - `EditorScreen.kt`: reference colours (A10/A11/A9/A3/A4/A7/Y1/E1/D2/I2), navBar 42dp
    with 40dp back + title + time, action bar 42dp (Undo/Redo/Play/Add/Close), preview A11
    with pinch/pan, play bar 46dp (undo/redo/prev frame/play/next frame/Export + 2dp
    progress line), timeline 280dp (70dp header, 42dp ruler, 28dp rows, 100dp/s, frame/
    half-second/second ticks, 1.5dp playhead, 30dp trim grips, kf drag, trim drag, bar drag
    scroll, visibility toggle), panel 200dp with 10 tabs (Elements, Transform, Color,
    Effects, Blending, Graph, Speed, Timing, Text, Shape), floating add button 73dp,
    add popup 251dp with 20 shape cells 48dp + Text/Null tabs, 29 blend modes, export
    dialog with reference strings (Video, GIF, PNG/JPEG Sequence, XML Embedded, Current
    Frame PNG).
  - `DashboardScreen.kt`: rows 80dp, 64dp thumbnails rendered by the Rust engine, 5dp
    radius, 16sp/13sp text, create/rename/duplicate/delete, empty-state strings.
  - `strings.xml`: non-brand labels copied from the decoded reference strings with the
    same resource names; `EditorViewModel`: `stepFrame`, `setHidden`, `toggleLayerHidden`,
    `renameProject`, `setTextContent`, `setFillColor`, `exportXml`, `exportSequence`
    (PNG + JPEG via Bitmap).
- **Release signing done:** generated a 2048-bit RSA keystore (alias `rusone`, DN
  `CN=RustOne, OU=Dev, O=RustOne, L=ID, ST=ID, C=ID`) in /tmp, set the 4 repo secrets
  `RUSONE_KEYSTORE_BASE64`, `RUSONE_KEYSTORE_PASSWORD`, `RUSONE_KEY_ALIAS`,
  `RUSONE_KEY_PASSWORD` through the GitHub REST API with a sealed box; keystore and
  passwords are not in the repo or chat (values never printed).
- **Builds:** local `cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o app/src/main/jniLibs
  build --release -p rusone-jni` exit 0; local `gradle :app:assembleRelease --no-daemon`
  (JDK 17, ANDROID_HOME=/tmp/sdk) → BUILD SUCCESSFUL, `app-release.apk` 13,599,155 B.
  CI run 52582188584 (main, commit 04c2f89) **success** (Rust tests 101 + release APK
  signed with CN=RustOne); tag v0.4.0 run 52583225941 **success**.
  Release https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.4.0 :
  `app-release.apk` 13,582,323 B, SHA-256
  `5852be6a4a2b946c210234d9bcda55bd1e66fb4d4837f686dbbc93707dcfc45f` (matches
  `apk.sha256`), `apksigner` Verifies, v2 true, cert CN=RustOne (cert SHA-256
  `018d1f8824b6dcacfd6674d89f93bfdf5e7bf7288eee0613241b24da9eda948c`), 3 ABIs, all
  `.so` 16 KB aligned (`zipalign -c -P 16` OK).
- **FITUR counter:** JALAN 38, SEBAGIAN 13, BELUM DITES 11, BELUM 3, BLOCKED 1 →
  **38/66 = 57.6% JALAN** (row 44 84/315, row 64 BELUM→SEBAGIAN, row 66 SEBAGIAN→JALAN).
- **Still open:** rows 49, 53–62 (never run on a device/emulator — no /dev/kvm);
  wgpu/GPU shader pipeline (46); 231 effects; video/audio import (51, 52); release
  package export; select bar/multi-select/group; 15 of the 25 reference fragments not
  built; visual parity unverified. Old chat token still needs revoking by the user.

## Session 7 (2026-12-29) — primary XAPK verification + doc audit (no engine code change)

- **Primary XAPK obtained and verified.** `wget https://files.catbox.moe/lmvd71.zip` →
  111,617,428 B, sha256 `64ba044ae1e056fb3032027421dc30fc3af7a87f0eb835f1bbb0044d03b1439b`.
  `manifest.json`: versionName **5.0.273.1028433**, versionCode 1028433. `base.apk`
  157,356,721 B, SHA-256 `91d409e4e5c2e4232f0274afecdcea32c8cce212523b446b16247260677e36d1`
  = manifest value. Details in `docs/REFERENCE_SOURCES.md` row 7.
- **Tools prepared in /tmp (not in repo):** Temurin JDK 17 (`api.adoptium.net`, 193 MB),
  apktool 2.11.1 jar (24.5 MB, `apktool --version` → `2.11.1`). `apktool d -f -s base.apk`
  exit 0. No aapt/apksigner needed for this step.
- **Asset comparison (primary vs repo):**
  - effects: 320 entries = 315 effect XML + `presets/ resource/ textures/ thumb testimg.webp`;
    catalogue 315/315, 0 missing on either side.
  - shapes: 20/20, 0 missing on either side.
  - `assets/effects/presets`: 13 files; byte-identical to the community copy.
  - `assets/shaders`: **26** files (21 `.frag`, 5 `.vert`), not 16 as the brief expected.
    Repo does not use them (CPU renderer; row 46 BELUM).
- **UI primary data:** 467 layout files (443 in `res/layout`), 3,326 strings, 1,224
  dimens decoded. Concrete values now in `UI_REFERENCE.md`: editor background
  `#ff191b27`, select bar `#ff00ffa8`, navBar 42dp, select bar 42dp, play/info bars
  46dp, timeline 280dp, panel 200dp, add button 73dp, add popup 251dp, timeline row
  28dp, header 70dp, trim grip 30dp, 100dp/s time scale, project row 80dp / thumb
  64dp, blend cell 60x80dp, 25 editor fragments (animation curve, move transform,
  colour & fill, border & shadow, effects, camera, speed, text, live shape,
  drawing, points, volume, …), export strings (Video, GIF, PNG/JPEG sequence,
  XML embedded, project package).
- **Gap audit vs earlier reports/history** (see below) — README and UI_REFERENCE had
  stale numbers; fixed. No status in FITUR.md changed (counter still JALAN 37,
  SEBAGIAN 13, BELUM DITES 11, BELUM 4, BLOCKED 1 → **37/66 = 56.1% JALAN**).
- **Gap list:**
  1. README said 89 tests / 53 of 315 effects / v0.2.0 / “TTF fonts not implemented”
     — stale after sessions 5–6 (99 tests, 65/315, v0.3.1, TTF done). Fixed.
  2. UI_REFERENCE said “Graph editor: not built | BELUM”, “19 built-in shapes”,
     “uncompiled” — stale vs sessions 3–4 (Graph tab exists, engine tested; 20 shapes;
     compiled in CI). Rewritten with primary data.
  3. CHANGELOG had two “0.2.0” entries (session 2 no-APK section and session 4) — the
     session 2 entry is an internal engine-only milestone, left as history to avoid
     rewriting past records; the later 0.2.0 is the released version.
  4. Brief expected 16 shaders in the APK; real count is 26 (21 frag + 5 vert).
  5. Brief expected base.apk hash match — confirmed.
  6. Session 7 brief’s docs audit found `CLONE_VERIFICATION.md` header still said 98
     tests (now 99). Fixed.
  7. Previous claim “reference APK not obtainable” is no longer true; the original
     XAPK is now accessible from catbox. Row 8 stays BLOCKED only because no project
     exported by the real app exists (no device/emulator run) — reason updated.
- **Security scan:** `grep -RInE "ghp_|github_pat_|AKIA|sk-|token"` over the repo
  (excluding `.git`, `reference/`) found only PROGRESS.md mentions of the pattern
  `ghp_` describing the earlier redaction; no credential value in working tree.
  `git log --all -S 'ghp_'` shows commits 2ed5ebc and 881d226 because PROGRESS.md text
  mentions the literal `ghp_` — the earlier history rewrite still holds. Reminder:
  the user must revoke the old token that was pasted in chat.
- **Secrets:** `GITHUB_TOKEN` SET; `RUSONE_KEYSTORE_BASE64`, `RUSONE_KEYSTORE_PASSWORD`,
  `RUSONE_KEY_ALIAS`, `RUSONE_KEY_PASSWORD` MISSING → release signing still BLOCKED.
- Rust test re-run in this session: result in `TEST_REPORT.md` §11 / CI.

## Session 6 (2026-12-28) — 7 shader-ported effects, v0.3.1

- `effects.rs`: `solidcolor`, `solidmatte`, `rgb-gamma`, `rgbsep`, `offset`,
  `replacecolor`, `spotcolor` ported from `reference/am-docs/decompiled_apk/assets/effects/`
  shaders → **65 of 315** effects (37 exact + 27 approx + `lift`). Helpers `pvec2`,
  `set_straight`, `yuv_from_rgb`, `rgb_from_yuv`.
- Test `session6_shader_port_effects_do_the_expected_pixel_math`; `cargo test --workspace`
  → **99 passed, 0 failed** (57 core + 42 render).
- FITUR.md counter unchanged: JALAN 37, SEBAGIAN 13, BELUM DITES 11, BELUM 4, BLOCKED 1
  (**37/66 = 56.1% JALAN**); row 44 stays SEBAGIAN (65/315).
- Version 0.3.1 (versionCode 4).
- Known limits: `solidmatte` `screenSpace` not modelled; `offset` wrap uses clamped
  bilinear at the seam; `rgbsep`/`replacecolor` follow the shader's premultiplied algebra
  literally.
- Still open (unchanged): wgpu (46), video/audio import & audio track (51, 52, 49 audio),
  250 effects, Android device run (49, 53–62), release keystore signing, reference APK
  import (8), HSL blend-mode shaders, font families beyond Lato/Archivo.

## Session 5 (2026-12-28, continuation) — engine batch: TTF, nested scene, camera, masks, decorations, media fill, shapes

- Secrets: no change (`GITHUB_TOKEN` SET, `RUSONE_*` MISSING → release signing still BLOCKED);
  no android tooling in this VM → device rows stay BELUM DITES.
- Engine (`cargo test --workspace --manifest-path engine/Cargo.toml` → **98 passed, 0 failed**:
  57 core + 41 render; was 89):
  - Real TrueType text: `ab_glyph` + bundled OFL fonts `Lato-Regular.ttf` (656,568 B) and
    `ArchivoBlack-Regular.ttf` (90,988 B) under `engine/crates/rusone-render/assets/fonts/`
    with their OFL licence files; `font::ttf_text_mask` rasterises anti-aliased glyphs,
    wrap/align, family chosen from the `font` descriptor; rendered through the layer
    matrix as an alpha mask (`composite_mask`).
  - Nested `<embedScene>` rendered recursively (nested scene at its own size, centred on
    the layer origin, composited through the layer matrix, report merged, depth limit 6).
  - Camera layer: inverse camera transform drives the 2D view matrix of every layer
    (perspective/FOV/DOF/fog NOT applied — UNVERIFIED).
  - Media fill: `<fillImage value>` parsed/written; `assets.rs` decodes PNG and loads scene
    media relative to the XML; `render_frame_with_assets` samples the image into the shape
    bbox; CLI `render`/`gif` load assets; missing asset warns and falls back to fill colour.
  - Decorations rendered: border / path-stroke (supersampled distance-to-edge coverage,
    inside/outside/centered), shadow / glow (mask offset, blur, hardness falloff, colour ×
    opacity, composited behind the layer); `enabled=false` respected.
  - Shape templates: `stamp` (perforation notches from `stamp.xml` script) and `testshape`
    (V notch from `testshape.xml`) → all 20 catalogue templates.
  - Effects: +`maskblur`, `mattechoke`, `glow`, `inner-glow`, `shadow`; shared `showMask`
    and `maskToLayer` params in `effects::apply` → **58 of 315** (30 exact + 27 approx +
    `lift`). 257 remain and are reported in `unimplemented_effects`.
  - Blend modes: `soft-overlay`, `soft-light`, `vivid-light` ported exactly from the
    reference GLSL shaders in `reference/am-docs/decompiled_apk/assets/effects/`.
  - Ops: `moveKeyframe` (single track or `transformAll`), `setParent` (cycle-safe); summary
    JSON adds `template`, `shapeParams`, `parent`; Inspector/Timeline use them.
- Android (compiled only, never run): preview pinch/pan zoom; timeline drag of keyframe
  markers and layer-bar edges (resize); parent picker; shape-parameter sliders.
- Checks: corpus 19/19 parses; CLI roundtrip 3970 B, PNG 34,477 B, GIF 66,371 B.
- FITUR.md counter: JALAN 37, SEBAGIAN 13, BELUM DITES 11, BELUM 4, BLOCKED 1 →
  **37/66 = 56.1% JALAN** (engine-level features count; Android UI rows remain BELUM DITES).
- Version bumped to 0.3.0 (versionCode 3). Commit `5fef36a` pushed to `main` (run
  52354537477 success) and tagged `v0.3.0` (run 52354569333 success). Release
  https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.3.0 : `app-debug.apk`
  15,749,280 B, SHA-256 `e1b46d4d0e8fdf07f7e069c187ecb3ee25d1b3c34387cc6d760dd4d3dd9f33c4`
  (matches `apk.sha256`); `apksigner` Verifies, v2 true, cert CN=Android Debug (SHA-256
  `b3dbd72e9064311a8c6514ccfc7d39e50a2b40f2b23914adbecd064e047176cd`); 3 ABIs, all
  `librusone_jni.so` data offsets 16 KB aligned; classes.dex…classes6.dex. Still
  debug-signed (no `RUSONE_*` secrets) and never run on a device.
- Still open: wgpu (46), video/audio import & audio track (51, 52, 49 audio), 257 effects,
  HSL blend-mode exact formulas, effect-mask formula verification, JPEG/media fill modes,
  Android device run (49, 53–62), release keystore signing, reference APK import (8).

## Session 4 (2026-12-28, continuation) — engine features + MP4 code

- Secrets re-check (values never printed): `GITHUB_TOKEN` SET (40 chars);
  `RUSONE_KEYSTORE_BASE64`, `RUSONE_KEYSTORE_PASSWORD`, `RUSONE_KEY_ALIAS`,
  `RUSONE_KEY_PASSWORD` → MISSING. → `BLOCKED: keystore rilis belum tersedia`; no
  release-signed APK is claimed. No token/credential found in repo files or history
  (`git grep` negative; `git log --all -S 'ghp_'` only shows the redaction commit text).
  No adb/emulator/JDK/Android SDK in this VM → on-device run stays BELUM DITES.
- Engine (Rust, `cargo test --workspace` → **89 passed, 0 failed**: 55 core + 34 render;
  was 83):
  - Clipping masks: `clippingMask="true"` layer clips the composite below (alpha multiply,
    zeroed RGB when fully clipped), layer itself not drawn; `setClippingMask` op.
  - Mask/clipping-mask/exclude blend modes verified at render level.
  - Speed map: `Element::local_time` remaps time by the normalised integral of speed;
    single `speed` attr parsed/written; `setSpeed` op.
  - Graph editor engine: `setKeyframeEasing` op, `eval::track_json`, JNI `nativeTrackJson`.
  - 18 more effects → **53 of 315** (28 exact + 24 approximate + `lift`): satvib, channelmap,
    channelmaphsv, dissolve, wipe, wipe2, dblur, boxblur3, feather, flicker, flicker2,
    blink, blink2, transform, colorhot, colorhot2, flip, noise.
  - Reference corpus re-check: 13/13 presets + 6/6 community scenes parse; CLI roundtrip,
    PNG and GIF output unchanged (37,332 B PNG, 71,626 B GIF).
- Android (compiled only; never run): `engine/Mp4Exporter.kt` (MediaCodec H.264 +
  MediaMuxer, RGBA→I420, EOS drain), `EditorViewModel.exportMp4`, "Export MP4" button,
  Graph tab (draggable Bezier handles + presets, wired to `setKeyframeEasing`), Inspector
  speed field, clipping-mask toggles, more blend-mode buttons. Version bumped to 0.2.0
  (versionCode 2).
- CI run 52332179005 (push a84e01a, before the doc/version commit) **success**: jobs
  161853807436 (`Rust engine tests`) and 161854093589 (`Build and sign APK`); artifact
  `rusone-motion-apk` 10,170,886 B. This proves the new Kotlin compiles into the APK;
  it does NOT prove MP4 export works (never executed).
- Docs + version commit 2ed5ebc → runs 52334374473 (push main) and 52334375403 (tag v0.2.0)
  both **success**. Release https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.2.0
  with `app-debug.apk` 13,100,140 B, SHA-256
  `6f5c47218224c626ecfb65ecbebd1cdaa3396e1b580117896124de205694e03c`; `apksigner`
  (CI artifact): Verifies, v2 true, cert CN=Android Debug; 3 ABIs (64-bit `p_align` 16384);
  CI rust-tests-log: 55 + 34 passed. Still debug-signed (no `RUSONE_*` secrets).
- FITUR.md counter: JALAN 33, SEBAGIAN 16, BELUM DITES 11, BELUM 5, BLOCKED 1 →
  **33/66 = 50.0% JALAN**.
- Still open: signing keystore secrets; device/emulator run (rows 49, 53–62); reference APK
  (row 8); wgpu/GPU, TTF fonts, video/audio import, remaining 262 effects, effect-based
  masks, UI parity.

## Session 3 (2026-12-28, continuation) — GitHub unblocked

- Langkah 0 re-check: `GITHUB_TOKEN` **SET** (40 chars, Freebuff project secret).
  `GET /user` → 200, login `Rafflie-CH`, scopes `repo, workflow, write:packages`.
  Signing secrets `RUSONE_KEYSTORE_BASE64`, `RUSONE_KEYSTORE_PASSWORD`, `RUSONE_KEY_ALIAS`,
  `RUSONE_KEY_PASSWORD` → MISSING. `GH_TOKEN` → MISSING.
- Security: `AGENTS.md` contained the token pasted in the chat in commit 1949851.
  Redacted the file and rewrote history (`git filter-branch`); `git log --all -S 'ghp_'`
  is now empty. Nothing with the token was pushed.
- Created public repo https://github.com/Rafflie-CH/rustone-motion (HTTP 201).
  Pushed 4 commits to `main` (first push failed nothing; token passed only through an
  env-reading credential helper, never in a URL or file).
- CI run 52308006019: rust-tests passed, build-apk failed (`cargo-ndk`: no Cargo.toml at
  repo root). Fix: `working-directory: engine` for the cargo-ndk step. Also changed the
  workflow so that, without `RUSONE_KEYSTORE_BASE64`, it builds the debug APK (debug-key
  signed) instead of an unsigned release APK that would fail `apksigner verify`.
- CI run 52308507366: **success** (both jobs). Tag `v0.1.0` → run 52309414449 success →
  Release https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.1.0
  with `app-debug.apk` (12,982,384 B) and `apk.sha256`.
- APK checks: `apksigner verify` → Verifies, v2 true, cert CN=Android Debug;
  SHA-256 `889031526621303188e113125fd1c7a6b40183be532fe451effd0e6e66e87a62` (matches
  recomputed hash); ABIs arm64-v8a, armeabi-v7a, x86_64; 64-bit `.so` p_align 16384.
- FITUR.md counter: JALAN 31, SEBAGIAN 16, BELUM DITES 10, BELUM 8, BLOCKED 1 → **31/66 = 47.0% JALAN**.
  Row 65 CI → JALAN; row 66 APK/Release → SEBAGIAN (debug-signed only, not run on device).
- Still open: signing keystore secrets; install/launch on device or emulator (rows 53–62);
  reference APK download (row 8, 403); wgpu, MP4/MediaCodec, masks, graph editor, TTF, 280 effects.

## Session 2 (2026-12-28, continuation)

- Langkah 0 check: `GITHUB_TOKEN` / `GH_TOKEN` **not set** → `BLOCKED: GITHUB_TOKEN tidak ditemukan`.
  No repo was created, nothing was pushed, CI was not run, no APK, no Release. Toolchain
  unchanged: git, cargo, rustc present; java, javac, gradle, adb, apksigner, sdkmanager
  missing.
- Continued with the token-independent work (section 3 of the brief):
  - 25 more CPU effect ids → **35 of 315** implemented (24 exact + 10 approximate + lift).
    `effects::apply` now gets element-local time and duration (for `fade`).
  - Animated GIF export (pure-Rust GIF89a + LZW): `gif.rs`, `render_gif`, JNI
    `nativeRenderGif`, CLI `rusone gif`, Kotlin `Export GIF` button (uncompiled).
  - `cargo test --workspace`: **83 passed, 0 failed** (53 core + 30 render).
  - `rusone gif examples/demo.xml examples/demo.gif 10 270 480` → 71,626 bytes; Pillow
    decoded it: 270x480, 20 frames, 100 ms/frame, infinite loop.
- Progress from FITUR.md: **30/66 JALAN = 45.5%**.
- Still BLOCKED: GitHub (token missing), APK build (no local JDK/SDK; CI not runnable
  without push), reference APK download (403).

## Current stage

Tahap 1 (Foundation) is partially done for the **engine**: repository code exists, Rust
engine builds and passes tests, CLI renders real PNG frames. Android APK, signing,
GitHub repository, CI run and Release are **BLOCKED** (see blockers). Tahap 2–6 are
started only at engine level; UI is written but uncompiled.

Progress from FITUR.md: see the counter at the end of FITUR.md.

## Environment and access verification (Langkah 0)

| Pemeriksaan | Status | Bukti | Catatan |
|---|---|---|---|
| Terminal | OK | `run_terminal_command` works; Ubuntu container, 2 vCPU, 4 GB RAM, 8 GB disk | |
| Internet | OK | `curl https://api.github.com` → 200, `https://github.com` → 200, crates.io index reachable (cargo downloaded deps) | |
| APK download | FAIL | `curl -sS -I -L "https://d.apkpure.com/b/XAPK/com.alightcreative.motion?version=latest"` → `HTTP/2 403`, `cf-mitigated: challenge`; with Android UA and `.../APK/...` variant also 403. apkpure.net, apkpure.com, apkmirror → 403. apkcombo.com download page is JS-rendered (static HTML has no `.apk`/`.xapk` link). | BLOCKED |
| APK analysis | PARTIAL | Cloned two community repos with a decompiled APK tree (`reference/am-docs/decompiled_apk`: 348 xml + 369 webp assets; manifest + apktool.yml). | No direct APK signature/install test possible. |
| Logo download | OK | `curl -o reference/logo.jpg` → http 200, 880,447 bytes, `file`: JPEG 2560x2560 | Used as visual reference only. |
| Git | OK (local) | `git` 2.x present; local commits possible. No global git config existed. | |
| GitHub authentication | BLOCKED | Session 2 re-check: `GITHUB_TOKEN=MISSING`, `GH_TOKEN=MISSING`; signing secrets also missing. No `gh` CLI, no `~/.ssh`. The PAT pasted in the chat is not used (rule: never put a key in a command/file/reply; it must be saved as a Freebuff project secret). | Waiting for `GITHUB_TOKEN` project secret. |
| Repository creation | BELUM | Needs GitHub auth. | |
| Git push | BELUM | Needs GitHub auth. | |
| GitHub Actions | BELUM DITES | Workflow written (`.github/workflows/android.yml`), never executed. | |
| Artifact download | BELUM DITES | No Actions run yet. | |
| Android build tools | MISSING | `java`, `javac`, `gradle`, `aapt`, `apksigner`, `adb` not found; no `ANDROID_HOME`/`ANDROID_SDK_ROOT`; `/opt` empty. `env | grep -i android` → nothing. | APK cannot be built in this VM. |
| Rust toolchain | OK | Installed via rustup on 2026-12-28: `rustc 1.101.0 (4fe83d837 2026-12-22)`, `cargo 1.101.0 (6b5fa479c 2026-12-16)`. | Host only; Android targets not installed here. |
| JDK | MISSING | `java -version` → command not found. | |

## Done this session

- Cloned and studied reference sources (`docs/REFERENCE_SOURCES.md`).
- Generated catalogues from the decompiled reference assets via `tools/extract_catalog.py`:
  315 effects, 20 shapes → `engine/crates/rusone-core/data/{effect,shape}_catalog.json`.
- Rust workspace `engine/` with crates `rusone-core`, `rusone-render`, `rusone-jni`, `rusone-cli`.
- `rusone-core`: color, values, easing (linear, cubic bezier with Newton+bisection,
  bounce, elasticStep, step, cyclic, reversed), keyframes/tracks, transform + 2D matrix,
  29 blend modes, scene model, scene XML reader/writer with lossless unknown-attribute
  preservation, eval helpers, JSON edit operations.
- `rusone-render`: CPU renderer — 18 shape templates + fallbacks, 5x7 bitmap font text,
  gradients (linear/radial/sweep), 4x4 supersampled polygon fill, opacity, blend modes,
  Copy Background (`lift`), 9 effects + 1 approximate, PNG encoder.
- `rusone-jni`: JNI facade (`nativeVersion`, `nativeNewProject`, `nativeApplyEdits`,
  `nativeNormalizeSceneXml`, `nativeSceneSummary`, `nativeSceneSummaryAt`,
  `nativeCatalogJson`, `nativeRenderFrame`, `nativeRenderPng`, `nativeRenderReportJson`)
  with Java exception mapping and panic guard. Builds to `librusone_jni.so` on host.
- `rusone-cli`: `info`, `roundtrip`, `render`, `catalog`.
- Reference corpus check: all 13 real preset XML files from the decompiled reference APK and 6/6 community example scenes parse with `rusone info` (after relaxing the keyframe-order rule that real files break).
- Demo: `examples/demo.xml` (5 layers, keyframes, 2 effects) → round-trip OK, three PNGs
  rendered (`examples/render_0000.png`, `render_1000.png`, `render_2000.png`), viewed.
- Android app sources (Gradle + Compose + JNI bridge + ProjectStore + EditorViewModel +
  Dashboard + Editor with preview/timeline/inspector/effects tabs) and CI workflow written.
- Docs: README, FITUR, UI_REFERENCE, ARCHITECTURE, PROJECT_FORMAT, CLONE_VERIFICATION,
  TEST_REPORT, CHANGELOG.

## Not started / partial

- Gradle build of the app (unverified), APK signing, instrumentation tests.
- wgpu GPU renderer (stack requires wgpu; only CPU renderer exists now).
- MediaCodec/MediaMuxer pipeline: video/audio import, MP4 and GIF export.
- 305 of 315 effects, exact effect parameter semantics, shader system.
- Masks (clippingMask attribute is parsed and preserved but not rendered), drawing
  tool UI, camera rendering, nested scene rendering, real fonts.
- Undo/redo granularity (coalescing slider drags into one undo step).

## Blockers

### Blocker 1: Reference APK download — LIFTED 2026-12-29 (session 7)
- **Description (historical):** `https://d.apkpure.com/b/XAPK/com.alightcreative.motion?version=latest` and mirrors returned HTTP 403 Cloudflare challenge; apkcombo download needs JS.
- **Resolution:** the user supplied `https://files.catbox.moe/lmvd71.zip`; downloaded and verified in session 7 (original XAPK 5.0.273.1028433, `base.apk` SHA-256 `91d409e4…` matches `manifest.json`). Assets compared (315/315 effects, 20/20 shapes, 26 shaders) and UI layout XML decoded with apktool 2.11.1. See `docs/REFERENCE_SOURCES.md` row 7 and `UI_REFERENCE.md`.
- **Remaining gap:** a project exported by the real app cannot be produced here (no device/emulator) → row 8 stays BLOCKED; screenshots/runtime UI parity still UNVERIFIED.

### Blocker 2: No JDK / Android SDK / NDK in this VM
- **Description:** No `java`, `gradle`, `sdkmanager`, `aapt`, `apksigner`.
- **Impact:** Cannot compile the Android app, cannot run instrumentation tests, cannot produce an APK locally.
- **Mitigated by:** CI workflow builds the APK on GitHub Actions once the repo exists.

### Blocker 3: GitHub authentication not available
- **Description:** No GitHub credentials in the environment. Token pasted into chat was intentionally not used.
- **Impact:** Repository not created, no push, no CI run, no Release, no APK artifact.
- **Next action:** Save the PAT as Freebuff project secret `GITHUB_TOKEN` (Settings → Project settings → Secrets), plus signing secrets `RUSONE_KEYSTORE_BASE64`, `RUSONE_KEYSTORE_PASSWORD`, `RUSONE_KEY_ALIAS`, `RUSONE_KEY_PASSWORD`.

### Blocker 4: release signing secrets — LIFTED 2026-12-29 (session 8)
- **Description (historical):** `RUSONE_KEYSTORE_BASE64`, `RUSONE_KEYSTORE_PASSWORD`, `RUSONE_KEY_ALIAS`, `RUSONE_KEY_PASSWORD` were not set, so releases were debug-signed.
- **Resolution:** session 8 generated a release keystore in /tmp and set all four repo secrets through the GitHub REST API; CI built and signed `app-release.apk` (CN=RustOne) for v0.4.0 (run 52583225941).
- **Remaining gap:** the APK has still not been installed or launched on a device; that is tracked under rows 49 and 53–62.

### Blocker 2 (update 2026-12-29, session 8): toolchain can be installed in /tmp
- JDK 17, Gradle 8.11.1, Android SDK 36, NDK r28c, cargo-ndk, Rust Android targets were installed in /tmp in session 8, so local `assembleRelease` works. No `/dev/kvm` exists, so no emulator can run here.

## Next steps

1. Save `GITHUB_TOKEN` secret → create public repo `rustone-motion`, push, watch CI, read logs, fix build errors until the APK assembles and passes `apksigner verify`.
2. Add signing keystore secrets → tagged release `v0.1.0`.
3. Instrumentation test on emulator in CI (Android 8 / latest) once APK builds.
4. Implement MediaCodec/MediaMuxer MP4 export in Kotlin with frames from `nativeRenderFrame`.
5. Port renderer effects to wgpu shader pipeline; implement the remaining effects from the catalogue.
