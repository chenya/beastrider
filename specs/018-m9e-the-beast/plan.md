# Implementation Plan: M9e The Beast

**Branch**: `feat/m9e-the-beast` | **Date**: 2026-12-17 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/018-m9e-the-beast/spec.md`

## Summary

Give the beast painted, animated art with the shared painted parts, seat its riders on the painted saddle,
and leave play as it is. The approach, in order:

1. **Baseline**: save traces, boxes and pictures before anything changes ([R14](research.md)).
2. **One Rust getter**: `Hero.ridden_beast()`, read-only ([rider-seat](contracts/rider-seat.md)).
3. **Painting, pass 1**, then **stop for the owner's approval** ([R1](research.md), [R2](research.md)).
4. **Pass 2**: export sixteen pieces, record them, place them in the rig with the `Seat` marker
   ([R3](research.md)).
5. **The beast's source and first moves**: `BeastAnimSource`, the bob, riders seated, and the far leg
   hidden. The walk, the run and the wind-up are built first ([R4](research.md) to [R8](research.md)), then
   **stop for the owner's second approval**.
6. **The rest**: idle, stand, the sweep and recovery, and the tail's curve ([R9](research.md)).
7. **Proof**: beast checks, every earlier check, pictures, recordings, the owner's playtest and the frame
   rate.

## Technical Context

**Language/Version**: Rust 1.100.0 (gdext 0.5.5, API level 4.6) and typed GDScript on Godot 4.7.2.

**Primary Dependencies**: gdext (the one approved dependency). Outside the project: GIMP 3.2 through the
owner's MCP server.

**Storage**: PNG pieces in `godot/art/beast/` and the layered painting in `art/source/`. They are
git-ignored and kept in the owner's Google Drive, with checksums in `docs/art-files.sha256`. In git: their
`.import` files, `pivots.txt`, the rig map, the clips, their builder and the config. The tuning file does not
change.

**Testing**: `cargo test`; windowed check scripts in `godot/tools/checks/`; owner checks by eye and by play.

**Target Platform**: Ubuntu 24.04 desktop, Intel UHD 630, Compatibility renderer, 1280x720, V-Sync on.

**Project Type**: Desktop game (Godot project plus a Rust gdext library).

**Performance Goals**: 60 fps with the ridden beast, two heroes, the largest encounter and a cast.

**Constraints**:

- No change to rules, hitboxes, positions or tuning; the beast and rider getters keep their meaning.
- The animator core is not changed.
- The hero, grunts, brutes and the Warlord stay as in M9d apart from how a rider is drawn on the beast, and
  every earlier check passes unedited.
- No images in git.
- No export before the first approval, and no further clip before the second.

**Scale/Scope**: Sixteen pieces, eight beast clips, two rider clips each for the hero and the grunt, one
scene, four new and three changed game scripts, two tools, eight check scripts and one Rust getter.

No open questions remain.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Before | After | How |
| --- | --- | --- | --- |
| **I. Fun First, Playable Always** | ✅ | ✅ | Play does not change. The silhouette stays until the painted scene replaces it in one step, and a missing clip falls back to idle. The owner's playtest decides whether riding still feels like a reward. |
| **II. One Milestone at a Time** | ✅ | ✅ | Only the beast and how its riders sit on it. M9e closes the character track. |
| **III. Architecture Serves the Game** | ✅ | ✅ | A second source for the M9d adapter, with no change to its core. The seat helper exists because two rider kinds must sit on one saddle; it is the smallest piece that keeps them alike. Rust keeps every rule; the new getter only reads. |
| **IV. Data-Driven Tuning** | ✅ | ✅ | No tuning changes. `bob_amount` still sets the bob height with F5, and the sweep's times still come from the rider's timer. Clip speeds describe the drawing, so they stay in the config. No time is kept in a clip. |
| **V. Runs Well on Weak Hardware** | ✅ | ✅ | Compatibility renderer only, with no new shader, material or light. Sixteen pieces and five glows for one beast. Measured on the UHD 630. |
| **VI. Original Art, Cheap Animation** | ✅ | ✅ | An original creature from the art bible's brief, animated as a cutout with `AnimationPlayer`. Every image is logged with source, date and terms. |
| **VII. Co-op Ready, Local Only** | ✅ | ✅ | Either hero can ride; the seat helper takes whichever body rides, and player 2 is in the seat check. |
| **VIII. Always Debuggable** | ✅ | ✅ | F1, F2, F5 and F10 unchanged. The checks stay out of the release build. |
| **Code Style** | ✅ | ✅ | Rust: a documented `#[func]`, no unsafe code. GDScript: typed, doc comments, the guide's order, lines under 100 characters. |

No principle is violated, before or after design. The choices worth recording are in Complexity Tracking.

## Project Structure

### Documentation (this feature)

