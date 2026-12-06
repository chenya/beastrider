---

description: "Task list for M5a The Mood"
---

# Tasks: M5a The Mood

**Input**: Design documents from `specs/008-m5a-the-mood/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: Rust unit tests are included for the Rust changes, the `look` section and `body_size()`
([research.md R13](research.md)): colour parsing and every rule in
[contracts/tuning-data.md](contracts/tuning-data.md). They are written before the code they test.
The look itself is verified by windowed check scripts that read pixels and node state, by rerunning
the M4a and M4b check scripts unchanged, and by playing ([quickstart.md](quickstart.md)).

**Organization**: Tasks are grouped by user story. The P1 stories come first (US1 the scene, US2
the silhouettes, US5 the same fight), then the P2 stories (US3 torches, US4 palette, US6 live
tuning, US7 frame rate and gate).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on unfinished tasks)
- **[Story]**: Which user story the task belongs to (US1–US7 from spec.md)
- **(owner)**: Needs the owner: the Godot editor GUI, or a judgement made by playing. The owner may
  hand an editor task to the agent, which then builds the scene with a headless Godot script
  (`PackedScene.pack` and `ResourceSaver.save`) or small text edits, as recorded in the plan's
  Complexity Tracking.

## Path Conventions

`rust/` (the crate) and `godot/` (the project), as before. Run Rust commands from `rust/`. Values
in tests must differ from those in `godot/data/tuning.json`, so the magic-number check in T046
stays meaningful. Pixel and size checks need a windowed 1280×720 run on the UHD 630, not
`--headless` (a headless run reports a 64 px screen and rejects `lane.bottom`). Never put a script
on a Rust-class root node (`Hero`, `Enemy`, `TrainingDummy`, `Potion`): a GDScript `_ready`
replaces the Rust `ready()` (M2b research R6); body scripts go on the `Body` child, as now. Check
scripts back up `godot/data/tuning.json` before they run and restore it after.

## Session plan (about 15 h/week, Principle II)

- **Session 1**: Phases 1–3 (the assets log and box baseline, the `look` tuning, then US1 the
  scene). Ends playable: the M4b fight on a dusk plain with a vignette.
- **Session 2**: Phases 4–5 (US2 silhouettes, potions and the flash; US5 the same fight). Ends
  with the look of the fight in place and play proven unchanged.
- **Session 3**: Phases 6–10 (US3 torches, US4 palette, US6 live tuning, US7 frame rate and gate,
  polish and the commit).

If a session stalls, shrink the next step, as the constitution's Development Workflow says (for
example, a rim with a fixed offset before the offset toward the glow).

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: The assets log, and a record of M4b's boxes to compare against.

- [X] T001 [P] Create `docs/assets-log.md`: a short intro (Principle VI: every non-placeholder art or audio asset with its source and licence) and a table with columns Asset, Source, Licence, Where used, whose one row says "None: every visual is made in the project from shapes, gradients, lights and shaders (M5a)"
- [X] T002 [P] Before any look change, write and run a windowed check script in the scratchpad that records M4b's boxes in a fixed scenario (the hero at its start; one grunt, one brute and one dummy spawned with F3, F7 and F6 at known positions; one potion of each kind placed): each `hurtbox()`, `attack_box()` where present, and `pickup_box()`, saved as JSON in the scratchpad as the baseline for T027

**Checkpoint**: The baseline exists; nothing in the game has changed yet.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The `look` section, loaded and checked on the rules side. Every story reads it.

**⚠️ CRITICAL**: No story can start until this phase is complete.

- [X] T003 Write the tests first in `rust/src/tuning.rs`: `Rgb::parse_hex` accepts `"#a1B2c3"` and rejects `"a1b2c3"`, `"#a1b2c"`, `"#a1b2c3d"`, `"#g1b2c3"` and a non-string; for each `look` rule in [contracts/tuning-data.md](contracts/tuning-data.md) one accepted boundary value and one rejected value whose message names `look.<field>`, exactly: "every colour field: a string `#` followed by exactly six hex digits (either case)"; "`glow_x`, `glow_y`: `0 <= v <= 1`"; "`glow_radius`: `> 0`"; "`glow_strength`: `0 <= v <= 1`"; "`rim_width`, `windup_rim_width`: `>= 0`"; "`torch_energy`: `>= 0`"; "`torch_flicker`: `0 <= v <= 1`"; "`torch_flicker_speed`: `>= 0`"; "`vignette_strength`, `vignette_softness`: `0 <= v <= 1`"; "`potion_glow_alpha`: `0 <= v <= 1`"; "`potion_glow_scale`: `>= 1`"; a missing `look` section is rejected naming `look`; extend the test helper `raw()` with a `look` section whose values differ from `tuning.json`
- [X] T004 Implement in `rust/src/tuning.rs`: a `Copy` `Rgb { r, g, b }` with `parse_hex` (`#` then six hex digits, either case, each channel divided by 255) and a conversion to a Godot `Color` with alpha 1; `RawLook` read from the `look` object (colours through the existing text reader, numbers through the existing number reader); a `Copy` `LookTuning` with the 11 colours and 13 numbers of the contract and one accessor each, built only by `validate` with the rules above; `TuningValues::look()`; messages in the M2a form, e.g. `look.sky_horizon: must be a colour like "#9a2412", got "red"`. Update the `//!` module doc to point at `specs/008-m5a-the-mood/contracts/tuning-data.md` as well. Make T003 pass (depends on T003)
- [X] T005 Add to `rust/src/tuning_store.rs` one `#[func]` per `look` value, as listed in [contracts/look-nodes.md](contracts/look-nodes.md) (`sky_zenith()` … `potion_glow_scale()`), returning `Color` or `f32` and a neutral default (`Color::BLACK` or `0.0`) while there are no values, each with a `///` doc naming its field (depends on T004)
- [X] T005a Add `#[func] body_size() -> Vector2` to `Hero` (`rust/src/hero.rs`), `Enemy` (`rust/src/enemy.rs`) and `TrainingDummy` (`rust/src/training_dummy.rs`): the kind's tuned `hurtbox_width` × `hurtbox_height` in every mode, `Entering` and `Dying` included, or `Vector2.ZERO` without tuning; `///` doc: "for drawing; never empty while there are values". Write the test first: the size helper behind it gives the tuned size for every `EnemyMode`, `Entering` and `Dying` included (analysis finding I1; [research R7](research.md)) (depends on T004)
- [X] T006 Add the `look` section with the contract's starting values to `godot/data/tuning.json` (depends on T004)
- [X] T007 Run `cargo fmt --check`, `cargo clippy --all-targets` (0 warnings) and `cargo test` in `rust/`; build, Play and press F5: "Tuning reloaded", the game plays exactly as M4b (depends on T005, T006)

