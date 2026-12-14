# Contract: the painted enemy rig

The scene structure every painted enemy shares, and what its scripts promise.

## Scene

```text
Grunt (Enemy)
├── Body (Polygon2D, painted_enemy_body.gd)   # polygon and authored_size unchanged: the box
│   ├── Rim                                   # the world rim, hidden at 0
│   ├── Shape
│   │   └── Hips                              # pivots: plain Node2D, one Art sprite each
│   │       ├── LegFar ── ShinFar, Art
│   │       ├── LegNear ── ShinNear, Art
│   │       └── Torso ── ArmFar, Art, Head, ArmNear
│   │                                     └── ArmNear ── Art, ForearmNear ── Blade, Art
│   ├── Look (painted_look.gd)
│   ├── Clips (AnimationPlayer, manual)       # library: grunt_clips.tres
│   └── EnemyAnimator (enemy_animator.gd)     # config: grunt_visual.tres
└── HealthBar                                 # unchanged
```

- Tree order is draw order. The fist (`ForearmNear/Art`) comes after `Blade`.
- A pivot never has a scale of its own from the art; only `Art` is scaled.
- Every `Art` sprite without a mask uses `res://world/painted_piece.tres`, one file for all enemies.

## Scripts

| Script | Promise |
| --- | --- |
| `painted_look.gd` (`PaintedLook`) | `set_flash(amount)` on every `Art`; `pieces()` for checks. Knows no character. |
| `hero_look.gd` (`HeroLook`) | extends it with the player tint; behaves as in M9a. |
| `painted_enemy_body.gd` | extends `enemy_body.gd`: keeps the death fade and saddle lift; no rim flare, no flattening; flips to `facing_x()`; adds the ridden beast's bob to its height; calls the animator from `_pose`; hands flash to `Look` and tells the animator to hide the glow while it shows. |
| `enemy_animator.gd`, `enemy_visual_config.gd` | see [enemy-animator.md](enemy-animator.md). |

None of them names the grunt. `enemy_body.gd`, `silhouette.gd`, `beast_body.gd`, `boss_body.gd` and
their scenes are not edited.

## Rig map: `godot/tools/rigs/grunt.json`

M9a's format plus the optional keys below; a map without them behaves as before.

| Key | Meaning | Default |
| --- | --- | --- |
| `animator` | the `AnimationPlayer` under `Body` | `HeroAnimator` |
| `look_name`, `look_script` | the look node to add | `HeroLook`, `res://world/hero_look.gd` |
| `masks` | whether each piece needs a mask image | `true` |
| `clips` | `"scene"`: adjust clips as for the hero; `"external"`: never touch them | `"scene"` |
| `nodes` | pivots without art, created before the pieces | `[]` |
| `stand_on` | leg pieces from hip to sole; sets the height of `Shape/Hips` so the sole is at `y = 0`; running again changes nothing | none |

**Errors** (named, nothing saved): an unknown key value, a missing piece image, `stand_on` naming an
unknown piece, `clip_keys` or `hip_reference` together with `"clips": "external"`, and a missing `animator`
when the clips are in the scene.

## What the brute needs in M9c

Its images, `pivots.txt`, `brute.json`, `brute_clips.tres`, `brute_visual.tres`, and the new body script
on its scene. No change to a shared script.
