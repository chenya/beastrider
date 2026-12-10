# Contract: classes, methods, scenes and inputs for M7

What each side exposes. Rust items marked `#[func]` or `#[signal]` are callable from GDScript;
GDScript reads them and holds no state ([data-model.md](../data-model.md)).

## Input Map (`project.godot`)

| Action | Keys (physical) | Gamepad (added at run time by `InputSetup` for the claiming device only) |
| --- | --- | --- |
| `p1_left`, `p1_right`, `p1_up`, `p1_down` | A, D, W, S | left stick, D-pad |
| `p1_attack` | J | A (bottom face button) |
| `p1_magic` | K | B (right face button) |
| `p2_left`, `p2_right`, `p2_up`, `p2_down` | ←, →, ↑, ↓ | left stick, D-pad |
| `p2_attack` | Numpad 1 | A |
| `p2_magic` | Numpad 2 | B |

Removed: the arrows, Z and X from player 1. `game_restart` (R) and the debug keys unchanged.

## `RunTracker` (the `Run` autoload, Rust)

| Item | Kind | Meaning |
| --- | --- | --- |
| `is_joined(index: i64) -> bool` | `#[func]` | Whether that player has joined |
| `joined_count() -> i64` | `#[func]` | 1 or 2 |
| `is_down(index) -> bool` | `#[func]` | Fallen and not revived |
| `player_score(index) -> i64`, `player_kills(index) -> i64` | `#[func]` | Per-player stats |
| `score() -> i64`, `kills() -> i64` | `#[func]` | Totals (unchanged names) |
| `best() -> i64` | `#[func]` | The best for this run's kind |
| `run_kind() -> i64` | `#[func]` | 1 or 2 (`RunKind`, mirrored by value) |
| `pad_device(index) -> i64` | `#[func]` | The device a player holds, −1 for none |
| `pad_claimed(index: i64, device: i64)` | `#[signal]` | A pad was claimed; `InputSetup` binds it |
| `player_joined(index: i64)` | `#[signal]` | A player joined (HUD swaps the prompt for the panel) |
| `score_changed(score: i64)` | `#[signal]` | Unchanged: the total |
| `game_over(...)`, `stage_cleared(...)` | `#[signal]` | Unchanged arguments (totals, the kind's best); per-player values through the getters |
| `join(player)`, `hero_fell(player)`, `hero_revived(player)`, `add_kill(player, points)`, `take_join_request()` | Rust only | Used by `Stage`, `Hero`, enemies and the boss |
| `input(event)` | virtual | Pad presses → the claim rule ([R4](../research.md)) |

## `Stage` (Rust)

| Item | Kind | Meaning |
| --- | --- | --- |
| `hero_scene: PackedScene` | `#[export]` | `res://world/hero.tscn`, for player 2 and after a restart |
| `hero(index: i64) -> Option<Gd<Hero>>` | `#[func]` | That joined player's hero, or null |
| join check | each tick | `p2_attack` or a pad join request → spawn at the left edge, lane middle, after player 1 in `World` ([R5](../research.md)) |
| revive | on each encounter clear | Every joined `Dead` hero: `revive(coop.revive_health_share)` |
| camera | each tick | Midpoint target and the pair hold ([R6](../research.md)) |
| `spawn_boss` | changed | Sets the boss's health scale |
| `skip_to_next_encounter`, `skip_to_boss` | changed | Move every joined hero |

## `Hero` (Rust)

| Item | Kind | Meaning |
| --- | --- | --- |
| `player_index: i32` | `#[export]` | 1 or 2; checked on `ready()` |
| `player_index() -> i64` | `#[func]` | For presentation |
| `is_dead() -> bool` | `#[func]` | Unchanged |
| `revived()` | `#[signal]` | The hero got back up |
| `refill_health()`, `refill_magic()` | `#[func]` | Unchanged; the overlay calls them on every joined hero |

## `WaveDirector`, `Enemy`, `Boss` (Rust)

Scaled waves and turns ([R9](../research.md)); held targets ([R8](../research.md)); credit by
`last_hit_by` ([R11](../research.md)). `Boss::set_health_scale(scale: f32)` is Rust-only.
`SpellTarget::take_spell(damage, from_x, caster: PlayerId)`.

## GDScript

| Script | Change |
| --- | --- |
| `autoload/input_setup.gd` (new autoload `InputSetup`) | On `Run.pad_claimed` and on start, adds that device's stick, D-pad, A and B events to `p<n>_*` |
| `world/hero_body.gd` | Rim from `Tuning.player_rim_color(index)`, axe rim tinted by `Tuning.player_weapon_tint(index)`; fades to `Tuning.fallen_hero_alpha()` once fallen; back to full on `revived` |
| `world/hero_animator.gd` | Plays the fall clip backwards on `revived` |
| `ui/health_bar.gd`, `ui/magic_meter.gd` | `@export var player_index: int`; hero from `stage.hero(player_index)` (or the exported hero in Ashen Stand) |
| `ui/score_label.gd`, `ui/kills_label.gd` | `@export var player_index: int`; `Run.player_score` / `player_kills` |
| `ui/join_prompt.gd` (new) | Visible while `not Run.is_joined(2)` on the stage; text names Numpad 1 and a gamepad's A |
| `ui/end_screen.gd`, `ui/game_over.gd` | A line per joined player (score, kills), the total, the best for the run's kind |
| `debug/debug_overlay.gd` | A line per joined hero; F4, F9 on every joined hero |

## Scenes

| Scene | Change |
| --- | --- |
| `stage.tscn` | `Stage.hero_scene`; player 1's HUD pieces get `player_index = 1`; a mirrored player 2 panel (top right) with `player_index = 2` and the join prompt |
| `arena.tscn` | Player 1's HUD pieces get `player_index = 1`; no join |
| `world/hero.tscn` | Unchanged (player index set by the stage before adding it) |
