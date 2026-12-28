# Project format (Alight Motion `<scene>` XML)

Source of the rules: `docs/REFERENCE_SOURCES.md` items 2 and 3 (community reverse
engineering of AM 5.0.273.1028425) and direct inspection of the 13 preset XML files in
`reference/am-docs/decompiled_apk/assets/effects/presets/`. Items that could not be
checked against a real export are marked **UNVERIFIED**; overall compatibility status is
**PARTIAL**.

## Document

```xml
<?xml version='1.0' encoding='UTF-8' ?>
<scene title="New Project" width="1080" height="1080" exportWidth="1080" exportHeight="1080"
       bgcolor="#FFD8D8D8" totalTime="5000" fps="30" modifiedTime="1700000000000"
       amver="1028425" ffver="106" am="com.alightcreative.motion/5.0.273.1028425" amplatform="android">
  <media .../>
  <bookmark .../>
  <shape .../> <text .../> <drawing .../> <audio .../> <camera .../> <nullobj .../> <embedScene .../>
</scene>
```

- `totalTime` is milliseconds; `fps` is a string (`30`, `29.97`); `modifiedTime` is epoch ms.
- `amver` is the app version code (1028425 for 5.0.273.1028425), `ffver` is the format
  version: 106 project, 107 preset (`type="preset"`), 108 when any element has a
  `<speedMap>` with more than one keyframe. On read 107/108 are treated like 106 where
  applicable; on write the effective value is computed (`Scene::effective_ffver`).
- Defaults for a new project: fps `30`, bgcolor `#FFD8D8D8` (Light Grey), name
  `New Project`, element timing `startTime=0`, `endTime=totalTime`.
- `am` / `amplatform`: we write the reference string `com.alightcreative.motion/5.0.273.1028425`
  and `android` so that the file is recognised by the reference app. This is a format
  field, not branding: the app's own name/icon live in Android resources. (Marked here so
  the choice is explicit.)

## IDs and labels

- Element `id`: unique positive integer, next id = `max(element.id) + 1`.
- New labels: first unused `"<base> <n>"` from 1 (`Rectangle 1`, `Text 1`, `Null 1`, ...).

## Elements

Common attributes written in this order: `id`, `tag`, `label`, `hidden` (only when
true), `startTime`, `endTime`, `clippingMask` (only true), `fillType`, `blending`
(omitted for normal), type-specific (`s` for shapes; `size`, `font`, `wrapWidth`, `align`
for text; camera attributes), `parent`, `speed` (only when a single speed ≠ 1), then any
unknown attributes preserved verbatim.

Notes added in session 4:
- `speed` attribute: read into a fixed `speed_map` track; written when the speed map has
  at most one keyframe and the value is not 1. `<speedMap>` is written when it has more
  than one keyframe (ffver 108). Evaluation remaps local time by the normalised integral
  of speed (`Element::local_time`); the exact reference remap formula is UNVERIFIED.
- `clippingMask="true"`: our renderer treats the layer as a clipping mask that clips the
  composite below it. Reference stacking rule is UNVERIFIED (community docs only name the
  attribute).

Common children written in order: `transform`, `fillColor`, `gradient`, `effect` (stack
order), `gain`, `speedMap` (only when >1 keyframe), decorations (`border`, `shadow`,
`glow`, `path-stroke`; `stroke` for drawings), type-specific (`property` for shapes,
`parameter`/`contour` for imports, `content` for text, nested `scene` for embedScene),
unknown children preserved verbatim.

### Transform

```xml
<transform orientation="0" size="1">
  <location value="540.000000,540.000000,0.000000"/>
  <pivot value="0.000000,0.000000"/>   <!-- older files call this <anchor> -->
  <scale value="1.000000,1.000000"/>
  <skew value="0.000000,0.000000"/>
  <rotation value="0.000000"/>
  <opacity value="1.000000"/>
</transform>
```

Each child is either `value="..."` or contains `<kf>` children. **`<location value="x,y"/>`
with two numbers is accepted** (real presets do this) and modelled as `z = 0`.

### Properties, keyframes, easing

- `<property name="..." type="float|int|bool|string|vec2|vec3|vec4|quat|color|uri|size" [value="..."]>`.
- Keyed: `<kf t="0.000000" v="0.500000" e="cubicBezier 0.42 0.0 0.58 1.0"/>`.
- `t` is **normalised 0..1** over the element's `startTime..endTime`. Evidence: 13 preset
  files, all `t` values have 6 decimals and lie in about -0.016..1.003.
- `e` applies to the segment **into the next keyframe**; omitted/`linear` = linear.
- `e` forms: `linear`, `cubicBezier x1 y1 x2 y2` (verified). `bounce`, `elasticStep`,
  `step`, `cyclic`, `reversed` are our own serialisations and **UNVERIFIED**.
