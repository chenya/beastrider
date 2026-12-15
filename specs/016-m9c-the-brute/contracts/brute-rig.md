# Contract: the brute's rig

How the brute uses [M9b's painted enemy rig](../../015-m9b-the-grunt/contracts/enemy-rig.md). Everything
not named here is as that contract says.

## Scene: `godot/world/brute.tscn`

```text
Brute (Enemy, kind "Brute")                   # unchanged
├── Body (Polygon2D, painted_enemy_body.gd)   # polygon and authored_size 72×140 unchanged
│   ├── Rim
│   ├── Shape
│   │   └── Hips
│   │       ├── LegFar ── ShinFar, Art
│   │       ├── LegNear ── ShinNear, Art
│   │       └── Torso ── ArmFar, Art, Head, ArmNear
│   │                    ├── ArmFar ── ForearmFar, Art
│   │                    └── ArmNear ── Art, ForearmNear ── Club, Art
│   ├── Look (painted_look.gd)
│   ├── Clips (AnimationPlayer, manual)       # library: brute_clips.tres
│   └── EnemyAnimator (enemy_animator.gd)     # config: brute_visual.tres
└── HealthBar                                 # unchanged, body_height 140
```

- Tree order is draw order. The near fist (`ForearmNear/Art`) comes after `Club`.
- `ForearmFar` is drawn behind the far upper arm, and the whole far arm behind the torso.
- Whether `Head` is drawn before or after the torso's `Art` is settled by the approved painting: the hump may
  overlap the head.

## Rig map: `godot/tools/rigs/brute.json`

Only keys the tool already knows:

| Key | Value |
| --- | --- |
| `scene`, `art`, `prefix` | `res://world/brute.tscn`, `res://art/brute`, `brute` |
| `authored_height` | the approved in-game height, 120 to 130 |
| `animator`, `look_name`, `look_script` | `Clips`, `Look`, `res://world/painted_look.gd` |
| `masks`, `clips` | `false`, `"external"` |
| `nodes` | `["Shape/Hips"]` |
| `stand_on` | `["thigh_near", "shin_near"]` |
| `remove` | `Shape/Torso`, `Head`, `Legs`, `ArmLeft`, `ArmRight`, `MaulShaft`, `MaulHead` (all under `Shape`) |
| `draw_order` | as the tree above |
| `pieces` | the eleven in [the data model](../data-model.md), all `"create": true`; each `rest_direction` is the painted bone's own, so zero rotation shows the approved painting |

Running the tool a second time changes nothing. A headless save also writes two empty flash values into the
scene's flash material; they are removed by hand, as for the grunt.

## Clip builder: `godot/tools/build_brute_clips.gd`

```sh
godot --headless --path godot -s res://tools/build_brute_clips.gd [-- <other output path>]
```

- Writes `res://world/brute_clips.tres`, or the path given. Prints the number of clips and
  `walk_reference_speed`, which must equal the config's.
- Its joint table must match the placed scene, and its tracks are the grunt's with `Club` for `Blade` and
  `Shape/Hips/Torso/ArmFar/ForearmFar:rotation` added.
- It reports any foot more than 0.1 px out of a leg's reach. The finished clips report none.
- The saved library is generated: change the poses, not the file.

## Checks: `godot/tools/checks/brute_*.gd`

`brute_check.gd` extends `grunt_check.gd` without changing it and is not run by itself. The others take the
same arguments as their grunt versions, print `PASS` or `FAIL` lines, put the tuning file back, and end with
the number of failures (the picture and recording scripts only save files).
