# Changelog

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
