def sub(f, pairs):
    s = open(f).read()
    for a, b in pairs:
        assert a in s, (f, a[:80])
        s = s.replace(a, b, 1)
    open(f, "w").write(s)

# ---------------- FITUR.md ----------------
sub("FITUR.md", [
("| 44 | Effect execution in renderer | SEBAGIAN | 9 implemented + `lift` (special) + 1 approximate: gaussianblur, brightcont2, invert, exposure, mosaic, pixelate, sharpen, noise3, vignette, softglow (approx), lift | T-core effects tests + render tests | **11 of 315**. Remaining 304 are reported by the renderer in `unimplemented_effects` (never silently ignored) |",
 "| 44 | Effect execution in renderer | SEBAGIAN | **24 exact** (gaussianblur, boxblur, boxblur2, fastboxblur, brightcont, brightcont2, invert, exposure, mosaic, pixelate, sharpen, unsharpmask, noise3, vignette, coloradj, hueshift, threshold, fade, lumakey, chromakey, highlightshadow, wavewarp, swirl, zoomblur) + `lift` (special) + **10 approximate** (softglow, colortemperature, colortune, colorbalance, colortint, colorize, palettemap, mirror, tile, findedges) | T-core `every_implemented_effect_runs_with_defaults` (each id exists in the catalogue and runs with catalogue defaults), `color_and_matte_effects_do_the_expected_pixel_math`, `geometric_effects_move_pixels`, render tests | **35 of 315**. Remaining 280 are reported in `unimplemented_effects` (never silently ignored). Parameter ids/types/defaults come from the embedded catalogue; exact reference formulas for the 10 approximate effects are UNVERIFIED |"),
("| 50 | GIF export | BELUM | — | — | |",
 "| 50 | GIF export | JALAN (engine) | `rusone-render/src/gif.rs` (pure-Rust GIF89a: 216-colour cube, LZW, disposal 2, NETSCAPE loop), `render_gif`, JNI `nativeRenderGif`, CLI `gif` | T-core 3 gif tests + `gif_export_produces_animated_gif` (10 frames at 10 fps); T-cli `rusone gif examples/demo.xml examples/demo.gif 10 270 480` → 71,626 bytes; Pillow decodes it: GIF 270x480, 20 frames, 100 ms, loop 0, frames differ (33k–56k px vs frame 0) | Android \"Export GIF\" button BELUM DITES (never compiled). Exact AM palette/dither behaviour UNVERIFIED |"),
("| 47 | PNG frame export | JALAN (engine) | `render_png` | T-core `png_output_has_valid_signature_and_size`, T-cli `render` → 3 real PNGs | Android \"Export PNG\" button BELUM DITES |",
 "| 47 | PNG frame export | JALAN (engine) | `render_png` | T-core `png_output_has_valid_signature_and_size`, T-cli `render` → 3 real PNGs | Android \"Export PNG\" button BELUM DITES |"),
("""Total tracked rows: 66.
- **JALAN: 29** — rows 1, 2, 3, 4, 5, 6, 7, 9, 16, 17, 19, 20, 21, 22, 24, 27, 28, 29, 30, 31, 35, 37, 38, 41, 42, 43, 45, 47, 48
- **SEBAGIAN: 15** — rows 10, 11, 12, 13, 14, 15, 18, 23, 26, 32, 33, 36, 40, 44, 63
- **BELUM DITES: 11** — rows 53–62 (Android UI/app rows), 65 (CI workflow)
- **BELUM: 9** — rows 25, 34, 39, 46, 49, 50, 51, 52, 64
- **BLOCKED: 2** — rows 8, 66

29 + 15 + 11 + 9 + 2 = 66. Progress: **29/66 = 43.9% JALAN** (engine-level features count
as JALAN only where a passing test or CLI run exists; all Android UI rows are BELUM DITES
until the app is actually built and run).""",
 """Total tracked rows: 66.
- **JALAN: 30** — rows 1, 2, 3, 4, 5, 6, 7, 9, 16, 17, 19, 20, 21, 22, 24, 27, 28, 29, 30, 31, 35, 37, 38, 41, 42, 43, 45, 47, 48, 50
- **SEBAGIAN: 15** — rows 10, 11, 12, 13, 14, 15, 18, 23, 26, 32, 33, 36, 40, 44, 63
- **BELUM DITES: 11** — rows 53–62 (Android UI/app rows), 65 (CI workflow)
- **BELUM: 8** — rows 25, 34, 39, 46, 49, 51, 52, 64
- **BLOCKED: 2** — rows 8, 66

30 + 15 + 11 + 8 + 2 = 66. Progress: **30/66 = 45.5% JALAN** (engine-level features count
as JALAN only where a passing test or CLI run exists; all Android UI rows are BELUM DITES
until the app is actually built and run). Session 2: GIF export row 50 moved BELUM → JALAN (engine)."""),
])

