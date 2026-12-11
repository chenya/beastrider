# Contract: the painted hero's look

What the scenes and scripts can rely on. Everything not listed keeps its M8 contract.

## `painted_piece.gdshader` (new)

`shader_type canvas_item; render_mode unshaded;`

| Uniform | Scope | Meaning |
| --- | --- | --- |
| `mask` | material (`sampler2D`) | The piece's tint mask. |
| `flash_amount` | instance (`float`, 0–1) | Blend toward bone, as `flash.gdshader`. |
| `tint_color` | instance (colour) | The player's tint. |
| `tint_strength` | instance (`float`, 0–1) | How far masked areas move to the tint; 0 = none. |

Order: texture × vertex colour (so `modulate` keeps working); masked recolour that keeps the
pixel's luminance; then the flash.

## `rim_fill.gdshader` (new)

A sprite's texture alpha in its `modulate` colour; for the world-rim copies of painted pieces.

## `HeroLook` (new, `hero_look.gd`, child of the hero's `Body`)

| Member | Meaning |
| --- | --- |
| `set_flash(amount: float)` | Sets `flash_amount` on every painted piece. |
| per frame | Sets `tint_color` and `tint_strength` on every piece from `Tuning` for the hero's player. |

Holds no game state; reads the hero's player index and `Tuning` only.

## `Silhouette` (changed)

- Collects `Polygon2D` and `Sprite2D` pieces under `Shape`, in tree order. Recolours only
  `Polygon2D` pieces to the silhouette colour (enemies unchanged).
- Rim copies of a `Sprite2D` piece are `Sprite2D`s with its texture and offset, drawn with
  `rim_fill.gdshader`, placed as M5a's.
- A rim width of 0 hides the `Rim` container.

## The hero (`hero_body.gd`, changed)

- `_rim_width()` returns `Tuning.hero_world_rim()`; rim colours stay the player's (M7).
- Its flash goes to `HeroLook.set_flash` instead of the `Shape` material.
- Lift, blink, fallen fade and facing unchanged.

## `Tuning` (Rust, new getters)

| Func | Returns |
| --- | --- |
| `player_tint_color(index: int)` | `Color` |
| `player_tint_strength(index: int)` | `float` |
| `hero_world_rim()` | `float` (px) |

## The rig scene (`world/hero.tscn`)

- Same pivot names and paths; pivots that were pieces are `Node2D`.
- Each pivot has one `Art` (`Sprite2D`, `centered = false`, linear filter) with a shared
  `painted_piece` material.
- No `Polygon2D` remains under `Shape`. `Body` itself stays the invisible box polygon (the Rust
  hero reads its width, M5a).
- Clips unchanged except the `Shape/Hips:position` keys, shifted by the tool.

## Debug

F1, F2 and F5 unchanged; F2 still draws the M8 boxes. No new debug key: the silhouette check is a
check script. Release builds: unchanged, and `tools/` is not exported.
