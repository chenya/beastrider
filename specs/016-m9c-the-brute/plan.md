# Implementation Plan: M9c The Brute

**Branch**: `feat/m9c-the-brute` | **Date**: 2026-12-15 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/016-m9c-the-brute/spec.md`

## Summary

Give every brute painted, animated art with the parts M9b built, and change nothing those parts already
do. The approach:

- **The art passes** follow the brute section of `docs/art-bible.md`: paint in layers, show the previews
  and a size report, **stop for the owner's approval**, then export, then record. None is done yet
  ([R1](research.md)).
- **Eleven pieces**, the merged brief's list: the grunt's ten with the far arm cut at the elbow and the
  club in the blade's place ([R2](research.md)).
- **The rig**: the M9a tool places the pieces in `brute.tscn` from a new rig map. That scene swaps its
  body script for M9b's `painted_enemy_body.gd`, which already has no rim flare, so the M5a telegraph
  code is left alone for the Warlord and the beast ([R3](research.md)).
- **The clips** come from `build_brute_clips.gd`, a copy of the grunt's builder with the brute's joints,
  one more arm track and new poses. Eleven clips; no riding ([R4](research.md)).
- **The shudder** has to read in 0.1 seconds, which is all a brute's stun lasts ([R5](research.md)).
- **One config file** names the clips, the walk speed and the glowing pieces ([R6](research.md)).
- **Proof that nothing else moved**: traces and pictures taken before `brute.tscn` changes, every existing
  check run unedited, and brute versions of the grunt's checks ([R8](research.md)).

## Technical Context

**Language/Version**: Rust 1.100.0 (gdext 0.5.5, API level 4.6), not changed here, and typed GDScript on
Godot 4.7.2.

**Primary Dependencies**: gdext (the one approved dependency). Outside the project: GIMP 3.2.8 through the
owner's MCP server, reachable on 2026-12-15.

**Storage**: Eleven PNG pieces in `godot/art/brute/` and the layered painting in `art/source/`, both
git-ignored and kept in the owner's Google Drive, with checksums in `docs/art-files.sha256`. In git: their
`.import` files, `pivots.txt`, the rig map, the clip library, its builder and the config. `tuning.json`
does not change, unless the owner says yes to a shared glow change (T027).

**Testing**: `cargo test` (unchanged); windowed check scripts in `godot/tools/checks/`; owner checks by eye
and by play.

**Target Platform**: Ubuntu 24.04 desktop, Intel UHD 630, Compatibility renderer, 1280x720, V-Sync on.

**Project Type**: Desktop game (Godot project plus a Rust gdext library).

**Performance Goals**: 60 fps with ten painted enemies, at least three of them brutes, two painted heroes,
the beast and a cast. M9b's scene with ten grunts ran at about 350 frames a second without V-Sync.

**Constraints**: No change to Rust, hitboxes, tuning or shared enemy code. The hero, the grunts, the
Warlord, the beast and the dummy stay exactly as in M9b. The one possible exception is the shared glow values,
with the owner's explicit yes (T027). No images in git. No export before the owner's
approval.

**Scale/Scope**: Eleven pieces, eleven clips, one scene, one rig map, one config, one builder script and
eight check scripts.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Before | After | How |
| --- | --- | --- | --- |
| **I. Fun First, Playable Always** | ✅ | ✅ | Play does not change. The silhouette brute stays until the painted scene replaces it in one step, and a missing clip falls back to idle. The owner's three-run playtest decides whether the telegraph is clear enough. |
| **II. One Milestone at a Time** | ✅ | ✅ | Only the brute. The Warlord and the beast wait. M9c is in the brief's character track, which the owner added after M8, as for M9a and M9b. |
| **III. Architecture Serves the Game** | ✅ | ✅ | No new abstraction: M9b's shared parts get their second user. Rust keeps the rules; nothing new holds state. |
| **IV. Data-Driven Tuning** | ✅ | ✅ | No tuning value is added or changed. The walk's reference speed describes the drawn clip, so it sits in the config with the art, as for the grunt. |
| **V. Runs Well on Weak Hardware** | ✅ | ✅ | Compatibility renderer only; no new shader, light or material. One more sprite per brute than per grunt. Measured on the UHD 630 in the finished scene. |
| **VI. Original Art, Cheap Animation** | ✅ | ✅ | An original character from the art bible's brief, painted for the game; cutout animation with `AnimationPlayer`; every image logged with source, date and terms. |
| **VII. Co-op Ready, Local Only** | ✅ | ✅ | Nothing refers to a single player; the co-op waves' extra brutes use the same scene. |
| **VIII. Always Debuggable** | ✅ | ✅ | F1, F2, F5 and F7 unchanged; F7 sends a painted brute. Check scripts join the repository and stay out of the release build. |
| **Code Style** | ✅ | ✅ | The builder and the checks are typed GDScript with doc comments in the project's order. No Rust is touched. |

No principle is violated, before or after design.

## Project Structure

### Documentation (this feature)

```text
specs/016-m9c-the-brute/
├── plan.md                 # This file
├── research.md             # Phase 0: decisions R1–R9
├── data-model.md           # Phase 1: pieces, clips, config values
├── quickstart.md           # Phase 1: how to check it
├── contracts/
│   └── brute-rig.md        # The brute's scene, rig map, clips and config
├── screenshots/            # Screenshots and the recording (git-ignored)
└── tasks.md                # Phase 2 (/speckit-tasks)
```

The shared parts keep M9b's contracts:
[the rig](../015-m9b-the-grunt/contracts/enemy-rig.md),
[the animator](../015-m9b-the-grunt/contracts/enemy-animator.md) and
[what `Enemy` exposes](../015-m9b-the-grunt/contracts/enemy-state.md).

### Source Code (repository root)

```text
art/source/brute_layers.xcf          # New: the layered painting (ignored, in Drive)
godot/
├── art/brute/                       # New: eleven pieces (ignored), .import files, pivots.txt
├── tools/
│   ├── build_brute_clips.gd         # New: copied from build_grunt_clips.gd
│   ├── rigs/brute.json              # New
│   └── checks/                      # New: brute_check, _clips, _motion, _states, _flash,
│                                    #      _glow, _crowd, _fps (.gd)
└── world/
    ├── brute.tscn                   # The painted rig
    ├── brute_clips.tres             # New: eleven clips
    └── brute_visual.tres            # New: the brute's config
docs/
├── art-files.md, art-files.sha256   # The brute's images
├── assets-log.md                    # Their source and terms
└── art-bible.md                     # What differed from the recipe
```

**Not edited**: anything in `rust/`, `godot/data/tuning.json`, every existing script and `.tres` in
`godot/world/`, `apply_cutout_art.gd`, `build_grunt_clips.gd` and the existing checks.

**Structure Decision**: The existing layout, with the brute's files beside the grunt's under matching names.

## Complexity Tracking

No violations, and no change to a shared part is planned. One choice is recorded because it repeats code:

| Choice | Why | Simpler option rejected because |
| --- | --- | --- |
| `build_brute_clips.gd` copies the grunt's builder, its pose solver included (about 250 lines alike) | The owner asked for a copy, and it leaves the grunt's builder and clips untouched | Moving the solver into a shared script means editing the grunt's builder in the milestone that must not change shared parts. If the Warlord needs a third copy, share it then |

If a shared part has to change after all, add a row here with the reason and the simpler option rejected,
keep the grunt's behaviour identical, and run every grunt check again. A glow strength for the brute alone
would be such a change ([R6](research.md)).
