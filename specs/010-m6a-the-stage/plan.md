# Implementation Plan: M6a The Stage

**Branch**: `feat/m6a-the-stage` | **Date**: 2026-12-07 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/010-m6a-the-stage/spec.md`

## Summary

Turn Ashen Stand's single screen into one short side-scrolling stage with locked encounters,
ending in Stage Clear, without changing the fight. The approach:

- **A moving view every fighter respects**: one `ViewSpan` (the camera's unshaken left edge plus
  the screen width) replaces every fixed `screen_width` on the rules side, so the hero, enemies,
  the dummy, spawns, the spell and potions all follow the screen. In Ashen Stand the span is
  `[0, 1280]`, so nothing there changes ([R1, R2](research.md)).
- **A Rust `Stage` and `StageCamera`**: the `Stage` runs `Travelling → Locked → … → Finished`,
  drives the camera with a pure easing step that only moves right and stops exactly at the next
  encounter's lock position or the stage's end, and targets the rightmost living member of the
  players' group ([R3, R4](research.md)).
- **Encounters from data**: a new `stage` section in the tuning file (length, camera lead and
  smoothing, potion margin, GO distance, encounters with their waves); F5 merges new values into
  encounters not yet reached ([R8](research.md), [contracts/tuning-data.md](contracts/tuning-data.md)).
- **A finite mode for the wave director**: it runs the list the `Stage` hands it with the existing
  banner, spawn, crowd, drop and score rules, then emits `waves_finished`; Ashen Stand keeps the
  endless mode ([R7](research.md)).
- **The run's end**: `Run` gains `StageClear` and an elapsed time; one end screen shows Stage Clear
  or Game Over with score, kills, time and best, and Game Over the encounter reached
  ([R9](research.md)).
- **Depth**: three repeating `Parallax2D` bands inside the existing landforms layer (so M5a's tones
  are kept), plus 4–6 kinds of reused landmark silhouettes; the ground in screen-wide pieces; torches
  placed along the stage ([R5, R6](research.md)).
- **One hero, two scenes**: the hero is extracted to `world/hero.tscn`; `main.tscn` becomes
  `arena.tscn` (run from the editor) and `stage.tscn` becomes the main scene ([R10](research.md)).
- **Debug**: F10 jumps to the next encounter; the overlay shows the camera and the encounter
  ([R11](research.md)).

## Technical Context

**Language/Version**: Rust 1.100.0 (rules and state: stage, camera, view span, director mode,
run, tuning and their tests); GDScript (Godot 4.7.2) for scenes, parallax, GO sign, end screen and
overlay. Unchanged.

**Primary Dependencies**: Godot **4.7.2-stable**; gdext `=0.5.5` with `api-4-6`. No new crates,
addons, textures or fonts. `Parallax2D` is built in ([R5](research.md)).

**Storage**: `godot/data/tuning.json`, extended with `stage`, read at start-up and on F5. Nothing
is saved; the session best stays in memory as before.

**Testing**: `cargo test` for the camera step, the stage rule, the merge, the view clamp, the
finite director, the run's time and states, and the `stage` checks ([R12](research.md));
windowed check scripts for scrolling, locks and the end screens; the M4a–M5b check scripts rerun
against `arena.tscn`; the owner's judgement by playing ([quickstart.md](quickstart.md) 1–19).

**Target Platform**: Ubuntu 24.04 LTS, Intel UHD 630 (Mesa, OpenGL 4.6 core), Compatibility
renderer; release export as in M2a.

**Project Type**: Desktop game: a Godot project plus a Rust GDExtension library.

**Performance Goals**: A steady 60 fps at 1280×720 with V-Sync on while scrolling with every layer
and torch, and through the largest encounter with a cast; restart in under 2 s.

**Constraints**: Compatibility renderer only; no new shaders; at most a few torch lights on screen
(R6); no fight value, timing or box changes; GDScript holds no game state; Ashen Stand's scene
keeps playing as in M5b; no outside art.

**Scale/Scope**: Rust: 3 new files (`stage.rs`, `stage_camera.rs`, `view.rs`); changed
`combat.rs`, `hero.rs`, `enemy.rs`, `training_dummy.rs`, `potion.rs`, `wave_director.rs`,
`run.rs`, `tuning.rs`, `tuning_store.rs`, `lib.rs`. Godot: `stage.tscn` (new main scene),
`world/hero.tscn` (extracted), `main.tscn` → `arena.tscn`; 2 new scripts (`ui/go_sign.gd`,
`ui/end_screen.gd`); changed `world/ground.gd`, `ui/game_over.gd`, `debug/debug_overlay.gd`,
`project.godot` (main scene, F10 action); `tuning.json` gains `stage`.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Rule | Pre-research | Post-design | How M6a meets it |
| --- | --- | --- | --- |
| **I. Fun First, Playable Always** | ✅ | ✅ | Ten of the thirteen checks are player-visible. The game stays playable after every step: the view span refactor first (Ashen Stand unchanged), then the stage rules behind the arena, then the stage scene, then presentation. The milestone ends with the owner playing the stage three times (quickstart 19). |
| **II. One Milestone at a Time** | ✅ | ✅ | The brief's M6 row ("scrolling level with locked encounter zones and a boss") is split like M5: M6a without the boss, which is M6b. Out of scope as the spec lists: boss, checkpoints, more stages, title screen, pre-placed enemies, lane changes, jump, sound. Sized at three sessions (R13), with the landmarks as the part to trim. The brief records the split when M6a is done. |
| **III. Architecture Serves the Game** | ✅ | ✅ | Each piece names its problem: `ViewSpan` because every fighter must stay on a screen that now moves; a `Stage` state machine because the stage has three modes with exhaustive transitions; `StageCamera`'s pure step because "never left, stops exactly at the lock" must be testable; a finite director mode because encounters end; `TuningStore::revision` because the stage must merge new data only ahead; `world/hero.tscn` because two scenes need the same hero. Not added: a shared HUD scene (two scenes do not need it yet), a level editor, data-driven torches. |
| **IV. Data-Driven Tuning** | ✅ | ✅ | The stage length, encounter positions and waves, camera lead and smoothing, potion margin and GO distance are in `tuning.json`, checked and reloaded with F5. Torch and landmark positions are art layout in the scene, like M5a's two torches; they change nothing in play. The GO blink rate is a presentation constant like M4b's flash timings. |
| **V. Runs Well on Weak Hardware** | ✅ | ✅ | `Parallax2D` is a transform per layer; the ground is split per screen so each piece takes few lights; lights off screen are culled; at most about three torches on screen (R6). Measured on the UHD 630 (quickstart 15). |
| **VI. Original Art, Cheap Animation** | ✅ | ✅ | Bands, landmarks, ground and the GO sign are original flat shapes made in the project; no Golden Axe level or asset. The assets log stays as it is. |
| **VII. Co-op Ready, Local Only** | ✅ | ✅ | The camera follows the living members of `team_players`, never a fixed hero; F10 moves every living player; the view span applies to every fighter. M7 changes only the target rule. No networking. |
| **VIII. Always Debuggable** | ✅ | ✅ | F10 arrives with the encounters it acts on; the overlay gains camera x, stage state and encounter; both absent from release builds; R restarts the stage in under 2 s. |
| **Tech: engine and API level** | ✅ | ✅ | 4.7.2, API level 4.6, unchanged; `Parallax2D` is in both. |
| **Tech: Rust/GDScript split** | ✅ | ✅ | Rust owns the camera, view, locking, encounters, stage progress, the finite waves, time and the run's end (check 11). GDScript draws: parallax, ground, GO sign, end screen, overlay, all reading Rust. |
| **Tech: types over strings** | ✅ | ✅ | `StageState`, `StageStatus`, `WaveMode` and `RunState::StageClear` are Rust enums with exhaustive matches; mirrored in GDScript by value. |
| **Tech: dependencies** | ✅ | ✅ | gdext only. |
| **Tech: one tuning-data format** | ✅ | ✅ | The same JSON file and loader; no second stage file (R8). |
| **Code Style: Rust** | ✅ | ✅ | rustfmt at 100; accessor names (`state()`, `camera_x()`, `elapsed_time()`); no `unsafe`; `///` on every public item and `#[func]`; pure rules with tests. |
| **Code Style: GDScript** | ✅ | ✅ | Typed, tabs, `##` docs, the constitution's code order; signals in the past tense (`encounter_cleared`, `stage_finished`, `waves_finished`). |
| **Code Style: shared naming** | ✅ | ✅ | `Stage`, `StageCamera`, `WaveMode` under the same names in both languages; `stage.<field>` in the file, getters and messages. |
| **Quality Gate** | ✅ | ✅ | fmt, build and clippy with 0 warnings, `cargo test`, 0 GDScript warnings, every check passed by playing on the UHD 630 (quickstart 1–19). |

