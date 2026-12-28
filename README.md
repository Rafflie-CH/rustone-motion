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
  crates/rusone-render/     CPU software renderer (shape rasteriser, text bitmap font,
                            CPU effects, PNG encoder)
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
# Rust engine tests (74 tests: 53 core + 21 render)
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

## Status in one paragraph

The Rust core (XML scene format, keyframes, easing incl. cubic bezier, transforms,
blend modes, 29 blend ids, 315-effect catalogue, 20-shape catalogue, editing operations)
is implemented and covered by passing tests. The software renderer produces real PNG
frames for shape and text layers with opacity, blend modes, parenting, gradients and 9
implemented effects (1 approximate) — see `examples/render_1000.png`. The Android app
code (dashboard, editor, timeline, inspector, effects browser, JNI bridge, project
storage) is written but has **not been compiled or run yet** because this machine has no
JDK/Android SDK and GitHub authentication was not available to run CI. Video/audio
decoding, MP4/GIF export, GPU (wgpu) rendering and the remaining ~305 effects are not
implemented. Nothing is claimed as done without evidence; see TEST_REPORT.md.
