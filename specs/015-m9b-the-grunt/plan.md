# Implementation Plan: M9b The Grunt

**Branch**: `feat/m9b-the-grunt` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/015-m9b-the-grunt/spec.md`

## Summary

Give every grunt painted, animated art, and build the shared enemy rig, animator and telegraph that the
brute and the Warlord will reuse, with play unchanged. The approach:

- **The art passes** follow the grunt section of `docs/art-bible.md`: paint in layers with previews and a
  size report, **stop for the owner's approval**, then export, then record. None is done yet
  ([R1](research.md)).
- **One rig structure for painted enemies**: the hero's, with a new body script that extends
  `enemy_body.gd` and leaves it untouched. Only `grunt.tscn` changes, and it already serves wave grunts,
  the rider and summoned grunts ([R2](research.md)).
- **The M9a placement tool** gains a few optional rig-map keys; the hero's output stays identical
  ([R3](research.md)). The clips live in their own library file ([R4](research.md)).
- **`EnemyAnimator`** holds no state. It sets timed clips to Rust's progress, plays the walk at the
  grunt's speed (backwards when it retreats), and takes everything specific from an `EnemyVisualConfig`
  resource ([R5](research.md)).
- **Rust exposes five read-only values**: state, progress, velocity, facing and the ridden beast. No rule
  changes ([R6](research.md)).
- **The telegraph** is an additive copy of the arm and blade with one shared material. Its colour, strength
  and ramp come from the look section, which also needs a few lines in Rust's tuning code
  ([R7](research.md), [R8](research.md)).
- **The flash** uses the per-instance route M9a proved, through a look script shared with the hero
  ([R9](research.md)).
- **Order of work**: the grunt on foot is finished and playable first, summoned grunts included, then the
  rider (clarified).

## Technical Context

**Language/Version**: Rust 1.100.0 (gdext 0.5.5, API level 4.6) and typed GDScript on Godot 4.7.2.

**Primary Dependencies**: gdext (the one approved dependency). Outside the project: GIMP 3.2 through the
owner's MCP server.

**Storage**: Ten PNG pieces in `godot/art/grunt/` and the layered painting in `art/source/`, both
git-ignored and kept in the owner's Google Drive, with checksums in `docs/art-files.sha256`. In git: their
`.import` files, `pivots.txt`, the rig map, the clip library and the config. `tuning.json` gains four look
values.

**Testing**: `cargo test` for the new getters and look values; windowed check scripts in
`godot/tools/checks/`; owner checks by eye and by play.

**Target Platform**: Ubuntu 24.04 desktop, Intel UHD 630, Compatibility renderer, 1280x720, V-Sync on.

**Project Type**: Desktop game (Godot project plus a Rust gdext library).

**Performance Goals**: 60 fps with ten painted grunts, two painted heroes, the beast and a cast. A probe
of ten figures with glow overlays took 0.15 ms GPU and 0.39 ms CPU ([R10](research.md)).

**Constraints**: No rule, hitbox or fight value changes. The brute, the Warlord, the beast and the dummy
stay exactly as in M9a. No images in git. No export before the owner's approval.

**Scale/Scope**: Ten pieces, thirteen clips, one scene; four new GDScript files and two edited; one new
material each for pieces and glow; five getters and four look values in Rust.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Before | After | How |
| --- | --- | --- | --- |
| **I. Fun First, Playable Always** | ✅ | ✅ | Play does not change. The silhouette grunt stays until the painted scene replaces it in one step, and a missing clip falls back to idle. The owner's three-run playtest decides whether the telegraph is clear enough. |
| **II. One Milestone at a Time** | ✅ | ✅ | Only the grunt, plus shared parts it uses itself. The brute, the Warlord and the beast wait. M9b is in the brief's character track, which the owner added after M8, as for M9a. The rider is split off only if two weeks are not enough (clarified). |
| **III. Architecture Serves the Game** | ✅ | ✅ | Rust keeps the rules and the only state machine; the animator reads it and remembers nothing. The Rust changes are read-only getters and checked look values. Shared parts are justified by the brute and Warlord milestones that follow (FR-019). |
| **IV. Data-Driven Tuning** | ✅ | ✅ | Glow colour, strength and ramp and the enemy rim are in `tuning.json`, checked all-or-nothing and reloaded with F5. The walk reference speed and shuffle threshold describe the drawn clips, so they sit in the config resource, not in code. |
| **V. Runs Well on Weak Hardware** | ✅ | ✅ | Compatibility renderer only, no new lights or particles, no new shader. Probed on the UHD 630 before design and measured again in the finished scene. |
| **VI. Original Art, Cheap Animation** | ✅ | ✅ | An original character from the art bible's brief, painted for the game; cutout animation with `AnimationPlayer`; every image logged with source, date and terms. |
| **VII. Co-op Ready, Local Only** | ✅ | ✅ | Nothing refers to a single player. Each grunt shows its own glow, so several may attack at once. |
| **VIII. Always Debuggable** | ✅ | ✅ | F1, F2 and F5 unchanged; F2 still draws Rust's boxes. Check scripts join the repository and stay out of the release build. |
| **Code Style** | ✅ | ✅ | Typed GDScript with doc comments in the project's order; exhaustive matches and a test per rule in Rust; new keys follow the existing names (`_color`). |

No principle is violated, before or after design.

## Project Structure

### Documentation (this feature)

```text
specs/015-m9b-the-grunt/
├── plan.md                 # This file
├── research.md             # Phase 0: decisions R1–R11
├── data-model.md           # Phase 1: pieces, states, clips, config
├── quickstart.md           # Phase 1: how to check it
├── contracts/
│   ├── enemy-rig.md        # Scene structure, scripts, rig-map keys
│   ├── enemy-animator.md   # Choosing and placing clips, the glow
│   ├── enemy-state.md      # What Rust exposes
│   └── tuning-data.md      # The look values
├── screenshots/            # Screenshots and the recording (git-ignored)
└── tasks.md                # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

