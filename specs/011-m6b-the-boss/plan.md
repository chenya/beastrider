# Implementation Plan: M6b The Boss

**Branch**: `feat/m6b-the-boss` | **Date**: 2026-12-07 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/011-m6b-the-boss/spec.md`

## Summary

Replace the stage's final encounter with a boss fight against the Ash Warlord, the first enemy with
behaviour of its own, without changing the rest of the game. The approach:

- **A `Boss` class of its own** in Rust, composing the shared health, attack timing, knockback and
  hit rules, with thirteen modes and two phases, every match exhaustive ([R1](research.md)).
- **Readable attacks**: a distance-based choice (close: Cleave; far: Charge or Cleave by per-phase
  weights, `max_repeat` against streaks), a Cleave with a long wind-up, a Charge that backs off to
  the far edge, locks its depth and direction and ends stunned, and a Summon of two grunts at the
  start of phase two ([R3, R4](research.md)). A loader rule guarantees the Charge's warning leaves
  time to step out of its path.
- **A fight that holds its ground**: armour during attacks (damage and effects, no stun or
  knockback), staggers between attacks behind a stagger guard so it can never be stun-locked, and a
  spell that damages without knocking it down through a small `SpellTarget` trait
  ([R5, R6](research.md)).
- **Fair crowds**: the boss reserves the attack tokens while it attacks; the director grants none
  and takes back turns not yet swung ([R8](research.md)).
- **Stage integration**: the final encounter becomes `"kind": "boss"`; its lock spawns the boss;
  its death frees the grunts, freezes for a beat and ends in Stage Clear naming it; F11 and F12
  ([R9, R12](research.md)).
- **Presentation reading Rust**: an original crowned, polearm-wielding silhouette with M5a's rim,
  a flare and lean on each warning, a brighter rim in phase two, a sink and fade; the bottom health
  bar, the banner and a slight darkening ([R10](research.md)).
- **Tuning**: a `boss` section with phase sub-sections and three `look` keys, all checked and
  reloaded with F5 ([R11](research.md), [contracts/tuning-data.md](contracts/tuning-data.md)).

## Technical Context

**Language/Version**: Rust 1.100.0 (the boss's rules and their tests); GDScript (Godot 4.7.2) for
the boss's look, HUD and debug keys. Unchanged.

**Primary Dependencies**: Godot **4.7.2-stable**; gdext `=0.5.5` with `api-4-6`. No new crates,
addons or assets.

**Storage**: `godot/data/tuning.json`, extended with `boss`, three `look` keys and the encounter
`kind`. Nothing is saved.

**Testing**: `cargo test` for the choice rule, armour and guard, phases, the Charge, the spell
trait, token reservation, the new checks and `boss_defeated` ([R13](research.md)); windowed check
scripts for the fight's guarantees (avoidable attacks, armour, phase, grunts waiting, the end);
the M6a and M4a–M5b check scripts rerun; the owner's fairness playtest
([quickstart.md](quickstart.md) 1–15).

**Target Platform**: Ubuntu 24.04 LTS, Intel UHD 630 (Mesa, OpenGL 4.6 core), Compatibility
renderer; release export as before.

**Project Type**: Desktop game: a Godot project plus a Rust GDExtension library.

**Performance Goals**: 60 fps at 1280×720, V-Sync on, in phase two with two grunts and a cast;
restart under 2 s.

**Constraints**: Compatibility renderer; no new shaders or lights; no change to the hero, grunts,
brutes or other encounters' values; GDScript holds no game state; the boss is one silhouette (no
cutout animation); original look and name.

**Scale/Scope**: Rust: new `boss.rs`; changed `fighters.rs`, `magic.rs`, `hero.rs`, `enemy.rs`,
`training_dummy.rs`, `crowd.rs`, `wave_director.rs`, `run.rs`, `tuning.rs`, `tuning_store.rs`,
`stage.rs`, `lib.rs`. Godot: `world/boss.tscn` (new), `stage.tscn`; new scripts `boss_body.gd`,
`boss_bar.gd`, `boss_banner.gd`, `boss_mood.gd`; changed `end_screen.gd`, `screen_shake.gd`,
`debug_hitboxes.gd`, `debug_overlay.gd`, `project.godot` (F11, F12); `tuning.json`.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Rule | Pre-research | Post-design | How M6b meets it |
| --- | --- | --- | --- |
| **I. Fun First, Playable Always** | ✅ | ✅ | Eleven of thirteen checks are player-visible, and check 10 is a playtest that decides the milestone: retune until the owner judges the fight fair. Playable after every step: the rules behind tests first, then the boss in the arena-free stage via F11, then the HUD. |
| **II. One Milestone at a Time** | ✅ | ✅ | The brief's M6b row only: one boss at the stage's end. Out: animating it, more bosses, boss magic, jump, sound, a second stage. About three sessions (R14), with retuning as the part that may grow. |
| **III. Architecture Serves the Game** | ✅ | ✅ | Each addition names its problem: a `Boss` class because its behaviour, not its numbers, differs (Complexity Tracking); a `SpellTarget` trait because three classes now take the spell differently; token reservation because grunts must not swing while the boss attacks; an encounter `kind` because the stage's last encounter is no longer waves. Not added: a behaviour tree, a generic "boss framework", data-driven attack patterns. |
| **IV. Data-Driven Tuning** | ✅ | ✅ | Every value the spec lists (health, damage, wind-ups, speeds, stun and guard times, pauses and weights per phase, threshold, summon count, points), plus the look's flare colour, lean and dim, is in `tuning.json` and reloaded with F5. The boss's name is display text, a presentation constant like "Wave". |
| **V. Runs Well on Weak Hardware** | ✅ | ✅ | One more silhouette, two grunts, no new lights or shaders; measured on the UHD 630 (quickstart 12). |
| **VI. Original Art, Cheap Animation** | ✅ | ✅ | An original crowned silhouette with a polearm, moved as one shape (lean, sink, fade), like M5a's enemies; nothing from Golden Axe. Assets log unchanged. |
| **VII. Co-op Ready, Local Only** | ✅ | ✅ | The boss targets the nearest living member of the players' group, never "the hero"; the Charge aligns to the target it picked; hits resolve against every player. |
| **VIII. Always Debuggable** | ✅ | ✅ | F11 and F12 arrive with the boss they act on; F2 draws the boss's boxes; both keys absent from release builds; R restarts in under 2 s. |
| **Tech: engine and API level** | ✅ | ✅ | Unchanged. |
| **Tech: Rust/GDScript split** | ✅ | ✅ | Decisions, timings, armour, phases, hits, the Summon and the reservation are Rust (check 12); the bar, banner, darkening, flare, lean and fade are GDScript reading it. |
| **Tech: types over strings** | ✅ | ✅ | `BossMode`, `BossPhase`, `BossStatus`, `EncounterContent` are enums with exhaustive matches; the encounter's `"kind"` string is parsed into the enum by the loader only. |
| **Tech: dependencies** | ✅ | ✅ | gdext only. |
| **Tech: one tuning-data format** | ✅ | ✅ | The same file and loader. |
| **Code Style: Rust** | ✅ | ✅ | rustfmt at 100; accessor names; no `unsafe`; `///` on every public item and `#[func]`; pure rules with tests. |
| **Code Style: GDScript** | ✅ | ✅ | Typed, tabs, `##` docs, the constitution's order; `BossStatus` mirrored by value. |
| **Code Style: shared naming** | ✅ | ✅ | `Boss`, `boss_defeated`, `boss.<field>` in both languages and the file. |
| **Quality Gate** | ✅ | ✅ | fmt, build, clippy 0 warnings, `cargo test`, 0 GDScript warnings, every check passed by playing on the UHD 630. |

