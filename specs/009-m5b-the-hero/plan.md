# Implementation Plan: M5b The Hero

**Branch**: `feat/m5b-the-hero` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/009-m5b-the-hero/spec.md`

## Summary

Turn the hero into a cutout-animated silhouette whose every move reads clearly, without changing
how the game plays. The approach:

- **A rig of rigid pieces**: `Node2D` pivots at the joints (hips, waist, neck, shoulders, elbows,
  front hand), each holding an original near-black `Polygon2D`: legs, torso with pauldrons, cape,
  head with the horned helm, two-piece arms and a two-handed great axe. Back limbs draw behind
  their parent with `show_behind_parent`. No `Skeleton2D` ([R1, R2](research.md)).
- **Kept names**: `Body` stays the invisible M4b box the hero's Rust reads; under it, `Rim` (rims,
  drawn first) and `Shape` (the rig, holding the flash material, reaching every piece through
  `use_parent_material`) ([R3](research.md)).
- **A rim per piece**: `Silhouette` now copies every piece and, each frame after the pose, places
  each copy at its piece moved toward the glow in world space, so the rim stays on the sky side in
  every pose and both facings; enemies use the same code and look exactly as in M5a
  ([R4](research.md)).
- **Animation follows Rust**: read-only getters for the hero's state, attack phase, phase
  progress, velocity, facing and the side of the last blow. A `HeroAnimator` in manual mode
  scrubs the timed moves (wind-up, strike, recovery, hit-stun, cast) to the phase progress, loops
  idle and walk at rates from the tuning and the hero's speed, cuts into timed moves, and blends
  only between idle and walk ([R5, R6](research.md)).
- **The swing**: the widest arc at a quarter of the strike, meeting the first active frame within
  1–2 frames; the axe head sweeps through the unchanged attack box ([R7, R8](research.md)).
- **Tuning**: a new `animation` section (stride length, breathing rate, blend time), checked by
  the Rust loader and applied by F5 ([R10](research.md),
  [contracts/tuning-data.md](contracts/tuning-data.md)).
- **No rule changes**: no gameplay value, timing, hurtbox or attack box changes; grunts, brutes
  and the dummy keep their M5a look.

## Technical Context

**Language/Version**: Rust 1.100.0 (rules and state; here read-only getters, the tuning loader
and its tests); GDScript (Godot 4.7.2) for the rig and animation. Unchanged.

**Primary Dependencies**: Godot **4.7.2-stable**; gdext `=0.5.5` with `api-4-6`. No new crates,
addons, textures or fonts ([R1](research.md)).

**Storage**: `godot/data/tuning.json`, extended with `animation`, read at start-up and on F5.
Nothing is saved.

**Testing**: `cargo test` for phase progress, the hit-stun's progress and side, and the
`animation` section ([R12](research.md)); windowed check scripts reading node state and pixels;
the M4a, M4b and M5a check scripts rerun; the owner's judgement by playing
([quickstart.md](quickstart.md) scenarios 1–17).

**Target Platform**: Ubuntu 24.04 LTS, Intel UHD 630 (Mesa, OpenGL 4.6 core), Compatibility
renderer; release export as in M2a.

**Project Type**: Desktop game: a Godot project plus a Rust GDExtension library.

**Performance Goals**: A steady 60 fps at 1280×720 with V-Sync on, with ten enemies, both torches
and a cast (apart from the intended freezes); restart in under 2 s.

**Constraints**: Compatibility renderer only; no new lights or shaders; no gameplay value, timing
or box changes; GDScript holds no game state (the animator reads Rust each frame); the animation
never decides or delays a state change; no outside art.

**Scale/Scope**: Rust: `fighter.rs` (`AttackTimer::progress` and tests), `hero.rs` (two enums,
six getters, the hit-stun's length and side, the walk velocity, tests), `tuning.rs` (the
`animation` section, checks, tests), `tuning_store.rs` (three getters). Godot: `main.tscn` (the
hero's `Body` rebuilt as a rig with an `AnimationPlayer` and nine clips); 1 new script
(`hero_animator.gd`); 2 scripts changed (`silhouette.gd`, `hero_body.gd`); `tuning.json` gains
`animation`.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Rule | Pre-research | Post-design | How M5b meets it |
| --- | --- | --- | --- |
| **I. Fun First, Playable Always** | ✅ | ✅ | Seven of the eleven checks are player-visible; play is unchanged by design (FR-011). The game stays playable after every step: getters first (no visible change), then the rig standing still, then each clip. The milestone ends in the owner naming every move from screenshots and playing. |
| **II. One Milestone at a Time** | ✅ | ✅ | Only the brief's M5b row: "The first cutout-animated hero". Enemies, new moves, jump, sound and painted art stay out. Sized at two or three sessions: one for the Rust getters and tuning, one for the rig and clips, one for checks and tuning by eye. |
| **III. Architecture Serves the Game** | ✅ | ✅ | Each piece names its problem: pivots because each piece turns at its own joint; per-piece rims in `Silhouette` because pieces now move apart and the rim must follow each (one rule for every fighter, not a second hero-only rim); an animator script because clips must follow the hero's state and progress every frame. Not added: `Skeleton2D`, `AnimationTree` (a second state machine), an animation library for enemies. |
| **IV. Data-Driven Tuning** | ✅ | ✅ | The values the owner tunes (stride length, breathing rate, blend time) are in `tuning.json`, checked and reloaded live. The swing's timing comes from the existing tuned phase times. Poses, the fall's length and the recoil are authored in the clips, as M4b's flash and blink timings and M5a's shapes were constants. |
| **V. Runs Well on Weak Hardware** | ✅ | ✅ | No new lights, shaders or particles; about thirteen polygons and thirteen rim copies on the hero, one manual `AnimationPlayer`, a few dozen transform writes per frame. Measured on the UHD 630 (quickstart 13). |
| **VI. Original Art, Cheap Animation** | ✅ | ✅ | Cutout animation with Godot's animation tools (`AnimationPlayer`; `Skeleton2D` is not useful here, as the constitution allows: "where useful"). Original shapes; nothing from Golden Axe. The assets log stays as it is (no outside asset). |
| **VII. Co-op Ready, Local Only** | ✅ | ✅ | The animator reads the hero it belongs to, never a global "the player"; a second hero scene gets its own rig and animator. No networking. |
| **VIII. Always Debuggable** | ✅ | ✅ | F1–F9 unchanged; F2 shows the unchanged boxes over every pose; absent from release builds; R still restarts in under 2 s with a fresh pose. |
| **Tech: engine and API level** | ✅ | ✅ | 4.7.2, API level 4.6, unchanged; all features built in. |
| **Tech: Rust/GDScript split** | ✅ | ✅ | Rust keeps every state and timing and gains read-only getters plus the `animation` loader section (check 9 and the owner's clarification). GDScript draws: it reads Rust each frame and writes nothing back. |
| **Tech: types over strings** | ✅ | ✅ | `HeroState` and `HeroAttackPhase` are Rust enums exported as integers and mirrored by GDScript enums; clip names are constants in one script. |
| **Tech: dependencies** | ✅ | ✅ | gdext only. |
| **Tech: one tuning-data format** | ✅ | ✅ | The same JSON file and loader. |
| **Code Style: Rust** | ✅ | ✅ | rustfmt at 100; accessor naming (`state()`, `velocity()`); no `unsafe`; `///` on every public item and getter; pure progress logic with tests. |
| **Code Style: GDScript** | ✅ | ✅ | Typed, tabs, `##` docs, the constitution's code order; clip names and the fall's timing as named constants. |
| **Code Style: shared naming** | ✅ | ✅ | `HeroState` and `HeroAttackPhase` in both languages; `animation.<field>` in the file, the getter and messages. |
| **Quality Gate** | ✅ | ✅ | fmt, build and clippy with 0 warnings, `cargo test`, 0 GDScript warnings, every check passed by playing on the UHD 630 (quickstart 1–17). |

