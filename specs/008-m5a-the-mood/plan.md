# Implementation Plan: M5a The Mood

**Branch**: `feat/m5a-the-mood` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/008-m5a-the-mood/spec.md`

## Summary

Give Ashen Stand its dark, mythic look without changing how it plays. The approach:

- **Five layers, back to front**: a still sky; landforms that follow the camera; the lit ground and
  the Y-sorted world under a dusk `CanvasModulate`; a vignette; then the HUD, the spell flash,
  Game Over and the debug overlay ([research R3](research.md)).
- **The sky**: one full-screen shader, a crimson-to-black ramp plus a soft glow ([R5](research.md)).
- **Landforms and ground**: flat original `Polygon2D` shapes; the ground uses vertex colours and
  replaces the lane band; both reach 64 px past every edge, so the shake never shows one
  ([R4, R6](research.md)).
- **Silhouettes**: each fighter's body is authored once as a few near-black, unshaded pieces; a
  shaded copy behind them, offset toward the glow, is the rim (bone on the hero, ember on
  enemies). A wind-up flares the rim. The body scales to the live hurtbox, so it always covers
  it ([R7](research.md)).
- **Light**: two torches with `PointLight2D` (shadows off) flickering by smoothed noise. Measured
  on the UHD 630: lights and the ambient reach only shaded pieces on their own layer, so the hit
  flash, potions, health bars and F2 outlines are made unshaded to stay bright
  ([R2, R8–R10](research.md)).
- **One palette**: a `Theme` resource for the HUD and screens ([R11](research.md)).
- **Tuning**: a `look` section in `tuning.json`, parsed and checked by the Rust loader (colours as
  `"#rrggbb"`), re-applied on F5 ([R12](research.md),
  [contracts/tuning-data.md](contracts/tuning-data.md)).
- **No rule changes**: Rust changes only in the tuning loader and store, plus one read-only
  `body_size()` per fighter class so silhouettes keep their size while an enemy's hurtbox is empty
  (entering, dying) ([R7](research.md)).

## Technical Context

**Language/Version**: Rust 1.100.0 (rules and state; here only the tuning loader); GDScript and
Godot shading language (Godot 4.7.2) for the look. Unchanged.

**Primary Dependencies**: Godot **4.7.2-stable**; gdext `=0.5.5` with `api-4-6`. No new crates,
addons, textures or fonts ([R1](research.md)).

**Storage**: `godot/data/tuning.json`, extended with `look`, read at start-up and on F5. Nothing is
saved.

**Testing**: `cargo test` for colour parsing and the `look` rules ([R13](research.md)); windowed
check scripts that read pixels and node state; the M4a and M4b check scripts rerun; the owner's
judgement by playing ([quickstart.md](quickstart.md) scenarios 1–19).

**Target Platform**: Ubuntu 24.04 LTS, Intel UHD 630 (Mesa, OpenGL 4.6 core), Compatibility
renderer; release export as in M2a.

**Project Type**: Desktop game: a Godot project plus a Rust GDExtension library.

**Performance Goals**: A steady 60 fps at 1280×720 with V-Sync on, with ten enemies, both torches
and a cast (apart from the intended freezes); restart in under 2 s.

**Constraints**: Compatibility renderer only; two lights, shadows off, no occluders, three small
shaders (sky, vignette, flash); no gameplay value or box changes; GDScript holds no game state;
no textures or fonts from outside; nothing from the spec's out-of-scope list.

**Scale/Scope**: Rust: `tuning.rs` (`Rgb`, `LookTuning`, checks, tests), `tuning_store.rs` (24
getters), and `body_size()` with a test in `hero.rs`, `enemy.rs` and `training_dummy.rs`.
Godot: 1 new scene (`torch.tscn`); `main.tscn` and 4 scenes changed (grunt, brute, dummy,
potion); 2 new shaders (`sky`, `vignette`) and `flash` changed; 4 new scripts
(`silhouette.gd`, `torch.gd`, `ground.gd`, `look_applier.gd`); 1 new theme (`palette.tres`); 8
scripts changed; 1 script removed (`lane_band.gd`); 1 new doc (`docs/assets-log.md`).

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Rule | Pre-research | Post-design | How M5a meets it |
| --- | --- | --- | --- |
| **I. Fun First, Playable Always** | ✅ | ✅ | Eight of the eleven checks are player-visible; play is unchanged by design (FR-011, SC-006), and the milestone ends in the owner's screenshot judgement and readability checks. The game stays playable after every step: the scene first, then fighters, torches, HUD. |
| **II. One Milestone at a Time** | ✅ | ✅ | Only the brief's M5a row (split from M5 and recorded in both briefs on 2026-12-06): sky, landforms, silhouettes, torches, vignette, palette. Character animation is M5b; parallax, weather, sound and new gameplay stay out. About two or three sessions. |
| **III. Architecture Serves the Game** | ✅ | ✅ | Each piece names its problem: a `Silhouette` base because four fighter bodies need the same rim, scaling and flash; a look applier because scene-wide values must re-apply on F5; separate canvas layers because the sky and landforms must not be darkened by the world's ambient (measured, R3); a theme because the palette must be set in one place. Not added: a lighting system, a material library, a shader per fighter. |
| **IV. Data-Driven Tuning** | ✅ | ✅ | Every look value the owner named (check 7), plus the landform tones, ambient and potion glow, in `tuning.json`, checked on load and reloaded live. Shapes, torch positions and reach, the edge margin and the HUD palette are named constants or a resource, as M4b's flash and blink timings were. No gameplay value is touched. |
| **V. Runs Well on Weak Hardware** | ✅ | ✅ | Two `PointLight2D`, shadows off, no occluders (8 per object, 32 in view allowed; R2); one full-screen sky shader, one vignette shader, the flash shader; a handful of polygons per fighter. Measured on the UHD 630 with ten enemies, both torches and a cast (quickstart 14). |
| **VI. Original Art, Cheap Animation** | ✅ | ✅ | Original simple shapes (no painting recreated, no Golden Axe asset); no animation (M5b). The assets log is created and says no outside asset is used. The slice passed its go decision, so the loop is fun and non-placeholder art may begin. |
| **VII. Co-op Ready, Local Only** | ✅ | ✅ | Silhouettes read each fighter's own hurtbox and state; nothing assumes one hero beyond the hero scene's bone rim, which a second hero scene would share. No networking. |
| **VIII. Always Debuggable** | ✅ | ✅ | F1–F9 unchanged and kept readable (F2 outlines and markers unshaded over the dark scene); absent from release builds; R still restarts in under 2 s. |
| **Tech: engine and API level** | ✅ | ✅ | 4.7.2, API level 4.6, unchanged; all features built in (R1). |
| **Tech: Rust/GDScript split** | ✅ | ✅ | Rust: loading and checking the `look` values (owner's clarification A), and a read-only `body_size()` per fighter class for drawing (FR-014). GDScript and shaders: everything drawn. No rule moves either way; look scripts derive everything from Rust state each frame. |
| **Tech: types over strings** | ✅ | ✅ | Colours are parsed into a typed `Rgb` on load, so a bad string is rejected there; each value has its own typed getter. No mode is a string or a bool flag. |
| **Tech: dependencies** | ✅ | ✅ | gdext only. |
| **Tech: one tuning-data format** | ✅ | ✅ | The same JSON file and loader; one new reader for colour strings. |
| **Code Style: Rust** | ✅ | ✅ | rustfmt at 100; accessor naming; `Result` for data; no `unsafe`; `///` on every public item and getter; pure parsing and checks with tests. |
| **Code Style: GDScript** | ✅ | ✅ | Typed, tabs, `##` docs, the constitution's code order; named constants for shapes and timings; shaders commented. |
| **Code Style: shared naming** | ✅ | ✅ | `look.<field>` in the file, the same name for the getter (`Tuning.rim_width()`), and in messages. |
| **Quality Gate** | ✅ | ✅ | fmt, build and clippy with 0 warnings, `cargo test`, 0 GDScript warnings, every check passed by playing on the UHD 630 (quickstart 1–19). |