# ---------------- CLONE_VERIFICATION.md ----------------
sub("CLONE_VERIFICATION.md", [
("| 9 | Effects | ✅ 315 in catalogue | 11 of 315 render | ✅ browser code | 11 implemented | ✅ tests | SEBAGIAN |",
 "| 9 | Effects | ✅ 315 in catalogue | 35 of 315 render (24 exact + 10 approx + lift) | ✅ browser code | 35 implemented | ✅ tests (catalogue default run + pixel math) | SEBAGIAN |"),
("| 12 | Export GIF | ✅ | ❌ | ❌ | ❌ | ❌ | BELUM |",
 "| 12 | Export GIF | ✅ | ✅ engine (GIF89a, 216 colours) | ✅ code (Export GIF button) | ✅ | ✅ 4 tests + Pillow decode of CLI output (20 frames, 100 ms, loop 0) | JALAN engine / UI BELUM DITES |"),
("| Effects: add, set param, output changes | pixel change | blur spreads alpha, brightness test, edit ops test | ✅ engine | JALAN engine / UI BELUM DITES |",
 "| Effects: add, set param, output changes | pixel change | blur spreads alpha, brightness test, edit ops test; 35 ids run with catalogue defaults | ✅ engine | JALAN engine / UI BELUM DITES |\n| Effects: fade in/out by element time | alpha ramp | `fade_effect_uses_element_local_time`: 0 / 0.5 / 1 at 0 / 250 / 500 ms | ✅ engine | JALAN engine |\n| Export GIF | playable animation | `gif_export_produces_animated_gif`, CLI → `examples/demo.gif`, Pillow decoded 20 frames | ✅ engine | JALAN engine / UI BELUM DITES |"),
])

# ---------------- UI_REFERENCE.md ----------------
sub("UI_REFERENCE.md", [
("| Export dialog | format, resolution, frame rate, quality | PNG export at export size; format/fps/quality dialog not built | SEBAGIAN (engine PNG ready) |",
 "| Export dialog | format, resolution, frame rate, quality | PNG export at export size + animated GIF export at the project fps; format/fps/quality dialog and MP4 not built | SEBAGIAN (engine PNG + GIF ready) |"),
])

# ---------------- ARCHITECTURE.md ----------------
sub("ARCHITECTURE.md", [
("        │   ├ effects.rs (CPU effects)         │\n        │   └ lib.rs     (rasteriser, compose, │",
 "        │   ├ effects.rs (36 CPU effect ids)    │\n        │   ├ gif.rs     (GIF89a + LZW encoder) │\n        │   └ lib.rs     (rasteriser, compose, │"),
("6. Apply the effect stack. `lift` as first effect = Copy Background: layer starts as a\n   copy of the composite below, alpha multiplied by the layer's coverage mask. Other\neffects run on the layer buffer.",
 "6. Apply the effect stack. `lift` as first effect = Copy Background: layer starts as a\n   copy of the composite below, alpha multiplied by the layer's coverage mask. Other\neffects run on the layer buffer (`effects::apply(id, params, layer, out_w, time_ms,\n   local_t, dur_ms)`; time-relative effects such as `fade` use the element-local time).\n   Implemented: 24 exact + 10 approximate ids (see `FITUR.md` row 44)."),
("- No global mutable state in Rust; each call parses the XML it receives.",
 "- No global mutable state in Rust; each call parses the XML it receives.\n\n## Export\n\n- PNG: `render_png` → `Frame::to_png()` (png crate).\n- GIF: `render_gif(scene, fps, w, h)` renders every frame at `fps` and encodes an animated\n  GIF89a in pure Rust (`gif.rs`: 6x6x6 colour cube + transparent index, LZW with 9–12 bit\n  codes, disposal 2, NETSCAPE2.0 infinite loop, delay = round(100/fps) centiseconds).\n- MP4 (MediaCodec/MediaMuxer): not implemented."),
])

# ---------------- CHANGELOG.md ----------------
s = open("CHANGELOG.md").read()
s = s.replace("# Changelog\n", """# Changelog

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
""", 1)
open("CHANGELOG.md", "w").write(s)

# ---------------- TEST_REPORT.md ----------------
s = open("TEST_REPORT.md").read()
s = s.replace("Total: **74 passed, 0 failed**.", "Total (session 1): **74 passed, 0 failed**. Session 2 adds 9 render tests → **83 passed, 0 failed** (see section 6).")
s += '''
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

Decoded with Pillow 12 in a temporary venv (`pip install pillow` in /tmp/venv; system pip
is blocked by PEP 668):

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
'''
open("TEST_REPORT.md", "w").write(s)

# ---------------- PROGRESS.md ----------------
s = open("PROGRESS.md").read()
old = "## Current stage\n"
new = """## Session 2 (2026-12-28, continuation)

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
"""
assert old in s
s = s.replace(old, new, 1)
s = s.replace("| GitHub authentication | BLOCKED | No `gh` CLI, no `~/.ssh`, no `gh_*`/`GITHUB_*` env vars in the sandbox.",
              "| GitHub authentication | BLOCKED | Session 2 re-check: `GITHUB_TOKEN=MISSING`, `GH_TOKEN=MISSING`; signing secrets also missing. No `gh` CLI, no `~/.ssh`.")
open("PROGRESS.md", "w").write(s)
print("docs updated")