**Result**: pass, before and after design. One departure, recorded below.

## Project Structure

### Documentation (this feature)

```text
specs/009-m5b-the-hero/
├── spec.md
├── plan.md              # this file
├── research.md          # R1–R13, with the UHD 630 probes
├── data-model.md
├── quickstart.md        # scenarios 1–17
├── contracts/
│   ├── tuning-data.md   # the animation section
│   └── hero-animation.md  # Hero getters, scene tree, scripts
├── checklists/requirements.md
├── poses/               # one screenshot per move (added at the end)
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
rust/src/
├── fighter.rs           # + AttackTimer::progress, tests
├── hero.rs              # + HeroState, HeroAttackPhase, six getters, Stun, walk velocity, tests
├── tuning.rs            # + the animation section, checks, tests
└── tuning_store.rs      # + stride_length, breath_rate, blend_time getters

godot/
├── data/tuning.json     # + animation
├── main.tscn            # the hero's Body rebuilt: Rim, Shape (the rig), HeroAnimator with clips
└── world/
    ├── silhouette.gd    # a rim copy per piece, synced each frame after a _pose() hook
    ├── hero_body.gd     # drives the animator; facing through _extra_scale; death tween removed
    └── hero_animator.gd # new: picks, cuts, blends, scrubs and advances the hero's clips
```

**Structure Decision**: The existing Godot project plus Rust GDExtension layout, unchanged. The
rig and its clips live in the hero's part of `main.tscn`, beside what they draw; the animator
script sits with the other body scripts in `godot/world`.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --- | --- | --- |
| The hero's rig and a first pass of its nine clips may be built by the agent (scene and `Animation` resources made with `PackedScene.pack` and `ResourceSaver.save`, or small text edits) rather than posed by hand in the editor (Tech: "Scenes, nodes and animation are built in the Godot editor"), as in M0–M5a, if the owner hands those tasks over at the start of `/speckit-implement`. | The agent cannot use the editor GUI, and the owner does not animate by hand (spec). The result is an ordinary scene with ordinary clips: the owner can open the Animation panel, see every key on the timeline and drag any pose by eye, which is the editor workflow the constitution asks for. | Posing every key by hand stays the default for the owner's own tasks; describing poses in prose for the owner to key would cost several sessions for the same result. Recorded at T039: the owner handed these tasks over; the agent built the rig (T015) and all nine clips (T018, T021, T025) with one rerunnable builder script. No other departure was found: every row of the Constitution Check holds after implementation (Rust changes only in the four planned files, read-only getters and the tuning section, no rule changed, no outside asset, gdext only). |
