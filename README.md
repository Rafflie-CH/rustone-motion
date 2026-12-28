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
                            camera view, decorations, PNG media fill, 58 CPU effects,
                            PNG/GIF encoders)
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
# Rust engine tests (98 tests: 57 core + 41 render)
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
- Release v0.1.0: https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.1.0
  (`app-debug.apk`, 12,982,384 B, SHA-256 `889031526621303188e113125fd1c7a6b40183be532fe451effd0e6e66e87a62`)
- Release v0.2.0: https://github.com/Rafflie-CH/rustone-motion/releases/tag/v0.2.0
  (`app-debug.apk`, 13,100,140 B, SHA-256 `6f5c47218224c626ecfb65ecbebd1cdaa3396e1b580117896124de205694e03c`,
  debug-signed)
- CI: `.github/workflows/android.yml` runs Rust tests, cargo-ndk, Gradle, `apksigner`,
  SHA-256, artifact upload and Release on `v*` tags. Latest green run before this doc
  commit: https://github.com/Rafflie-CH/rustone-motion/actions/runs/52332179005
  (commit a84e01a; 89 Rust tests, APK built)

## Status in one paragraph

The Rust core (XML scene format, keyframes, easing incl. cubic bezier, transforms,
blend modes, 29 blend ids, 315-effect catalogue, 20-shape catalogue, editing operations)
is implemented and covered by 89 passing tests. The software renderer produces real PNG
frames and animated GIFs for shape and text layers with opacity, blend modes, parenting,
gradients, clipping-mask layers, speed-map retiming and 53 of 315 effects (28 exact +
24 approximate + lift) — see `examples/render_1000.png` and `examples/demo.gif`. The
Android app (dashboard, editor, timeline, inspector, effects browser, graph editor,
PNG/GIF/MP4 export, JNI bridge, project storage) compiles in CI into a **debug-signed**
APK (`v0.2.0`) and passes `apksigner verify`, but has not been installed or run on a
device yet, so its UI rows and the new MP4 export stay BELUM DITES. Release-key signing
needs the `RUSONE_*` secrets. Video/audio decoding, GPU (wgpu) rendering, TTF fonts,
effect-based masks and the remaining 262 effects are not implemented. Nothing is claimed
as done without evidence; see TEST_REPORT.md.
