# Contract: the animation source

Splits M9b's [EnemyAnimator](../../015-m9b-the-grunt/contracts/enemy-animator.md) without changing what it
shows. That contract still describes a grunt and a brute, except `pose`, below.

## `AnimSource` (`godot/world/anim_source.gd`, `extends RefCounted`)

What the animator asks, each physics step. The base has safe answers (idle, no telegraph); each class
overrides them.

| Method | Answer |
| --- | --- |
| `role(shown: StringName, shown_at: float) -> StringName` | The role to show, given the one showing now and how far through it is (0 to 1) |
| `is_loop(role: StringName) -> bool` | Whether the role plays by itself or is scrubbed |
| `progress(role: StringName) -> float` | For a scrubbed role: how far through it, 0 to 1 |
| `rate(role: StringName, length: float) -> float` | For a loop: clip seconds per second; negative plays backwards |
| `telegraph_progress() -> float` | How far through a wind-up, 0 to 1, or `NO_TELEGRAPH` (−1) when none is shown |
| `instance_id() -> int` | The fighter's id, for the loop's starting point |

A source keeps no state, and never touches the `AnimationPlayer` or a sprite.

## `EnemyAnimSource` (`godot/world/enemy_anim_source.gd`)

Made with the `Enemy` and its config. Holds today's `_role_for`, `_down_role`, `_death_role`, `_is_swinging`,
`_scrub_to`, `_rate` and the wind-up test of `_glow_for`, moved as they are, with the `EnemyState` numbers.

## `BossAnimSource` (`godot/world/boss_anim_source.gd`)

Made with the `Boss` and its config. The first row that fits:

| `Boss.mode()` | Role | Placed by |
| --- | --- | --- |
| `Dying` | `dying` | progress |
| any, when `Run.is_playing()` is false | `idle` | breath |
| `Entering` | `walk` | speed |
| `Approaching` | `walk`, or `waiting` under `walk_min_speed` along the lane | speed |
| `Deciding` | `idle` | breath |
| `CleaveWindUp`, `CleaveActive`, `CleaveRecovery` | `wind_up`, `strike`, `recovery` | progress |
| `ChargeBackOff` | `back_off` | speed |
| `ChargeAlign` | `align` | speed, never slower than 1 |
| `ChargeWindUp` | `charge_wind_up` | progress |
| `Charging` | `run` | speed ÷ `run_reference_speed` |
| `ChargeStunned` | `charge_stagger` | progress |
| `Stunned` | `hit_stun` | progress |
| `PhaseShift` | `phase_shift` | progress |
| `Summon` | `summon` | progress |

- **By speed** means `velocity().x × facing_x() ÷ walk_reference_speed`, negative when it backs away.
  `waiting` and `align` use `max(1, speed ÷ walk_min_speed)`, as a grunt's shuffle.
- `telegraph_progress()` is `mode_progress()` in `CleaveWindUp` and `ChargeWindUp` while the run is playing,
  else `NO_TELEGRAPH`. It does not use `Boss.telegraph()`, which also rises in the phase shift.

## `EnemyAnimator` (the core)

| Member | Change |
| --- | --- |
| `var source: AnimSource` | New. Set by the body before the first `pose`; without one nothing is shown |
| `pose(delta: float)` | Was `pose(enemy, delta)` |
| `set_glow_hidden`, `glow_level`, `config` | None |

The core names no fighter class. Glow level: 0 for `NO_TELEGRAPH`, 1 if the ramp is 0, else
`min(progress ÷ ramp, 1)`.

## Who sets the source

- `painted_enemy_body.gd`: an `EnemyAnimSource` when ready, then `pose(delta)`. Nothing else there changes.
- `boss_body.gd`: a `BossAnimSource`.

## `EnemyVisualConfig`

One new field: `run_reference_speed`, the speed in px/s at which a planted foot of the run clip keeps still
(default 100). `grunt_visual.tres` and `brute_visual.tres` are not edited.

## Proof

Before `BossAnimSource` is written, every `grunt_*` and `brute_*` check passes unedited, and `fight_trace`,
`arena_boxes` and the brute and beast pictures of `other_looks` equal the baseline.