**Result**: pass, before and after design. One departure, recorded below.

## Project Structure

### Documentation (this feature)

```text
specs/008-m5a-the-mood/
├── spec.md
├── plan.md              # this file
├── research.md          # R1–R13, with the UHD 630 probes
├── data-model.md
├── quickstart.md        # scenarios 1–19
├── contracts/
│   ├── tuning-data.md   # the look section, rules and timing
│   └── look-nodes.md    # TuningStore getters, scene tree, scripts
├── checklists/requirements.md
├── acceptance.png       # the owner's crowded-wave screenshot (added at the end)
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
rust/src/
├── tuning.rs            # + Rgb, LookTuning, colour reader, look checks, tests
└── tuning_store.rs      # + 24 typed look getters

godot/
├── data/tuning.json     # + look
├── main.tscn            # layers, Sky, Landforms, Ground, torches, Ambient, LookApplier,
│                        #   Vignette; pillars and LaneBand removed; hero Body rebuilt
├── world/
│   ├── silhouette.gd    # new: rim, scaling, flash base for every fighter body
│   ├── hit_flash.gd     # now extends Node2D, drives the Shape material
│   ├── hero_body.gd     # extends Silhouette
│   ├── enemy_body.gd    # extends Silhouette; wind-up flares the rim
│   ├── flash.gdshader   # unshaded, blends toward bone
│   ├── sky.gdshader     # new
│   ├── torch.tscn, torch.gd  # new
│   ├── ground.gd        # new, replaces lane_band.gd (deleted)
│   ├── look_applier.gd  # new
│   ├── grunt.tscn, brute.tscn, training_dummy.tscn  # Body / Rim / Shape
│   ├── potion.tscn, potion_body.gd  # + glow, unshaded
│   └── enemy_health_bar.gd  # shown once hurt; palette
├── ui/
│   ├── palette.tres     # new Theme
│   ├── vignette.gdshader  # new
│   └── health_bar.gd, magic_meter.gd, spell_flash.gd  # palette colours
└── debug/               # unshaded material on the hitbox and marker drawing (in main.tscn)

docs/assets-log.md       # new
```

