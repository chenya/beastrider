# Implementation Plan: M7 Local Co-op

**Branch**: `feat/m7-local-co-op` | **Date**: 2026-12-08 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/012-m7-local-co-op/spec.md`

## Summary

Let a second player join on the same machine and play the stage as a two-hero fight, without
changing one-player play. The approach:

- **Player identity**: a checked `PlayerId` newtype (1 or 2) and `MAX_PLAYERS = 2`; every
  per-player value is indexed by it, never by "the second hero" ([R1](research.md)).
- **A roster in `Run`**: who has joined, each player's score and kills, which gamepad each player
  holds, whether a hero is down, and two session bests (one-player and two-player runs). It is the
  autoload, so joins and gamepads survive the restart's scene reload while the stats reset
  ([R2](research.md)).
- **Input per player**: player 1 on WASD, J, K; player 2 on the arrows, Numpad 1, Numpad 2, in the
  project's Input Map. Gamepads are claimed by the first player to press them (the clarified rule)
  by a pure Rust rule fed from `Run`'s input events; a small GDScript `InputSetup` adds a claimed
  pad's buttons to that player's actions ([R3, R4](research.md)).
- **Joining**: the stage spawns player 2's hero at the left screen edge on their attack press (keys
  or a free pad), waiting out any freeze, never on an end screen ([R5](research.md)).
- **One screen for two**: the camera aims at the living heroes' midpoint and may not advance past
  the point where the leftmost living hero would leave the screen; heroes stay clamped to the
  screen as today ([R6](research.md)).
- **Falling and getting back up**: a fallen hero lies faded and ignored; clearing the encounter
  revives them with the tuned share of health; the run ends only when every joined hero is down
  ([R7](research.md)).
- **Fair fights for two**: steady target choice with a margin; the boss holds the target it picked
  when deciding and when lining up a Charge; tuned extra grunts, brutes and attack turns, and a
  boss health multiplier, decided when a wave or the boss starts; a magic press during a cast freeze
  is dropped; kills and points credit the player whose blow or spell landed them
  ([R8–R11](research.md)).
- **Presentation reading Rust**: player 2's cold blue rim and weapon tint from the look data; a
  mirrored HUD panel on the right with a join prompt; per-player lines on both end screens; both
  heroes in the overlay; F4, F9, F10, F11 acting on every joined hero ([R12, R13](research.md)).
- **Tuning**: a `coop` section, a per-player `look.players` list, a crowd `target_switch_margin`,
  and a look `fallen_hero_alpha`, all checked and reloaded with F5
  ([contracts/tuning-data.md](contracts/tuning-data.md)).

## Technical Context

**Language/Version**: Rust 1.100.0 (rules, roster, input claims, camera rule, revive, scaling,
credit, and their tests); GDScript (Godot 4.7.2) for the HUD, end screens, overlay, hero colours
and the pad bindings. Unchanged.

**Primary Dependencies**: Godot **4.7.2-stable**; gdext `=0.5.5` with `api-4-6`. No new crates,
addons or assets.

**Storage**: `godot/data/tuning.json`, extended with `coop`, `look.players`,
`look.fallen_hero_alpha` and `crowd.target_switch_margin`; `look.hero_rim_color` moves into
`look.players`. The Input Map in `godot/project.godot`. Nothing is saved.

**Testing**: `cargo test` for everything the planning notes list plus target hysteresis and the
gamepad claim rule ([R14](research.md)); windowed check scripts that press both players' actions
(and synthetic gamepad events) for joining, input separation, the camera, friendly fire, revive,
scaling, the freeze rule and credit; the M6b, M6a and arena checks rerun with one player; the
owner's two-person playtest and a keyboard-rollover check ([quickstart.md](quickstart.md)).

**Target Platform**: Ubuntu 24.04 LTS, Intel UHD 630 (Mesa, OpenGL 4.6 core), Compatibility
renderer; release export as before.

**Project Type**: Desktop game: a Godot project plus a Rust GDExtension library.

**Performance Goals**: 60 fps at 1280×720, V-Sync on, with two animated heroes, the largest
encounter (with the two-player extras) and a cast; restart under 2 s.

**Constraints**: Compatibility renderer; no new shaders or lights; one-player play identical to
M6b (same waves, tokens, boss health, keys apart from the dropped extras); GDScript holds no game
state; no networking; at most two players.

**Scale/Scope**: Rust: new `player.rs` (PlayerId, pad claims); changed `run.rs`, `hero.rs`,
`stage.rs`, `wave_director.rs`, `crowd.rs` or `enemy.rs` (target hysteresis), `boss.rs`,
`magic.rs`, `fighter.rs` (`Hit.by`), `training_dummy.rs`, `tuning.rs`, `tuning_store.rs`,
`lib.rs`. Godot: `project.godot` (Input Map, `InputSetup` autoload), new `autoload/input_setup.gd`,
`stage.tscn` (hero scene export, player 2 HUD panel), changed `hero_body.gd`, `hero_animator.gd`
(getting up), `health_bar.gd`, `magic_meter.gd`, `score_label.gd`, `kills_label.gd`,
`end_screen.gd`, `game_over.gd`, `debug_overlay.gd`; new `ui/join_prompt.gd`; `tuning.json`.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Rule | Pre-research | Post-design | How M7 meets it |
| --- | --- | --- | --- |
| **I. Fun First, Playable Always** | ✅ | ✅ | Twelve of fourteen checks are player-visible; check 11 is a two-person playtest that decides the milestone. Playable after every step: input and identity first (one player unchanged), then joining, then the camera, revive and scaling, then the HUD. |
| **II. One Milestone at a Time** | ✅ | ✅ | The brief's M7 row only: a second player on the same machine. Out: online, a third player, split screen, character select, different moves, leaving mid-run, jump, sound. About three to four sessions ([R16](research.md)); the split point is named there if it grows. |
| **III. Architecture Serves the Game** | ✅ | ✅ | Each addition names its problem: `PlayerId` because two players' data must never mix; a roster in `Run` because joins must outlive the restart's reload; a pad-claim rule because a lone pad must serve either player (clarified); target hysteresis because enemies would twitch between two heroes at equal distance; `Hit.by` because points must go to whoever earned them. Not added: an input-remapping menu, a generic player manager node, per-player cameras. |
| **IV. Data-Driven Tuning** | ✅ | ✅ | Extra grunts, brutes and turns, the boss multiplier, the revive share, the target margin, each player's rim and weapon colours and the fallen alpha are in `tuning.json` and reloaded with F5. Key bindings live in the Input Map (input configuration, not tuning); the prompt text is display text. |
| **V. Runs Well on Weak Hardware** | ✅ | ✅ | One more animated hero and a few more enemies; no new lights or shaders; measured on the UHD 630 with the largest encounter, two heroes and a cast ([quickstart.md](quickstart.md) 14). |
| **VI. Original Art, Cheap Animation** | ✅ | ✅ | Player 2 is the same original rig with other colours; the getting-up is the fall clip played back, no new art. Assets log unchanged. |
| **VII. Co-op Ready, Local Only** | ✅ | ✅ | This is the milestone the principle prepared: every per-player value by `PlayerId`, no code tests "the second hero"; no networking. |
| **VIII. Always Debuggable** | ✅ | ✅ | The overlay shows both heroes; F4 and F9 refill, F10 and F11 move every joined hero; all absent from release builds; R restarts in under 2 s with both players joined. |
| **Tech: engine and API level** | ✅ | ✅ | Unchanged. |
| **Tech: Rust/GDScript split** | ✅ | ✅ | Joining, pad claims, the camera rule, revive, scaling, the freeze rule, credit and bests are Rust (check 13); the HUD, colours, prompt and the Input Map edits for a claimed pad are GDScript glue reading Rust. |
| **Tech: types over strings** | ✅ | ✅ | `PlayerId`, `PadPress`, `PadOutcome`, `RunKind` are types with exhaustive matches; action names are still built from the index in one place ([R3](research.md)). |
| **Tech: dependencies** | ✅ | ✅ | gdext only. |
| **Tech: one tuning-data format** | ✅ | ✅ | The same file and loader. |
| **Code Style: Rust** | ✅ | ✅ | rustfmt at 100; `try_new` for `PlayerId`; no `unsafe`; `///` on every public item and `#[func]`; pure rules with tests. |
| **Code Style: GDScript** | ✅ | ✅ | Typed, tabs, `##` docs, the constitution's order; player numbers read from Rust, never hard-coded beyond the panel's export. |
| **Code Style: shared naming** | ✅ | ✅ | `PlayerId`, `player_index`, `joined`, `coop.<field>` in both languages and the file. |
| **Quality Gate** | ✅ | ✅ | fmt, build, clippy 0 warnings, `cargo test`, 0 GDScript warnings, every check passed by playing on the UHD 630. |

