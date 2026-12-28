# Clone Verification Matrix

Status: `JALAN` (works + tested with evidence), `SEBAGIAN`, `BELUM`, `BELUM DITES`,
`BLOCKED`. Evidence references are the automated tests in TEST_REPORT.md
(`cargo test --workspace --manifest-path engine/Cargo.toml`, 74 tests passing on
2026-12-28) or CLI runs. Android UI rows are `BELUM DITES` until CI builds and a device /
emulator run exists.

## Feature Verification

| No | Feature | Reference Verified | Implemented | UI Connected | Engine Working | Test Passing | Status |
|----|---------|-------------------|-------------|--------------|----------------|--------------|--------|
| 1 | Keyframe System | ✅ (XML docs + presets) | ✅ engine | partial (add/remove only) | ✅ | ✅ core 8 tests | JALAN (engine) / UI BELUM DITES |
| 2 | Graph Editor | ✅ (vendor help) | ❌ | ❌ | n/a | ❌ | BELUM |
| 3 | Easing Functions | ✅ cubic bezier | ✅ | ❌ (fixed ease-in-out on new KF) | ✅ | ✅ 6 tests | SEBAGIAN |
| 4 | Timeline | ✅ (docs) | ✅ UI code | ✅ code | ✅ frame eval | ❌ UI untested | BELUM DITES |
| 5 | Layer Management | ✅ (7 layer tags) | ✅ parse/write + ops | ✅ code | ✅ ordering/parenting | ✅ | JALAN engine / UI BELUM DITES |
| 6 | Transform | ✅ (defaults/attrs) | ✅ | ✅ code | ✅ | ✅ 5 tests | JALAN engine / UI BELUM DITES |
| 7 | Masking | ✅ (clippingMask attr) | ❌ rendering | ❌ | ❌ | ❌ | BELUM |
| 8 | Blending | ✅ (29 ids) | ✅ ids + 26 formulas | ✅ code | ✅ | ✅ 6 tests | SEBAGIAN (soft-overlay approx.) |
| 9 | Effects | ✅ 315 in catalogue | 11 of 315 render | ✅ browser code | 11 implemented | ✅ tests | SEBAGIAN |
| 10 | Export MP4 | ✅ (vendor) | ❌ | ❌ | ❌ | ❌ | BELUM |
| 11 | Export PNG | ✅ | ✅ engine | ✅ code | ✅ | ✅ PNG valid, CLI 3 files | JALAN engine / UI BELUM DITES |
| 12 | Export GIF | ✅ | ❌ | ❌ | ❌ | ❌ | BELUM |
| 13 | Audio | ✅ (layer tag, gain) | parse/write only | ❌ | ❌ | ❌ | SEBAGIAN |
| 14 | Video import | ✅ | ❌ | ❌ | ❌ | ❌ | BELUM |
| 15 | Project save/load (XML) | ✅ (format docs) | ✅ | ✅ code | ✅ | ✅ round-trip tests | JALAN engine / UI BELUM DITES |
| 16 | Undo / Redo | ✅ (app behaviour) | ✅ XML stacks | ✅ code | ✅ | ❌ UI untested | BELUM DITES |
| 17 | Project dashboard | ✅ | ✅ code | ✅ code | n/a | ❌ | BELUM DITES |
| 18 | Shape templates | ✅ 20 templates | 18 native paths | ✅ code | ✅ | ✅ 4 tests | JALAN engine / UI BELUM DITES |
| 19 | Text layer | ✅ | bitmap font | ✅ code | partial | ✅ render test | SEBAGIAN |
| 20 | GPU shader pipeline | ✅ (stack) | ❌ | ❌ | ❌ | ❌ | BELUM |

## UI Verification

| Component | Position | Size | Spacing | State | Animation | Connected | Status |
|-----------|----------|------|---------|-------|-----------|-----------|--------|
| Timeline | ❌ unverified | ❌ | ❌ | code | ❌ | code | BELUM DITES |
| Toolbar | ❌ | ❌ | ❌ | code | ❌ | code | BELUM DITES |
| Inspector | ❌ | ❌ | ❌ | code | ❌ | code | BELUM DITES |
| Preview | ❌ | ❌ | ❌ | code | ❌ | code | BELUM DITES |
| Effects browser | ❌ | ❌ | ❌ | code | ❌ | code | BELUM DITES |

No reference pixel measurements exist (no screenshots/runtime access to the reference
app). When the APK is available, this section must be filled from real captures.

## Behavioral Verification

| Interaction | Expected | Actual | Verified | Status |
|-------------|----------|--------|----------|--------|
| Click layer (select, inspector shows it) | select layer | code path exists | ❌ UI not run | BELUM DITES |
| Drag playhead → time + preview update | scrub | engine `summary_json_at` + render at time | engine ✅ (`keyframed_transform_and_opacity_reach_pixels`), UI ❌ | SEBAGIAN |
| Change opacity → canvas updates | pixel alpha | 0.5 opacity over black = [128,0,0] | ✅ engine test | JALAN engine |
| Change position/rotation/scale | moves object | render tests | ✅ engine | JALAN engine |
| Move keyframe → animation time changes | reorder segment | `move_keyframe` + collision error | ✅ core test | JALAN engine |
| Change easing → different curve | eased value | 0.8024 reference + render test | ✅ | JALAN engine |
| Reorder layers → composite order changes | z-order | render test | ✅ engine | JALAN engine |
| Resize layer duration → visible window | clip | `visible_at`, `local_time` | ✅ core test | JALAN engine |
| Save project → reload identical | full state | file round-trip test | ✅ core test | JALAN engine |
| Undo / Redo | restore previous XML | code only | ❌ | BELUM DITES |
| Drag keyframe in timeline (UI) | move KF | not implemented | ❌ | BELUM |
| Pinch zoom / pan canvas (UI) | view transform | not implemented | ❌ | BELUM |
| Effects: add, set param, output changes | pixel change | blur spreads alpha, brightness test, edit ops test | ✅ engine | JALAN engine / UI BELUM DITES |
| Copy Background + invert grade | invert composite | render test | ✅ engine | JALAN engine |
| Parenting moves child | composed matrix | render test | ✅ engine | JALAN engine |

## Project Compatibility Verification

| Test | Expected | Actual | Verified | Status |
|------|----------|--------|----------|--------|
| Save project (engine, 5 layers + KFs + effects) | file created | `project_file_save_and_load_roundtrip` passes | ✅ | JALAN engine |
| Load project | data restored | loaded scene equals saved scene | ✅ | JALAN engine |
| Export XML | stable serialisation | two round-trips byte-identical | ✅ | JALAN engine |
| Import reference example XML (docs) | parsed correctly | `parses_minimal_scene_from_reference_docs`, `parses_effects_keyframes_and_easing` | ✅ | JALAN |
| Import real Alight Motion export | data intact | — | ❌ no APK | BLOCKED |
| Import our XML into Alight Motion | app opens file | — | ❌ no APK | BLOCKED |
| Parse preset XML shipped in reference APK | no errors | 13/13 presets + 6/6 community example scenes accepted by `rusone info` (after removing the strict keyframe-order rule that real files break) | ✅ | JALAN (read-only parse) |

## Android / release verification

| Test | Expected | Actual | Verified | Status |
|------|----------|--------|----------|--------|
| Gradle assembleRelease | APK built | not run (no JDK/SDK locally, no CI) | ❌ | BELUM DITES |
| apksigner verify | valid signature | not run | ❌ | BLOCKED |
| Install + launch on device/emulator | opens to dashboard | not run | ❌ | BLOCKED |
| Instrumentation tests | pass | not written | ❌ | BELUM |
