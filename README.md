# RustOne Motion

**Edit Berat di HP Ringan. Ditenagai Rust.**

RustOne Motion is an Android motion-graphics / video animation app with a Rust core
engine and a Kotlin + Jetpack Compose UI. The goal is full behavioural and file-format
parity with Alight Motion. This repository is a work in progress; the exact status of
every feature is tracked in [FITUR.md](FITUR.md) and [CLONE_VERIFICATION.md](CLONE_VERIFICATION.md).

## Repository layout

```
engine/                     Rust workspace
  crates/rusone-core/       scene model, keyframes, easing, transform, blend modes,
                            effect/shape catalogues, Alight Motion scene XML read/write,
                            edit operations (JSON ops)
  crates/rusone-render/     CPU software renderer (shape rasteriser, TrueType text via
                            ab_glyph with bundled Lato / Archivo Black, nested scenes,
                            camera view, decorations, PNG media fill, 84 of 315 CPU
                            effects, PNG/GIF encoders)
  crates/rusone-jni/        JNI facade for Android (lib rusone_jni.so)
  crates/rusone-cli/        `rusone` CLI: info / roundtrip / render / catalog
app/                        Android app (Kotlin + Jetpack Compose), JNI bridge
tools/extract_catalog.py    Regenerates the effect/shape catalogues from the reference assets
examples/                   Demo project XML and rendered PNG frames
docs/                       Reference sources and notes
.github/workflows/          CI: Rust tests, Android build, signing, APK verification, release
```

## Local checks

```bash
# Rust engine tests (102 tests: 58 core + 44 render)
cargo test --workspace --manifest-path engine/Cargo.toml

# CLI end to end: inspect, round-trip and render the demo project
cd engine && cargo build --release -p rusone-cli
./target/release/rusone info ../examples/demo.xml
./target/release/rusone roundtrip ../examples/demo.xml ../examples/demo-roundtrip.xml
./target/release/rusone render ../examples/demo.xml 1000 ../examples/render_1000.png 270 480
```

The Android app needs Android SDK 36 + NDK r28 + JDK 17 and the Rust targets
`aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android`, plus
`cargo-ndk`:

```bash
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o app/src/main/jniLibs \
  build --release -p rusone-jni --manifest-path engine/Cargo.toml
gradle assembleRelease
```

CI (`.github/workflows/android.yml`) does exactly this, verifies the APK signature with
`apksigner`, records the SHA-256 and publishes a GitHub Release for `v*` tags.

## Download / repository

- Repository: https://github.com/Rafflie-CH/rustone-motion (branch `main`)
- Latest release **v0.6.0** (release-signed): https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.6.0
  (`app-release.apk`, 14,091,559 B, SHA-256 `effac1925320463cdb20744fb5ec76be06ddf8eef427922b53b616862bb2e7c4`,
  `apksigner` Verifies, v2 true, cert CN=RustOne; 3 ABIs, 16 KB aligned)
- Release v0.5.0: https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.5.0
  (13,811,199 B, SHA-256 `7333327875b32ed5908567e3d49282b620ca86bb426f442df5c786f6b2408213`)
- Release v0.4.0: https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.4.0
  (`app-release.apk`, 13,582,323 B, SHA-256 `5852be6a4a2b946c210234d9bcda55bd1e66fb4d4837f686dbbc93707dcfc45f`)
- Release v0.3.1: https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.3.1
  (`app-debug.apk`, 15,773,924 B, SHA-256 `c5f47580b713f494876015f69af943fb241fe663cbdd3477d093374315fa6658`,
  debug-signed)
- Release v0.3.0: https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.3.0
  (`app-debug.apk`, 15,749,280 B, SHA-256 `e1b46d4d0e8fdf07f7e069c187ecb3ee25d1b3c34387cc6d760dd4d3dd9f33c4`)
- Release v0.2.0: https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.2.0
  (`app-debug.apk`, 13,100,140 B, SHA-256 `6f5c47218224c626ecfb65ecbebd1cdaa3396e1b580117896124de205694e03c`)
- Release v0.1.0: https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.1.0
  (`app-debug.apk`, 12,982,384 B, SHA-256 `889031526621303188e113125fd1c7a6b40183be532fe451effd0e6e66e87a62`)
- CI: `.github/workflows/android.yml` runs Rust tests, cargo-ndk, Gradle, `apksigner`,
  SHA-256, artifact upload and Release on `v*` tags. Latest green runs:
  https://github.com/Rafflie-CH/rustone-motion/actions/runs/52712614964 (`main`,
  commit b3b91ea) and https://github.com/Rafflie-CH/rustone-motion/actions/runs/52712640851
  (`v0.6.0`); 107 Rust tests, 132/315 effects, release-signed APK built and released.

## Status in one paragraph

The Rust core (XML scene format, keyframes, easing incl. cubic bezier, transforms,
29 blend ids, 315-effect catalogue, 20-shape catalogue, editing operations) is
implemented and covered by **102 passing tests** (58 core + 44 render). The software
renderer produces real PNG frames and animated GIFs for shape and text layers with
opacity, blend modes, parenting, gradients, clipping-mask layers, speed-map retiming,
real TrueType text (Lato / Archivo Black), nested scenes, 2D camera view, PNG media
fill, decorations and **108 of 315 effects** (80 exact + 27 approximate + lift; the 24
reference `blend.*` effects read the composite below the layer) — see
`examples/render_1000.png` and `examples/demo.gif`. The Android app (dashboard, editor,
timeline, panels, effects browser, graph editor, blend grid, add popup, PNG/GIF/MP4/
PNG+JPEG sequence/XML export, JNI bridge, project storage) was rewritten in session 8
from the decoded reference resources (colours, dimens, strings) and is built as a
**release-signed** APK (`v0.6.0`, RustOne logo mipmaps, keystore secrets `RUSONE_*` set on the repo) that
passes `apksigner verify` (cert CN=RustOne) and `zipalign -c -P 16`. It has not been
installed or run on a device yet (no emulator in the VM), so the UI rows and MP4 export
stay BELUM DITES and visual parity is unverified. Still not implemented: GPU (wgpu)
rendering (row 46), video import (51), audio import/playback/export (52), 231 of 315
effects, select bar/multi-select/group, 15 of the 25 reference fragments, and full UI
parity (row 64 SEBAGIAN). The original Alight Motion XAPK 5.0.273.1028433 is verified as
a primary reference (`docs/REFERENCE_SOURCES.md` row 7). Exact status:
**38/66 JALAN = 57.6%** and **108/315 effects** in
[FITUR.md](FITUR.md). Nothing is claimed as done without evidence; see TEST_REPORT.md.
