# Data Model: M9e The Beast

Presentation data only. Rules and fight values do not change, and the Rust beast and rider state is read,
never written.

## Beast state (Rust, read only)

| Getter | Meaning | Used for |
| --- | --- | --- |
| `is_idle()` | No rider | `idle` role |
| `is_enemy_ridden()` | A grunt rides it | walk or run; glow allowed |
| `rider_player()` | The riding player's index, or −1 | Checks only |
| `velocity()` | Its movement, px/s | A cap on the movement measured from its position |
| `facing_x()` | 1 or −1 | The body's mirror |
| `sweep_phase()` | −1 none, 0 wind-up, 1 active, 2 recovery (the rider's sweep) | Sweep roles; glow |
| `sweep_progress()` | 0 to 1 through the phase | Scrubbing; glow ramp |
| `body_size()` | The tuned box (200 x 150) | The body's scale |
| `bob_amount()` | The tuned bob, px (4) | `Shape` height (R4) |

**New**: `Hero.ridden_beast() -> Beast` (null on foot), the same as `Enemy.ridden_beast()`.

## Beast roles and clips

| Role | Clip | Kind | Driven by |
| --- | --- | --- | --- |
| `idle` | `beast_idle` | loop | breath rate; snort and weight shift inside the loop |
| `stand` | `beast_stand` | loop | breath rate |
| `walk` | `beast_walk` | loop | speed ÷ `walk_reference_speed` |
| `run` | `beast_run` | loop | speed ÷ `run_reference_speed` |
| `march` | `beast_march` | loop | speed ÷ `walk_reference_speed` |
| `wind_up` | `beast_tail_wind_up` | scrubbed | `sweep_progress()` in phase 0 |
| `strike` | `beast_tail_sweep` | scrubbed | `sweep_progress()` in phase 1 |
| `recovery` | `beast_tail_recover` | scrubbed | `sweep_progress()` in phase 2 |

Transitions: loops blend into each other over `animation.blend_time`, so mounting is a blend. Anything into
or out of a scrubbed clip cuts (R10). The first and last keys of the three sweep clips match the `stand`
rest pose at the tail, so the cuts in and out of a whole sweep do not show.

## Pieces (sixteen)

| Piece | Pivot | Parent | Glows |
| --- | --- | --- | --- |
| torso (saddle, girth) | `Shape/Hips/Torso` | — | |
| neck | `.../Torso/Neck` | torso | |
| head (jaw, rein) | `.../Torso/Neck/Head` | neck | |
| forelimb near, far | `.../Torso/ForelimbNear`, `ForelimbFar` | torso | |
| thigh near, far | `Shape/Hips/LegNear`, `LegFar` | hips | |
| shin near, far | `.../LegNear/ShinNear`, `.../LegFar/ShinFar` | thigh | |
| foot near, far | `.../ShinNear/FootNear`, `.../ShinFar/FootFar` | shin | |
| tail base | `.../Torso/TailBase` | torso | yes |
| tail upper | `.../TailBase/TailUpper` | tail base | yes |
| tail middle | `.../TailUpper/TailMid` | tail upper | yes |
| tail lower | `.../TailMid/TailLower` | tail middle | yes |
| tail tip | `.../TailLower/TailTip` | tail lower | yes |

Markers, not pieces: `Shape/Bob`, `.../Torso/%Seat`, `.../TailTip/TailEnd`.

## Beast config (`beast_visual.tres`, an `EnemyVisualConfig`)

| Field | Value |
| --- | --- |
| `player_path` | `../Clips` |
| `clips` | the eight roles above |
| `walk_reference_speed` | from the walk's gait, aiming near 170 |
| `run_reference_speed` | from the run's gait, aiming near 380 |
| `walk_min_speed` | 20: slower than this along the lane, a moving beast steps in place |
| `rise_from` | unused |
| `glow_pieces` | the five tail pieces, from `Shape/Hips/Torso/TailBase` to `.../TailTip` |

## Rider seating

| Value | Where | Rule |
| --- | --- | --- |
| Rider `Body` height | `hero_body.gd`, `enemy_body.gd`, `painted_enemy_body.gd` | Unchanged from M9d |
| Rider `Shape` offset | `RiderSeat.place()` | Hips on `%Seat` while mounted; zero on foot |
| Rider `Shape` scale | `RiderSeat.place()` | x is the beast's `Shape` scale x, so the rider turns with the sweep's spin; 1 on foot |
| Far thigh `visible` | every rider clip | false in `ride`, `ride_sweep`; true elsewhere |

Validation: at rest the seat is 70 ± 4 px above the beast's feet (FR-017). In play, the rider's hips are
within 4 px of the seat in every pose (SC-004); by construction they are within a fraction of a pixel.

## Sizes to check (today's tuning)

| Measure | Target |
| --- | --- |
| Height, feet to top of back or head | 100 to 115 px |
| Body width without the tail | ≥ 133 px, inside x −100..100 |
| Seat height at rest | 66 to 74 px |
| Tail tip at full stretch, from the centre | 135 to 160 px |
