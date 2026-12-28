# UI reference

Source: vendor and community documentation listed in `docs/REFERENCE_SOURCES.md`
(`guide.alightmotion.com`, `support.alightmotion.com`, the community `authoring.md` /
`guide.md` pages). No screenshot, pixel measurement or runtime session of the reference
app was available, so **all layout coordinates, sizes, spacing and transition timings are
UNVERIFIED**. What follows is the documented information structure, and how RustOne
Motion maps onto it.

## Concepts documented for the reference app

- **7 layer types:** Shape, Drawing, Text, Camera, Null Object, Audio, Nested Scene.
- **Common properties:** Transform (position, scale, rotation, anchor point, skew),
  Fill (none, solid, gradient linear/radial/sweep, media, intrinsic), Stroke (width,
  colour, inside/centre/outside, cap, join), Blending (opacity + 24 blend modes),
  Border & Shadow (drop shadow with offset/blur/colour/opacity, inner/outer border).
- **Effect browser:** 196–315 effects across 12 categories (blur, color, distort,
  procedural, 3d, transform, drawing, matte, opacity, repeat, text, other), each with a
  parameter table whose control types are: Number, Angle (°), Percentage, Relative %,
  Frequency (Hz), Duration (s), Temperature (K), Speed (RPM), Slider, Toggle, Color,
  Dropdown, Point (X, Y), XYZ, XYZ Rotation, Hue Disc, Orientation. Some parameters are
  grouped under a collapsible "Advanced" section; some effects are marked "Members Only"
  or "Experimental"; some are restricted to specific layer types.
- **Shape templates:** 19 built-in parametric templates with on-canvas handles.
- **Blend modes:** 24 colour blend modes grouped in Darken, Lighten, Contrast,
  Difference, Color categories.
- **Animation:** keyframes on most parameters, easing (linear, ease in/out, custom
  graph), looped animation by repeating end value, copy/paste animation curves,
  parenting through null objects.
- **Workflow steps** (vendor help centre): add keyframes → select them (diamonds) → pick
  easing or drag the curve in the graph editor.
- **Project defaults:** 30 fps (picker 12, 15, 18, 20, 24, 25, 30, 48, 50, 60),
  background choices Black/White/Light Grey/Green/Blue/Transparent, name "New Project",
  "New Project 1", ...
- **Package/version:** `com.alightcreative.motion` 5.0.273.1028425, minSdk 24, targetSdk 36
  (from `apktool.yml` in the decompiled tree).

## Screens RustOne Motion implements and their information structure

| Area | Reference structure (documented) | RustOne Motion (this repo) | Status |
|---|---|---|---|
| Project dashboard | list of projects, create new, open | `DashboardScreen`: create form (name, width, height, duration, fps, size presets), saved project cards with Open/Delete | BELUM DITES (uncompiled) |
| Editor top bar | back, project name, undo/redo, save/export | same functions as text buttons | BELUM DITES |
| Preview canvas | live preview at playhead | native-rendered PNG frame, Fit-scaled; play/pause at 50 ms steps | BELUM DITES |
| Timeline | layer rows, keyframe diamonds, playhead, multi-track | Canvas: one bar per layer (start..end), keyframe diamonds, playhead line, tap/drag to scrub | BELUM DITES; drag keyframe, resize bar, drag reorder BELUM |
| Layer list | z-ordered list, add menu, select, visibility, lock | Layers tab: add Rect/Circle/Star/Triangle/Plus/Text/Null, list top-most first, select, move up/down, delete | BELUM DITES |
| Inspector | transform, fill, stroke, blending, timing | Inspector tab: rename, X/Y sliders, opacity, scale, rotation, keyframe position/opacity at playhead, delete keyframe, start/end ms, blend mode presets | BELUM DITES |
| Graph editor | curve editing per keyframe | not built | BELUM |
| Effect browser | categorised, searchable list, parameter controls, enable/disable | Effects tab: current effects with up to 6 parameters each (text value + Set + KF), search over the 315-effect catalogue, Add/Remove | BELUM DITES |
| Export dialog | format, resolution, frame rate, quality | PNG export at export size + animated GIF export at the project fps; format/fps/quality dialog and MP4 not built | SEBAGIAN (engine PNG + GIF ready) |
| Settings | app settings | not built | BELUM |

## Branding

- Name: RustOne Motion. Slogan: "Edit Berat di HP Ringan. Ditenagai Rust."
- Icon: original adaptive icon (`res/drawable/ic_launcher_foreground.xml`, dark navy
  background, orange gear ring, cyan "R" ribbon, green stroke) inspired by the supplied
  reference logo (`https://files.catbox.moe/plhbom.jpg`, downloaded and verified:
  JPEG 2560x2560, dark rounded square with orange gear and cyan/green R). No asset from
  Alight Motion is used.