**Checkpoint**: The look values load, are checked and reload; nothing draws them yet.

---

## Phase 3: User Story 1 – A battle at dusk (Priority: P1) 🎯 MVP

**Goal**: The sky, glow, landforms, ground and vignette; the scene fills the screen through every
shake.

**Independent Test**: [quickstart.md](quickstart.md) scenarios 1–2.

- [X] T008 [P] [US1] Create `godot/world/sky.gdshader` (`canvas_item`): uniforms `zenith`, `horizon` (colours), `horizon_line` (fraction of the screen height), `glow_color`, `glow_centre` (fractions), `glow_radius` (fraction of the screen height), `glow_strength`; a vertical ramp from `zenith` at the top to `horizon` at `horizon_line` (and `horizon` below it), plus the glow added with a smooth radial falloff, aspect-corrected; commented ([research R5](research.md))
- [X] T009 [P] [US1] Create `godot/ui/vignette.gdshader` (`canvas_item`, `render_mode unshaded`): uniforms `strength` and `softness`; black with alpha rising toward the screen edges by a smoothstep over `softness`, scaled by `strength`, aspect-corrected; commented
- [X] T010 [P] [US1] Create `godot/world/ground.gd` (`extends Polygon2D`), replacing `lane_band.gd`: builds a polygon from x = −`EDGE_MARGIN` to viewport width + `EDGE_MARGIN` and from `Tuning.lane_top()` to viewport height + `EDGE_MARGIN`, with `vertex_colors` from the named constants `BACK_EDGE_COLOR` (lighter, at the lane top) and `FOREGROUND_COLOR` (darker, at the bottom); rebuilds on `Tuning.tuning_reloaded`; `EDGE_MARGIN` = 64 ([R4, R6](research.md))
- [X] T011 [P] [US1] Create `godot/world/look_applier.gd` (`extends Node`): exported references to the sky `ColorRect`, the three landform `Polygon2D`s, the `CanvasModulate` and the vignette `ColorRect`; at `_ready` and on `Tuning.tuning_reloaded` sets the sky uniforms (`horizon_line` = `Tuning.lane_top()` / viewport height), the landform colours, the ambient colour and the vignette uniforms from the `Tuning` getters ([R12](research.md))
- [X] T012 [US1] (owner) Build the scene in `godot/main.tscn` per [contracts/look-nodes.md](contracts/look-nodes.md): `Sky` (`CanvasLayer`, layer −2) with a full-screen `SkyRect` using `sky.gdshader`; `Landforms` (`CanvasLayer`, layer −1, `follow_viewport_enabled`) with `Far`, `Middle` and `Near` `Polygon2D`s of original shapes (far: a low jagged ridge; middle: broken rocks and a ruined tower; near: dead trees and boulders), standing on the horizon line, reaching 64 px past the left and right edges; `Ground` (`Polygon2D`, `ground.gd`) in place of `LaneBand` (delete `godot/world/lane_band.gd` and its `.uid`); `Ambient` (`CanvasModulate`); `LookApplier` wired to them; `Vignette` (`CanvasLayer`, layer 1) with a full-screen `VignetteRect` using `vignette.gdshader`; layers renumbered: `Hud` 2, `SpellFlash` 3, `GameOver` 3 (after `SpellFlash` in the tree), `DebugOverlay` 4; an unshaded `CanvasItemMaterial` on `DebugHitboxes` and `DebugMarkers` so F2 stays readable ([R2, R3](research.md)) (depends on T008–T011)
- [X] T013 [US1] Write and run a windowed check script in the scratchpad: the sky's top pixel is darker than its pixel just above the horizon, the glow's centre is brighter than the sky beside it; each landform layer's tone matches its tuned colour, nearer darker; the ground is lighter at its back edge than at the bottom; a corner pixel is darker than the centre with the vignette and not without it; with the camera offset set to ±6 px on each axis no screen-edge pixel shows the clear colour; the layer numbers are −2, −1, 1, 2, 3, 3, 4 as above; an F2 hurtbox outline pixel reads at its full colour (depends on T012)
- [X] T014 [US1] (owner) Quickstart scenarios 1–2: the scene before the first enemy and through repeated shakes (depends on T013)