```text
art/source/grunt_layers.xcf          # New: the layered painting (ignored, in Drive)
godot/
├── art/grunt/                       # New: ten pieces (ignored), .import files, pivots.txt
├── tools/
│   ├── apply_cutout_art.gd          # Optional rig-map keys
│   ├── rigs/grunt.json              # New
│   └── checks/                      # New: check scripts
├── world/
│   ├── painted_look.gd              # New: pieces and flash, shared
│   ├── hero_look.gd                 # Extends it; same behaviour
│   ├── painted_enemy_body.gd        # New: extends enemy_body.gd
│   ├── enemy_animator.gd            # New
│   ├── enemy_visual_config.gd       # New
│   ├── painted_piece.tres           # New: shared material, no mask
│   ├── telegraph_glow.tres          # New: shared additive material
│   ├── grunt.tscn                   # The painted rig
│   ├── grunt_clips.tres             # New: thirteen clips
│   └── grunt_visual.tres            # New: the grunt's config
└── data/tuning.json                 # Four look values
rust/src/
├── fighter.rs                       # Countdown keeps its length; progress()
├── enemy.rs                         # EnemyState and five getters
├── tuning.rs                        # Look values and checks
└── tuning_store.rs                  # Getters for GDScript
docs/
├── art-files.md, art-files.sha256   # The grunt's images
├── assets-log.md                    # Their source and terms
└── art-bible.md                     # What differed from the recipe
```

**Structure Decision**: The existing layout. `godot/tools/checks/` is new: check scripts have lived in a
temporary folder and were lost in a reboot ([R11](research.md)).

## Complexity Tracking

No violations. Two choices are recorded because they add something a smaller milestone would not:

| Choice | Why | Simpler option rejected because |
| --- | --- | --- |
| Shared animator with a config resource, used by one enemy today | The owner's acceptance check 12; the brute (M9c) and the Warlord reuse it | A grunt-only script would be copied in the next milestone |
| First version of the clips made by a builder script | As in M5b; thirteen clips with exact stride and timing are quicker to get right in numbers, then adjusted by eye | Keying every clip by hand in the editor takes the owner's time |

If the frame rate falls below 60 fps and the pieces are packed into an atlas, record that here with the
measurement.
