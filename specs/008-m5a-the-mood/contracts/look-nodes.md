# Contract: the look's nodes, scripts and what they read

What GDScript may call on the rules side, the scene structure the look relies on, and which
script reads which value. No rules-side class gains a method or signal except `TuningStore`, and
one read-only `body_size()` on `Hero`, `Enemy` and `TrainingDummy` (FR-014: a visual needs the box
size while an enemy's hurtbox is empty).

## `body_size()` on `Hero`, `Enemy` and `TrainingDummy`

`body_size() -> Vector2`: the fighter kind's tuned `hurtbox_width` × `hurtbox_height`, in every
mode, entering and dying included; `Vector2.ZERO` while there is no tuning. For drawing only.

## `TuningStore` (the `Tuning` autoload): new read-only functions

One typed `#[func]` per `look` value; each returns the current value, or a neutral default
(`Color.BLACK` or `0.0`) while there are no valid values, as the existing getters do.

| Function | Returns |
| --- | --- |
| `sky_zenith()`, `sky_horizon()`, `glow_color()` | `Color` |
| `glow_x()`, `glow_y()`, `glow_radius()`, `glow_strength()` | `float` |
| `landform_far()`, `landform_middle()`, `landform_near()`, `ambient()` | `Color` |
| `hero_rim_color()`, `enemy_rim_color()`, `windup_rim_color()` | `Color` |
| `rim_width()`, `windup_rim_width()` | `float` |
| `torch_color()` | `Color` |
| `torch_energy()`, `torch_flicker()`, `torch_flicker_speed()` | `float` |
| `vignette_strength()`, `vignette_softness()` | `float` |
| `potion_glow_alpha()`, `potion_glow_scale()` | `float` |

Already available and used as-is: `Tuning.lane_top()`, `lane_bottom()`, `flash_time()`,
`death_fade_time()`, `tuning_reloaded`; `Hero.hurtbox()`, `is_invulnerable()`, `died`,
`was_hit`; `Enemy.hurtbox()`, `is_winding_up()`, `is_knocked_down()`, `is_alive()`, `health()`,
`max_health()`, `died`, `was_hit`; `TrainingDummy.hurtbox()`, `was_hit`; `Potion.pickup_box()`,
`is_blinking()`, `kind`.

## Scene structure (`main.tscn`)

```text
Main (Node2D)
├── ShakeCamera (Camera2D)                       unchanged
├── Sky (CanvasLayer, layer -2)
│   └── SkyRect (ColorRect, full screen, sky.gdshader)
├── Landforms (CanvasLayer, layer -1, follow_viewport_enabled)
│   ├── Far (Polygon2D)    ├── Middle (Polygon2D)    └── Near (Polygon2D)
├── Ground (Polygon2D, ground.gd)                replaces LaneBand
├── World (Node2D, Y-sorted)                     Pillar1–3 removed
│   ├── TorchLeft, TorchRight (torch.tscn)
│   └── Hero (Hero)
│       └── Body (Polygon2D: the invisible M4b box; hero_body.gd extends Silhouette)
│           ├── Rim (Node2D, filled at ready)
│           └── Shape (Node2D, flash material) └── pieces (Polygon2D, use_parent_material)
├── Ambient (CanvasModulate)
├── LookApplier (Node, look_applier.gd)
├── WaveDirector, DebugMarkers, DebugHitboxes    unchanged (debug drawing gets an unshaded material)
├── Vignette (CanvasLayer, layer 1) └── VignetteRect (ColorRect, vignette.gdshader)
├── Hud (CanvasLayer, layer 2)                   was 1; controls themed with palette.tres
├── SpellFlash (CanvasLayer, layer 3)            was 2
├── GameOver (CanvasLayer, layer 3)              was 2; after SpellFlash in the tree, as now
└── DebugOverlay (CanvasLayer, layer 4)          was 3
```

`grunt.tscn`, `brute.tscn` and `training_dummy.tscn` get the same `Body` / `Rim` / `Shape`
structure; `potion.tscn` gains a `Glow` (`Sprite2D`, radial `GradientTexture2D`) child under
`Body`.

## Scripts

| Script | Kind | Reads | Does |
| --- | --- | --- | --- |
| `world/silhouette.gd` (`class_name Silhouette`, extends `HitFlash`) | new | owner's `body_size()`; `Tuning` rim values, `glow_x`, `glow_y` | builds `Rim` from `Shape` at ready; each frame scales the body to the hurtbox, offsets and colours the rim |
| `world/hit_flash.gd` (`HitFlash`, extends `Polygon2D`) | changed | `was_hit`, `flash_time()` | drives `flash_amount` on the `Shape` material |
| `world/hero_body.gd` | changed | `is_invulnerable()`, `died` | as M4b, on the whole body; bone rim |
| `world/enemy_body.gd` | changed | `is_winding_up()`, `is_knocked_down()`, `died` | wind-up flares the rim (no colour change); knocked-down scale and death fade as M4b |
| `world/flash.gdshader` | changed | `flash_amount`, `flash_color` | `render_mode unshaded`; blends toward bone |
| `world/torch.gd` | new | `torch_*` values | flicker by smoothed noise: light energy and flame scale |
| `world/ground.gd` | new (replaces `lane_band.gd`) | `lane_top()`, `lane_bottom()`, `tuning_reloaded` | builds the ground polygon with vertex colours, `EDGE_MARGIN` past every edge |
| `world/look_applier.gd` | new | sky, glow, landform, ambient, vignette values; `tuning_reloaded` | sets shader uniforms, polygon colours and the ambient |
| `world/sky.gdshader`, `ui/vignette.gdshader` | new | uniforms only | the sky ramp and glow; the edge darkening |
| `world/potion_body.gd` | changed | `pickup_box()`, `is_blinking()`, `kind`, `potion_glow_*` | flask and glow (additive), unshaded; blink hides both |
| `world/enemy_health_bar.gd` | changed | `is_alive()`, `health()`, `max_health()`, `palette.tres` | visible only while alive and hurt; palette colours |
| `ui/palette.tres` | new | — | the HUD palette, in one place |
| `ui/health_bar.gd`, `ui/magic_meter.gd`, `ui/spell_flash.gd` | changed | `palette.tres` | palette colours instead of their own constants |

`world/lane_band.gd` and its `.uid` are deleted with the `LaneBand` node.

## Rules for every look script

- Presentation only: no game state, no rule decisions; values are read from `Tuning` or the
  fighter, never stored beyond a frame except presentation timers (blink, flicker time, fade).
- No look script changes a hitbox, hurtbox, pickup box, position or speed.
- Typed GDScript, `##` docs on every script, exported property and public method; named constants
  for every number that is not a tuning value.
