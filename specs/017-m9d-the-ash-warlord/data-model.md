# Data Model: M9d The Ash Warlord

Nothing here is saved, and no rule reads it. Modes, progress and velocity are in
[what `Boss` tells the animations](contracts/boss-state.md); which mode shows which role is in
[the animation source](contracts/animation-source.md).

## Piece

Twelve, each one image in `godot/art/warlord/`, format as in
[M9a's art contract](../014-m9a-the-painted-hero/contracts/art-files.md), without masks.

| Piece | Pivot under `Body` | Parent | Glows ember | Seams |
| --- | --- | --- | --- | --- |
| `torso` | `Shape/Hips/Torso` | none | | yes |
| `head` (with crown) | `Shape/Hips/Torso/Head` | `torso` | | yes |
| `cloak` | `Shape/Hips/Cloak` | `torso` | | never |
| `arm_upper_far` | `Shape/Hips/Torso/ArmFar` | `torso` | yes | never |
| `arm_lower_far` | `Shape/Hips/Torso/ArmFar/ForearmFar` | `arm_upper_far` | yes | never |
| `arm_upper_near` | `Shape/Hips/Torso/ArmNear` | `torso` | yes | never |
| `arm_lower_near` | `Shape/Hips/Torso/ArmNear/ForearmNear` | `arm_upper_near` | yes | never |
| `polearm` | `Shape/Hips/Torso/ArmNear/ForearmNear/Polearm` | `arm_lower_near` | yes | never |
| `thigh_far` | `Shape/Hips/LegFar` | `torso` | | if painted |
| `shin_far` | `Shape/Hips/LegFar/ShinFar` | `thigh_far` | | if painted |
| `thigh_near` | `Shape/Hips/LegNear` | `torso` | | if painted |
| `shin_near` | `Shape/Hips/LegNear/ShinNear` | `thigh_near` | | if painted |

**Rules** (in-game pixels, at rest):

- 230 to 245 tall to the crown's tip, soles at `y = 0`.
- The body (head, and torso below the shoulder armour's lower edge) is at least 74 wide and inside the box,
  `x` from −55 to 55.
- Arms, shoulder armour and cloak stay inside `x` from −63 to 63. The polearm is free.
- The height of the armour's lower edge is written down with the size report and reused on the placed rig.
- From the near fist's grip to the polearm's tip is at most 150, so the levelled polearm can keep to its 90 px limit
  (below) with the fist beside the body, while the upright tip still passes the crown.
- No orange or red on an arm or the polearm, where the ember glow has to show.

## Seam image

`<piece>_seams.png`: the same canvas as its piece, transparent but for the seams, painted light so the tuned
colour decides the hue. Listed in `docs/art-files.md` and the assets log like a piece, but not in
`pivots.txt`.

## Clip

Fifteen, in `warlord_clips.tres`. Timed clips are 1 second long; only shares of it mean anything.

| Clip | Role | Shows |
| --- | --- | --- |
| `idle` | `idle` | Upright, polearm vertical, slow breath |
| `walk` | `walk` | Long unhurried stride; also the entry |
| `shuffle` | `waiting` | Small steps in the idle stance, for moving in depth |
| `cleave_wind_up` | `wind_up` | Draws the polearm wide and back, and hangs there |
| `cleave_strike` | `strike` | The sweep, widest within the active time |
| `cleave_recovery` | `recovery` | The blade low in front, hauled back to stance |
| `back_off` | `back_off` | Back-stepping, polearm across the body |
| `align` | `align` | Small steps, knees bending, polearm half lowered |
| `charge_wind_up` | `charge_wind_up` | Polearm level from the first frame, sinking into a deep crouch |
| `run` | `run` | Full run, polearm level |
| `charge_stagger` | `charge_stagger` | Rocks at the edge, propped on the polearm, then straightens |
| `summon` | `summon` | Polearm raised high in both hands, and held |
| `recoil` | `hit_stun` | Starts bent back, returns to stance |
| `phase_shift` | `phase_shift` | Pulls itself up, chest open, polearm low: unlike any wind-up |
| `dying` | `dying` | Knees give, sinks to them, head bows |

With the entry, which is the walk, these cover FR-002's fifteen animations; `shuffle` is extra.

**Rules**:

- Every clip has a key on every track, so no pose leaks into the next.
- The far hand is at most 3 px off the haft at every key.
- `walk` and `back_off` share one ground speed.
- `cleave_wind_up` ends near where `cleave_strike` starts, and so on through each attack. `cleave_recovery`,
  `charge_stagger`, `summon`, `recoil` and `phase_shift` end in the idle stance.
- `recoil` and `dying` start with bent knees.
- In `charge_wind_up` and `run` the polearm's tip is at most 90 px past the front of the hurtbox (`x` up to 145), so
  it reaches a hero no more than 0.1 s before the blow at 900 px/s.
- The order "crouch and level", "draw back", "raise", "open the chest" keeps the four poses apart when filled
  black.

## Config: `warlord_visual.tres`

| Field | Value |
| --- | --- |
| `clips` | the roles and clips above |
| `walk_reference_speed`, `run_reference_speed` | printed by the builder; near 110 and 900 |
| `walk_min_speed` | chosen with the clips, below the 90 px/s entry |
| `glow_pieces` | the pivots of both upper arms, both forearms and the polearm |

## Look values: `look` in `godot/data/tuning.json`

| Field | Start | Rule |
| --- | --- | --- |
| `boss_seam_color` | `#d81030` | colour |
| `boss_seam_strength` | 1.2 | 0 or more |
| `boss_seam_pulse` | 0 | 0 to 0.5, optional, default 0 |
| `boss_seam_note` | text naming both colours | never read |

Removed: `boss_phase_two_rim_color`, `boss_lean_degrees`. A wrong value rejects the whole reload, as today.

## Seam level

| Moment | Level |
| --- | --- |
| Phase one | 0 |
| Phase shift | rises with `mode_progress()` |
| Rest of phase two | 1 |
| Dying | stays; the figure's fade dims it |
| While a white flash shows | hidden, level kept |
