# Data Model: M7 Local Co-op

Rules-side state is Rust; presentation reads it and holds none. Field names match the tuning file
([contracts/tuning-data.md](contracts/tuning-data.md)); classes and methods in
[contracts/coop-nodes.md](contracts/coop-nodes.md).

## PlayerId (new, `player.rs`)

| Item | Meaning |
| --- | --- |
| `PlayerId(u8)` | 1 or 2; built only by `try_new(i64) -> Option<PlayerId>` (0, 3 and the rest give `None`) |
| `ONE`, `TWO` | The two players |
| `MAX_PLAYERS` | 2 |
| `all()` | Both, lower index first |
| `slot()` | 0 or 1, for `[T; MAX_PLAYERS]` arrays |
| `index()` | 1 or 2, for action names and GDScript |

## Pad claims (new, `player.rs`)

| Item | Meaning |
| --- | --- |
| `PadClaims` | Device id → `PlayerId`, kept until the game closes (a re-plugged pad returns to its player) |
| `PadPress` | `Attack` or `Other` (any other button or a D-pad direction; stick motion never claims) |
| `PadOutcome` | `Owned(PlayerId)` (claimed before: nothing changes), `Claimed(PlayerId)`, `JoinWith(PlayerId)`, `Ignored` |

Rule `press(device, press, p2_joined)` (clarified):

| Pad | Player 2 joined | Press | Outcome |
| --- | --- | --- | --- |
| claimed by P | any | any | `Owned(P)` |
| free | no | `Attack` | `JoinWith(TWO)` (claims it for player 2) |
| free | no | `Other` | `Claimed(ONE)` if player 1 has no pad, else `Ignored` |
| free | yes | any | `Claimed` for player 1 if they have no pad, else player 2 if they have none, else `Ignored` |

## Roster (in `RunRecord`, `run.rs`)

| Field | Type | Meaning |
| --- | --- | --- |
| `joined` | `[bool; MAX_PLAYERS]` | Player 1 always; player 2 from their join until the game closes; kept on restart |
| `down` | `[bool; MAX_PLAYERS]` | Fallen and not yet revived; cleared on restart |
| `stats` | `[PlayerStats; MAX_PLAYERS]` | `score`, `kills` per player; cleared on restart |
| `kind` | `RunKind::{OnePlayer, TwoPlayer}` | `TwoPlayer` once player 2 joins; on restart, from who is joined |
| `best` | `[i64; 2]` by `RunKind` | Session bests of the run's total (clarified) |
| `pads` | `PadClaims` | Kept on restart |
| `join_request` | `Option<PlayerId>` | A pad's `JoinWith`, waiting for the stage (R5) |

Derived: `total()` = sum of the scores; `joined_count()`; `all_down()` = every joined player down.

### Run state (as M6a, with the new end rule)

| From | Event | To |
| --- | --- | --- |
| `Playing` | `hero_fell(p)` and `all_down()` | `GameOver` (total compared with the kind's best) |
| `Playing` | `hero_fell(p)` with a partner up | `Playing` |
| `Playing` | `clear_stage` | `StageClear` (as M6b) |
| any | `restart()` | `Playing`, stats and `down` cleared, `joined` and `pads` kept |

## Hero (changed, `hero.rs`)

| Field / rule | Change |
| --- | --- |
| `player_index: i32` (export) | Checked into `player: PlayerId` on `ready()` |
| `Dead` mode | Entered as before; calls `Run.hero_fell(player)` instead of `end_run()` |
| `revive(share)` | `Dead` → `Free`: health `max(1, share × max)`, magic kept, invulnerability started, clamped onto the screen; emits `revived` |
| magic press | Dropped while a cast freeze runs; kept through an impact freeze (R10) |
| blows | `Hit.by = Some(player)`; spells pass `caster = player` |

## Enemy and Boss (changed)

| Field / rule | Change |
| --- | --- |
| `target: Option<InstanceId>` | Kept between ticks; `pick_target` with `crowd.target_switch_margin` (R8) |
| Boss target | Re-picked on entering `Deciding` and `ChargeAlign`, or when the held target falls |
| `last_hit_by: Option<PlayerId>` | Set by every hit with `by`, and by the spell's caster; the death credits it |
| Boss `health_scale: f32` | Set once by the stage at spawn: `coop.boss_health_multiplier` with two joined, else 1 |

## Wave scaling (changed, `wave_director.rs`)

`scaled_wave(spec, wave_index, players, coop)`: with two players, `grunts + extra_grunts_per_wave`
and, when `extra_brutes_every_n_waves = n > 0` and `wave_index % n == n − 1`, `brutes + 1`; one
player: `spec` unchanged. Read when each wave starts. Token capacity: `crowd.max_attack_tokens`
plus `coop.extra_attack_tokens` while two players are joined.

## Camera (changed, `stage.rs`)

| Rule | Meaning |
| --- | --- |
| `camera_target(xs, lead, current)` | Midpoint of the leftmost and rightmost living hero, minus `lead`; `current` with none |
| `pair_hold(xs, half_width)` | Leftmost living hero's x minus `half_width`: the camera's left edge may not pass it |
| ceiling | `min(encounter ceiling, pair_hold)`; `camera_step` never moves left |

## Join check (new, `stage.rs`)

`can_join(run_playing, frozen, p2_joined) -> JoinCheck::{Now, Wait, Never}`: `Never` when player 2
is joined or the run is over (Game Over, Stage Clear); `Wait` during an impact or cast freeze (the
request is kept); `Now` otherwise.