- Smoothing attribute `s` on `<kf>` is not modelled (warning emitted).
- **Keyframe order:** the community docs say `t` must be strictly increasing, but the
  real preset files in the reference APK break that rule (for example `0.983992` then `0`
  inside one property in `text-presets.xml`). RustOne Motion therefore validates only that
  `t` is finite, preserves file order on write, and evaluates a time-sorted view.
- Unknown easing strings fall back to linear and emit a warning.
- Values use six decimals in output (`540.000000`); colours `#AARRGGBB` uppercase.

### Shapes

- Live template: `s=".<slug>"`, parameters as `<property>` (e.g. `size`, `cornerRadius`,
  `pointCount`, `outerRadius`, `innerRadius`, `offsetAngle`, `sideCount`, `radius`,
  `startAngle`, `endAngle`, `p1..p5`, `start`, `end`, `lineWidth`, `headWidth`,
  `headLength`, `stemSize`, `tail`, `tailWidth`, `closed`, `offset`, `tail`, `squeeze`,
  `tailWidth`, `perforationSize`, `perforationSpacing`).
- Imported shape: no `s`, `<parameter><contour d="M0,0 L100,0 L100,100 Z"/></parameter>`
  (parsed into `ShapeData::contour`; other `<parameter>` content kept verbatim).

### Text

`size` (default 18), `font` (descriptor string), `wrapWidth` (default 512),
`align` (`left|center|right`), child `<content>` (XML-escaped text; newlines are literal).

### Effects

`<effect id="com.alightcreative.effects.box" [hidden="true"] locallyApplied="true">` with
`<property name="height" type="float" value="0.500000"/>` children. `id` is the canonical
id from `assets/effects/*.xml` (315 of them, see `effect_catalog.json`).

### Fill image (media fill)

`<fillImage value="uri"/>` with `fillType="media"` on the element (addresses a `<media uri>`
entry). Parsed into `Element::fill_media`, written after `<fillColor>` and before
`<gradient>`. The renderer decodes PNG files found next to the scene XML (CLI
`load_assets`) and samples the image into the shape bbox (stretch). Session 5.

### Decorations (rendered since session 5)

`<border>`, `<shadow>`, `<glow>`, `<path-stroke>` are parsed/written and now rendered:
border/path-stroke as distance-to-edge coverage (`direction` inside/outside/centered,
`size`, `color`, `opacity`); shadow/glow as a blurred, offset copy of the layer mask
behind the layer (`offset`, `size`, `hardness`, `opacity`, `color`). `enabled="false"`
disables a decoration. Exact reference falloff formula is UNVERIFIED.

### Camera and nested scene (rendered since session 5)

A visible `<camera>` layer's inverse transform is applied to the 2D view of all layers
(perspective/FOV/DOF/fog not applied). `<embedScene>` renders its nested scene at its
own size, centred on the layer origin and transformed by the layer matrix (mapping is our
convention, UNVERIFIED).

### Gradient

`<gradient type="linear|radial|sweep" startColor endColor start="x,y" end="x,y"/>`.
Multi-stop `<color>` children are parsed with `pos|p|t` + `value` — **UNVERIFIED**.

### Media, bookmarks

`<media uri filename title type size duration sig orientation width height infoUpdated/>`,
`<bookmark t="1500" [audio="1"]/>`.

## Round-trip evidence

- `xml::tests::write_then_parse_roundtrip`: reference minimal scene → write → parse → equal.
- `xml::tests::full_feature_roundtrip_is_stable`: 7 elements (shape with keyframes,
  gradient, effect, border, shadow; text; null; audio with gain; camera; drawing with
  stroke; imported shape with parent) → two round-trips identical, serialisation stable.
- `model::tests::…`, `lib.rs::project_file_save_and_load_roundtrip`: save/load equality.
- `tools/`-generated catalogue: 315 effects / 20 shapes match the asset counts.
- CLI: `rusone roundtrip examples/demo.xml` → "roundtrip ok: 3970 bytes, 5 elements".
- **Reference corpus parse:** `rusone info <file>` accepts all **13/13** preset XML files
  from the decompiled reference APK (`reference/am-docs/decompiled_apk/assets/effects/presets/*.xml`)
  and **6/6** example scenes from `reference/am-xml-schema/examples/scenes/*.xml`.
  (Earlier run: 2/13 passed, 11 failed on the strict keyframe-order rule; fixed as above.)

## Compatibility status: PARTIAL / UNVERIFIED

Not yet done: importing a project exported by the real Alight Motion app, and importing
our file in the real app. Both need the reference APK, which was not obtainable (HTTP 403,
see PROGRESS.md). Until that test runs, "full XML compatibility" is not claimed.