**Checkpoint**: The M4b fight now happens on a dusk plain with a vignette.

---

## Phase 4: User Story 2 – Silhouettes that still read (Priority: P1)

**Goal**: Distinct near-black silhouettes with bone (hero) and ember (enemy) rims, a wind-up
flare, a bright unshaded hit flash, and potions brightest in the lane.

**Independent Test**: [quickstart.md](quickstart.md) scenarios 3–6.

- [X] T015 [P] [US2] Change `godot/world/flash.gdshader`: add `render_mode unshaded` and a `flash_color` uniform (bone, `Color(0.94, 0.9, 0.82)`, by default) and blend toward it instead of white ([R8](research.md))
- [X] T016 [US2] Change `godot/world/hit_flash.gd`: `HitFlash` now `extends Node2D` and drives `flash_amount` on the material of its `Shape` child (found by name, typed), keeping the `was_hit` connection, `Tuning.flash_time()` and the M4b timing; update its `##` docs (depends on T015)
- [X] T017 [US2] Create `godot/world/silhouette.gd` (`class_name Silhouette`, `extends HitFlash`): `@export var authored_size: Vector2` (the M4b box the pieces were drawn at); at `_ready` duplicates every `Polygon2D` under `Shape` into the `Rim` child (behind `Shape`), shaded; each frame scales the body by the owner's `body_size() / authored_size` (not `hurtbox()`, which is empty while an enemy enters or dies) (times `_extra_scale()`, `Vector2.ONE` by default), sets `Rim.position` to the unit direction from the body's centre to the glow's screen position (`Tuning.glow_x()`, `glow_y()` × viewport size) times the rim width, and colours the rim by `_rim_color()` / `_rim_width()` (virtual: `Tuning.enemy_rim_color()` / `rim_width()` by default); the `Shape` pieces near-black (`SHAPE_COLOR`), unshaded through the flash material ([R7](research.md)) (depends on T016, T005a)
- [X] T018 [P] [US2] Change `godot/world/hero_body.gd` to `extends Silhouette`: `_rim_color()` returns `Tuning.hero_rim_color()`; the invulnerability blink and the fall act on the whole body (shape and rim) with M4b's constants (depends on T017)
- [X] T019 [P] [US2] Change `godot/world/enemy_body.gd` to `extends Silhouette`: no colour change on wind-up; while `is_winding_up()`, `_rim_color()` and `_rim_width()` return `Tuning.windup_rim_color()` and `windup_rim_width()`; while flared the `Rim` uses an unshaded `CanvasItemMaterial` (`FLARE_MATERIAL`, created once) and the shaded default otherwise, so the telegraph is full strength far from the torches; `_extra_scale()` returns `KNOCKED_DOWN_SCALE` while `is_knocked_down()`; the death fade unchanged; remove `WIND_UP_COLOR` (depends on T017)
- [X] T020 [US2] (owner) Rebuild every fighter body as `Body` (`Node2D`, the body script) → `Rim` (`Node2D`, empty) and `Shape` (`Node2D`, the flash `ShaderMaterial`) → pieces (`Polygon2D`, `use_parent_material = true`), original outlines from simple shapes, the body covering the M4b box and ornaments reaching at most a fifth of the box's width beyond it (FR-005), `authored_size` set to that box: the hero in `godot/main.tscn` (48 × 96; a horned helm, a cape edge, broad shoulders), `godot/world/grunt.tscn` (52 × 100; a hunched back, long arms, a crude blade), `godot/world/brute.tscn` (72 × 140; massive shoulders, a small head, a heavy maul), `godot/world/training_dummy.tscn` (56 × 120; a post and crossbar, using `silhouette.gd` directly); keep each enemy's `HealthBar.body_height` (depends on T017–T019)
- [X] T021 [P] [US2] Change `godot/world/potion_body.gd` and `godot/world/potion.tscn`: an unshaded `CanvasItemMaterial` on the flask; a `Glow` child `Sprite2D` whose texture is a radial `GradientTexture2D` (white at the centre to transparent at the edge, 64 × 64, made in the scene), with an additive, unshaded `CanvasItemMaterial`, `modulate` the kind's colour with alpha `Tuning.potion_glow_alpha()`, scaled so its diameter is `Tuning.potion_glow_scale()` × the flask's width, read each frame; the blink hides both, as M4b ([R10](research.md))
- [X] T022 [US2] Write and run a windowed check script in the scratchpad: for the hero, a grunt, a brute and a dummy, the bounds of the `Shape` pieces in world space cover the `hurtbox()` and reach at most a fifth of its width beyond it, also after retuning `hero.hurtbox_width` with F5; the hero's rim colour is the hero's tuned colour and an enemy's the enemy's; during a wind-up the rim uses the wind-up colour and width, and back after, and far from both torches a flared rim pixel is at least 1.5 times as bright as the same rim at rest; an entering enemy's body shows at full size before it reaches the screen edge, and a dying enemy fades at full size over `death_fade_time`; a hit drives a shape pixel to at least 0.85 brightness under the ambient; a knocked-down enemy's body is flattened; with potions placed near and far from the glow and one beside a torch (after US3; until then near and far only), no fighter body, ground or landform pixel is brighter than a potion's (effects, flames and rim outlines excluded, FR-008); a blinking potion hides and shows (depends on T020, T021)
- [X] T023 [US2] (owner) Quickstart scenarios 3–6: name 10 fighters by outline, watch 20 wind-ups, every effect, potions (depends on T022)

