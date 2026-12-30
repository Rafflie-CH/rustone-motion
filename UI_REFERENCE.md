# UI reference

Source: the **original XAPK** of `com.alightcreative.motion` 5.0.273.1028433 (see
`docs/REFERENCE_SOURCES.md` row 7), decoded with apktool 2.11.1 on Temurin JDK 17
(`/tmp/tools/apktool d -f -s base.apk`). Primary evidence: `res/layout*/*.xml`
(467 layout files, 443 in `res/layout`), `res/values*/dimens.xml`, `strings.xml`
(3,326 strings), `colors.xml`, `styles.xml`, `AndroidManifest.xml`. Before session 7
only vendor/community docs were available; coordinates below marked **[P]** are now
measured from the primary resources. Screenshots / runtime states / transition
timings are still **UNVERIFIED** (no device or emulator run).

## Reference structure (primary, from decoded resources)

### App shell

- Launcher activity: `com.alightcreative.app.motion.activities.main.MainActivity`
  (portrait, theme `Theme.App.Starting`). Editor: `EditActivity` (portrait,
  `AppTheme.NoActionBar`). Other activities: About, ColorPicker, Settings,
  MediaBrowser, AudioBrowser, ImportActivity (`com.alightcreative.importer.xml.ui`),
  ExportPreview, SaveToStorage, ProjectList, EffectBrowser. **[P]**
- Home screen (`activity_home_screen.xml`): `DrawerLayout` with side menu; top bar
  (`appLogo`, `buttonSideMenu`, `buttonTutorial`, `userProfileImage`, `buttonAccount`);
  tabs Home / Ranking / Tutorial / Projects / Templates; a `ComposeView`
  `composableMainContent` (Compose is used for part of the home content, so that part
  is not visible in XML); bottom action holders `createProjectHolder`, `exportHolder`.
- Project list (`activity_project_list_main.xml`): tabs Home / Projects / My Elements
  with underline; `newProject` button; multi-select bar (`cancelSelectMode`,
  `projectSelectionInfo`, `buttonDeleteProject`, `buttonDuplicateProject`,
  `buttonShareProject`).
- Project list item (`listitem_project_list.xml`): height 80dp, 64dp rounded (5dp)
  thumbnail at 14dp start, bold 16sp title, 13sp details. **[P]**

### Editor (`activity_edit.xml`)

ConstraintLayout, background `@color/A10` = `#ff191b27`. **[P]**

- `navBar` include: height **42dp** (`activity_edit_navbar.xml`) — back to project
  list (40dp wide), editable project title, nested-nav RecyclerView, time readout
  `editTimeView`, project settings / share / group settings (40dp each).
  `actionBarHolder` swaps in `activity_edit_actionbar.xml` (Undo, Redo, Play, Add,
  Close — equal weight, `action_bar_bg`).
- `selectOptionsBar`: height **42dp**, background `@color/Y1` = `#ff00ffa8`
  (`activity_edit_selectbar.xml`): multi-select message, Group, Group+Mask,
  Group+Exclude, Delete, alignment tools (left/center-H/right/top/center-V/bottom,
  distribute V/H), cancel.
- Preview: `SurfaceView previewView` full area; view-mode column 50dp wide
  (pixel, grid, solo, camera); canvas zoom button holder.
- Timeline: `RecyclerViewEx timeline`, height **`@dimen/edit_timeline_height` =
  280dp** (200dp half-panel, `edit_panel_height` 200dp, `edit_panel_half_height`
  100dp). `playheadTouchZone` 100x38dp. Timeline constants: `timeline_row_height`
  28dp, `timeline_header_width_expanded` 70dp, `timeline_grip_width` 35dp,
  `timeline_element_trim_grip_size` 30dp, `timeline_base_dp_per_sec` 100dp,
  `timeline_scroll_per_second` 120dp, `timeline_scroll_margin` 38dp,
  `timeline_tick_frame` 5dp, `timeline_tick_halfsec` 12dp,
  `timeline_item_corner_rad` 1.5dp. **[P]**
- Timeline row (`timeline_header.xml` + `timeline_item.xml`): header with
  clipping-mask indicator, 32dp track thumbnail, 10dp colour tag, 44dp visibility
  toggle, 30dp selection checkmark; row bar with background, thumbnail strip
  (`ThumbnailView`), audio thumbnails (`AudioThumbnailView`), label, clipping-mask
  icon `↙︎`, keyframe view (`KeyframeView`), 30dp trim grips left/right.
- Play bar (`activity_edit_playbar.xml`): height **46dp** include; 2dp level meter at
  the bottom; Undo, Redo, previous frame, Play, next frame, copy/paste overflow
  (+ "NEW" tag 7sp), preview mode, bookmark toggle.
