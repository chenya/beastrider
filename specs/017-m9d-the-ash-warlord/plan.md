# Implementation Plan: M9d The Ash Warlord

**Branch**: `feat/m9d-the-ash-warlord` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/017-m9d-the-ash-warlord/spec.md`

## Summary

Give the Ash Warlord painted, animated art with the shared painted-enemy parts, and leave the fight as it is.
The approach, in order:

1. **Baseline**: save traces and pictures before anything changes ([R14](research.md)).
2. **Boss getters**: `mode()`, `mode_progress()` and `velocity()`, read-only ([R4](research.md)).
3. **The one planned change to shared code**: split `EnemyAnimator` into its core and a small source per
   class. Grunts and brutes must pass every check before anything else is built on it ([R3](research.md)).
4. **Painting, pass 1**, then **stop for the owner's approval** ([R1](research.md)).
5. **Pass 2**: export twelve pieces and their seam images, record them, place them in the rig
   ([R2](research.md)).
6. **First moves**: the walk, the Cleave's wind-up and the levelled Charge pose, then **stop for the owner's
   second approval**.
7. **The rest**: fifteen clips with a solved two-handed grip, the crimson seams, the cloak's sway
   ([R5](research.md) to [R9](research.md)).
8. **Proof**: boss checks, pictures, recordings, the owner's playtest and the frame rate.

## Technical Context

**Language/Version**: Rust 1.100.0 (gdext 0.5.5, API level 4.6) and typed GDScript on Godot 4.7.2.

**Primary Dependencies**: gdext (the one approved dependency). Outside the project: GIMP 3.2 through the
owner's MCP server.

**Storage**: PNG pieces and seam images in `godot/art/warlord/` and the layered painting in `art/source/`, all
git-ignored and kept in the owner's Google Drive, with checksums in `docs/art-files.sha256`. In git: their
`.import` files, `pivots.txt`, the rig map, the clips, their builder, the config and three look values in
`godot/data/tuning.json`.

**Testing**: `cargo test`; windowed check scripts in `godot/tools/checks/`; owner checks by eye and by play.

**Target Platform**: Ubuntu 24.04 desktop, Intel UHD 630, Compatibility renderer, 1280x720, V-Sync on.

**Project Type**: Desktop game (Godot project plus a Rust gdext library).

**Performance Goals**: 60 fps in phase two with two summoned grunts, two heroes and a cast.

**Constraints**: No change to boss behaviour, hitboxes or fight tuning. Existing getters keep their meaning.
Hero, grunts, brutes, beast and dummy stay exactly as in M9c, and their checks pass unedited. No images in
git. No export before the first approval, and no further clip before the second.

**Scale/Scope**: Twelve pieces, two or more seam images, fifteen clips, one scene, five new and four changed
game scripts, one builder, nine check scripts, three Rust getters.

No open questions remain.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Before | After | How |
| --- | --- | --- | --- |
| **I. Fun First, Playable Always** | ✅ | ✅ | The fight does not change. The silhouette stays until the painted scene replaces it in one step, and a missing clip falls back to idle. The owner's playtest decides whether the warnings are clear enough. |
| **II. One Milestone at a Time** | ✅ | ✅ | Only the Warlord. The beast waits. M9d is in the brief's character track, as M9a to M9c were. |
| **III. Architecture Serves the Game** | ✅ | ✅ | The source split is added when a second class needs it, not before, and is the smallest one that keeps a single animator. Rust keeps every rule; the new getters only read. Cloak and seams are the Warlord's own scripts. |
| **IV. Data-Driven Tuning** | ✅ | ✅ | The seams' colour, strength and pulse are look values, checked and reloaded with F5. Clip speeds describe the drawing, so they stay in the config. No time is kept in a clip. |
| **V. Runs Well on Weak Hardware** | ✅ | ✅ | Compatibility renderer only; no new shader or light, one new additive material. At most twelve pieces, five glows and the seams for a single boss. Measured on the UHD 630. |
| **VI. Original Art, Cheap Animation** | ✅ | ✅ | An original character from the art bible's brief; cutout animation with `AnimationPlayer`; every image logged with source, date and terms. |
| **VII. Co-op Ready, Local Only** | ✅ | ✅ | Nothing refers to a single player, and the frame-rate scene has two heroes. |
| **VIII. Always Debuggable** | ✅ | ✅ | F1, F2, F5, F11 and F12 unchanged; F12 still brings on phase two. The checks stay out of the release build. |
| **Code Style** | ✅ | ✅ | Rust: exhaustive matches, documented `#[func]`s, unit tests, no unsafe code. GDScript: typed, doc comments, the guide's order, lines under 100 characters. |

