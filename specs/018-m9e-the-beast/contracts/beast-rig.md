# Contract: the painted beast

What `beast.tscn`, its scripts, its rig map, its clips and its config promise each other and the rest of
the game. Pieces and roles are listed in [data-model.md](../data-model.md).

## Scene (`godot/world/beast.tscn`)

- The root stays a `Beast`, with the same groups and Rust behaviour. The stage and the wave director load it
  by this path.
- `Body` stays the 200 x 150 box at its authored size, running `beast_body.gd`, so the body still scales to
  `beast.body_size()` and mirrors to `facing_x()`.
- Under `Body`: `Shape` (with `Bob` and the rig, as in [research R3](../research.md)), `Look`
  (`PaintedLook`), `Clips` (`AnimationPlayer` with the library in `beast_clips.tres`) and `EnemyAnimator`
  (config `beast_visual.tres`).
- No `Polygon2D` is left under `Shape`, and `Rim` stays, with its width at `look.enemy_world_rim` (0).
- `%Seat` (`Marker2D`, unique name) is a child of `Shape/Hips/Torso`. `TailEnd` (`Marker2D`) is a child of
  `TailTip`, at the end of its painting.

## `beast_body.gd`

- It extends `Silhouette`, as today, and keeps the doc comment's promise: presentation only, nothing
  written back.
- In `_ready` it gives the animator `BeastAnimSource.new(beast, config)`.
- In `_pose(delta)`, each physics step, it calls `_animator.pose(delta)` and then sets
  `Shape.position.y = Bob.position.y * beast.bob_amount()`.
- `_rim_flared()` returns false: the warning is the pose and the tail's glow.
- `_extra_scale()` returns `Vector2(facing_x, 1)`.
- `_rim_width()` returns `Tuning.enemy_world_rim()`.
- It has no flash and never calls `set_glow_hidden`.

## `BeastAnimSource` (`godot/world/beast_anim_source.gd`, extends `AnimSource`)

| Method | Answer |
| --- | --- |
| `role(shown, shown_at)` | Per the table in research R5; the sweep phase wins over moving |
| `is_loop(role)` | true for `idle`, `stand`, `walk`, `run` |
| `progress(role)` | `sweep_progress()` for the three sweep roles, else 0 |
| `rate(role, length)` | `walk`: speed ÷ walk reference; `run`: speed ÷ run reference; else breath rate × length |
| `telegraph_progress()` | `sweep_progress()` if wind-up and `is_enemy_ridden()` and `Run.is_playing()`, else `NO_TELEGRAPH` |
| `instance_id()` | the beast's |

The source keeps no state, and the animator core (`enemy_animator.gd`, `anim_source.gd`) is not changed.

## Rig map (`godot/tools/rigs/beast.json`)

- It uses the M9b enemy-map format (`animator: "Clips"`, `look_script: painted_look.gd`, `masks: false`,
  `clips: "external"`). Its `stand_on` is `["thigh_near", "shin_near"]`: the placing tool treats the chain's
  last piece as pointing down, so the flat foot stays out of it. `Hips` is then raised by the near ankle's
  height above the sole, so the feet rest on the bottom of the box. Its `remove` list is `Shape/LegBack`,
  `Shape/Torso`, `Shape/Head`, `Shape/Arm`, `Shape/LegFront` and `Shape/TailPivot`, whose `Tail` goes with
  it.
- It adds one key the placement tool ignores: `"seat": [x, y]`, the seat point in the painting's pixels,
  measured where a rider's hips rest. The `Seat` marker is placed at
  `(seat − torso pivot) × authored_height ÷ figure_height` under `Torso`, the scale the tool uses for every
  joint.
- `pivots.txt` lists the sixteen pieces in the M9a format.

## Clips (`godot/world/beast_clips.tres`, built by `godot/tools/build_beast_clips.gd`)

- The builder takes the standing hip height from `Shape/Hips` in `beast.tscn` as placed, so every planted
  foot's sole sits on the bottom of the box in every clip.
- These are the seven clips in the data model. Every clip keys the same tracks: `Shape:scale` (the
  turn, stepped, never narrower than 0.3), `Shape/Bob:position:y`,
  `Hips` position and rotation, and every pivot's rotation.
- Scrubbed clips carry no timing: one key spacing across the clip, with the rules' progress choosing the
  point.
- The sweep clips start and end on `stand`'s rest pose. The sweep is a spin: in the last quarter of `wind_up`
  the beast turns right round (`Shape:scale` x from 1 to −1), `strike` opens with the tail arriving where it
  faced, and `recovery` turns it back.
- The builder is run headless and saves nothing if a pose is out of range. Running it twice gives the same
  file.

## Promises to the checks

- The beast's `Body/Shape` y is the bob: it moves by more than 1 px while walking (`grunt_rider.gd`).
- Both soles are on the bottom of the box within 1 px in `beast_stand`, and so is each planted sole in
  `beast_walk` and `beast_run`; in `beast_stand` the beast meets the sizes in the data model.
- At the `strike` clip's widest point, `TailEnd` is 135 to 160 px from the body's centre at today's tuning.