**Result**: pass, before and after design. Two departures from the planning notes and one
possible departure from the constitution, recorded below.

## Project Structure

### Documentation (this feature)

```text
specs/010-m6a-the-stage/
├── spec.md
├── plan.md              # this file
├── research.md          # R1–R13, with the Parallax2D and light-limit probes
├── data-model.md
├── quickstart.md        # scenarios 1–19
├── contracts/
│   ├── tuning-data.md   # the stage section
│   └── stage-nodes.md   # Stage, StageCamera, director, Run, scenes, scripts
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
rust/src/
├── view.rs              # new: ViewSpan, current_span, clamping
├── stage.rs             # new: Stage, StageState, merge, F10, tests
├── stage_camera.rs      # new: StageCamera, camera_step, tests
├── combat.rs            # clamp_to_area and spawn_point take a ViewSpan
├── hero.rs              # view span for limits, slide, spell, dummy spawn
├── enemy.rs             # view span for entering, drift, clamp
├── training_dummy.rs    # view span for the slide
├── potion.rs            # removed once left behind
├── wave_director.rs     # WaveMode, run_waves, waves_finished, view-span spawn edges
├── run.rs               # StageClear, elapsed time, stage_cleared, game_over + time
├── tuning.rs            # the stage section, checks, tests; validate takes the screen size
├── tuning_store.rs      # stage_length, revision
└── lib.rs               # new modules

godot/
├── project.godot        # main scene stage.tscn; debug_next_encounter on F10
├── data/tuning.json     # + stage
├── stage.tscn           # new main scene
├── arena.tscn           # renamed from main.tscn (Ashen Stand, run from the editor)
├── world/hero.tscn      # extracted from main.tscn
├── world/ground.gd      # pieces per screen over the stage length
├── ui/go_sign.gd        # new
├── ui/end_screen.gd     # new: Stage Clear and Game Over on the stage
├── ui/game_over.gd      # accepts the time argument (Ashen Stand)
└── debug/debug_overlay.gd  # stage lines, F10
```

