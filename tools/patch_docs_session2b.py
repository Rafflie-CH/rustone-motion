def sub(f, pairs):
    s = open(f).read()
    for a, b in pairs:
        assert a in s, (f, a[:80])
        s = s.replace(a, b, 1)
    open(f, "w").write(s)

# ---------------- ARCHITECTURE.md (line based) ----------------
lines = open("ARCHITECTURE.md").read().split("\n")
out = []
for ln in lines:
    if "effects.rs (CPU effects)" in ln:
        ln = "        │   ├ effects.rs (36 CPU effect ids)    │"
    if "lib.rs     (rasteriser, compose," in ln:
        out.append("        │   ├ gif.rs     (GIF89a + LZW encoder) │")
    out.append(ln)
s = "\n".join(out)
old = "6. Apply the effect stack. `lift` as first effect = Copy Background: layer starts as a\n   copy of the composite below, alpha multiplied by the layer's coverage mask. Other\n   effects run on the layer buffer."
assert old in s
s = s.replace(old, "6. Apply the effect stack. `lift` as first effect = Copy Background: layer starts as a\n   copy of the composite below, alpha multiplied by the layer's coverage mask. Other\n   effects run on the layer buffer (`effects::apply(id, params, layer, out_w, time_ms,\n   local_t, dur_ms)`; time-relative effects such as `fade` use the element-local time).\n   Implemented: 24 exact + 10 approximate ids (see `FITUR.md` row 44).")
old = "- No global mutable state in Rust; each call parses the XML it receives."
assert old in s
s = s.replace(old, old + "\n\n## Export\n\n- PNG: `render_png` → `Frame::to_png()` (png crate).\n- GIF: `render_gif(scene, fps, w, h)` renders every frame at `fps` and encodes an animated\n  GIF89a in pure Rust (`gif.rs`: 6x6x6 colour cube + transparent index, LZW with 9–12 bit\n  codes, disposal 2, NETSCAPE2.0 infinite loop, delay = round(100/fps) centiseconds).\n- MP4 (MediaCodec/MediaMuxer): not implemented.")
open("ARCHITECTURE.md", "w").write(s)

# ---------------- CHANGELOG.md ----------------
s = open("CHANGELOG.md").read()
assert s.startswith("# Changelog\n")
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
assert "## 6. Session 2" not in s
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
'''
open("TEST_REPORT.md", "w").write(s)

# ---------------- PROGRESS.md ----------------
s = open("PROGRESS.md").read()
old = "## Current stage\n"
assert old in s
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
s = s.replace(old, new, 1)
s = s.replace("| GitHub authentication | BLOCKED | No `gh` CLI, no `~/.ssh`, no `gh_*`/`GITHUB_*` env vars in the sandbox.",
              "| GitHub authentication | BLOCKED | Session 2 re-check: `GITHUB_TOKEN=MISSING`, `GH_TOKEN=MISSING`; signing secrets also missing. No `gh` CLI, no `~/.ssh`.")
open("PROGRESS.md", "w").write(s)
print("docs updated")