**Checkpoint**: The fight looks like the mood and reads as clearly as M4b.

---

## Phase 5: User Story 5 – The same fight (Priority: P1)

**Goal**: Proof that only the look changed.

**Independent Test**: [quickstart.md](quickstart.md) scenarios 9–10.

- [X] T024 [US5] Rerun the T002 script on the new build and compare with the baseline: every box equal to the pixel; and `git diff main --stat -- rust/src` lists only `tuning.rs`, `tuning_store.rs`, `hero.rs`, `enemy.rs` and `training_dummy.rs`, the last three adding only `body_size()` and its test; and the gameplay sections of `godot/data/tuning.json` equal `main`'s (depends on T020, T021)
- [X] T025 [US5] Rerun the M4a and M4b check scripts (`check_m4a`, `check_t016`, `check_t028`, `check_t031` in the scratchpad, rewritten from the M4b transcript if the scratchpad was cleared) unchanged: all pass; R restarts in under 2 s ten times out of ten (depends on T024)
- [X] T026 [US5] (owner) Quickstart scenarios 9–10: F2 boxes against M4b; a run with the M4b values; R ten times (depends on T025)

**Checkpoint**: The P1 look is in, and the fight is unchanged.

---

## Phase 6: User Story 3 – Torchlight (Priority: P2)

