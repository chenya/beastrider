# Data Model: M6a The Stage

Rules-side state is Rust; presentation reads it and holds none. Field names match the tuning
file ([contracts/tuning-data.md](contracts/tuning-data.md)); node and getter names are in
[contracts/stage-nodes.md](contracts/stage-nodes.md).

## ViewSpan (new, `view.rs`)

The part of the world on screen, along the lane.

| Field | Type | Meaning |
| --- | --- | --- |
| `left` | f32 | World x of the screen's left edge: the camera's unshaken position |
| `right` | f32 | `left` + viewport width |

- `current_span(node)`: from the viewport's current `Camera2D`; `[0, width]` if there is none.
- Fighters outside `Entering` are kept with their half width inside `[left, right]` and inside
  the lane; this replaces every use of `screen_width` (research R1, R2).
- An entering enemy starts at `left − half width` or `right + half width` and stops entering once
  fully inside the span.

## StageTuning (new, `tuning.rs`)

| Field | Type | Valid |
| --- | --- | --- |
| `stage_length` | f32, px | finite, ≥ screen width |
| `camera_lead` | f32, px | finite, 0 ≤ lead ≤ screen width |
| `camera_smoothing` | f32, 1/s | finite, > 0 |
| `potion_despawn_margin` | f32, px | finite, ≥ 0 |
| `go_sign_distance` | f32, px | finite, > 0 |
| `encounters` | list of `EncounterSpec` | not empty |

## EncounterSpec

| Field | Type | Valid |
| --- | --- | --- |
| `x` | f32, px | finite, 0 ≤ x ≤ `stage_length − screen width`, strictly greater than the previous encounter's `x` |
| `waves` | list of `WaveSpec` (`grunts`, `brutes`, as in `waves.list`) | not empty; each wave as the `waves.list` checks (whole numbers ≥ 0, at least one enemy) |

The encounter locks with the camera's left edge at its lock position, `max(x, camera x)`:
normally `x` itself (the camera's ceiling stops it there), or the current view if F5 moved the
encounter behind the camera. The locked screen is `[lock, lock + screen width]`. The last
encounter is the final one.

## StagePlan (the `Stage`'s copy)

| Field | Type | Meaning |
| --- | --- | --- |
| `tuning` | `StageTuning` | The values in use |
| `revision` | u64 | The `TuningStore` revision they came from |
| `reached` | usize | Encounters locked or cleared so far (0 at the start) |

Merge on a newer revision (research R8): `encounters[..reached]` keep their old entries; entries
from `reached` on are the new file's; every other field takes the new value.

## StageState (`Stage`)

```rust
enum StageState {
    Travelling { last_cleared: Option<usize> },
    Locked { encounter: usize },
    Finished,
}
```

| From | Event | To | Side effects |
| --- | --- | --- | --- |
| `Travelling` | camera `x` ≥ next encounter's `x` (the camera's ceiling stops it exactly there) | `Locked { next }` | `reached += 1`; director `run_waves(waves)`; `encounter_locked(next)` |
| `Locked { i }` | director `waves_finished`, `i` not last | `Travelling { last_cleared: Some(i) }` | `encounter_cleared(i)` |
| `Locked { i }` | director `waves_finished`, `i` last | `Finished` | `encounter_cleared(i)`; `Run.clear_stage()`; `stage_finished()` |
| `Travelling` | merge leaves nothing ahead | `Finished` | `Run.clear_stage()`; `stage_finished()` |
| `Travelling` | F10 | `Travelling` | enemies freed without points; camera to next `x`; players to `x + camera_lead` |
| any | hero dies | unchanged | the run is over; the camera holds (no living player) |

Every match on `StageState` is exhaustive. GDScript sees it through `Stage.state()` as
`StageStatus`, an integer enum without the data: `Travelling` → 0, `Locked` → 1, `Finished` → 2
(the encounter index comes from `current_encounter()`).

Camera ceiling each tick: `Travelling` → `min(next encounter x, stage_length − width)`;
`Locked`/`Finished` → current camera `x`.

GO sign shown: `Travelling { last_cleared: Some(i) }` and camera `x` <
`encounters[i].x + go_sign_distance`.

## Camera (`StageCamera`)

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | f32 | The camera's left edge in the world, written to `position.x` |

`camera_step(x, target, ceiling, max_x, rate, delta) -> f32` (pure):
`upper = max(x, min(ceiling, max_x))`; `x' = clamp(x + (target − x)(1 − e^(−rate·delta)), x, upper)`,
floored at 0. The upper bound never falls below `x`, so a ceiling or stage end behind the camera
(after an F5 that shortens the stage or moves an encounter back) makes it hold, never move left,
and never panic (`f32::clamp` requires min ≤ max).
Target = rightmost living member of `team_players` − `camera_lead`; the current `x` if none.

## WaveMode and finite progress (`WaveDirector`)

```rust
enum WaveMode { Endless, Finite }
```

- `Endless` (default): unchanged from M4a.
- `Finite`: idle until `run_waves(list)`; waves numbered 1..n within the encounter, each with the
  banner and spawn rules of M4a; the breather runs between waves, not after the last;
  `waves_finished` once the last is cleared, then idle. F8 skips to the next wave, or finishes
  after the last. F3/F7 with no encounter running add one enemy and nothing else.

## Run (`RunRecord`)

| Field | Change |
| --- | --- |
| `state` | `RunState` gains `StageClear` |
| `elapsed` | new, seconds (f64); advances in `process` only while `Playing`; 0 after restart |
| `best` | updated by `end_run` (Game Over) and by `clear_stage` (Stage Clear), once per run |

`game_over(kills, score, wave, best, time)`; new `stage_cleared(kills, score, time, best)`.

## Potion

Freed once its x is less than the view's `left − potion_despawn_margin`. Lifetime and blink
unchanged.

## Scenery (scene only, no rules)

- **Landform bands**: three repeating `Parallax2D` bands (far, middle, near) in the `Landforms`
  canvas layer, tiling every 2560 px.
- **Landmarks**: 4–6 kinds of original silhouettes, reused; per-depth non-repeating `Parallax2D`
  nodes, plus a ground-depth `Node2D` behind the world.
- **Ground**: one `Polygon2D` per screen width over `stage_length`.
- **Torches**: hand-placed `torch.tscn` instances, one every 600–800 px.
