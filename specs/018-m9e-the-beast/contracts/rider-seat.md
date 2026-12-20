# Contract: riders on the painted saddle

How a hero or a grunt is drawn on the beast. Nothing here moves a rider in the rules: positions, depth
offsets, hurtboxes, mounting, throwing and the tuned saddle height are as in M8 to M9d.

## Rust: `Hero.ridden_beast()`

```rust
/// The beast it rides, so its drawing can sit on the saddle (M9e); null on foot.
#[func]
pub fn ridden_beast(&self) -> Option<Gd<Beast>>
```

It reads the hero's existing `mount` field through `beast_by_id`, exactly as `Enemy.ridden_beast()` does. It
has no other effect.

## `RiderSeat` (`godot/world/rider_seat.gd`, static, presentation only)

```gdscript
## Puts the rider's hips on the seat of [param beast], or back on its own feet when [param beast] is
## null, by moving [param shape] only.
static func place(body: Node2D, shape: Node2D, hips: Node2D, beast: Beast) -> void
```

- When ridden: `shape.position = body.global_transform.affine_inverse() * seat.global_position −
  hips.position`, where `seat` is `beast.get_node_or_null(^"%Seat")`. The beast is its scene's root, so the
  unique name resolves from it. If the beast has no seat (art missing), it leaves `shape.position` at zero.
- On foot: `shape.position = Vector2.ZERO`.
- It reads the seat's position and the beast's `Body/Shape` scale, and writes only `shape.position` and
  `shape.scale`: the rider is turned with the beast in the sweep's spin, and back to 1 on foot.

## Callers

| Body script | Calls | When |
| --- | --- | --- |
| `hero_body.gd` | `RiderSeat.place(self, $Shape, $Shape/Hips, hero.ridden_beast())` | each `_process`, after its own lift |
| `painted_enemy_body.gd` | `RiderSeat.place(self, $Shape, $Shape/Hips, enemy.ridden_beast())` | each `_process`, after its lift and bob |

Both bodies get a `process_priority` above the beast body's, so the beast's turn and bob for the frame are
already in place. The brute and the Warlord never ride, so for them the call only keeps `Shape` at zero.

## The rider's clips

| Rider | Far thigh | Built by |
| --- | --- | --- |
| Hero | `Shape/Hips/LegBack` | `godot/tools/hero_ride_legs.gd`, safe to run again, into `hero.tscn` |
| Grunt | `Shape/Hips/LegFar` | `godot/tools/build_grunt_clips.gd` |

- Every clip of the rider keys `<far thigh>:visible`: false in the riding clips (the grunt's `ride` and
  `ride_sweep`, the hero's `ride` and `lean`), true in every other clip. The far shin is its child and goes
  with it.
- In the riding clips the near thigh and shin are posed astride the flank, with the foot hanging below
  the saddle. Lean and timing are unchanged.
- No other key of any other clip changes. The check is a comparison of the clip files before and after,
  apart from the new track.

## Promises to the checks

- The rider's `Body` is placed as in M9d, so `grunt_rider.gd` passes unedited.
- While mounted, the rider's `Hips` global position is within 4 px of `%Seat` in every beast and rider pose,
  both facings, for the hero, player 2's hero and a grunt (`beast_seat.gd`).
- Off the beast, `Shape.position` is zero on the frame after the throw.
