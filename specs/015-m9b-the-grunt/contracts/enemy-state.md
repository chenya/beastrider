# Contract: what `Enemy` exposes for drawing

Read-only additions to the Rust `Enemy` class. Existing methods keep their names and answers. No rule
reads any of these.

| Method | Returns |
| --- | --- |
| `state() -> int` | The `EnemyState` value (see [the data model](../data-model.md)). |
| `phase_progress() -> float` | 0 to 1 through a timed mode; 0 in the others. |
| `velocity() -> Vector2` | Its own walk in the last step, px/s, after the lane clamp. Zero when it did not walk: attacking, stunned, knocked down, dying, or frozen out because the run is over. Knockback and crowd separation are not included. While riding, the rider's walk. |
| `facing_x() -> float` | −1 left, 1 right. |
| `ridden_beast() -> Beast` | The beast it rides, or `null`. |

`Countdown` (in `fighter.rs`) also keeps its starting length and gains `progress() -> f32`: 0 at the
start, 1 when it has run out, and 1 for a length of 0.

## Tests (`cargo test`)

- `Countdown::progress` at the start, halfway, at the end, past the end, and for length 0.
- Every `EnemyMode` maps to its `EnemyState`, with the values in the table.
- Progress for each timed mode, and 0 for each untimed one.
- Every existing test passes unchanged, except that the one for getting up builds its expected countdown by
  running it, because a countdown now also remembers its starting length.
