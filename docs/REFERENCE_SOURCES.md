# Reference sources

Everything about Alight Motion in this repository comes from the sources below. Nothing
was taken from memory. "Primary" = vendor material or extracted app assets; "secondary"
= community reverse-engineering notes. Items only known from secondary sources are
marked `UNVERIFIED` in the docs and in code comments.

| # | Source | Type | How it was accessed | Notes |
|---|--------|------|---------------------|-------|
| 1 | Alight Motion XAPK from `https://d.apkpure.com/b/XAPK/com.alightcreative.motion?version=latest` | Primary (intended) | **NOT accessible.** HTTP 403 (Cloudflare challenge) with curl on 2026-12-28, both with and without a browser user agent. | Blocker: reference APK could not be downloaded directly. |
| 2 | `https://github.com/kuchingneko28/alight-motion-docs` (cloned, 28 MB) | Secondary, contains a decompiled APK tree (`decompiled_apk/`: `AndroidManifest.xml`, `apktool.yml`, `assets/effects/*.xml` 315 files, `assets/shapes/*.xml` 20 files, `assets/effects/presets/*.xml` 13 preset files) | `git clone --depth 1` succeeded | Extracted assets are the basis of `engine/crates/rusone-core/data/*.json` and the preset `t`-normalisation evidence. Docs page `docs/authoring.md` describes format version 106/107/108, element defaults, ID allocation, attribute order. |
| 3 | `https://github.com/boiniArun2006/alight-motion-xml-schema` (cloned, 805 KB) | Secondary | `git clone --depth 1` succeeded | `docs/03-scene-project-xml.md`, `docs/05-keyframes-easing.md`, `reference/blend-modes.md` (29 ids), `reference/easing-types.md`, `catalog/effects.md` (315 effects). |
| 4 | `https://guide.alightmotion.com/effects` | Primary (vendor) | Seen via search index; not fetched in full | Confirms vendor-side effect list exists. |
| 5 | `https://support.alightmotion.com/hc/en-us/articles/10536934703889-Animation-Easing-Curves` | Primary (vendor) | Search excerpt only | Confirms easing applies to location, scale, rotation, color, opacity. |
| 6 | `https://files.catbox.moe/plhbom.jpg` (brand logo reference) | Primary (user supplied) | Downloaded 2026-12-28, 880,447 bytes, JPEG 2560x2560 | Verified with `file`. Used only as visual reference for the original app icon; the logo file itself is not committed. |

## Checks made on the extracted reference assets

- `assets/effects/*.xml` = 315 effect definitions, 12 named categories + 44 without
  category (`tools/extract_catalog.py` output: `effects=315 shapes=20`).
- `assets/shapes/*.xml` = 20 shape templates with parameter defaults.
- Keyframe `t` in the 13 real preset files is normalised 0..1 with six decimals
  (observed min -0.016508, max 1.003378, 100% of values have 6 decimal places) — this
  settles the disagreement between the two community repos (one says normalised, one
  says seconds). `totalTime` is milliseconds (`6033` with `fps="30"`).
- `apktool.yml`: `minSdkVersion 24`, `targetSdkVersion 36`, `versionName 5.0.273.1028425`,
  `versionCode 1028425`.

## What is NOT verified against the real app

- Rendering behaviour (exact blur radius mapping, gradient coordinate space, matrix
  order, blend mode edge cases, text shaping with Google Fonts).
- Whether Alight Motion accepts our written XML unchanged (no reference APK → no import
  test).
- Audio/video container details, `.alight` project package layout, autosave behaviour.
- UI layout pixel coordinates (no screenshots/runtime access to the reference app).