**Result**: pass, before and after design. Departures from the planning notes are recorded below.

## Project Structure

### Documentation (this feature)

```text
specs/012-m7-local-co-op/
├── spec.md
├── plan.md              # this file
├── research.md          # R1–R16
├── data-model.md
├── quickstart.md        # scenarios 1–16
├── contracts/
│   ├── tuning-data.md   # coop section, look.players, fallen alpha, target margin
│   └── coop-nodes.md    # PlayerId, Run's roster, Stage, Hero, InputSetup, HUD, input map
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
rust/src/
├── player.rs            # new: PlayerId, MAX_PLAYERS, PadClaims and the claim rule, tests
├── run.rs               # roster: joined, down, per-player stats, pads, two bests, RunKind
├── hero.rs              # PlayerId, fall without ending the run, revive, credit, freeze press
├── stage.rs             # joining, spawning joined heroes, pair camera rule, revive on clear,
│                        # boss multiplier, hero(player), every-hero F10/F11
├── stage_camera.rs      # (unchanged rule; the hold comes in as the ceiling)
├── wave_director.rs     # two-player extras at wave start, extra turns
├── enemy.rs, crowd.rs   # target hysteresis; last_hit_by and credit
├── boss.rs              # held target; health scale; credit
├── fighter.rs           # Hit.by
├── magic.rs             # SpellTarget::take_spell gains the caster
├── training_dummy.rs    # the new take_spell signature
├── tuning.rs, tuning_store.rs   # coop, look.players, fallen alpha, target margin
└── lib.rs

godot/
├── project.godot        # Input Map: p1 WASD/J/K, p2 arrows/KP1/KP2; InputSetup autoload
├── autoload/input_setup.gd      # new: adds a claimed pad's events to that player's actions
├── data/tuning.json     # + coop, look.players, fallen alpha, target margin
├── stage.tscn           # hero_scene export; player 2's HUD panel and join prompt
├── world/hero_body.gd   # rim and weapon tint by player; fallen fade
├── world/hero_animator.gd       # getting up
├── ui/health_bar.gd, ui/magic_meter.gd, ui/score_label.gd, ui/kills_label.gd  # per player
├── ui/join_prompt.gd    # new
├── ui/end_screen.gd, ui/game_over.gd   # per-player lines, the run kind's best
└── debug/debug_overlay.gd       # both heroes; F4, F9, F10, F11 on every joined hero
```