**Result**: pass, before and after design. Departures recorded below.

## Project Structure

### Documentation (this feature)

```text
specs/011-m6b-the-boss/
├── spec.md
├── plan.md              # this file
├── research.md          # R1–R14
├── data-model.md
├── quickstart.md        # scenarios 1–15
├── contracts/
│   ├── tuning-data.md   # the boss section, look keys, encounter kind
│   └── boss-nodes.md    # Boss, changes to existing classes, scenes, scripts
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
rust/src/
├── boss.rs              # new: Boss, BossMode, BossPhase, choice, armour, charge, tests
├── fighters.rs          # FighterRef::Boss
├── magic.rs             # SpellTarget trait and its helper
├── hero.rs              # the spell through SpellTarget
├── enemy.rs             # SpellTarget; revoke_turn
├── training_dummy.rs    # SpellTarget
├── crowd.rs             # token reservation
├── wave_director.rs     # reserve_turns, release_turns, revoking unstarted turns
├── run.rs               # boss_defeated
├── tuning.rs            # boss section, look keys, EncounterContent
├── tuning_store.rs      # look getters
├── stage.rs             # boss encounters, boss(), skip_to_boss()
└── lib.rs

godot/
├── data/tuning.json     # + boss, look keys, last encounter kind boss
├── project.godot        # F11, F12
├── stage.tscn           # boss_scene, BossBar, BossBanner, BossMood
├── world/boss.tscn      # new
├── world/boss_body.gd   # new
├── ui/boss_bar.gd, ui/boss_banner.gd, ui/boss_mood.gd   # new
├── ui/end_screen.gd     # "Ash Warlord defeated"
├── world/screen_shake.gd, debug/debug_hitboxes.gd       # include Boss
└── debug/debug_overlay.gd                                # F11, F12
```

**Structure Decision**: The existing layout. The boss sits beside `enemy.rs`; its scene beside the
grunt's and brute's.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --- | --- | --- |
| A second enemy class (`Boss`) rather than a third `EnemyKind`. | The boss differs in behaviour (thirteen modes, three attacks with their own geometry, phases, armour, a summon), not in numbers. | A kind branch would add boss arms to nearly every `Enemy` method and mode match, meaningless for grunts and brutes. |
| Planning notes: "without any change to grunt code". The plan adds `Enemy::revoke_turn()` (R8). | Blocking new tokens does not stop a grunt granted a turn a moment earlier from swinging during the boss's attack (SC-006). | Only blocking grants leaves SC-006 failing whenever a grunt held a turn as the boss began. |
| Planning notes: the stagger guard was not listed; the plan adds it (R5). | The spec's clarification requires the boss never to be stun-locked. | Without it, non-stop hits between attacks keep it staggered. |
| Planning notes: Cleave "only when the target is within reach"; the plan makes close range always Cleave and applies `max_repeat` to the far-range roll only (R3). | The spec's clarified choice rule and SC-005 ("within close range the boss Cleaves every time"). | Applying `max_repeat` at close range would force a Charge at point-blank range, which SC-005 forbids. |
| Planning notes: the spell trait for Enemy and Boss; the plan also implements it for the training dummy (R6). | The dummy is the third thing the spell hits today; one loop with no per-class branch. | Keeping the dummy's own branch leaves the special case the trait exists to remove. |
| Possible, as in M5b and M6a: the boss scene and the stage's new nodes built by the agent with a builder script, if the owner hands those tasks over at `/speckit-implement`. | The agent cannot use the editor GUI; the result is an ordinary scene the owner can edit. | Describing every polygon point in prose for the owner. |
