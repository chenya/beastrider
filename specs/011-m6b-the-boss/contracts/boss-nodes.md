# Contract: boss nodes, getters, signals and scenes

All `#[func]`, `#[signal]` and public items carry `///` docs. Enums cross to GDScript as `i64` and
are mirrored by GDScript enums with the same values.

## `Boss` (new, Rust, `boss.rs`, `extends Node2D`)

In `World` and `team_enemies`. Exports: none (the `Stage` sets the director when it spawns it).

```rust
#[signal] fn was_hit(direction: f32, strength: f32);   // as every fighter, for flash and shake
#[signal] fn boss_defeated();                          // once, when it starts dying

#[func] fn state() -> BossStatus;        // Entering 0, Idle 1 (Deciding, Approaching),
                                         // Attacking 2, Stunned 3, PhaseShift 4, Summon 5, Dying 6
#[func] fn phase() -> i64;               // 1 or 2
#[func] fn health() -> f32;
#[func] fn max_health() -> f32;
#[func] fn hurtbox() -> Rect2;           // empty while entering or dying
#[func] fn attack_box() -> Rect2;        // the Cleave's while active, the body while charging
#[func] fn body_size() -> Vector2;
#[func] fn telegraph() -> f32;           // 0..1: how far through a warning (Cleave wind-up,
                                         // Charge wind-up, phase shift); 0 otherwise
#[func] fn facing_x() -> f32;
#[func] fn dying_progress() -> f32;      // 0..1
#[func] fn set_health_near_threshold();  // F12: one point above the threshold, phase one only

pub fn take_hit(&mut self, hit: &Hit<InstanceId>);
pub fn set_director(&mut self, director: Gd<WaveDirector>);
impl SpellTarget for Boss { fn take_spell(&mut self, damage: f32, from_x: f32); } // damage only; nothing while entering or dying
```

It steps in `physics_process` like every fighter: skips during the impact and cast freezes, keeps
to the view span and the lane, reserves the attack tokens through the director while armoured.

## Changes to existing Rust

| File | Change |
| --- | --- |
| `fighters.rs` | `FighterRef::Boss(Gd<Boss>)`; every match covers it |
| `magic.rs` | `SpellTarget` trait; a helper that applies the spell to a node of any target class |
| `hero.rs` | the spell's loop goes through the helper (no per-class branch) |
| `enemy.rs` | `impl SpellTarget for Enemy` (its current `take_spell`); `revoke_turn()` |
| `training_dummy.rs` | `impl SpellTarget for TrainingDummy` |
| `crowd.rs` | `AttackTokens::reserve`, `release`; `grant` gives nothing while reserved |
| `wave_director.rs` | `reserve_turns(owner)`, `release_turns(owner)`; revokes unstarted turns while reserved |
| `run.rs` | `boss_defeated` in `RunRecord`; `clear_stage(boss_defeated)`; `stage_cleared(…, boss_defeated: bool)` |
| `tuning.rs` | the `boss` section, the three `look` keys, `EncounterContent` |
| `stage.rs` | `#[export] boss_scene`; boss encounters spawn it; `boss()`, `skip_to_boss()` |

## Scenes

```text
world/boss.tscn
└── Boss (Rust)
    └── Body      Polygon2D (invisible box), boss_body.gd
        ├── Rim
        └── Shape  the silhouette: horned crown, cloak, long-bladed polearm (original shapes)
```

`stage.tscn`: `Stage.boss_scene = boss.tscn`; the last encounter is the boss; `Hud` gains `BossBar`
and `BossBanner`; a `BossMood` node; the overlay handles F11 and F12.

## Presentation scripts (GDScript, no state)

| Script | Role |
| --- | --- |
| `world/boss_body.gd` (new, extends `silhouette.gd`) | rim flare by `telegraph()`, phase-two rim colour, lean by `telegraph() × look.boss_lean_degrees` toward the facing, sink and fade by `dying_progress()` |
| `ui/boss_bar.gd` (new) | bottom bar "Ash Warlord" with the boss's health, shown while a boss is alive |
| `ui/boss_banner.gd` (new) | "Ash Warlord" banner while the boss is entering |
| `ui/boss_mood.gd` (new) | vignette strength + `look.boss_dim` while a living boss exists |
| `ui/end_screen.gd` | "Ash Warlord defeated" line when `stage_cleared`'s `boss_defeated` is true |
| `world/screen_shake.gd`, `debug/debug_hitboxes.gd` | include `Boss` |
| `debug/debug_overlay.gd` | F11 `skip_to_boss()`, F12 `set_health_near_threshold()` on `Stage.boss()` |
