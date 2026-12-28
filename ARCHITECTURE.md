# Architecture

## Overview

```
┌──────────────────────────── Android app (Kotlin, Compose) ───────────────────────────┐
│ MainActivity ── DashboardScreen ── EditorScreen (preview / timeline / tabs)            │
│                       │                    │                                          │
│                EditorViewModel (StateFlow state, undo/redo XML stacks, playback)      │
│                       │  JSON edit ops     │ render requests                           │
│                ProjectStore (filesDir/projects/*.xml)                                 │
└───────────────────────┼────────────────────┼──────────────────────────────────────────┘
                        ▼                    ▼
          ┌────────── RustEngine.kt (JNI) ──────────┐
          │  external fun native*(...)               │
          └───────────────┬─────────────────────────┘
                          ▼  librusone_jni.so
        ┌──────── rusone-jni (facade, panic guard, Java exception mapping) ────────┐
        │                                                                          │
        │   rusone-core                          rusone-render                       │
        │   ├ model.rs   Scene / Element / ...   ├ shapes.rs  (template outlines)   │
        │   ├ xml.rs     AM scene XML R/W        ├ font.rs    (5x7 bitmap font)     │
        │   ├ effects.rs (36 CPU effect ids)    │
        │   ├ gif.rs     (GIF89a + LZW encoder) │
        │   ├ easing.rs  cubic bezier etc.       └ lib.rs     (rasteriser, compose, │
        │   ├ transform.rs 2D affine matrix                 PNG encoder)           │
        │   ├ blend.rs   29 modes + W3C compositing                                │
        │   ├ value.rs / color.rs                                                   │
        │   ├ catalog.rs 315 effects / 20 shapes (embedded JSON)                    │
        │   ├ eval.rs    time evaluation, summaries                                 │
        │   └ edit.rs    JSON edit operations                                       │
        └──────────────────────────────────────────────────────────────────────────┘
                          ▲
                          │ used by
                  rusone-cli (`rusone info|roundtrip|render|catalog`)
```

## Key design decisions

1. **All scene logic lives in Rust.** The Kotlin UI never edits XML. It sends JSON
   operations (`{"op":"setTransform","id":1,...}`) to `nativeApplyEdits`, which parses the
   scene, applies the op, validates it, and returns new XML. This keeps one implementation
   of the rules and makes every edit testable in `cargo test`.
2. **The scene XML is the single source of truth** in the editor state. Undo/redo stores
   previous XML documents (bounded stack of 40).
3. **Missing features are reported, not hidden.** The renderer returns a report listing
   unimplemented effects, approximate effects and warnings (for example unsupported
   fonts); the UI shows it under the preview.
4. **Errors are values.** Rust returns `Result<_, String>`; the JNI layer converts errors
   into a Java `com.rusone.motion.engine.RustEngineError` with the original message.
5. **Catalogue generated, not hand-written.** `tools/extract_catalog.py` reads the
   decompiled reference assets and writes `effect_catalog.json` / `shape_catalog.json`,
   embedded with `include_str!`.

## Renderer (`rusone-render`)

Per frame at time `t` (ms):

1. Fill canvas with `scene.bgcolor` (straight-alpha RGBA float buffer).
2. Resolve visible elements in z-order (`startTime <= t <= endTime`, not hidden).
3. Evaluate transform tracks at the element's normalised local time
   `(t - startTime) / (endTime - startTime)`, remapped by the layer speed / `<speedMap>`
   (normalised integral of the speed curve); compose parent matrices recursively
   (memoised, cycle-safe); scale the matrix from canvas pixels to output pixels.
4. Build content:
   - Shape: parameters = template defaults from catalogue + evaluated `<property>` tracks;
     outline from `shapes::paths`; colour from `fillColor` or `gradient`.
   - Text: glyph rectangles from the built-in bitmap font.
   - Drawing: stroke segment quads.
5. Rasterise into a layer: 4x4 supersampling, pixels mapped through the inverse matrix to
   local space, even-odd inside test; colour evaluated at the pixel centre.
6. Clipping mask: when `clippingMask="true"`, the layer is not drawn; its coverage
   multiplies the alpha of the composite already painted below (RGB zeroed when clipped
   out).
7. Apply the effect stack. `lift` as first effect = Copy Background: layer starts as a
   copy of the composite below, alpha multiplied by the layer's coverage mask. Other
effects run on the layer buffer (`effects::apply(id, params, layer, out_w, time_ms,
   local_t, dur_ms)`; time-relative effects such as `fade` use the element-local time).
   Implemented: 28 exact + 24 approximate ids (see `FITUR.md` row 44).
8. Composite layer over the canvas with `opacity` and `blendMode` using W3C source-over
   with blend function. `mask`, `clipping-mask` and `exclude` restrict alpha only.

Output: `Frame { width, height, rgba: Vec<u8> }`, `Frame::to_png()`.

## Threading

- JNI calls are synchronous from Kotlin; `EditorViewModel` runs them on
  `Dispatchers.Default` and cancels/restarts preview jobs.
- No global mutable state in Rust; each call parses the XML it receives.

## Export

- PNG: `render_png` → `Frame::to_png()` (png crate).
- GIF: `render_gif(scene, fps, w, h)` renders every frame at `fps` and encodes an animated
  GIF89a in pure Rust (`gif.rs`: 6x6x6 colour cube + transparent index, LZW with 9–12 bit
  codes, disposal 2, NETSCAPE2.0 infinite loop, delay = round(100/fps) centiseconds).
- MP4: `app/.../engine/Mp4Exporter.kt` — `RustEngine.renderFrame` (RGBA) per frame on
  `Dispatchers.IO` → RGBA→I420 conversion (BT.601 limited range, even-size padding) →
  MediaCodec H.264 (`COLOR_FormatYUV420Flexible` input Image) → MediaMuxer MP4. Written
  and compiled in CI, but never executed on a device yet (BELUM DITES). No audio track.
- Graph editor: `EditorViewModel.trackKeyframes` → JNI `nativeTrackJson` →
  `eval::track_json`; edits go back through the `setKeyframeEasing` op. The UI draws the
  cubic Bezier curve and lets the user drag the two control points.

## Not in this architecture yet

- wgpu GPU renderer and shader pipeline (required by the project stack; not implemented).
- Video/audio decode and import (required; not implemented).
- Real font rasterisation (TrueType / Google Fonts).
- Effect-based masks (`maskblur`, `showMask`, `maskToLayer`), camera, nested scene
  rendering.
