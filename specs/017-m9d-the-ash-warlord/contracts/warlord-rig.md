# Contract: the Warlord's rig

How the Warlord uses [M9b's painted enemy rig](../../015-m9b-the-grunt/contracts/enemy-rig.md). Everything
not named here is as that contract says.

## Scene: `godot/world/boss.tscn`

```text
Boss (Boss)                                   # unchanged
└── Body (Polygon2D, boss_body.gd)            # polygon and authored_size 110×230 unchanged
    ├── Rim
    ├── Shape
    │   └── Hips
    │       ├── Cloak (warlord_cloak.gd) ── Art
    │       ├── LegFar ── ShinFar, Art
    │       ├── LegNear ── ShinNear, Art
    │       └── Torso ── ArmFar, Head, Art, ArmNear
    │                    ├── ArmFar ── ForearmFar, Art
    │                    └── ArmNear ── Art, ForearmNear ── Polearm, Art
    ├── Look (painted_look.gd)
    ├── Clips (AnimationPlayer, manual)       # library: warlord_clips.tres
    ├── EnemyAnimator (enemy_animator.gd)     # config: warlord_visual.tres
    └── Seams (warlord_seams.gd)
```

- Tree order is draw order. The cloak hangs behind the legs as well as the torso, so it is the first child of
  `Hips` and not a child of `Torso`. The builder keys its position and turn so that it stays on the shoulders
  when the torso leans. No `z_index`: fighters are sorted by their place in the lane, and it would put the
  cloak behind the others.
- The near fist comes after the polearm. The far fist is behind the haft and behind the torso.
- At run time each glowing `Art` gets a `Glow` child and each seamed `Art` a `Seam` child.

## Rig map: `godot/tools/rigs/warlord.json`

Only keys the tool already knows, with the brute's values except:

| Key | Value |
| --- | --- |
| `scene`, `art`, `prefix` | `res://world/boss.tscn`, `res://art/warlord`, `warlord` |
| `authored_height` | the approved height, 230 to 245 |
| `remove` | `Shape/Cloak`, `ArmBack`, `Legs`, `Torso`, `Head`, `Crown`, `PolearmHaft`, `PolearmBlade`, `ArmFront` (all under `Shape`) |
| `pieces` | the twelve in [the data model](../data-model.md), all `"create": true` |

Seam images are not in the map: the tool places pieces, and the seams follow them. Running the tool twice
changes nothing.

## Clip builder: `godot/tools/build_warlord_clips.gd`

```sh
godot --headless --path godot -s res://tools/build_warlord_clips.gd [-- <other output path>]
```

- Writes `res://world/warlord_clips.tres`, or the path given. Prints the number of clips,
  `walk_reference_speed` and `run_reference_speed`, which must equal the config's.
- A pose names the near fist's place and the far hand's place along the haft. The builder solves the near arm at
  the key poses and blends it by its turns, and solves the far arm at every key.
- It reports any foot more than 0.1 px, and any far hand more than 3 px, out of reach. The finished clips
  report none.
- The saved library is generated: change the poses, not the file.

## `boss_body.gd`

Extends `Silhouette`. Reads the boss, writes only drawing.

- Ready: gives the animator its `BossAnimSource`.
- `_pose(delta)`: `EnemyAnimator.pose`, then `Seams.show_level`.
- `_set_flash(amount)`: the look flashes; the glow and the seams hide while it is above 0.
- `_extra_scale()`: mirrors by `facing_x()`. `_rim_width()`: `look.enemy_world_rim`. Never flared, no lean.
- Fade: `modulate.a` is 1 for the first half of `dying_progress()`, then falls to 0 at its end. The half is a
  named constant.

## `warlord_seams.gd`

| Member | Meaning |
| --- | --- |
| `@export var seams: Dictionary[NodePath, Texture2D]` | Seam image for each piece's pivot |
| `show_level(boss: Boss)` | Phase one 0; in the phase shift the larger of the level now and `mode_progress()`; then 1; unchanged while dying |
| `set_hidden(hidden: bool)` | Hides the seams while the white flash shows |
| `level() -> float` | The level now, for checks |

Colour, strength and pulse are read from `Tuning` every step, so F5 shows on the next one. At level 0 the
sprites are not visible.

## `warlord_cloak.gd`

Turns its `Art` child around the cloak's joint: a damped spring toward an angle set by the boss's velocity,
mirrored by its facing, and limited. Still during the impact freeze and the cast. Never writes its own node,
which the clips pose. The spring's stiffness, damping and limit are exported values with doc comments,
set on the node: they describe the drawing, like the config's speeds, and no rule reads them.

## Checks: `godot/tools/checks/warlord_*.gd`

`warlord_check.gd` extends `grunt_check.gd` without changing it and is not run by itself. The others print
`PASS` or `FAIL` lines, put the tuning file back and end with the number of failures (`warlord_clips` and
`warlord_record` only save files).