- Info bar (`activity_edit_infobar.xml`): height 46dp include; project time, offset
  time, icon/text modes.
- Add button 73dp (`add_button_size`), `addPopup` height 251dp
  (`activity_edit_addpopup.xml`) with quick-add bar and `addCompList` RecyclerView.
  Shape grid entry 48dp (`add_shape_size`).
- `elementFragmentHolder` height 200dp (`edit_panel_height`) hosts the bottom
  inspector fragments.

### Editor panels (decoded fragments)

- `fragment_element_props.xml`: scrollable property list, "Edit Origin" and
  "Convert to Group" buttons (40dp).
- `fragment_move_transform.xml`: `ControlPad trackpad`, `ControlPad pivotPad`,
  `RotateView rotatePad`, X / Y / Z value fields (63x25dp), width/height fields,
  link button, scale spinners, skew X/Y fields.
- `fragment_color_and_fill.xml`: tabs None / Fill / Gradation / Media / Intrinsic
  (CardView tab holder); `ColorPickerWidget`; gradient type buttons (linear /
  radial / sweep), `GradationBar` with start/end colour; media picker with
  Fill / Fit / Stretch crop buttons.
- `fragment_border_and_shadow.xml`: stroke width spinner, cap (butt / round /
  square) and join (bevel / round / miter) selectors, start/end shape styles,
  border slider, shadow list, border list.
- `fragment_effects.xml`: effect list (`RecyclerView effectList`), settings header
  with effect name, overflow, delete, and per-effect settings list.
  `effect_browser_activity.xml`: header with close, back, search, title
  "Effect Browser", two fragment holders. Setting rows: `effect_setting_slider`,
  `_spinner`, `_switch`, `_color`, `_hue_disc`, `_pos`, `_xyz`, `_orientaton`,
  `_selector`, `_text`.
- `fragment_effect_settings.xml`, `fragment_option.xml`, `fragment_blend` —
  `blend_mode.xml` cell = 60x80dp with icon + name.
- `fragment_animation_curve.xml` (graph editor): easing type selectors Bezier /
  Bounce / Steps / Custom with cue badges, four curve preset buttons with badges,
  back, add/remove keyframe, reverse easing, overflow.
- `fragment_speed_keyframe.xml`, `fragment_text_edit.xml`, `fragment_live_shape.xml`,
  `fragment_drawing.xml`, `fragment_edit_points2.xml` (path point editing),
  `fragment_camera_options.xml` (perspective button, camera angle spinner,
  `CameraViewPerspective`, zoom spinner, Focus Blur switch + list, Fog switch + list),
  `fragment_animator_settings.xml`, `fragment_volume_edit.xml`.
- `fragment_settings_base.xml`, `fragment_setting_actionbar.xml` — project settings.

### Export (strings + dialogs) **[P]**

Reference export options present in `strings.xml`: "Exporting Video", "Exporting GIF",
"Export PNG Sequence", "Export JPEG Sequence", "Export XML Embedded",
"Export Project Package", "Export Resolution", "Frame Rate", "Quality",
"Export Current Frame as PNG", "Export & Share", watermark option, "Export Anyway"
(watermark), storage/short-project error messages. `export_prepare_dialog.xml`
(18sp centred `prepareMessage` "prep_export", 220dp progress line),
`export_progress_dialog.xml`, `export_list_popup_frag.xml`, `export_item.xml`,
`activity_export_preview.xml`. No MP4-specific resolution/bitrate list was read; the
available formats came from strings only.

### Other reference facts verified in session 7

- Shape catalogue: **20** templates (`assets/shapes/*.xml`), not 19; identical set
  to the repo catalogue.
- Effect catalogue: **315** effect XML + 5 non-effect entries (320 total); the 315
  XML and the 13 preset XML are byte-identical to the community copy in
  `reference/am-docs`. 13 preset files under `assets/effects/presets/`.
- `assets/shaders/`: **26** GLSL files (21 `.frag`, 5 `.vert`: nanovg_base, points,
  solid, tex2d, tex2d_ext), e.g. `grad_linear/radial/sweep`, `tex2d_mask`,
  `tex2d_invert`, `tex2d_grad_*`, `checker`, `grid`. The repo does not use these
  files yet (CPU renderer, row 46 BELUM).
- Colours: `A10 #ff191b27` (editor background), `A9 #ff202332`, `A2 #ff1e2239`
  (primary text), `W1 #ffffffff`, `Y1 #ff00ffa8` (select bar), `G1 #ffeaeaec`.
  Theme parents are `Theme.AppCompat.Light` / `Theme.AppCompat.Light` variants
  (not dark by default) — our app uses a dark Material3 theme.
