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
| 7 | Alight Motion original XAPK from `https://files.catbox.moe/lmvd71.zip` (user supplied) | **Primary** | Downloaded 2026-12-29 with `wget`: 111,617,428 B; `sha256sum lmvd71.zip` = `64ba044ae1e056fb3032027421dc30fc3af7a87f0eb835f1bbb0044d03b1439b`. Unzipped to `xapk/`: `manifest.json` (versionName **5.0.273.1028433**, versionCode **1028433**, exportedAt 2026-12-28T17:48:39Z), `base.apk` **157,356,721 B**, SHA-256 `91d409e4e5c2e4232f0274afecdcea32c8cce212523b446b16247260677e36d1` = value in `manifest.json`; splits arm64_v8a / in / xxhdpi hashes also match. `unzip base.apk`: `assets/effects` **320** entries (315 effect XML + `presets/`, `resource/`, `textures/`, `thumb`, `testimg.webp`), `assets/shapes` **20** XML, `assets/shaders` **26** GLSL files (21 `.frag`, 5 `.vert`), `assets/data/device_capabilities.csv`, `assets/fontthumb/` previews. Decoded with **apktool 2.11.1** on Temurin JDK 17 (`apktool d -f -s`): `apktool.yml` confirms minSdk 24 / targetSdk 36 / versionCode 1028433; 467 layout files (`res/layout` 443, plus sw600dp, land, ldrtl, v26, watch); `strings.xml` 3,326 strings; `dimens.xml` 1,224 dimensions. | Verified in session 7 (2026-12-29). Effect/shape assets match the repo catalogues exactly (315/315, 20/20); the 315 effect XML, 20 shape XML and 13 preset XML are byte-identical to source #2 (`diff -rq` shows only extra `resource/` and `textures/` files in the primary APK). UI measurements recorded in `UI_REFERENCE.md`. Note: the prompt for session 7 expected 16 shader files; the real count is 26. |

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

## What is still NOT verified against the real app

- Rendering behaviour (exact blur radius mapping, gradient coordinate space, matrix
  order, blend mode edge cases, text shaping with Google Fonts). The GLSL shaders in
  `assets/shaders/` and the effect XML scripts are now available from source #7 and
  were already used for the 7 effects and 3 blend modes ported in sessions 5–6; most
  effects are still not ported.
- Whether Alight Motion accepts our written XML unchanged (the original APK is now
  available, but we have no device/emulator run and no project exported by the real app).
- Audio/video container details, `.alight` project package layout, autosave behaviour.
- UI pixel parity, screenshots, runtime states and transition timings (layout XML is
  decoded and measured in `UI_REFERENCE.md`; no runtime capture exists yet).

## What the primary XAPK verified in session 7 (2026-12-29)

- Effect catalogue 315/315 and shape catalogue 20/20 match the repo JSON catalogues;
  the 13 preset XML files are identical to the community copy.
- Reference `assets/shaders/` = 26 files (21 `.frag`, 5 `.vert`); repo does not use
  them (CPU renderer, row 46 BELUM).
- UI structure, ids, dp sizes and strings from decoded resources (see `UI_REFERENCE.md`).
- Version is 5.0.273.1028433, slightly newer than the 1028425 community decompile;
  the effect/shape assets did not change.