**Goal**: Two flickering torches replace the pillars and warm the ground and nearby rims.

**Independent Test**: [quickstart.md](quickstart.md) scenario 7.

- [X] T027 [P] [US3] Create `godot/world/torch.gd` (`extends Node2D`): a `FastNoiseLite` (seeded from the node's instance id), a clock; each frame `n = noise.get_noise_1d(clock × Tuning.torch_flicker_speed())`, the light's `energy = Tuning.torch_energy() × (1 + Tuning.torch_flicker() × n)` and `color = Tuning.torch_color()`, the flame's scale `1 + FLAME_SWAY × n`; named constants `FLAME_SWAY` and `TORCH_REACH` (360 px, applied to the light's `texture_scale`) ([R9](research.md))
- [X] T028 [US3] (owner) Create `godot/world/torch.tscn`: root `Torch` (`Node2D`, `torch.gd`, origin at the base); `Brazier` (`Polygon2D`, near-black, unshaded material); `Flame` (`Polygon2D`, ember, unshaded material); `Light` (`PointLight2D`, a radial `GradientTexture2D` white to transparent, shadows off, no occluders). In `godot/main.tscn` remove `Pillar1`–`Pillar3` and add `TorchLeft` at (400, 454) and `TorchRight` at (880, 454) under `World` (24 px inside the lane top of 430) (depends on T027)
- [X] T029 [US3] Write and run a windowed check script in the scratchpad: no `Pillar` nodes remain; with a potion beside a torch, no fighter body, ground or landform pixel is brighter than the potion's (FR-008); the hero's rim pixel is brighter standing beside a torch than 600 px away; over 300 frames the light's energy stays within `torch_energy × (1 ± torch_flicker)` and never changes by more than a fifth of that range between frames; with the hero's feet at the lane top (430) passing a torch, a torch pixel is drawn over the hero, and with its feet at 500 the hero is drawn over the torch (depends on T028)
- [X] T030 [US3] (owner) Quickstart scenario 7 (depends on T029)

**Checkpoint**: Firelight in the lane.

---