- Base theme/dimens are from `values/`; alternate `values-h320dp-port`,
  `h360dp-land`, `h480dp`, `h550dp-port`, `h580dp`, `h650dp`, `h720dp`, `land`,
  `large`, `port`, `sw360dp`, `sw380dp`, `sw600dp`, `v25`, `v26`, `night` exist →
  the reference scales the editor layout for small heights.
- `AndroidManifest.xml`: minSdk 24, targetSdk 36, versionCode 1028433,
  versionName 5.0.273.1028433.
- `assets/data/device_capabilities.csv` (device-ID keyed capability table) exists.
- `assets/fontthumb/` holds font preview images for many families; the font files
  themselves are not bundled in `base.apk` (`assets/fonts` is absent).

## RustOne Motion mapping (our app, code in `app/`)

Our UI is written in Compose and **has never been run on a device** (compiled in CI
only) → all rows stay **BELUM DITES** for our app. Layout values below are our
design, now compared with the primary reference; pixel parity is NOT claimed.

| Area | Reference (primary) | RustOne Motion (this repo) | Status |
|---|---|---|---|
| Project dashboard | Home + Projects tabs, 80dp list rows, 64dp thumb, new-project form (name, resolution, fps, bg colour) | `DashboardScreen`: create form (name, width, height, duration, fps, presets), project cards with Open/Delete | BELUM DITES |
| Editor top bar | 42dp navBar (back, title, time) + action bar (undo, redo, play, add, close) | text buttons: back, name, undo/redo, save | BELUM DITES |
| Preview | SurfaceView + view modes (pixel/grid/solo/camera) + zoom | native PNG frame Fit-scaled, pinch/pan, play/pause | BELUM DITES |
| Timeline | 280dp panel, 28dp rows, 70dp header, canvas time scale 100dp/s, keyframe view, trim grips | Canvas: bar per layer, keyframe diamonds, playhead scrub, drag keyframe, drag bar edges; no thumbnail strip, no 28dp row header, no 100dp/s ruler | BELUM DITES; visual parity BELUM |
| Layer list | z-ordered list with visibility/lock/clipping-mask indicators, add popup (251dp) | Layers tab: add Rect/Circle/Star/Triangle/Plus/Text/Null, select, up/down, delete | BELUM DITES |
| Inspector | Separate fragments: transform (trackpad/pivot/rotate pads, 63x25 fields), colour & fill, border/shadow, effects, camera, text, speed, live shape | Inspector tab: rename, X/Y, opacity, scale, rotation, keyframes, start/end, speed, blend modes, clipping-mask, parent picker, shape sliders | BELUM DITES; no pads, no border/shadow/camera/text fragments |
| Graph editor | `fragment_animation_curve`: Bezier/Bounce/Steps/Custom types, 4 curve presets, reverse, add/remove keyframe | Graph tab with draggable Bezier handles, presets (Linear/Ease/Ease in-out), per-keyframe selection | BELUM DITES (engine tested) |
| Effect browser | `effect_browser_activity` with search + categories; 60x80dp blend cells; typed setting rows (slider, spinner, switch, colour, hue disc, XY, XYZ, orientation, selector) | Effects tab: current effects with up to 6 text params, catalogue search (315), Add/Remove | BELUM DITES |
| Export | Video, GIF, PNG/JPEG sequence, XML embedded, project package; resolution, frame rate, quality; progress dialog | PNG (export size), GIF (project fps), MP4 (MediaCodec H.264) buttons; no dialog, no sequence/XML-embedded/package | SEBAGIAN (engine PNG/GIF) / BELUM DITES (UI, MP4) |
| Settings | `activity_settings`, `fragment_settings_base`, project settings | not built | BELUM |

## Branding

- Name: RustOne Motion. Slogan: "Edit Berat di HP Ringan. Ditenagai Rust."
- Icon: original adaptive icon (`res/drawable/ic_launcher_foreground.xml`, dark navy
  background, orange gear ring, cyan "R" ribbon, green stroke) inspired by the supplied
  reference logo (`https://files.catbox.moe/plhbom.jpg`, downloaded and verified:
  JPEG 2560x2560, dark rounded square with orange gear and cyan/green R). No asset from
  Alight Motion is used.

## Note on the original XAPK

The original XAPK is now available and verified: `https://files.catbox.moe/lmvd71.zip`
→ `manifest.json` versionName 5.0.273.1028433, versionCode 1028433; `base.apk`
SHA-256 `91d409e4e5c2e4232f0274afecdcea32c8cce212523b446b16247260677e36d1` matches
`manifest.json`. Session 7 decoded the resources with apktool and recorded the
measurements above. Screenshots and runtime behaviour still need a device/emulator
run; pixel parity remains **UNVERIFIED**.

## Session 8 implementation vs reference (compiled, not visually verified)

Our Compose UI was rewritten in session 8 from the decoded primary resources.
"Status" is **BELUM DITES / SEBAGIAN** for visual parity: it compiles into the
release-signed v0.4.0 APK, but no device/emulator run or screenshot exists.