No principle is violated, before or after design. The choices worth recording are in Complexity Tracking.

## Project Structure

### Documentation (this feature)

```text
specs/017-m9d-the-ash-warlord/
├── plan.md                  # This file
├── research.md              # Phase 0: decisions R1–R14
├── data-model.md            # Phase 1: pieces, seams, clips, config, look values
├── quickstart.md            # Phase 1: how to check it
├── contracts/
│   ├── animation-source.md  # The shared animator's split
│   ├── boss-state.md        # The new Boss getters
│   └── warlord-rig.md       # Scene, rig map, clips, seams and cloak
├── screenshots/             # Pictures and recordings (git-ignored)
└── tasks.md                 # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

```text
art/source/warlord_layers.xcf        # New: the layered painting (ignored, in Drive)
rust/src/
├── boss.rs                          # mode(), mode_progress(), velocity() and their tests
├── tuning.rs                        # Seam look values in, two silhouette-only ones out
└── tuning_store.rs                  # Their accessors
godot/
├── art/warlord/                     # New: pieces and seams (ignored), .import files, pivots.txt
├── data/tuning.json                 # look section only
├── tools/
│   ├── build_warlord_clips.gd       # New: copied from build_grunt_clips.gd
│   ├── rigs/warlord.json            # New
│   └── checks/                      # New: warlord_check, _clips, _motion, _states, _flash,
│                                    #      _glow, _seams, _record, _fps (.gd)
└── world/
    ├── enemy_animator.gd            # Shared: the core
    ├── anim_source.gd               # New, shared: what a source answers
    ├── enemy_anim_source.gd         # New, shared: the grunt's and brute's logic, moved
    ├── enemy_visual_config.gd       # Shared: run_reference_speed
    ├── painted_enemy_body.gd        # Shared: hands the animator its source
    ├── boss_anim_source.gd          # New
    ├── boss_body.gd                 # Rewritten for the painted Warlord
    ├── boss.tscn                    # The painted rig
    ├── warlord_clips.tres           # New: fifteen clips
    ├── warlord_visual.tres          # New: the Warlord's config
    ├── warlord_seams.gd, .tres      # New: the crimson seams and their material
    └── warlord_cloak.gd             # New
docs/
├── art-files.md, art-files.sha256   # The Warlord's images
├── assets-log.md                    # Their source and terms
└── art-bible.md                     # What differed from the recipe
```

**Not edited**: `grunt.tscn`, `brute.tscn`, their clips, configs and builders, `painted_look.gd`,
`silhouette.gd`, `hit_flash.gd`, `telegraph_glow.tres`, the shaders, `apply_cutout_art.gd`, the existing
checks, and every tuning section but `look`.

**Structure Decision**: The existing layout. The scene and body keep their names, `boss.tscn` and
`boss_body.gd`, because the stage loads the scene by that path; new files are named for the Warlord, as the
grunt's and the brute's are.

## Complexity Tracking

No principle is violated. These choices add or repeat code, or change a shared part:

| Choice | Why needed | Simpler option rejected because |
| --- | --- | --- |
| **Shared**: `EnemyAnimator` split into a core and a source per class (`AnimSource`, `EnemyAnimSource`, `BossAnimSource`); `painted_enemy_body.gd` hands it its source | The Warlord is a second Rust class with different modes, which an animator typed to `Enemy` cannot follow | A copied animator: every fix to scrubbing, blending, freezing or glow would have to be made twice, and the two would drift apart |
| **Shared**: `run_reference_speed` in `EnemyVisualConfig` | The run's feet must match 900 px/s, and the walk's speed does not describe them | A constant in `BossAnimSource`: it would sit away from the clip it describes |
| Rust change beyond the Boss getters: three seam look values in, `boss_phase_two_rim_color` and `boss_lean_degrees` out | The request asks for new look values, and Rust reads and checks every one. The two old values drive only the silhouette | Leaving the old values: two settings that do nothing on F5 |
| `build_warlord_clips.gd` copies the grunt's builder, its leg solver included | The owner asked for a copy, and it leaves the finished builders and clips untouched | Sharing the solver, as M9c suggested for a third copy, means editing two finished builders in a milestone that must not change those characters |

If another shared part has to change after all, add a row here with the reason and the simpler option
rejected, and run every grunt and brute check again. Changing the shared glow values also needs the owner's
explicit yes (FR-013).
