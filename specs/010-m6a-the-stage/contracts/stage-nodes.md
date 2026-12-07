# Contract: stage nodes, getters, signals and scenes

All `#[func]` and `#[signal]` items carry `///` doc comments. Enums cross to GDScript as `i64`
(`GodotConvert`, `via = i64`) and are mirrored by GDScript enums with the same values.

## `Stage` (new, Rust, `stage.rs`, `extends Node`)

Exports, set in the editor: `camera: StageCamera`, `director: WaveDirector`, `world: Node2D`.

```rust
#[signal] fn encounter_locked(index: i64);
#[signal] fn encounter_cleared(index: i64);
#[signal] fn stage_finished();

#[func] fn state() -> StageStatus;          // Travelling = 0, Locked = 1, Finished = 2
#[func] fn current_encounter() -> i64;      // the locked one, else the next one; -1 when none is left
#[func] fn encounter_count() -> i64;
#[func] fn encounters_reached() -> i64;     // for "Encounter N of M" (N = max(reached, 1))
#[func] fn camera_x() -> f32;
#[func] fn is_go_shown() -> bool;
#[func] fn skip_to_next_encounter();        // F10; debug builds call it, nothing while locked or finished
```

Each physics tick, in this order: merge newer tuning; pick the camera target from `team_players`;
`camera.follow(...)`; lock if the camera reached the next encounter (lock position
`max(encounter x, camera x)`). (Each `Potion` and `TrainingDummy` removes itself once left behind,
from the view span; the `Stage` does not.)
The node sits before `World` in the tree, so fighters clamp against this tick's view.

Handlers of its signals must not call back into the `Stage`.

## `StageCamera` (new, Rust, `stage_camera.rs`, `extends Camera2D`)

No virtual methods. `anchor_mode` top-left; position smoothing and limits off.

```rust
pub fn follow(&mut self, target_x: f32, ceiling_x: f32, max_x: f32, rate: f32, delta: f32);
pub fn place(&mut self, x: f32);            // F10 and the start of the run
#[func] fn view_left() -> f32;
```

The stage's `StageCamera` carries `world/screen_shake.gd`, which writes only `offset`
(research R4).

## `WaveDirector` (changed)

```rust
#[export] mode: WaveMode;                   // Endless = 0 (default), Finite = 1
#[signal] fn waves_finished();              // Finite only, after the last wave is cleared
pub fn run_waves(&mut self, waves: Vec<WaveSpec>);  // Finite only; emits nothing itself
#[func] fn is_running() -> bool;            // Finite: an encounter's waves are in progress
```

Spawn edges come from the view span. `spawn_grunt`, `spawn_brute` and `skip_wave` keep their
meaning (research R7).

## `RunTracker` / `Run` autoload (changed)

```rust
#[signal] fn game_over(kills: i64, score: i64, wave: i64, best: i64, time: f64);  // + time
#[signal] fn stage_cleared(kills: i64, score: i64, time: f64, best: i64);         // new
#[func] fn elapsed_time() -> f64;                                                  // new
#[func] fn is_stage_clear() -> bool;                                               // new
pub fn clear_stage(&mut self);              // the Stage calls it once
```

`is_playing()` is false at Game Over and at Stage Clear. Handlers use the arguments and call
nothing on `Run` during the emit.

## `TuningStore` / `Tuning` autoload (changed)

`stage_length()`, `revision()` (see [tuning-data.md](tuning-data.md)); `values().stage()` for Rust.

## Changed rules-side callers of the view

`hero.rs` (walk limits, slide, spell on-screen test, dummy spawn point), `enemy.rs` (entering,
drift, clamp), `training_dummy.rs` (slide; removed once left behind), `wave_director.rs` (spawn edges, crowd clamp),
`potion.rs` (left-behind removal), `combat.rs` (`clamp_to_area` and `spawn_point` take a
`ViewSpan`). In Ashen Stand the span is `[0, 1280]`, so nothing there changes.

## Scenes

```text
stage.tscn (main scene)
├── Stage                 Stage (Rust): camera, director, world
├── StageCamera           StageCamera (Rust) + world/screen_shake.gd
├── Sky                   CanvasLayer -2 (unchanged)
├── Landforms             CanvasLayer -1, follow_viewport_enabled
│   ├── FarBand           Parallax2D, scroll 0.25, repeating
│   ├── FarLandmarks      Parallax2D, scroll 0.25
│   ├── MiddleBand        Parallax2D, scroll 0.5, repeating
│   ├── MiddleLandmarks   Parallax2D, scroll 0.5
│   ├── NearBand          Parallax2D, scroll 0.75, repeating
│   └── NearLandmarks     Parallax2D, scroll 0.75
├── Ground                Node2D, ground.gd: one Polygon2D per screen width
├── GroundLandmarks       Node2D: landmarks at the lane's back edge
├── World                 Node2D, Y-sorted: torches along the stage, Hero (world/hero.tscn)
├── Ambient               CanvasModulate (unchanged)
├── LookApplier, WaveDirector (mode Finite), DebugMarkers, DebugHitboxes
├── Vignette, SpellFlash  (unchanged)
├── Hud                   + GoSign (Label, go_sign.gd)
├── EndScreen             CanvasLayer, end_screen.gd: Stage Clear and Game Over
└── DebugOverlay          + StageLine, EncounterLine; F10
```

`arena.tscn` (Ashen Stand, renamed from `main.tscn`): unchanged except the hero is the
`world/hero.tscn` instance; its director stays `Endless`; it keeps `ui/game_over.gd`.

`LookApplier` gets the three band nodes' polygons through the same exports it uses today.

## Presentation scripts (GDScript, no game state)

| Script | Role |
| --- | --- |
| `ui/go_sign.gd` (new) | Shows "GO →" while `Stage.is_go_shown()`, blinking at a constant rate |
| `ui/end_screen.gd` (new) | On `Run.stage_cleared`: "Stage Clear", score, kills, time (m:ss), best, "Press R to play again". On `Run.game_over`: "Game Over", the same values plus "Encounter N of M" from the `Stage`, and the restart hint |
| `ui/game_over.gd` | Accepts the new `time` argument; Ashen Stand only |
| `world/ground.gd` | `@export var spans_stage: bool`; builds one piece per screen width over `Tuning.stage_length()` when set, one screen otherwise; rebuilt on F5 |
| `debug/debug_overlay.gd` | `@export var stage: Stage` (optional, empty in Ashen Stand); lines for camera x, stage state and current encounter; F10 (`debug_next_encounter`) calls `skip_to_next_encounter()` |
