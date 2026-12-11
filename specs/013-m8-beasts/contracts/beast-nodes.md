# Contract: beast nodes, inputs and debug for M8

What GDScript and the scenes can rely on. Everything not listed keeps its M7 contract.

## `Beast` (Rust class, `Node2D`, new)

Origin at its feet; added to `World` (Y-sorted) and to the group `beasts`; never to a team group.

| Func | Returns | Meaning |
| --- | --- | --- |
| `is_idle()` | `bool` | No rider. |
| `rider_player()` | `int` | The riding player's index, 0 if idle or ridden by an enemy. |
| `is_enemy_ridden()` | `bool` | A grunt rides it. |
| `enemy_thrown()` | `bool` | An enemy rider has come off it. |
| `facing_x()` | `float` | −1 or 1. |
| `velocity()` | `Vector2` | Its last move, px/s (0 while idle). |
| `sweep_phase()` | `int` | The rider's sweep: −1 none, 0 wind-up, 1 active, 2 recovery. |
| `sweep_progress()` | `float` | 0–1 through the current sweep phase. |
| `body_rect()` | `Rect2` | Its body outline, for F2 (not a hurtbox). |
| `body_size()` | `Vector2` | `body_width` × `body_height`, which its silhouette is scaled to (as every fighter's). |
| `bob_amount()` | `float` | From tuning, for the drawing. |

No signals. It cannot be hit: no `take_hit`, no `SpellTarget`.

## `Hero` (changed)

| Func | Returns | Meaning |
| --- | --- | --- |
| `is_mounted()` | `bool` | New. Riding a beast. |
| `mount_lift()` | `float` | New. `beast.saddle_height` while mounted, else 0: the rig's upward lift. |
| `attack_box()` | `Rect2` | While sweeping, the whole two-sided sweep box; otherwise as before. |
| `hurtbox()` | `Rect2` | Lifted by `mount_lift()` while mounted (drawing only; hits compare feet depth). |
| `attack_phase()`, `phase_progress()` | as before | Cover the sweep too; the animator chooses `lean` over the axe clips while mounted. |

Input: `p{n}_mount` read with the other actions; a missing action is the usual set-up error.

## `Enemy` (changed)

| Func | Returns | Meaning |
| --- | --- | --- |
| `is_mounted()` | `bool` | New. |
| `mount_lift()` | `float` | New. As for the hero. |
| `attack_box()`, `hurtbox()`, `is_winding_up()` | as before | Cover the sweep and the lift. |

Rust only: `Enemy::ride(beast)` before it enters the tree (the director's spawn).

## `WaveDirector` (changed)

| Member | Meaning |
| --- | --- |
| `@export beast_scene: PackedScene` | New. `world/beast.tscn`; set on the stage's director. |
| `spawn_beast_beside(hero: Hero)` | New `#[func]`. An idle beast beside the hero, on the side with more room, inside the screen and the lane. For Shift+F3. |
| riders in waves | A wave's `beast_riders` spawn as a grunt and a beast entering together from one edge. |

## Input Map (`project.godot`)

| Action | Keys | Pad (added by `InputSetup` for the claiming player) |
| --- | --- | --- |
| `p1_mount` | L | Y (`JOY_BUTTON_Y`) |
| `p2_mount` | KP 3 | Y |
| `debug_spawn_beast` | Shift+F3 | none |

`debug_spawn_grunt` (F3) is read with exact matching, so Shift+F3 sends no grunt.

## Debug (debug builds only)

- **F2**: the sweep's box on both sides during its active part; each rider's hurtbox lifted; each
  beast's body as a thin outline in a neutral colour, never the hurtbox colour.
- **Shift+F3**: `spawn_beast_beside(player 1's hero)`.
- **F1 overlay**: per joined hero, `mounted` or not; per beast, `idle` / `ridden by P1` /
  `ridden by P2` / `ridden by a grunt`, and `enemy thrown` once true.
- Release builds: none of the above, as before.

## Scenes

- `world/beast.tscn`: root `Beast`; `Rims` and `Body` containers (M5b); Polygon2D `Torso`, `Head`,
  `LegFront`, `LegBack`, and a `TailPivot` holding `Tail`; script `world/beast_body.gd` on the
  `Body` container (never on the root, whose Rust `ready()` a script would replace).
- `world/hero.tscn`: animation clips `ride` and `lean` in the hero's `AnimationPlayer`.
- `stage.tscn`: `WaveDirector.beast_scene` set.
