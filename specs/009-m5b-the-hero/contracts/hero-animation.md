# Contract: hero animation nodes and getters

## Rules side: new read-only `Hero` getters

All `#[func]`, each with a `///` doc comment, none changing state. Values as in
[data-model.md](../data-model.md).

```rust
/// What the hero is doing, for drawing.
#[derive(GodotConvert, Debug, Clone, Copy, PartialEq, Eq)]
#[godot(via = i64)]
pub enum HeroState { Free = 0, Attacking = 1, HitStun = 2, Casting = 3, Dead = 4 }

/// The part of the hero's swing, for drawing.
#[derive(GodotConvert, Debug, Clone, Copy, PartialEq, Eq)]
#[godot(via = i64)]
pub enum HeroAttackPhase { WindUp = 0, Active = 1, Recovery = 2 }

fn state(&self) -> HeroState
fn attack_phase(&self) -> HeroAttackPhase
fn phase_progress(&self) -> f32
fn velocity(&self) -> Vector2
fn facing_x(&self) -> f32
fn is_stunned_from_behind(&self) -> bool
```

Existing getters used as before: `is_dead()`, `is_invulnerable()`, `body_size()`, and the
signals `was_hit` and `died`. `cast_progress()` is unchanged.

GDScript mirrors the enums with the same values:

```gdscript
enum HeroState { FREE = 0, ATTACKING = 1, HIT_STUN = 2, CASTING = 3, DEAD = 4 }
enum HeroAttackPhase { WIND_UP = 0, ACTIVE = 1, RECOVERY = 2 }
```

## Scene tree (`main.tscn`, the hero)

```text
Hero (Rust)
└── Body              Polygon2D, M4b box, self_modulate alpha 0, hero_body.gd
    ├── Rim           Node2D: rim copies, built at ready (drawn first)
    ├── Shape         Node2D: flash ShaderMaterial (drawn second)
    │   └── Hips      Node2D pivot, use_parent_material … the rig (research R2)
    └── HeroAnimator  AnimationPlayer, hero_animator.gd, callback mode manual, root node ".."
```

Node names `Body`, `Rim` and `Shape` must not change: Rust reads `Body`; `HitFlash` and
`Silhouette` read `Rim` and `Shape`. Every node under `Shape` sets `use_parent_material`.

## Scripts

| Script | Change |
| --- | --- |
| `world/silhouette.gd` | Copies every `Polygon2D` under `Shape` at any depth into `Rim`; each physics step calls `_pose(delta)` (a new virtual, empty by default), right after the fighter's own step; each frame sets each copy's global transform to its piece's plus the rim offset in world space. Scaling, colour and flare as in M5a. (Posing moved to the physics step while implementing; see research.) |
| `world/hero_body.gd` | `_pose(delta)` calls `HeroAnimator.pose(hero, delta)`; `_extra_scale()` returns `(facing_x, 1)`; the death tween is removed (the `death` clip replaces it); blink unchanged. |
| `world/hero_animator.gd` | New. `class_name HeroAnimator extends AnimationPlayer`. `pose(hero: Hero, delta: float)` picks the clip from the hero's state (data-model table), cuts or blends into it, then seeks (scrubbed) or advances (loops, death). Holds nothing but the AnimationPlayer's own playback. Advances nothing while `HitStop.is_frozen()`. |
| `world/enemy_body.gd`, `world/hit_flash.gd` | Unchanged. |

## Guarantees

- Every physics step, the pose is the one for the hero's state after that step: a state change
  shows on the first frame drawn after it (no delay), cutting into scrubbed clips and `death`.
- The rim copies are moved after the pose, every drawn frame.
- Nothing in the animation writes to the hero, the tuning or any rules-side object.