## Phase 7: User Story 4 – One palette for the screen (Priority: P2)

**Goal**: The HUD, health bars, banners, Game Over and flashes in bone, ember, blood red and black.

**Independent Test**: [quickstart.md](quickstart.md) scenarios 8 and 13.

- [X] T031 [US4] (owner) Create `godot/ui/palette.tres` (`Theme`): `Label` font colour bone and outline colour black with a small outline size; a `Palette` theme type with colours `bone`, `ember`, `blood`, `black` and `bar_back` ([R11](research.md))
- [X] T032 [P] [US4] Change `godot/ui/health_bar.gd`, `godot/ui/magic_meter.gd` and `godot/ui/spell_flash.gd` to take their colours from the theme (`get_theme_color(&"…", &"Palette")`) instead of their own colour constants: the health fill `blood`, the pips `ember` and `bar_back`, the spell flash `bone` (depends on T031)
- [X] T033 [P] [US4] Change `godot/world/enemy_health_bar.gd`: an unshaded `CanvasItemMaterial` set at ready; `visible = _enemy.is_alive() and _enemy.health() < _enemy.max_health()`; colours from `palette.tres` (loaded once, `get_color(&"…", &"Palette")`) instead of its own constants (depends on T031)
- [X] T034 [US4] (owner) In `godot/main.tscn`, set `theme = palette.tres` on the `Hud` controls (`FpsLabel`, `HealthBar`, `MagicMeter`, `KillsLabel`, `ScoreLabel`, `WaveBanner`), the `SpellFlash` `Flash` and `GameOver/Box`; leave the `DebugOverlay` as it is (depends on T031–T033)
- [X] T035 [US4] Write and run a windowed check script in the scratchpad: the HUD's health fill, a pip, a label and the Game Over title read the palette's colours; a fresh enemy shows no health bar, and after one blow its bar shows until it dies; export the release build and run it for 5 s with no errors (depends on T034)
- [X] T036 [US4] (owner) Quickstart scenarios 8 and 13 (depends on T035)

**Checkpoint**: One palette across the screen; the release build looks the same.

---

## Phase 8: User Story 6 – Tune the look live (Priority: P2)

**Goal**: Every `look` value retunes on F5; bad values are rejected naming the field.

**Independent Test**: [quickstart.md](quickstart.md) scenarios 11–12.

- [X] T037 [US6] Write and run a windowed check script in the scratchpad: for every `look` field, write a changed value, reload, and confirm on the next frame that it reached its target (the sky and vignette uniforms, a landform colour, the ambient colour, a rim colour and width on the hero and on an enemy, the wind-up colour on an enemy winding up, a torch's light colour and energy range, a potion's glow alpha and size); then `look.sky_horizon` = `"red"`, `look.torch_flicker` = 1.5 and `look.potion_glow_scale` = 0.5 are each rejected naming the field with the look unchanged; restore the file (depends on T034, T028)
- [X] T038 [US6] (owner) Quickstart scenarios 11–12 (depends on T037)

**Checkpoint**: The mood can be tuned by numbers alone.

---

## Phase 9: User Story 7 – Still 60 fps, original and clean (Priority: P2)

**Goal**: 60 fps with ten enemies, both torches and a cast; the assets log; the Quality Gate; the
owner's screenshot judgement.

**Independent Test**: [quickstart.md](quickstart.md) scenarios 14–16 and 18.