| Area | Reference (primary) | RustOne Motion session 8 | Status |
|---|---|---|---|
| Colours | A10 `#ff191b27`, A11 `#ff141620`, A9 `#ff202332`, A3 `#ff242636`, A4 `#ff2b2f39`, A7 `#ff2c3046`, Y1 `#ff00ffa8`, E1 `#ff29e59c`, D2 `#ff979797`, I2 `#ff828a93` | same hex values in `EditorScreen.kt` / `DashboardScreen.kt` / `MainActivity.kt` theme | compiled; visual parity UNVERIFIED |
| Editor nav bar | 42dp; back 40dp, title edit, time readout, 40dp actions | navBar 42dp: 40dp back, editable title, time readout, Rename | compiled |
| Action bar | 42dp, equal-weight Undo / Redo / Play / Add / Close | action bar 42dp, 5 equal-weight buttons with those functions | compiled |
| Select bar | 42dp, `Y1` `#ff00ffa8` | not shown (multi-select / group ops not built) | BELUM |
| Preview | SurfaceView + 50dp view-mode column (pixel/grid/solo/camera) + zoom | preview area `A11`, pinch/pan zoom; view-mode column not built | SEBAGIAN |
| Play bar | 46dp: undo, redo, prev frame, play, next frame, copy/paste, preview mode; 2dp level meter | play bar 46dp: undo, redo, prev frame, play/pause, next frame, Export; 2dp playback progress line | SEBAGIAN |
| Timeline | 280dp; header 70dp; ruler top space 42dp; rows 28dp; 100dp/s; ticks frame 5dp / half-sec 12dp / sec 18dp; playhead 1.5dp; trim grips 30dp; row label 11sp | same dimensions and drawing; header column 70dp includes visibility toggle; tap row selects; drag ruler scrubs; drag keyframe marker moves keyframe; drag 30dp grip resizes; drag bar scrolls (horizontal, or vertical when the drag is mostly vertical); vertical scroll shared with the header column; each bar tiles a 64px engine-rendered thumbnail of that layer at its mid time (session 10, compiled only) | SEBAGIAN (audio rows have no waveform/thumbnail) |
| Panel | 200dp (`edit_panel_height`) hosting 25 fragments | 200dp panel with 10 tabs: Elements, Transform, Color, Effects, Blending, Graph, Speed, Timing, Text, Shape | SEBAGIAN |
| Blend cells | 60x80dp icon + 11sp name | 60x80dp adaptive cells (min 60dp), 32dp two-square icon, 11sp name, selected cell A3 with E1 text/icon (session 10) | SEBAGIAN |
| Add button / popup | button 73dp (`add_button_radius` 28dp), popup 251dp, shape cell 48dp, tabs Shape / Media / Audio / Object / Templates | floating 73dp `+` button, 251dp popup, tabs Shape (20 shape cells 48dp) / Media (Import Image via GetContent) / Audio (Import Audio via GetContent) / Object (Text, Null) / Templates (Title Card, Lower Third, Color Pop) — session 10, compiled only | SEBAGIAN |
| Dashboard | project rows 80dp, thumb 64dp (5dp radius), title 16sp bold, details 13sp, divider 0.5dp G3, empty state strings | same row layout; thumbnail is a real first-frame render from the Rust engine; create/rename/duplicate/delete; empty state uses reference strings | SEBAGIAN (no Home/Ranking/Tutorial/Templates tabs) |
| Export | strings: Video, GIF, PNG Sequence, JPEG Sequence, XML Embedded, Project Package, Current Frame PNG; resolution, frame rate, quality; progress dialog | export dialog with reference labels, resolution readout, fps + quality fields, MP4 / GIF / PNG sequence / JPEG sequence / XML embedded / current frame PNG / project package (zip `project.xml` + `media/`) wired to the engine (session 10, compiled only; MP4 never executed) | SEBAGIAN (MP4 never executed) |
| Strings | `res/values/strings.xml` | non-brand labels copied with the same resource names into `app/src/main/res/values/strings.xml` | done (brand strings remain RustOne Motion) |

### Session 10 UI notes (compiled only, not run on a device)

- Select bar: 42dp tall, Y1 `#ff00ffa8`, shown when the Layers tab is in multi-select
  mode (long-press a layer); shows "N selected" + Group / Duplicate / Delete / Cancel.
- Add popup 5 tabs: Shape / Media / Audio / Object / Templates; image and audio tabs
  open the Android document picker (`GetContent`, `image/*` / `audio/*`).
- Blend cells 60x80dp; timeline thumbnails (64px PNG per layer, tiled in the bar);
  vertical scroll of timeline rows shared with the header column.
- Export dialog adds "Export Project Package".
