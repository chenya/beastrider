# Research: M5a The Mood

Decisions for the look, checked against the target machine where behaviour mattered. Probes R2–R4
ran in a real window on the Intel UHD 630 (Mesa 25.2.8, OpenGL 4.6 core, Godot 4.7.2 Compatibility
renderer) and read pixels back from the rendered frame.

## R1. Versions and dependencies

- **Decision**: Godot 4.7.2-stable, gdext `=0.5.5` with `api-4-6`, Rust 1.100.0, unchanged. No new
  crate, addon, texture or font.
- **Rationale**: Everything the look needs is built in: `canvas_item` shaders, `Polygon2D`
  (with `vertex_colors` for gradients), `PointLight2D` with a `GradientTexture2D`,
  `CanvasModulate`, `CanvasLayer`, `FastNoiseLite` and `Theme`.
- **Alternatives considered**: a pixel or painted texture pack (needs an assets-log entry and is
  against "the owner does not draw"; rejected); a lighting addon (a new dependency for what
  `PointLight2D` does).

## R2. Lights and the ambient colour on the Compatibility renderer (probe)

Measured, with a `CanvasModulate` of 0.3 grey and an orange `PointLight2D` (energy 1, radial
gradient texture, shadows off):

| Item on the world layer | Pixel read |
| --- | --- |
| white `Polygon2D` | 0.30 grey: the ambient multiplies everything shaded |
| white, `CanvasItemMaterial.light_mode = UNSHADED` | 1.00: unaffected |
| white, shader with `render_mode unshaded` | 1.00: unaffected |
| white under the light | (0.79, 0.60, 0.40): light adds to the ambient, then multiplies |
| near-black 0.08 under the light | (0.09, 0.07, 0.04): a black body barely changes |
| additive red 0.5, shaded | about 0.15 over black: dimmed by the ambient |
| additive red 0.5, unshaded | 0.50 over black: full strength |
| the clear colour under the light | unchanged: the background is never lit |

Project limits reported: `rendering/limits/opengl/max_lights_per_object = 8`,
`max_renderable_lights = 32`.

- **Decision**: `PointLight2D` lights `Polygon2D` on this renderer, as the owner's design assumes.
  Use one `CanvasModulate` for the dusk ambient on the world layer and two `PointLight2D` torches
  with shadows off and no occluders. Choose per piece whether it is shaded:
  - **Shaded** (darkened by the ambient, warmed by torches): the ground and each fighter's rim at
    rest (a flared rim is unshaded, R7).
    The rim is where torchlight shows on a fighter, since a near-black body cannot visibly
    brighten (US3).
  - **Unshaded**: each fighter's black shape (so the hit flash reaches full brightness, FR-007),
    the torch flames, potions and their glow (brightest in the lane, FR-008), enemy health bars,
    and the F2 hitbox outlines and debug markers (readable, FR-015).
- **Rationale**: Measured. A shaded hit flash would peak at the ambient grey and read far weaker
  than in M4b; shaded potions would be dimmer than a lit rim near a torch.
- **Alternatives considered**: no `CanvasModulate`, darkness from colours alone (torchlight would
  then add only on already-bright pieces, and the ground pool of light would vanish); shading the
  black shape too (no visible gain, loses the flash).

## R3. Canvas layers keep the sky and landforms out of the world's lighting (probe)

Measured: a white box on a `CanvasLayer` at layer −1 stays pure white both with the world's
`CanvasModulate` and directly under the torch. Lights and `CanvasModulate` act only on their own
canvas.

- **Decision**: layers, back to front:

  | Layer | Node | Content | Follows the camera |
  | --- | --- | --- | --- |
  | −2 | `Sky` | the sky gradient and glow | no (infinitely far; never shows an edge) |
  | −1 | `Landforms` | three landform `Polygon2D` layers | yes (`follow_viewport_enabled`) |
  | 0 | the main canvas | `Ground`, `World` (Y-sorted, torches inside), `CanvasModulate`, debug drawing | yes |
  | 1 | `Vignette` | the full-screen vignette | no |
  | 2 | `Hud` (was 1) | health bar, meter, score, kills, banner, FPS | no |
  | 3 | `SpellFlash` (was 2), then `GameOver` (was 2) | the spell flash; the Game Over screen | no |
  | 4 | `DebugOverlay` (was 3) | the F1 panel and messages | no |