- [X] T039 [US7] (owner) Quickstart scenario 14: ten enemies near the torches, F2 on, panel open, 60 s with a cast, F4 to stay alive, window focused. FPS stays 60 apart from the first second and the intended freezes (depends on T030, T036)
- [X] T040 [US7] In `rust/`, run `cargo fmt --check`, `cargo build`, `cargo clippy --all-targets` and `cargo test`; fix every warning until all pass with 0 warnings. No `#[allow]` without a written reason
- [X] T041 [US7] Check every GDScript file (`godot/world/hit_flash.gd`, `silhouette.gd`, `hero_body.gd`, `enemy_body.gd`, `enemy_health_bar.gd`, `potion_body.gd`, `screen_shake.gd`, `ground.gd`, `torch.gd`, `look_applier.gd`, `godot/ui/fps_label.gd`, `health_bar.gd`, `kills_label.gd`, `score_label.gd`, `wave_banner.gd`, `game_over.gd`, `magic_meter.gd`, `spell_flash.gd`, `godot/debug/debug_overlay.gd`, `debug_markers.gd`, `debug_hitboxes.gd`) through the editor's language server (a headless editor with `--lsp-port`, with a negative control as in M4b's T038): 0 errors or warnings, `untyped_declaration` still Error; and confirm no `.gd` file on disk is missing from this list
- [X] T042 [US7] (owner) Confirm `docs/assets-log.md` (quickstart 15) and take three mid-fight screenshots, one of a crowded wave saved as `specs/008-m5a-the-mood/acceptance.png`; judge SC-001: does each read as a dark fantasy battle at dusk? If not, retune the `look` values with F5 and repeat (quickstart 16) (depends on T039)

**Checkpoint**: The Quality Gate is green and the owner says the mood reads.

---

## Phase 10: Polish & Cross-Cutting Concerns

**Purpose**: Constitution review, docs and the milestone commit.

