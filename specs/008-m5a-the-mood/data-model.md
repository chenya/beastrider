# Data Model: M5a The Mood

M5a adds no game state. Its "entities" are tuning values on the rules side and presentation nodes
that read them. Decisions are in [research.md](research.md); the data file is in
[contracts/tuning-data.md](contracts/tuning-data.md) and the nodes in
[contracts/look-nodes.md](contracts/look-nodes.md).

## Rules side (`rust/src/tuning.rs`, `tuning_store.rs`)

### `Rgb` (pure, `Copy`)

`Rgb { r: f32, g: f32, b: f32 }`, each 0–1.

| Operation | Rule |
| --- | --- |
| `parse_hex(text) -> Option<Rgb>` | `#` then exactly six hex digits, either case; anything else is `None` |
| into a Godot `Color` | alpha 1 |

### `LookTuning` (`Copy`, part of `TuningValues`)

Fields as in the contract: 11 colours (`Rgb`) and 13 numbers (`f32`). Built only by `validate`,
which applies the contract's rules and names the failing field (`look.<field>`). Accessors one per
field, like the other value groups.

### `TuningStore`

Gains one `#[func]` per `look` field (contract). No new signal: `tuning_reloaded` already tells
the look to re-apply.

### `body_size()` on `Hero`, `Enemy` and `TrainingDummy`

A read-only `#[func] body_size() -> Vector2`: the tuned `hurtbox_width` × `hurtbox_height` of the
fighter's kind in every mode (`Entering` and `Dying` included), `Vector2.ZERO` without tuning. For
drawing only; no rule reads it.

No other rules-side type changes. `Potion`, `Run`, `WaveDirector` and the combat rules are
untouched, and no rule in `Hero`, `Enemy` or `TrainingDummy` changes.

## Presentation side

### Silhouette (every fighter's `Body`)

| Part | Shaded | Colour | Changes when |
| --- | --- | --- | --- |
| `Shape` pieces | no | near-black (`SHAPE_COLOR`) | `flash_amount` on a hit, blending to bone |
| `Rim` (copy of the pieces) | yes at rest (ambient, torches); no while flared | hero: `hero_rim_color`; others: `enemy_rim_color` | an enemy's wind-up: `windup_rim_color`, `windup_rim_width` |

Each frame: `scale = body_size() / authored_size` (times the knocked-down scale while down);
`body_size()` is never empty while there are values, unlike an entering or dying enemy's
`hurtbox()`;
`Rim.position = direction_to_glow × rim width`, where the direction runs from the body's centre
to the glow's screen position (`glow_x`, `glow_y`).

| Fighter state (read from Rust) | Body shows |
| --- | --- |
| free, approaching, waiting | resting rim |
| winding up (`is_winding_up()`) | flared rim |
| hit (`was_hit`) | shape flashes for `flash_time` |
| knocked down (`is_knocked_down()`) | whole body at `KNOCKED_DOWN_SCALE`, as M4b |
| hero invulnerable | whole body blinks, as M4b |
| hero dead (`died`) | whole body tips over, as M4b |
| enemy dying (`died`) | whole enemy fades over `death_fade_time`, as M4b |

### Torch

Fixed position in `World`; per frame `energy = torch_energy × (1 + torch_flicker × n(t))`, `n`
smoothed noise in −1…1 sampled at `t × torch_flicker_speed`; flame scale `1 + FLAME_SWAY × n`.
The only state is its own clock and noise seed (presentation timers).

### Enemy health bar

`visible = is_alive() and health() < max_health()`. Derived each frame; nothing stored.

### Potion

Flask and glow, unshaded; the glow a `Sprite2D` with a radial gradient texture made in the project,
diameter `potion_glow_scale × flask width`, alpha `potion_glow_alpha`;
`visible = not is_blinking() or blink phase on`, as M4b.

### Scene (sky, landforms, ground, ambient, vignette)

Set by `LookApplier` at ready and on `tuning_reloaded`; the ground also re-places itself from the
lane limits on reload. The sky's horizon line is `lane_top() / viewport height`.

## Assets log (`docs/assets-log.md`)

A table: asset, source, licence, where used. Starts with one line saying no outside asset is used;
every visual is made in the project from shapes, gradients, lights and shaders.
