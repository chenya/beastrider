# Data Model: M9c The Brute

Nothing here is saved or read by a rule. The enemy's states, their progress and what is shown when are
[M9b's](../015-m9b-the-grunt/data-model.md) and do not change; this file has only what is the brute's own.

## Piece

Eleven, each one image in `godot/art/brute/`, format as in
[M9a's art contract](../014-m9a-the-painted-hero/contracts/art-files.md), without masks.

| Piece | Pivot under `Body` | Parent | Glows |
| --- | --- | --- | --- |
| `torso` | `Shape/Hips/Torso` | none | |
| `head` | `Shape/Hips/Torso/Head` | `torso` | |
| `arm_upper_far` | `Shape/Hips/Torso/ArmFar` | `torso` | |
| `arm_lower_far` | `Shape/Hips/Torso/ArmFar/ForearmFar` | `arm_upper_far` | |
| `arm_upper_near` | `Shape/Hips/Torso/ArmNear` | `torso` | yes |
| `arm_lower_near` | `Shape/Hips/Torso/ArmNear/ForearmNear` | `arm_upper_near` | yes |
| `club` | `Shape/Hips/Torso/ArmNear/ForearmNear/Club` | `arm_lower_near` | yes |
| `thigh_far` | `Shape/Hips/LegFar` | `torso` | |
| `shin_far` | `Shape/Hips/LegFar/ShinFar` | `thigh_far` | |
| `thigh_near` | `Shape/Hips/LegNear` | `torso` | |
| `shin_near` | `Shape/Hips/LegNear/ShinNear` | `thigh_near` | |

**Rules** (in-game pixels, at rest):

- Height 120 to 130, soles at `y = 0`.
- The body is the `head` layer and the `torso` layer below the shoulder armour's lower edge: at least 48 wide,
  and inside the box, `x` from −36 to 36.
- The arms, and the `torso` layer from the armour's lower edge up, stay inside `x` from −44 to 44. The club is
  free.
- The shoulder hump, armour, belt and kilt are part of `torso`. The height of the armour's lower edge is written
  down with the size report, so the same line is used when the placed rig is measured.
- Every piece has one line in `pivots.txt`.

## Clip

Eleven, in `brute_clips.tres`. What each shows is in [research R4](research.md).

| Clip | Played |
| --- | --- |
| `idle`, `waiting` | loop |
| `walk` | loop, by speed; backwards when backing off |
| `wind_up`, `strike`, `recovery`, `hit_stun` | by progress |
| `knocked_down`, `knocked_again`, `dying`, `dying_lying` | by progress |

**Rules**:

- Every clip has a key on every track, so no pose leaks from one clip to the next.
- Timed clips are 1 second long; only shares of it mean anything.
- `strike` is widest a quarter of the way through.
- `wind_up` has the club behind and above the shoulder from half-way on.
- `hit_stun` starts at its strongest pose; both feet stay planted.
- Clips that follow each other meet: `wind_up` ends near where `strike` starts, `strike` ends where
  `recovery` starts, and `recovery`, `hit_stun` and both knocked-down clips end in the ready pose.

## Config: `brute_visual.tres`

| Field | Value |
| --- | --- |
| `player_path` | `../Clips` (the default) |
| `clips` | the eleven above, each role to the clip of the same name; no `ride`, no `ride_sweep` |
| `walk_reference_speed` | printed by the builder; close to 100 |
| `walk_min_speed` | 60 (the default): between the 40 px/s drift and the 100 px/s walk |
| `rise_from` | the share of the knocked-down clips at which the figure is more than half-way up; from the clips |
| `glow_pieces` | the pivots of `arm_upper_near`, `arm_lower_near` and `club` |