**Structure Decision**: The existing Godot project plus Rust GDExtension layout, unchanged. The
stage rules sit beside the director and the run in `rust/src`; the stage scene sits at the
project root beside the arena, as `main.tscn` did.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --- | --- | --- |
| Planning notes: enemies clamped to the view *only while locked*. The plan clamps every non-entering fighter at all times (R2). | One rule with no branch on the stage's state; F3/F7 enemies while travelling stay visible instead of being left off screen holding a wave open. Identical to the notes while locked, which is the only time enemies exist without cheats. | Clamping only while locked needs the fighters to know the stage's state and leaves debug enemies stranded. |
| Planning notes: `arena.tscn` "stays in the project". It does not exist yet: Ashen Stand is `main.tscn`. The plan renames it (R10). | The stage becomes the main scene; the arena needs a name that says what it is. | Keeping `main.tscn` as the arena's name while another scene is the main one would mislead. |
| Possible, as in M5b: the stage scene (bands, landmarks, ground, torches), the hero's extraction and the end screen may be built by the agent with a rerunnable builder script and small text edits rather than by hand in the editor (Tech: "Scenes, nodes and animation are built in the Godot editor"), if the owner hands those tasks over at the start of `/speckit-implement`. | The agent cannot use the editor GUI; the result is an ordinary scene the owner can open, move any landmark or torch in and re-save. | Describing every landmark and torch position in prose for the owner to place by hand would cost a session for the same result. Stays the default for the owner's own tasks. |
