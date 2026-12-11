# Data Model: M9a The Painted Hero

Presentation data only: no Rust game state changes. Rust's tuning gains three look values.

## Keeper (outside the project)

| Field | Where | Rule |
| --- | --- | --- |
| Image | `art/source/hero_source.png` | Passes the art bible's 7 keeper checks; ignored by git (clarified). |
| Prompt | `art/source/hero_source.txt` | The prompt and the style paragraph as used; committed. |

## Piece

One per rig part, eleven in all: R2's nine, with each leg cut at the knee for the seated ride
(found in play; see research.md, "Found while implementing").

| Field | Rule |
| --- | --- |
| Image | `godot/art/hero/hero_<piece>.png`, transparent sRGB, one shared scale (figure = 192 px tall). |
| Mask | `godot/art/hero/hero_<piece>_mask.png`, same size, greyscale: 1 = takes the tint. |
| Pivot | Joint position in the piece's pixels (from `pivots.txt`). |
| End | The point the bone runs to (the next joint, or the tip): sets the rest angle and bone length. |
| Origin | The piece's top-left in the source figure's pixels: places pieces relative to each other. |
| Pivot node | The rig pivot it hangs on (rig map). |
| Material | Its own shared `ShaderMaterial` (`painted_piece.gdshader`, `mask` set); shared by both heroes. |

Pieces: `head`, `torso`, `arm_upper_near`, `arm_lower_near`, `arm_upper_far`, `arm_lower_far`,
`thigh_near`, `shin_near`, `thigh_far`, `shin_far`, `axe`.

## Rig map

Per character, `godot/tools/rigs/<character>.json` ([contract](contracts/art-files.md)): the rig
scene, the art folder, the authored height, and per piece its pivot node path, its parent piece
and the rig's bone direction at rest.

## Placed art (in the rig scene, written by the tool)

| Node | Property | Value |
| --- | --- | --- |
| `<pivot>/Art` | `texture`, `offset`, `rotation`, `scale` | the piece, −pivot, rest angle, `s` |
| child pivot | `position` | painted bone length × `s` along the rig's bone direction |
| every clip | `Shape/Hips:position` keys | shifted by (painted hip height − M5b hip height) |

`s = authored_height / figure_height` (0.5 for the hero).

## Look values (tuning, `look` section)

| Field | Type | Default | Rule |
| --- | --- | --- | --- |
| `players[i].tint_color` | colour | `#ffffff` | A valid colour. |
| `players[i].tint_strength` | number | 0 | 0 to 1. |
| `hero_world_rim` | number (px) | 0 | 0 or more; 0 hides the hero's world rim. |

All optional (absent → default), checked all-or-nothing with the rest of the file on load and F5.
`rim_color` and `weapon_tint` are unchanged (M7) and colour the world rim.

## Per-hero shader values (instance uniforms, set by `HeroLook` each frame)

| Uniform | From |
| --- | --- |
| `flash_amount` | `HitFlash`'s tween (0–1) |
| `tint_color` | `Tuning.player_tint_color(player)` |
| `tint_strength` | `Tuning.player_tint_strength(player)` |

## Hand-step record

Per hand step (clarified): the step, why the agent's attempt fell short, roughly how long it took,
and the art bible change it led to; kept in `research.md`, "Found while implementing".

## Assets log row

Asset (`hero_source.png` and the eleven pieces and masks), source (tool and model version), date,
prompt (`art/source/hero_source.txt`), the tool's terms for generated images with a link (checked
that day), edits (cut and extended in GIMP by the agent; touch-up by the owner; any hand steps),
where used (`godot/art/hero/`).