**Structure Decision**: The existing Godot project plus Rust GDExtension layout, unchanged. The
look lives in `godot/world` and `godot/ui` beside what it draws; the Rust changes are the tuning
modules and one read-only getter per fighter class.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --- | --- | --- |
| Scenes (`main.tscn`, `torch.tscn`, the fighter and potion scenes) and the polygon outlines of the landforms and silhouettes may be built by the agent rather than by hand in the editor (Tech: "Scenes, nodes and animation are built in the Godot editor"), as in M0–M4b, if the owner hands those tasks over at the start of `/speckit-implement`. | The agent cannot use the editor GUI; the M3–M4b methods (`PackedScene.pack` and `ResourceSaver.save`, or small text edits) produce ordinary scenes that open and can be reshaped in the editor. The outlines are simple, original shapes, sized to the M4b boxes, that the owner can adjust by dragging points in the editor at any time. Recorded at T047: the owner handed these tasks over, and the agent built the sky, landform, ground, ambient, applier and vignette nodes and the layer numbers in `main.tscn` (T012), the four fighter bodies (T020), the potion glow (T021), `torch.tscn` and the two torches in place of the pillars (T028), `palette.tres` (T031) and the theme assignments (T034) this way. No other departure was found: every row of the Constitution Check holds after implementation (Rust changes only in the five allowed files, no rule changed, no outside asset, gdext only). | Building by hand in the editor stays the default for the owner's own tasks. |