```text
specs/018-m9e-the-beast/
├── plan.md                  # This file
├── research.md              # Phase 0: decisions R1–R14
├── data-model.md            # Phase 1: state, roles, pieces, config, seating
├── quickstart.md            # Phase 1: how to check it
├── contracts/
│   ├── beast-rig.md         # Scene, body, source, rig map and clips
│   └── rider-seat.md        # Hero.ridden_beast(), RiderSeat and the riders' clips
├── screenshots/             # Pictures and recordings (git-ignored)
└── tasks.md                 # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

```text
art/source/beast_layers.xcf          # New: the layered painting (ignored, in Drive)
rust/src/hero.rs                     # ridden_beast()
godot/
├── art/beast/                       # New: pieces (ignored), .import files, pivots.txt
├── tools/
│   ├── build_beast_clips.gd         # New: the grunt builder's structure, three-segment legs
│   ├── build_grunt_clips.gd         # Far leg hidden and near leg astride in ride, ride_sweep
│   ├── hero_ride_legs.gd            # New, safe to run again: the same for the hero's clips
│   ├── rigs/beast.json              # New, with the seat point
│   └── checks/                      # New: beast_check, _clips, _motion, _states, _glow, _seat,
│                                    #      _record, _fps (.gd)
└── world/
    ├── beast.tscn                   # The painted rig, Bob, Seat and TailEnd
    ├── beast_body.gd                # Rewritten for the painted beast
    ├── beast_anim_source.gd         # New
    ├── beast_clips.tres             # New: eight clips
    ├── beast_visual.tres            # New: the beast's config
    ├── rider_seat.gd                # New, shared: hips on the seat
    ├── hero_body.gd                 # Calls RiderSeat
    ├── hero.tscn                    # Ride clips: far leg key, near leg pose
    ├── painted_enemy_body.gd        # Shared: calls RiderSeat
    └── grunt_clips.tres             # Rebuilt: far leg key, near leg pose
docs/
├── art-files.md, art-files.sha256   # The beast's images
├── assets-log.md                    # Their source and terms
└── art-bible.md                     # Brief: three tail pieces; afterwards, what differed
```

**Not edited**: `enemy_animator.gd`, `anim_source.gd`, `enemy_anim_source.gd`, `boss_anim_source.gd`,
`enemy_visual_config.gd`, `enemy_body.gd`, `silhouette.gd`, `painted_look.gd`, `hit_flash.gd`,
`telegraph_glow.tres`, the shaders, `apply_cutout_art.gd`, the brute's and the Warlord's scenes, clips and
builders, the existing checks, and `godot/data/tuning.json`.

**Structure Decision**: The existing layout. The scene and body keep their names, `beast.tscn` and
`beast_body.gd`, because the wave director loads the scene by that path; new files are named for the beast.

## Complexity Tracking

No principle is violated. These choices add code, or change a shared part or another character:

| Choice | Why needed | Simpler option rejected because |
| --- | --- | --- |
| **Shared**: `rider_seat.gd`, called from `hero_body.gd` and `painted_enemy_body.gd` | Riders must sit on a painted seat that bobs, lunges and turns, and the hero and the grunt have different bodies | Offsetting the rider's `Body`: it breaks `grunt_rider.gd`'s 1 px rule, which must pass unedited. A constant saddle offset: it misses the torso's turn into the sweep and would be a tuning change |
| **Other characters**: the hero's and grunt's `ride` and `ride_sweep` hide the far leg and pose the near one, with a `visible` key added to every clip | The rider is drawn in front of the beast, so its far leg would cross the flank (FR-012) | Keying only the riding clips: an animation does not reset what it does not key, so the leg could stay hidden after a throw |
| `build_grunt_clips.gd` edited and run again; `hero_ride_legs.gd`, safe to run again | The grunt's clips come from its builder; the hero's rig map cannot be run again | Editing `grunt_clips.tres` by hand: the builder would undo it next time |
| Rust: `Hero.ridden_beast()` | The hero's drawing must find the seat of the beast it rides | Searching the `beasts` group for the hero's rider index: slower and duplicates what the hero already knows |
| `Shape/Bob` marker scaled by `bob_amount` | Keeps the tuned bob and F5, and the `Body/Shape` bob that riders and `grunt_rider.gd` follow | Keying `Shape` directly: `bob_amount` would no longer do anything |
| **Rust rule (owner, 2026-12-27)**: a rider collects potions with the beast's body too (`potion::reach_box`, used by `Hero::collect_potions`), with a unit test and a case in `beast_thrown_off.gd` | The ride limits keep a rider 100 px from the screen's edge, so a potion by the edge could not be reached while riding (FR-016a) | Dropping potions clear of the edge: they would no longer land where the enemy fell. Letting the beast go partly off screen: the beast and its tail would be cut by the screen's edge |
| A thrown rider's beast cuts to idle (spec edge case updated) | Leaving a scrubbed clip cuts in the shared core, and the throw always lands under a freeze | Blending in the core: changes every enemy's recovery, which must stay as in M9d |

If another shared part has to change after all, add a row here with the reason and the simpler option
rejected, and run every earlier character's checks again (FR-023). Changing the shared glow values also
needs the owner's explicit yes (FR-011).
