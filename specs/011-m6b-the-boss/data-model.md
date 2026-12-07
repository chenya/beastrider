# Data Model: M6b The Boss

Rules-side state is Rust; presentation reads it and holds none. Field names match the tuning file
([contracts/tuning-data.md](contracts/tuning-data.md)); node names in
[contracts/boss-nodes.md](contracts/boss-nodes.md).

## Boss (new, `boss.rs`)

| Field | Type | Meaning |
| --- | --- | --- |
| `mode` | `BossMode` | What it is doing (below) |
| `phase` | `BossPhase::{One, Two}` | Phase two once health first falls to the threshold |
| `phase_pending` | bool | The threshold was crossed during an armoured mode; switch when it ends |
| `health` | `Health` | Shared rule; `boss.max_health` |
| `facing` | `Facing` | Toward the target, except while charging (locked) |
| `guard` | `Countdown` | The stagger guard (R5); hits do not stagger while it runs |
| `history` | (last attack, count) | For `max_repeat` (R3) |
| `knockback` | `Option<Knockback>` | Only from a stagger |
| `director` | `Option<Gd<WaveDirector>>` | Given by the `Stage`; for the Summon and the token reservation |

### BossMode (every match exhaustive)

| Mode | Armoured | Hittable | Ends when | Next |
| --- | --- | --- | --- | --- |
| `Entering` | – | no | fully inside the view from the right edge | `Deciding` |
| `Deciding(pause)` | no | yes | pause runs out | by the choice rule: `Approaching` or `ChargeBackOff` |
| `Approaching` | no | yes | target within `cleave.reach` and the depth tolerance; or after `approach_max_time` | `Cleave`; or the choice rule again from far range |
| `Cleave(attack)` | yes | yes | its wind-up, active and recovery times | `Deciding` (or phase shift if pending) |
| `ChargeBackOff` | yes | yes | at the edge farther from the target | `ChargeAlign` |
| `ChargeAlign` | yes | yes | at the target's depth (or after `charge.align_max_time`) | `ChargeWindUp` (depth and direction locked) |
| `ChargeWindUp(t)` | yes | yes | `charge.wind_up_time` | `Charging` |
| `Charging(run)` | yes | yes | reaches the far edge | `ChargeStunned` |
| `ChargeStunned(t)` | no | yes | `charge.stun_time` | `Deciding` (or phase shift) |
| `Stunned(t)` | no | yes | `stun_time` | `Deciding` with its remaining pause; guard starts |
| `PhaseShift(t)` | yes | yes | `phase_shift_time` | `Summon` |
| `Summon(t)` | yes | yes | `summon_time` (grunts sent at its start) | `Deciding` |
| `Dying(t)` | – | no | `death_time` | freed |

A non-armoured, hittable mode staggers on a hit unless the guard runs; every hit does damage. At 0
health from any mode: `Dying`, `boss_defeated` emitted, points and a kill counted once.

### Choice rule (R3)

`choose(distance_x, close_range, weights, roll, history, max_repeat) -> Approach | Charge`:
`distance_x ≤ close_range` → Approach; else Charge if `roll < charge / (charge + cleave)`, except
when the last `max_repeat` choices were all the same, which forces the other.

### Charge (R4)

`back_off_target(view, target_x, half_width)` → the far edge's x; `charge_run { depth, direction,
end_x, hit: Vec<InstanceId> }`; each tick moves `charge.speed × delta` toward `end_x`, never past it.

## Tokens (`crowd.rs`)

`AttackTokens` gains `reserved_by: Option<T>`; `reserve(id)`, `release(id)`; `grant` returns nothing
while reserved. The director also calls `Enemy::revoke_turn()` on holders that are not yet
attacking while reserved.

## Encounters (`tuning.rs`)

```rust
enum EncounterContent { Waves(Vec<WaveSpec>), Boss }
struct EncounterSpec { x: f32, content: EncounterContent }
```

At most one `Boss`, only as the last encounter.

## Run (`run.rs`)

`RunRecord` gains `boss_defeated: bool`, set by `clear_stage(boss_defeated)`; reset by `restart`.
`stage_cleared(kills, score, time, best, boss_defeated)`.

## Stage (`stage.rs`)

`StageEvent::Locked(i)` with a boss encounter → spawn the boss (`boss_scene`) instead of
`run_waves`. New: `boss()` getter, `skip_to_boss()` (F11), and `Finished` after the boss's death
(`boss_defeated` → free enemies, beat freeze → boss freed → `Finished`).

## Presentation (no state)

| Node | Reads |
| --- | --- |
| `BossBody` (`boss_body.gd`) | `telegraph()`, `phase()`, `dying_progress()`, `facing_x()` |
| `BossBar` (`boss_bar.gd`) | `Stage.boss()`: `health()`, `max_health()` |
| `BossBanner` (`boss_banner.gd`) | `Stage.boss()` entering |
| `BossMood` (`boss_mood.gd`) | whether a living boss exists; `look.boss_dim` |
