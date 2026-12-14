# Contract: EnemyAnimator

`class_name EnemyAnimator extends Node`, with `@export var config: EnemyVisualConfig`. It reads the enemy,
`Run`, `HitStop` and `Tuning`, writes only to its `AnimationPlayer` and its glow sprites, and keeps no
record of what the enemy was doing.

## Interface

| Method | Meaning |
| --- | --- |
| `pose(enemy: Enemy, delta: float)` | Shows this step's pose and glow. Called once per physics step, after the enemy's step. |
| `set_glow_hidden(hidden: bool)` | Hides the glow while the white flash shows. |
| `glow_level() -> float` | The glow now, 0 to 1, for checks. |

## Choosing the clip

The first row that fits in "What is shown when" in [the data model](../data-model.md).

- The enemy was knocked down **again** when a knocked-down clip is showing and its progress is more than 5%
  of the clip behind the position shown. If that position was before `rise_from`, `knocked_again` is
  chosen; otherwise `knocked_down`, from its start. The choice stays until the enemy leaves that state or is
  knocked down again.
- `dying_lying` is chosen on entering `DYING` if a knocked-down clip was showing, before `rise_from`;
  otherwise `dying`. The choice stays until the enemy is removed.
- A clip missing from the library falls back to `idle`, so the game stays playable while clips are made.

## Placing the clip

| Kind | Position |
| --- | --- |
| By progress | `phase_progress() × length`, every step, nothing in between |
| `ride_sweep` | `(part + phase_progress()) ÷ 3 × length`, part 0, 1, 2 |
| `walk` | advances by `delta × forward speed ÷ walk_reference_speed`; forward speed is `velocity().x × facing_x()`, so it can be negative |
| `waiting` | advances by `delta × max(1, speed ÷ walk_min_speed)` |
| `idle`, `ride` | one loop per breath, at `animation.breath_rate` |

- Loops start at an offset from the enemy's instance id.
- Loop to loop blends over `animation.blend_time`; any other change cuts.
- Nothing advances while `HitStop.is_frozen()` or `Run.is_cast_frozen()`.

## Glow

- Level: `WIND_UP` → `1` if the ramp is 0, else `min(phase_progress() ÷ ramp, 1)`; any other state → 0.
- It is 0 whenever `Run.is_playing()` is false.
- Each overlay is a `Sprite2D` named `Glow` under its piece's `Art`, with the same texture, offset and
  filter, and `res://world/telegraph_glow.tres` as its material. `self_modulate` is the glow colour times
  strength, with the level as alpha. At level 0 it is not visible.
- Colour, strength and ramp are read from `Tuning` every step, so F5 shows on the next one.
