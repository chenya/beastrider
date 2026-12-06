# Contract: tuning data for M5a

`godot/data/tuning.json` gains one section, `look`. One file, one loader on the rules side, the
M2a all-or-nothing F5 reload (owner's clarification A). Every other section is unchanged from M4b,
and no gameplay value changes. Field paths in messages follow the nesting, for example
`look.sky_horizon`.

```json
{
  "look": {
    "sky_zenith": "#0a0507",
    "sky_horizon": "#9a2412",
    "glow_color": "#ffb060",
    "glow_x": 0.72,
    "glow_y": 0.52,
    "glow_radius": 0.22,
    "glow_strength": 0.9,
    "landform_far": "#3a1512",
    "landform_middle": "#240c0b",
    "landform_near": "#140707",
    "ambient": "#8a6a6a",
    "hero_rim_color": "#efe6d2",
    "enemy_rim_color": "#ff7a2a",
    "rim_width": 3,
    "windup_rim_color": "#ffd27a",
    "windup_rim_width": 6,
    "torch_color": "#ff9a3c",
    "torch_energy": 1.4,
    "torch_flicker": 0.25,
    "torch_flicker_speed": 6.0,
    "vignette_strength": 0.6,
    "vignette_softness": 0.45,
    "potion_glow_alpha": 0.45,
    "potion_glow_scale": 2.2
  }
}
```

Units: colours as `"#rrggbb"`; `glow_x` and `glow_y` as fractions of the screen's width and height
from the top left; `glow_radius` as a fraction of the screen height; widths in pixels; flicker
speed in noise steps per second. Starting values are data, not requirements; the owner retunes
them.

| Field | Meaning |
| --- | --- |
| `sky_zenith`, `sky_horizon` | The sky's colour at the top of the screen and at the horizon (the lane's top). |
| `glow_color`, `glow_x`, `glow_y`, `glow_radius`, `glow_strength` | The low sun or glow: its colour, centre, size and how strongly it adds to the sky. |
| `landform_far`, `landform_middle`, `landform_near` | The flat tone of each landform layer, back to front. |
| `ambient` | The dusk light on the world layer: the ground and fighters' rims are multiplied by it. |
| `hero_rim_color`, `enemy_rim_color`, `rim_width` | The rim light: the hero's (bone), every enemy's and the dummy's (ember), and how far it shows past the shape. |
| `windup_rim_color`, `windup_rim_width` | The rim while an enemy winds up: the telegraph. |
| `torch_color`, `torch_energy`, `torch_flicker`, `torch_flicker_speed` | The torches' light colour, brightness, how much the brightness varies (a fraction of it) and how fast. |
| `vignette_strength`, `vignette_softness` | How dark the screen edges get, and how gradually. |
| `potion_glow_alpha`, `potion_glow_scale` | The potions' halo: its opacity and its size relative to the flask. |

## Rules

Every value is required; every number must be finite.

| Field | Rule |
| --- | --- |
| every colour field | a string `#` followed by exactly six hex digits (either case) |
| `glow_x`, `glow_y` | `0 <= v <= 1` |
| `glow_radius` | `> 0` |
| `glow_strength` | `0 <= v <= 1` |
| `rim_width`, `windup_rim_width` | `>= 0` (0 hides the rim) |
| `torch_energy` | `>= 0` (0 turns the torches' light off; flames still show) |
| `torch_flicker` | `0 <= v <= 1` (0: steady light) |
| `torch_flicker_speed` | `>= 0` |
| `vignette_strength`, `vignette_softness` | `0 <= v <= 1` |
| `potion_glow_alpha` | `0 <= v <= 1` |
| `potion_glow_scale` | `>= 1` |

Messages follow M2a, for example `look.sky_horizon: must be a colour like "#9a2412", got "red"` or
`look.torch_flicker: must be between 0 and 1, got 1.5`.

No new warnings. (The windup colour is not checked against the resting rim: telling them apart is
the owner's judgement, SC-003.)

## When a reloaded value takes effect

Every `look` value takes effect on the next frame after a successful F5, during play, a freeze or
Game Over alike:

- the sky, landform tones, ambient and vignette: re-applied by the look applier on
  `tuning_reloaded`;
- rim colours and widths, torch values and potion glow: read every frame by each body, torch and
  potion.

## Unchanged

`effects.shake_strength` keeps its M2b meaning. The scene's edge margin (64 px) is ten times its
starting value of 6; a shake stronger than 64 px would show the scene's edges, which is a visual
limit only.
