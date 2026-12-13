# Data Model: M9b The Grunt

Nothing here is saved or read by a rule. Rust owns the enemy's mode; everything below either describes
art or is derived from that mode each step.

## Piece

Ten, each one image in `godot/art/grunt/`, format as in
[M9a's art contract](../014-m9a-the-painted-hero/contracts/art-files.md).

| Piece | Pivot under `Body` | Parent | Glows |
| --- | --- | --- | --- |
| `torso` | `Shape/Hips/Torso` | none | |
| `head` | `Shape/Hips/Torso/Head` | `torso` | |
| `arm_far` | `Shape/Hips/Torso/ArmFar` | `torso` | |
| `arm_upper_near` | `Shape/Hips/Torso/ArmNear` | `torso` | yes |
| `arm_lower_near` | `Shape/Hips/Torso/ArmNear/ForearmNear` | `arm_upper_near` | yes |
| `blade` | `Shape/Hips/Torso/ArmNear/ForearmNear/Blade` | `arm_lower_near` | yes |
| `thigh_far` | `Shape/Hips/LegFar` | `torso` | |
| `shin_far` | `Shape/Hips/LegFar/ShinFar` | `thigh_far` | |
| `thigh_near` | `Shape/Hips/LegNear` | `torso` | |
| `shin_near` | `Shape/Hips/LegNear/ShinNear` | `thigh_near` | |

**Rules**: no masks; one shared scale; figure 82 to 85 px tall in the game with its soles at `y = 0`;
torso at least 35 px wide; every piece has one line in `pivots.txt`. The far arm hangs
from the torso and is drawn just behind it, as the hero's is. It is split at the elbow only if a clip
needs the bend.

## EnemyState

The enemy's mode as a whole number, for drawing. Mirrored in GDScript with the same values.

| Value | Name | Progress |
| --- | --- | --- |
| 0 | `ENTERING` | 0 |
| 1 | `WAITING` | 0 |
| 2 | `RETREATING` | 0 |
| 3 | `APPROACHING` | 0 |
| 4 | `WIND_UP` | through the wind-up |
| 5 | `ACTIVE` | through the active part |
| 6 | `RECOVERY` | through the recovery |
| 7 | `HIT_STUN` | through the stun |
| 8 | `KNOCKED_DOWN` | through `magic.knockdown_time` |
| 9 | `DYING` | through `run.death_fade_time` |

Progress runs from 0 to 1; a part of length 0 reads 1.

## Clip

| Clip | Played | Notes |
| --- | --- | --- |
| `idle` | loop | calm breathing; nobody left to fight |
| `walk` | loop, by speed | negative speed plays it backwards |
| `waiting` | loop | tense, restless, blade ready; also the shuffle |
| `wind_up`, `strike`, `recovery` | by progress | widest arc a quarter of the way through `strike` |
| `hit_stun` | by progress | flinch and stagger |
| `knocked_down` | by progress | fall, lie still, scramble up |
| `knocked_again` | by progress | the same, starting on the ground |
| `dying` | by progress | starts in a low crouch |
| `dying_lying` | by progress | starts on the ground |
| `ride` | loop | seated, knees bent |
| `ride_sweep` | by progress | one clip, a third each for wind-up, active and recovery |

## EnemyVisualConfig

One `.tres` per character. Presentation only.

| Field | Type | Rule | Grunt |
| --- | --- | --- | --- |
| `player_path` | `NodePath` | finds an `AnimationPlayer` | `../Clips` |
| `clips` | `Dictionary[StringName, StringName]` | role to clip name; a missing role falls back to `idle` | same names |
| `walk_reference_speed` | `float` | above 0; px/s at which a planted foot stays still | measured from the clip |
| `walk_min_speed` | `float` | 0 or more; below it the enemy shuffles | 60 |
| `rise_from` | `float` | 0 to 1; the share of the knocked-down clips after which the figure is more than halfway up | measured from the clips |
| `glow_pieces` | `Array[NodePath]` | pivots under `Body` whose `Art` glows | the three above |

These describe the drawing (they change only if the clip is redrawn), so they sit with the art, not in
`tuning.json`.

## Look values

See [contracts/tuning-data.md](contracts/tuning-data.md).

## What is shown when

| Situation | Clip | Glow |
| --- | --- | --- |
| Run not playing, enemy alive and not knocked down | `idle` (`ride` if mounted) | off |
| Mounted, sweeping | `ride_sweep` | wind-up only |
| Mounted, otherwise | `ride` | off |
| `WIND_UP` on foot | `wind_up` | rises, then holds |
| `ACTIVE`, `RECOVERY` | `strike`, `recovery` | off |
| `HIT_STUN` | `hit_stun` | off |
| `KNOCKED_DOWN` | `knocked_down`; `knocked_again` if hit again before `rise_from` | off |
| `DYING` | `dying`; `dying_lying` if it was knocked down and not past `rise_from` | off |
| Any other mode, speed along the lane at or above `walk_min_speed` | `walk` | off |
| Any other mode, slower | `waiting` | off |

Looping clips blend into each other over `animation.blend_time`. Everything else cuts.
