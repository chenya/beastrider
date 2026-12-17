# Contract: what `Boss` tells the animations

Three new `#[func]`s in `rust/src/boss.rs`. They only read; no rule uses them. Everything `Boss` exposes
today keeps its meaning and its numbers.

## `mode() -> BossAction`

The exact part of what it is doing, exported as an integer like `BossStatus`.

| Value | Name | `BossMode` |
| --- | --- | --- |
| 0 | `Entering` | `Entering` |
| 1 | `Deciding` | `Deciding` |
| 2 | `Approaching` | `Approaching` |
| 3 | `CleaveWindUp` | `Cleave`, timer in its wind-up |
| 4 | `CleaveActive` | `Cleave`, active |
| 5 | `CleaveRecovery` | `Cleave`, recovery |
| 6 | `ChargeBackOff` | `ChargeBackOff` |
| 7 | `ChargeAlign` | `ChargeAlign` |
| 8 | `ChargeWindUp` | `ChargeWindUp` |
| 9 | `Charging` | `Charging` |
| 10 | `ChargeStunned` | `ChargeStunned` |
| 11 | `Stunned` | `Stunned` |
| 12 | `PhaseShift` | `PhaseShift` |
| 13 | `Summon` | `Summon` |
| 14 | `Dying` | `Dying` |

The conversion is an exhaustive `match`, so a new mode does not compile until it has a value.

## `mode_progress() -> f32`

0 at the start of the current part towards 1 at its end, from that part's own timer or countdown.

- `Entering`, `ChargeBackOff` and `Charging` have no length and read 0.
- A part of length 0 reads 1.
- In a Cleave it restarts with each of the three parts.
- In `Dying` it equals `dying_progress()`.

## `velocity() -> Vector2`

Its own walk or run in its last step, in px/s, after the lane and edge clamps.

- Zero when it did not move itself: deciding, cleaving, winding up, stunned, shifting, summoning, dying, or
  stopped because every hero has fallen.
- The boss's step returns early once every hero has fallen, so the field is cleared there too.
- During the impact freeze and the cast it keeps its value; the stride and the cloak hold still by themselves.
- Knockback is not included.

## Tests (Rust)

- Every `BossMode` maps to its value, and `BossStatus` still maps as before.
- `mode_progress` at the start, middle and end of each timed part, in each part of the Cleave, at length 0,
  and for the parts with no length.
- Velocity needs a running scene, so `warlord_motion.gd` checks it against the positions.