- [X] T043 [P] Record the final `look` values: confirm `godot/data/tuning.json` holds them and passes the rules; update the JSON and the starting-values note in `specs/008-m5a-the-mood/contracts/tuning-data.md` if the owner retuned them (depends on T042)
- [X] T044 [P] Check the split (FR-014): no look script decides a rule or holds game state beyond presentation timers (blink, flicker clock, fade, flash tween); `git diff main --stat -- rust/src` lists only `tuning.rs`, `tuning_store.rs`, `hero.rs`, `enemy.rs` and `training_dummy.rs`, the last three adding only `body_size()` and its test; no hitbox, hurtbox, pickup box, position or speed is written by any `.gd` file
- [X] T045 [P] Review docs: `///` on every new `Rgb`, `LookTuning` and `TuningStore` item and on each `body_size()`; `//!` in `tuning.rs` points at both tuning contracts; `##` docs on every new or changed script, exported property and public method; comments in each shader
- [X] T046 [P] Check for magic numbers (Principle IV): no `look` value from `godot/data/tuning.json` appears as a literal in a script or shader (tests' values differ); every other number in the look scripts is a named constant
- [X] T047 Run the Constitution compliance review required by Governance: check the finished work against Principles I–VIII (v1.3.3) and the Code Style section, using the table in `specs/008-m5a-the-mood/plan.md` as the checklist; record any departure (for example scenes built by the agent) in that file's Complexity Tracking
- [X] T048 After a build, a Play and the export, run `git status`: `rust/target/`, `godot/.godot/` and `godot/export/` absent; `godot/world/lane_band.gd` and its `.uid` deleted; the new scripts with their `.uid` files, `torch.tscn`, `palette.tres`, the shaders, `docs/assets-log.md` and `specs/008-m5a-the-mood/acceptance.png` present to be committed
- [X] T049 (owner) Run the full quickstart.md, scenarios 1–18, in one sitting on the target machine
- [X] T050 Commit the M5a implementation on branch `feat/m5a-the-mood` in small logical commits that each pass the gate on their own staged tree (for example: the `look` tuning; the scene; the silhouettes and potions; torches and palette; docs and the acceptance image), staging by explicit path and reviewing `git diff --staged` before each, as the owner's git rules require. Ask the owner before committing; then `git status` must be clean (quickstart 19) (depends on T043–T049)
- [ ] T051 After the merge, update the status line in `docs/project-brief.md` and the live brief (M5a done, M5b next) on the next branch, as was done after M4b

### Notes from implementation

- **T003**: a missing `look` section is rejected by the file reader, which needs the engine, so
  that case is checked in game by T007 (`look: missing`), not by a unit test.
- **T005a**: `body_size()` reads the same private box helper as `hurtbox()`, which never looks at
  the mode; its unit test covers the new pure `rect_size()`; entering and dying are checked in game
  by T022.
- **T009**: the vignette is measured in screen UV, not aspect-corrected, so it reaches the long
  edges too ([research R3](research.md)).
- **T017–T020**: every `Body` stays a `Polygon2D` holding the M4b box, drawn invisible: the hero's
  Rust `ready` reads that polygon's width for its screen limit and swing start, a rule M5a must not
  change. Outlines are near-symmetric because facing is not exposed ([research R7](research.md)).
- **T021**: potion colours were brightened to outshine the torch-lit ground (FR-008).
- **T022**: the hit-flash threshold is 0.6, not 0.85: the first drawn hit frame is already about
  80% into the flash (luminance about 0.72); pinned at full strength it reads 0.90
  ([research R8](research.md)).
- **T046**: the sky and vignette shaders' uniform defaults were made neutral, so the tuning file is
  the only source of their values.
- **T039 (pre-measured by the agent on the UHD 630, not a substitute for the owner's check)**:
  58–62 fps every second; pairs of 26–39 ms frames every few seconds and one of about 48 ms at a
  cast's first frame occur with the look switched off too, so they predate M5a.
- **T048**: `acceptance.png` arrives with the owner's T042 screenshot.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies. T002 must run before any look change.
- **Foundational (Phase 2)**: Blocks every story. Ends playing as M4b. T005a only needs T004 and
  can run beside T005 and T006.
- **US1 (Phase 3)**: Needs Phase 2. The MVP: the scene.
- **US2 (Phase 4)**: Needs US1 (the ambient and layers the silhouettes are lit by).
- **US5 (Phase 5)**: Needs US2 (the rebuilt bodies and potions to compare) and T002's baseline.
- **US3 (Phase 6)**: Needs US2 (the shaded rims the torches warm).
- **US4 (Phase 7)**: Needs US1 (the layer numbers); independent of US3.
- **US6 (Phase 8)**: Needs US3 and US4 (every `look` value has a reader).
- **US7 (Phase 9)**: T039 needs US3 and US4; T040–T041 need all code; T042 last.
- **Polish (Phase 10)**: Needs all stories.

### Within Each Phase

- Tests before the code they test (T003 → T004).
- Shaders and scripts before the scenes that use them (T008–T011 → T012; T015–T019 → T020;
  T027 → T028; T031–T033 → T034).
- Windowed checks, then the owner's play checks, last in each story.

### Parallel Opportunities

- **Setup**: T001 and T002 together.
- **US1**: T008, T009, T010 and T011 together.
- **US2**: T015 and T021 together; T018 and T019 together once T017 exists.
- **US4**: T032 and T033 together.
- **US3 and US4** can proceed in parallel after US2.
- **Polish**: T043–T046 in parallel.

---

## Parallel Example: User Story 1

```bash
# All four pieces of the scene, together (different files):
Task: "Create godot/world/sky.gdshader"
Task: "Create godot/ui/vignette.gdshader"
Task: "Create godot/world/ground.gd"
Task: "Create godot/world/look_applier.gd"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Phase 1: the assets log and the box baseline.
2. Phase 2: the `look` tuning (the game still plays as M4b).
3. Phase 3: US1. The fight happens at dusk.
4. **STOP and VALIDATE**: quickstart 1–2. A screenshot already reads as dusk, with placeholder
   fighters.

### Incremental Delivery

1. Setup + Foundational → tests pass, M4b unchanged
2. US1 → the scene → MVP (session 1)
3. US2 → silhouettes, flash, potions
4. US5 → play proven unchanged (session 2)
5. US3 → torches; US4 → palette
6. US6 → live tuning proven
7. US7 → 60 fps, gate green, the owner's screenshot judgement
8. Polish → committed (session 3) → M5a done

### If a Session Stalls

Shrink the next step (constitution, Development Workflow): for example, one silhouette (the
hero's) before all four, or one torch before two.