**Structure Decision**: The existing layout. `PlayerId` and the claim rule get their own module,
because `run.rs`, `hero.rs`, `stage.rs` and the director all use them.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --- | --- | --- |
| Planning notes: gamepads by connection order. The plan claims a pad by the first press (R4). | The spec's clarification (owner's answer B, confirmed again at planning). | Connection order gives a lone pad to a fixed player. |
| Planning notes: one combined session best. The plan keeps two (R2). | The spec's clarification (answer B, confirmed at planning). | One best lets any two-player run beat solo records. |
| Planning notes: `enemy_health_multiplier`. The plan drops it (R9). | The spec's clarification: more enemies, not tougher ones (answer A, confirmed at planning). | A health multiplier makes every enemy tougher. |
| Planning notes: `InputSetup` binds the keys at startup. The plan keeps the keys in the project's Input Map and uses `InputSetup` only for claimed pads (R3). | The keys never change at run time; the Input Map is where M1–M6 bound them and where the editor shows them. | Binding keys in code hides them from the editor and duplicates the Input Map. |
| Planning notes: `LookApplier` applies the per-player colours. The plan has each hero's body read its own player's colours every frame (R12). | Fighters already read their look values each frame (M5a); a hero that joins mid-run needs nothing from the applier. | Pushing colours from the applier misses heroes spawned after its last apply. |
| Planning notes: "the cast freeze now also stops every hero except the caster". Already true since M4b; the plan adds dropping a magic press made during a cast freeze (R10). | Today the press is kept and casts when the freeze ends, which would break FR-012. | Only refusing `Casting` during the freeze still lets the kept press cast a moment later. |
| Planning notes: targeting "unchanged". The plan adds a switch margin (R8). | The spec's edge case: an enemy must not twitch between two heroes at equal distance. | Re-picking the nearest every tick flips the target on every step of a hero. |
| Possible, as in M5b–M6b: player 2's HUD panel and the stage's new exports built by the agent with a builder script, if the owner hands those tasks over at `/speckit-implement`. | The agent cannot use the editor GUI; the result is an ordinary scene the owner can edit. | Describing every node and anchor in prose for the owner. |