- **Rationale**: The owner's order. The vignette sits above the world and below the HUD (HUD
  unaffected); the spell flash stays above the HUD as in M4b and now also covers the vignette
  (spec edge case); Game Over and the overlay keep their order. Landforms need no lighting and a
  flat tuned tone each, so they live on their own layer.
- **Alternatives considered**: landforms on the world layer with an unshaded material (works, but
  they would then sort with the world and need z-index care).

- **Found while implementing**: the vignette is measured in screen UV rather than corrected for
  the aspect ratio, so its darkening follows the screen's shape and reaches the middle of the long
  edges as well as the corners; a round, aspect-corrected one left the top and bottom edges bright.

## R4. The screen shake and the edges (probe)

Measured: with a `Camera2D` offset of 20 px (the shake's mechanism, `screen_shake.gd`), a box on a
`CanvasLayer` with `follow_viewport_enabled` moves 20 px with the world; a plain `CanvasLayer`
does not move.

- **Decision**: the sky does not follow (it is full-screen and far away, so it can never show an
  edge); the landforms and the ground follow and extend `EDGE_MARGIN` = 64 px beyond every screen
  edge, ten times the tuned `effects.shake_strength` of 6.
- **Rationale**: FR-004: the scene fills the screen at every moment of the shake. A still sky
  behind a shaking world reads as distance, not as parallax (nothing moves on its own; FR-002).
- **Alternatives considered**: shaking the sky too (needs its own margin for no gain).

## R5. The sky: one shader on a full-screen rectangle

- **Decision**: a `ColorRect` filling the viewport on layer −2 with `sky.gdshader`: a vertical
  gradient from `sky_zenith` at the top to `sky_horizon` at the horizon line (the lane's top, as a
  fraction of the screen height, set by the look applier), plus a soft radial glow
  (`glow_color`, `glow_x`, `glow_y`, `glow_radius`, `glow_strength`) added on top with a smooth
  falloff. All uniforms are set from tuning by the look applier.
- **Rationale**: The owner's design. One rectangle and a few lines of maths per pixel is the
  cheapest full-screen effect there is; a `Control` is fine on its own layer, outside Y-sorting.
- **Alternatives considered**: a `GradientTexture2D` (cannot do the radial glow and the vertical
  ramp together without two nodes).

## R6. Landforms and ground: flat polygons, gradients by vertex colour

- **Decision**: three `Polygon2D` landform layers (far: low jagged ridge; middle: broken rocks and
  a ruined tower; near: dead trees and boulders), hand-placed original shapes, each one flat tone
  (`landform_far`, `landform_middle`, `landform_near`) set by the look applier. The ground is a
  `Polygon2D` on the world layer, built by its script from the lane limits like the M4b lane band,
  using `vertex_colors` so it is lighter at the back edge (the horizon glow) and darker toward the
  bottom, from two named palette constants. It replaces `LaneBand`.
- **Rationale**: No textures, no parallax, no shader; the lit ground must be a real shape because
  the background colour is never lit (R2).
- **Alternatives considered**: a ground shader (more code for the same gradient).

## R7. Silhouettes: pieces drawn twice, scaled to the live hurtbox

- **Decision**: each fighter's `Body` keeps its M4b box as an invisible `Polygon2D` (see
  "Found while implementing" below) and gets the shared script `silhouette.gd`
  (`class_name Silhouette`), holding a `Shape` node of `Polygon2D` pieces authored in the scene at
  the M4b box size (hero: horned helm, cape edge, shoulders; grunt: hunched back, long arms, a
  crude blade; brute: massive shoulders, small head, a heavy maul; dummy: a post and crossbar).
  At ready the script copies every piece into a `Rim` node drawn behind the shape. Each frame it:
  - offsets the rim by `rim_width` px toward the glow (the direction from the fighter's chest to
    the glow's screen position), so the rim shows on the side facing it;
  - colours the rim `hero_rim_color` on the hero and `enemy_rim_color` on enemies and the dummy,
    or `windup_rim_color` and `windup_rim_width` while an enemy winds up (FR-006);
  - scales the whole body from its authored size to the fighter's tuned box size, read from a new
    read-only `body_size()` on `Hero`, `Enemy` and `TrainingDummy`, so the body keeps covering the
    hurtbox even after an F5 retune (FR-005). Not `hurtbox()`: an `Enemy`'s is empty while it
    enters or dies (`rust/src/enemy.rs`), which would shrink the body to nothing while it walks in
    and cut its death fade. `body_size()` returns the kind's tuned size in every state; it is the
    one rules-side addition outside tuning, allowed by FR-014 because the visual cannot otherwise
    read that size.
  The `Shape` node carries the flash material and its pieces use the parent's material, so one
  `flash_amount` drives them all. The shape is unshaded and near-black. The rim is shaded at rest
  (R2), so torches warm it, and unshaded while flared, so the wind-up telegraph is full strength
  however dark the ambient or far the torches (FR-006).
- **Rationale**: The owner's design ("no shader needed"), plus the scaling so FR-005 holds under
  retuning. Copying the pieces at ready means each outline is authored once.
- **Alternatives considered**: a rim shader sampling neighbouring pixels (needs a texture or a
  `SubViewport` per fighter); a separately authored rim polygon (twice the shapes to keep in step).

- **Found while implementing**:
  - The hero's Rust `ready()` reads its `Body` polygon's width for how far it may walk to the
    screen edge and where its swing starts (M1). A `Node2D` body broke that check, and changing
    the Rust side would change a rule's source. So every `Body` stays a `Polygon2D` whose polygon
    is the M4b box, drawn invisible (`self_modulate` alpha 0); `HitFlash` extends `Polygon2D` as
    before. Only `Rim` and `Shape` are seen. The hero's half width stays exactly 24.
  - Facing is not exposed to scripts, and exposing it would be a further Rust change, so the
    outlines are close to symmetric (the brute's maul on one side). M5b's animation can add
    facing.
  - New `class_name` scripts need the editor's class cache refreshed
    (`godot --headless --import`) before headless scene builds can attach scripts that extend
    them.

## R8. The hit flash and the other fighter effects

- **Decision**: `flash.gdshader` gains `render_mode unshaded` and a `flash_color` uniform
  (bone by default) in place of pure white. `HitFlash` becomes the base of `Silhouette`: it finds
  the `Shape` child's material instead of its own. The hero's blink, fall and the enemy's knocked
  down scale and death fade act on the whole `Body` (shape and rim) exactly as in M4b, keeping their
  timing (FR-007).
- **Rationale**: R2: unshaded is the only way the flash reaches full brightness under the dusk
  ambient. Bone instead of white is the spec's palette assumption.

## R9. Torches

- **Decision**: a `torch.tscn` scene placed twice in `World` (Y-sorted, origin at the base):
  a brazier `Polygon2D` (near-black, unshaded), a flame `Polygon2D` (ember, unshaded) and a
  `PointLight2D` (radial `GradientTexture2D`, shadows off, `TORCH_REACH` 360 px as a named
  constant). `torch.gd` sets each frame `energy = torch_energy × (1 + torch_flicker × n)`, with
  `n` from a `FastNoiseLite` 1-D noise sampled at `time × torch_flicker_speed` (smooth, between
  −1 and 1, a different seed per torch), and the light colour `torch_color`. The flame's scale
  follows the same `n`. Positions: x = 400 and 880, y = lane top + 24, set in `main.tscn`.
- **Rationale**: Smoothed noise flickers without strobing (SC-005). Two lights are well inside the
  8-per-object limit (R2). Standing 24 px inside the back edge, a fighter at the very back
  (feet at the lane top) draws behind the torch and one further forward in front (spec
  clarification). The torches have no collision, as the pillars had none.
- **Alternatives considered**: random energy per frame (strobes); sine waves (visibly periodic).

- **Found while implementing**: the flash tween has already run one frame's step when the first
  hit frame is drawn, so the brightest frame seen is about 80% of full bone (luminance about 0.72,
  as M4b's white flash was about 80% white). Pinned at full strength, the shape reads 0.90; under
  the dusk ambient a shaded flash could not pass about 0.38. T022 checks for at least 0.6.

## R10. Potions, health bars and the debug drawing

- **Decision**:
  - Potions: the flask stays as `potion_body.gd` draws it, now with an unshaded material, plus a
    `Glow` child: a `Sprite2D` whose texture is a radial `GradientTexture2D` (white at the centre
    to transparent at the edge, generated in the project, so not an outside asset), with an
    additive, unshaded material, `modulate` the kind's colour at alpha `potion_glow_alpha`, and a
    diameter of `potion_glow_scale` × the flask's width. A plain `Polygon2D` outline has no inner
    vertex, so it cannot fade from its centre. The blink hides both.
  - "Brightest" (owner's answer A to analysis finding C1): no fighter body, ground or landform is
    brighter than a potion, beside a torch included; effects, flames and rim outlines are
    excluded, since a torch-lit bone rim reaches near-white (R2).
  - Enemy health bars: unshaded, drawn in palette colours, and visible only while the enemy is
    alive and `health() < max_health()`, which is true exactly once it has taken damage, since
    nothing heals an enemy (spec clarification). No new state.
  - `DebugHitboxes` and `DebugMarkers`: an unshaded material so F2 stays readable.
- **Rationale**: R2, FR-008, FR-010, FR-015.

## R11. The palette and the HUD

- **Decision**: one `Theme` resource, `godot/ui/palette.tres`: font colours for `Label` (bone),
  outline colour (black), and custom colours under a `Palette` theme type (`bone`, `ember`,
  `blood`, `black`, `bar_back`). Assigned to the HUD's controls and the Game Over box. Scripts that
  draw by hand (`health_bar.gd`, `magic_meter.gd`, `enemy_health_bar.gd`, `spell_flash.gd`) read
  colours from it: controls through `get_theme_color(name, &"Palette")`, the `Node2D` health bar by
  loading the resource. The debug overlay keeps its own style.
- **Rationale**: The owner's design: colours set in one place.
- **Alternatives considered**: a global project theme (would restyle the debug overlay too).

## R12. Tuning: a `look` section loaded and checked in Rust

- **Decision**: `tuning.json` gains a `look` section (the owner's clarification A). Colours are
  `"#rrggbb"` strings parsed into a `Copy` `Rgb { r, g, b }` in Rust, so a malformed colour is
  rejected with the field's path like any other bad value; numbers follow the existing rules.
  `TuningValues` gains a `Copy` `LookTuning`. `TuningStore` exposes one typed `#[func]` per value
  (`Color` or `f32`), as for every earlier value. Contract:
  [contracts/tuning-data.md](contracts/tuning-data.md).
- **Who applies it**: `look_applier.gd` (a node in `main.tscn`) sets the sky, landform, ambient
  and vignette values at ready and on every `tuning_reloaded`. Fighter bodies, torches and potions
  read their own values from `Tuning` each frame, as fighters always have, so new spawns need no
  push.
- **Rationale**: Clarification A; one file, one all-or-nothing F5.
- **Values that stay constants** (named, in the presentation scripts): the landform and silhouette
  outlines, the ground's two colours, the torch positions and reach, `EDGE_MARGIN`, and the HUD
  palette's exact colours (in `palette.tres`).

- **Found while implementing**: the M4b potion colours were too dim to outshine the torch-lit
  ground (luminance up to about 0.39 at a torch's foot), so they are brighter: health
  `(1.0, 0.32, 0.26)`, magic `(0.35, 0.6, 1.0)`.

## R13. Verification

- **Decision**:
  - `cargo test`: colour parsing (good, missing `#`, wrong length, bad hex digit) and each `look`
    rule, with the existing tests.
  - Windowed check scripts reading pixels and node state: boxes unchanged against M4b, silhouette
    bounds cover each hurtbox, potions brightest in the lane, the health bar hidden until hurt, the
    wind-up rim colour, a lit rim near a torch, every look value applied after F5, bad look values
    rejected; then M4a's and M4b's check scripts rerun unchanged.
  - The owner: screenshots (one, of a crowded wave, saved as
    `specs/008-m5a-the-mood/acceptance.png`), silhouette naming, wind-ups, and 60 fps with ten
    enemies, both torches and a cast on the UHD 630.
- **Rationale**: SC-001–SC-010; Principle V measures on the target machine.
