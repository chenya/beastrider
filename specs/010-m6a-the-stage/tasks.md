---

description: "Task list for M6a The Stage"
---

# Tasks: M6a The Stage

**Input**: Design documents from `specs/010-m6a-the-stage/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: Rust unit tests are included, as the planning notes asked ([research.md R12](research.md)):
the view clamp, the `stage` section's checks, the run's time and states, the director's finite
mode, the camera step, the stage's transitions, the F5 merge and F10. Each is written before the
code it tests and must fail first. Scrolling, locks and screens are verified by windowed check
scripts that read node state and pixels, by rerunning the M4a–M5b check scripts against
`arena.tscn`, and by playing ([quickstart.md](quickstart.md)).

**Organization**: Tasks are grouped by user story: US1 the march, US2 locked encounters, US3 Stage
Clear, Game Over and the restart (all P1), then US4 tuning and F10, and US5 the same fight, 60 fps
and the gate (P2). The view span, the `stage` section, the run's new state, the director's finite
mode and the hero's own scene are shared by every story, so they are foundational.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on unfinished tasks)
- **[Story]**: Which user story the task belongs to (US1–US5 from spec.md)
- **(owner)**: Needs the owner: the Godot editor GUI, or a judgement made by playing. The owner may
  hand an editor task to the agent, which then builds it with a rerunnable headless Godot builder
  script (`PackedScene.pack`, `ResourceSaver.save`) or small text edits, as the plan's Complexity
  Tracking records. The owner can then move any landmark or torch in the editor.

## Path Conventions

`rust/` (the crate) and `godot/` (the project), as before. Run Rust commands from `rust/`. Values
in tests must differ from those in `godot/data/tuning.json`. Pixel, scroll and size checks need a
windowed 1280×720 run on the UHD 630, not `--headless` (a headless run reports a 64 px screen and
rejects `lane.bottom`). Never put a script with `_ready` on a Rust-class node: a GDScript virtual
replaces the Rust one of the same name; `StageCamera` therefore has no virtual methods, so
`screen_shake.gd` can sit on it (research R4). Check scripts back up `godot/data/tuning.json`
before they run and restore it after, reload values with `Tuning.reload()`, hold simulated keys for
2–3 physics frames, and disable the `WaveDirector` when a check must not be disturbed by enemies.
After adding a `class_name` or a Rust class, run `godot --headless --path godot --import` once.

## Session plan (about 15 h/week, Principle II)

- **Session 1**: Phases 1–2 (baselines, the arena rename and hero extraction, then the rules side:
  view span, `stage` tuning, run, finite director). Ends playable: Ashen Stand exactly as in M5b.
- **Session 2**: Phases 3–4 (US1 the march: camera, stage scene, parallax, landmarks, ground,
  torches; US2 the locks and the GO sign). Ends playable: a stage with encounters.
- **Session 3**: Phases 5–8 (US3 end screens, US4 F5 merge and F10, US5 checks and frame rate,
  polish and the owner's playtest).

If a session stalls, shrink the next step: fewer landmark kinds first (research R13), never the
march, the locks or Stage Clear.

---

## Phase 1: Setup

**Purpose**: Record what must not change, then give Ashen Stand its own name and the hero its own
scene, with play unchanged.

- [X] T001 Record M5b baselines before any change, in the session scratchpad (not committed): with
  the current `godot/main.tscn`, capture the hero's, a grunt's, a brute's and the dummy's hurtbox
  and attack box over 90 frames of scripted play (as M5b's `hero_boxes_m5b.gd` did), a mid-fight
  screenshot including the three landform bands, and confirm the M4a, M4b, M5a and M5b check
  scripts pass. Copy `godot/data/tuning.json` aside.
- [X] T002 Rename `godot/main.tscn` to `godot/arena.tscn` with `git mv` (keep its `.uid` sidecar if
  any), set `run/main_scene="res://arena.tscn"` in `godot/project.godot` for now, and fix every
  reference to `res://main.tscn` (`grep -rn "main.tscn" godot specs/010-m6a-the-stage` and the
  scratchpad check scripts). Run the game: Ashen Stand plays as before.
- [X] T003 (owner) Extract the hero into `godot/world/hero.tscn`: the `Hero` node with `Body`, its
  `Rim`, `Shape` rig, flash material and `HeroAnimator` with all nine clips, as the editor's "Save
  Branch as Scene" does; instance it in `godot/arena.tscn` as `World/Hero` at the same position, so
  every `NodePath` to the hero (HealthBar, MagicMeter, SpellFlash, DebugMarkers, DebugHitboxes,
  DebugOverlay) still resolves. After saving, strip any `shader_parameter/... = null` lines.
  Verify: the T001 box capture is identical and the hero animates in every move (research R10).
- [X] T004 [P] Add the input action `debug_next_encounter` on F10 in `godot/project.godot`, beside
  the other `debug_*` actions.

**Checkpoint**: Ashen Stand runs from `arena.tscn`, unchanged; the hero is one shared scene.

---

## Phase 2: Foundational (blocking prerequisites)

**Purpose**: The rules every story needs: a moving view, the `stage` data, the run's new end and
time, and a director that can run a finite list. Ashen Stand must still play exactly as in M5b at
the end of this phase.

### Tests first (foundation)

- [X] T005 [P] Write failing tests in `rust/src/view.rs` for `ViewSpan { left, right }`: a feet
  position is clamped with its half width inside `[left, right]` and inside the lane; a span of
  `[0, 1280]` gives the same results as today's `combat::clamp_to_area` with `screen_width` 1280; a
  span of `[2000, 3280]` keeps a fighter at x 1990 at `2000 + half width`; `fully_inside` is false
  for an entering enemy at `left − half width` and true once it is inside (research R1, R2).
- [X] T006 [P] Write failing tests in `rust/src/tuning.rs` for the `stage` section, quoting
  [contracts/tuning-data.md](contracts/tuning-data.md): `stage_length` "≥ screen width (1280)";
  `camera_lead` "0 to screen width"; `camera_smoothing` "> 0"; `potion_despawn_margin` "≥ 0";
  `go_sign_distance` "> 0"; `encounters` "not empty"; `encounters[i].x` "0 to `stage_length −
  1280`, strictly increasing"; `encounters[i].waves` "not empty"; each wave's `grunts`/`brutes`
  "whole numbers ≥ 0, not both 0"; a missing `stage` section is rejected; every message names the
  field by its path (for example `stage.encounters[2].x`), and a valid file round-trips into
  `TuningValues::stage()`. Use values that differ from `tuning.json`.
- [X] T007 [P] Write failing tests in `rust/src/run.rs` for `RunRecord`: `elapsed` advances only
  while `Playing` (not at `GameOver`, not at `StageClear`); `clear_stage` ends the run once, sets
  `StageClear`, and folds the score into `best`; `end_run` then `clear_stage` in the same tick
  leaves `GameOver` with the best set once; `clear_stage` then `end_run` leaves `StageClear`; `reset` sets `elapsed` to 0, state to `Playing`, keeps `best`.
- [X] T008 [P] Write failing tests in `rust/src/wave_director.rs` for the finite progress: from a
  list of three waves it runs exactly those compositions in order (no extra grunts, no extra
  brutes), with banner, spawn interval, on-screen limit and the breather between waves; after the
  last wave is cleared it reports `Finished` once (no breather after it) and then nothing; `skip`
  moves to the next wave, and on the last wave finishes; `push_front` with no list running is a
  one-off spawn and never finishes anything (research R7).

### Implementation (foundation)

- [X] T009 Create `rust/src/view.rs` with `ViewSpan`, its clamp and `fully_inside` helpers, and
  `current_span(node: &Gd<Node>) -> ViewSpan` reading the viewport's current `Camera2D`
  (`global_position.x` as `left`, `left +` viewport width as `right`; `[0, width]` with no camera);
  register it in `rust/src/lib.rs`. `///` docs on every public item. T005 passes.
- [X] T010 Replace every fixed `screen_width` with a `ViewSpan` (research R1): `combat::clamp_to_area`
  and `combat::spawn_point` in `rust/src/combat.rs` (update their tests); the walk limits, the
  knockback slide, the spell's on-screen test and the dummy spawn point in `rust/src/hero.rs`; the
  entering test, drift and clamp in `rust/src/enemy.rs` (every mode but `Entering` is clamped);
  the slide in `rust/src/training_dummy.rs`; the spawn edges (`left − half width`, `right + half
  width`) and the crowd clamp in `rust/src/wave_director.rs`. `grep -n "get_viewport_rect" rust/src`
  then shows only `view.rs` and the tuning store. `cargo test` passes.
- [X] T011 Add the `stage` section to `rust/src/tuning.rs` (`RawStage`, `StageTuning`,
  `EncounterSpec`, reusing the wave entry check of `waves.list`); `validate` takes the screen size
  (width and height) instead of only its height; add `stage_length()` and `revision()` (raised on
  every successful load) to `rust/src/tuning_store.rs`, which passes the viewport's size. T006
  passes.
- [X] T012 Add the `stage` section with the starting values from
  [contracts/tuning-data.md](contracts/tuning-data.md) to `godot/data/tuning.json`. Run the game:
  it loads with no error.
- [X] T013 Implement `RunState::StageClear`, `elapsed` (advanced in `RunTracker::process` only while
  `Playing`), `clear_stage()`, `elapsed_time()`, `is_stage_clear()`, the new `stage_cleared(kills,
  score, time, best)` signal and the fifth `time` argument of `game_over` in `rust/src/run.rs`;
  `is_playing()` is false at `StageClear`; every match on `RunState` exhaustive. Update
  `godot/ui/game_over.gd` to accept the `time` argument (Ashen Stand ignores it). T007 passes.
- [X] T014 Implement `WaveMode { Endless, Finite }` (exported, default `Endless`), the finite
  `WaveProgress` from a list, `run_waves(list)` (emits nothing itself), `is_running()`, and the
  `waves_finished` signal in `rust/src/wave_director.rs`; in `Finite` the director is idle until
  `run_waves`; F3/F7 with no encounter running add one enemy and nothing else; F8 skips to the next
  wave or finishes. Endless behaviour is untouched. T008 passes.
- [X] T015 Foundational check: `cargo fmt --check`, `cargo clippy` with 0 warnings, `cargo test`;
  run `arena.tscn` windowed and compare the T001 box capture (identical), the landforms screenshot
  (identical) and rerun the M4a–M5b check scripts (all pass).

**Checkpoint**: Ashen Stand plays exactly as in M5b; every fighter now respects a view span.

---

## Phase 3: User Story 1 - The march (Priority: P1) 🎯 MVP

**Goal**: A stage four to five screens long that the hero walks through, with a camera that only
moves right, parallax depth, landmarks, ground and torches.

**Independent Test**: Quickstart 1–3 and 7: walk the stage start to end and back toward the left;
watch the layers; leave a potion behind. (With no encounters locking yet, the camera follows to the
stage's end.)

### Tests first (US1)

- [X] T016 [P] [US1] Write failing tests in `rust/src/stage_camera.rs` for `camera_step(x, target,
  ceiling, max_x, rate, delta)`: it never returns less than `x` (a target to the left holds);
  never more than `min(ceiling, max_x)` and never less than 0; it eases (one step moves part of the
  way, `1 − e^(−rate·delta)`); with the ceiling at an encounter's `x` it stops exactly there, never
  past; with no living player (target = `x`) it holds; with `max_x` or the ceiling below `x` (a
  shortened stage, an encounter moved behind), it returns `x` unchanged and does not panic
  (data-model "Camera").
- [X] T017 [P] [US1] Write failing tests in `rust/src/potion.rs` and `rust/src/training_dummy.rs`:
  a potion or a training dummy whose x is less than the span's `left − potion_despawn_margin` is
  due for removal; one at `left − margin + 1` is not; in Ashen Stand's `[0, 1280]` span neither is
  ever removed this way (spec edge case "F6's training dummy").

### Implementation (US1)

- [X] T018 [US1] Create `rust/src/stage_camera.rs`: `StageCamera` (`#[class(base = Camera2D)]`, no
  virtual methods), the pure `camera_step`, `follow(target_x, ceiling_x, max_x, rate, delta)`,
  `place(x)` and `#[func] view_left()`; it writes only `position.x`. Register in `rust/src/lib.rs`.
  T016 passes.
- [X] T019 [US1] Create `rust/src/stage.rs` with the `Stage` node (exports `camera`, `director`,
  `world`), copying the `stage` tuning into its `StagePlan` at the first tick with tuning, and, for
  now, only travelling: each physics tick pick the rightmost living member of `team_players`
  (`Hero::is_dead()` false) minus `camera_lead` as the target (the current `x` with none) and call
  `camera.follow` with the ceiling `stage_length − screen width`; `#[func] camera_x()` and
  `state()` (`StageStatus` exported as `i64`). Register in `rust/src/lib.rs`.
- [X] T020 [US1] Remove left-behind potions in `rust/src/potion.rs` and training dummies in
  `rust/src/training_dummy.rs`, from `view::current_span` and `stage.potion_despawn_margin` (one
  margin for both: both are things left behind); potion lifetime and blink unchanged. T017 passes.
- [X] T021 [US1] (owner) Build `godot/stage.tscn` (research R10, [contracts/stage-nodes.md](contracts/stage-nodes.md)
  "Scenes"): copy `arena.tscn`'s Sky, Landforms, Ambient, LookApplier, DebugMarkers,
  DebugHitboxes, Vignette, Hud, SpellFlash and DebugOverlay; add `Stage` before `World` with its
  exports set; replace `ShakeCamera` with a `StageCamera` (anchor top-left, smoothing and limits
  off) carrying `world/screen_shake.gd`; `World` (Y-sorted) holds the `world/hero.tscn` instance
  near the left edge; the `WaveDirector` has `mode = Finite`. Set
  `run/main_scene="res://stage.tscn"` in `godot/project.godot`. Verify: the game starts on the
  stage, the camera follows the hero, the shake still shakes (research R4 check; fallback: a child
  node writing the camera's `offset`).
- [X] T022 [P] [US1] Change `godot/world/ground.gd`: `@export var spans_stage: bool` (false in
  `arena.tscn`); when set, build one `Polygon2D` child per screen width over `Tuning.stage_length()`
  plus the edge margin, with M5a's colours, rebuilt after every reload; otherwise the one-screen
  ground as now (research R6).
- [X] T023 [US1] (owner) In `godot/stage.tscn`, put three `Parallax2D` nodes in the `Landforms`
  canvas layer, `FarBand` (scroll 0.25), `MiddleBand` (0.5), `NearBand` (0.75), each repeating
  (`repeat_size.x` 2560, enough `repeat_times` for the stage), holding a band redrawn from M5a's
  outline to tile every 2560 px with no landmark shapes in it; point `LookApplier`'s
  `landform_far/middle/near` exports at the new polygons, so their colours come from `look` as
  before (research R5).
- [X] T024 [US1] (owner) Add the landmarks (clarification; FR-005a): 4–6 kinds of original flat
  silhouettes (for example a dead tree, a broken wall, a standing stone, a ruined gate, a leaning
  pole of skulls, M5a's tower), reused, in non-repeating `FarLandmarks`, `MiddleLandmarks` and
  `NearLandmarks` `Parallax2D` nodes with the bands' scroll scales, placed at `screen_x ×
  scroll_scale`, and at ground depth in `GroundLandmarks` (a `Node2D` before `World`), so every
  screen of the stage looks different. Landmarks never block anyone. Colours follow the band they
  sit on (far, middle, near) or the ground.
- [X] T025 [US1] (owner) Place `world/torch.tscn` instances in `World` along the lane's back edge,
  one every 600–800 px across the stage, as decoration (research R6).
- [X] T026 [US1] Check script (scratchpad): walk the hero right for the whole stage and back left;
  assert every physics frame that the camera's x never decreases, stays in `[0, stage_length −
  1280]`, the hero's x stays inside the view span by its half width and its y inside the lane;
  sample the on-screen offset of the sky (0 change), the three bands and the ground and assert far
  < middle < near < ground in distance moved; drop a potion, walk on, assert it is freed once past
  `left − margin`. Then quickstart 1–3 and 7 by eye (owner).

**Checkpoint**: US1 is playable: a stage to walk through, with depth and torchlight.

---

## Phase 4: User Story 2 - Locked encounters (Priority: P1)

**Goal**: The camera locks at each encounter, the director runs its waves inside walls, and the GO
sign sends the hero on.

**Independent Test**: Quickstart 4–6: fight each encounter, push against both edges, knock enemies
into them, walk on after GO.

### Tests first (US2)

- [X] T027 [P] [US2] Write failing tests in `rust/src/stage.rs` for the pure stage rule (data-model
  "StageState"): travelling with the camera below the next encounter's `x` gives the ceiling
  `min(next x, stage_length − width)`; reaching it locks that encounter (`reached` + 1) and the
  ceiling holds at the current `x`; `waves_finished` on a non-last encounter returns to
  `Travelling { last_cleared }`, on the last goes to `Finished`; a cleared encounter never locks
  again; `is_go_shown` is true after a clear until the camera has moved `go_sign_distance` past
  that encounter's `x`, false while locked and before any clear. Every match is exhaustive.

### Implementation (US2)

- [X] T028 [US2] Implement the rule in `rust/src/stage.rs` (`StageState { Travelling { last_cleared:
  Option<usize> }, Locked { encounter: usize }, Finished }`): lock when the camera reaches the next
  `x`, call `director.run_waves(waves)` and emit `encounter_locked(index)`; connect the director's
  `waves_finished` in `ready` and, on it, emit `encounter_cleared(index)` and return to travelling
  or finish; `#[func] current_encounter()`, `encounter_count()`, `encounters_reached()`,
  `is_go_shown()`. Handlers never call back into the director. T027 passes.
- [X] T029 [P] [US2] Create `godot/ui/go_sign.gd` and a `GoSign` label ("GO →", palette theme,
  right side of the screen) in `godot/stage.tscn`'s `Hud`: visible while `Stage.is_go_shown()`,
  blinking at a constant rate (a named constant); no state of its own.
- [X] T030 [US2] Check script (scratchpad): with F10 not yet available, walk to each encounter;
  assert the camera stops exactly at its `x` and stays until the clear; across each fight assert
  no hero or non-entering enemy is ever outside the span (including after knockback and a cast
  near an edge); count spawns per edge (both used) and per wave (matching `stage.encounters`);
  assert the banner shows per wave and `GoSign` shows within one second of the last kill and hides
  after `go_sign_distance`. Then quickstart 4–6 by eye (owner).

**Checkpoint**: US1 + US2: a stage with locked fights and the GO sign.

---

## Phase 5: User Story 3 - Stage Clear, Game Over and the restart (Priority: P1)

**Goal**: The final encounter ends the run in Stage Clear; death anywhere ends it in Game Over;
both show the run's values; R restarts at the stage's start.

**Independent Test**: Quickstart 8–10.

- [X] T031 [US3] In `rust/src/stage.rs`, on entering `Finished` call `Run.clear_stage()` once, and
  only while `Run.is_playing()`: if the hero fell earlier in the same frame, Game Over stands and
  Stage Clear never shows (spec edge case "Death and the last kill on the same frame"). Emit
  `stage_finished()` either way; the camera holds; the hero can still walk inside the final screen but
  cannot attack or cast (`is_playing()` false).
- [X] T032 [US3] Create `godot/ui/end_screen.gd` and an `EndScreen` canvas layer in
  `godot/stage.tscn` (the Game Over layout and theme): on `Run.stage_cleared` show "Stage Clear",
  score, kills, time as m:ss, best and "Press R to play again"; on `Run.game_over` show "Game
  Over", the same values plus "Encounter N of M" (`Stage.encounters_reached()` at least 1, and
  `encounter_count()`), and the restart hint. Use the signals' arguments; call nothing on `Run`
  during the emit (research R9).
- [X] T033 [US3] Check script (scratchpad): clear the stage with the hero kept alive (F4) and
  compare the screen's values with `Run` and a wall clock (time within one second); die in the
  second encounter and check "Encounter 2 of 4"; press R from Stage Clear, Game Over and mid-run,
  10 times in all, asserting under 2 s to a fresh stage start (camera 0, hero at the left, every
  encounter ahead, score, kills, magic and time reset, best kept and raised by a better run of
  either ending); with the hero at 1 HP and the final encounter's last enemy at 1 HP, let both
  blows land on the same physics frame (place them and trigger both swings): Game Over shows, not
  Stage Clear. Then quickstart 8–10 by eye (owner).

**Checkpoint**: The stage is a complete run: start, march, fights, Stage Clear or Game Over,
restart.

---

## Phase 6: User Story 4 - A stage the owner can tune and test quickly (Priority: P2)

**Goal**: F5 merges new stage data into encounters ahead; F10 jumps to the next encounter; the
overlay shows where the camera and the stage are.

**Independent Test**: Quickstart 11–13 and 17.

### Tests first (US4)

- [X] T034 [P] [US4] Write failing tests in `rust/src/stage.rs` for the merge (research R8): with
  `reached = 2`, a new plan keeps encounters 0 and 1 unchanged and takes 2.. from the new list; the
  locked encounter's waves are never replaced; camera values take the new numbers at once; a new
  list shorter than `reached` leaves nothing ahead (finishing after the current clear, or at once
  while travelling); an unreached encounter moved behind the camera locks on the next tick at the
  current camera `x` (its lock position is `max(x, camera x)`), and the camera does not move.
- [X] T035 [P] [US4] Write failing tests in `rust/src/stage.rs` for F10 (research R11): while
  travelling it targets the next encounter's `x` for the camera and `x + camera_lead` (kept inside
  the lane and the span) for each living player, then locks on the next tick; while locked or
  finished it does nothing; the enemies it removes award no points or kills (`RunRecord` unchanged).

### Implementation (US4)

- [X] T036 [US4] Implement the merge in `rust/src/stage.rs`: each tick, if `Tuning.revision()` is
  newer than the plan's, merge as tested. T034 passes.
- [X] T037 [US4] Implement `#[func] skip_to_next_encounter()` in `rust/src/stage.rs`: free every
  enemy directly (never through a hit), `camera.place(next x)`, move every living member of
  `team_players` as tested. T035 passes.
- [X] T038 [US4] In `godot/debug/debug_overlay.gd`: `@export var stage: Stage` (left empty in
  `arena.tscn`); with a stage, add `StageLine` ("Camera x: …  Stage: travelling/locked/finished")
  and `EncounterLine` ("Encounter 2 of 4 locked/ahead/cleared") to the panel in `godot/stage.tscn`;
  `debug_next_encounter` calls `stage.skip_to_next_encounter()`. Both absent from release builds,
  as F1–F9 are.
- [X] T039 [US4] Check script (scratchpad), then quickstart 11–13 by eye: F10 from a fresh run
  reaches every encounter in turn, nothing while locked and after the last; change the third
  encounter's `x` and waves and F5 while at the first, then reach it; change a locked encounter's
  waves and F5 (not rebuilt); each bad value of quickstart 13 rejected with a message naming the
  field.

**Checkpoint**: The owner can tune and jump around the stage.

---

## Phase 7: User Story 5 - The same fight, still 60 fps, clean (Priority: P2)

**Goal**: Prove the fight is unchanged, the frame rate holds, and Ashen Stand still plays.

**Independent Test**: Quickstart 14–18.

- [X] T040 [US5] Box check: rerun the T001 capture in `stage.tscn` (at the first encounter) and in
  `arena.tscn`; the hero's, grunts', brutes' and the dummy's boxes match M5b to the pixel
  (SC-010).
- [X] T041 [US5] Rerun the M4a, M4b, M5a and M5b check scripts against `godot/arena.tscn`; all pass
  (quickstart 16).
- [ ] T042 [US5] (owner) Frame rate on the UHD 630, V-Sync on, F1 open: walk the whole stage, then
  in the final encounter bring ten enemies (F3/F7), cast (F9) and fight 60 s (F4): 60 fps apart
  from the first second and the intended freezes (quickstart 15, SC-011). If not, cut the torches'
  light reach or the landmark count first, and record the result in `research.md`.
- [ ] T043 [US5] Release export as in M2a and run it: F1–F10 do nothing, no overlay (quickstart 17).

---

## Phase 8: Polish & cross-cutting

- [X] T044 Quality Gate: `cargo fmt --check`, `cargo build` and `cargo clippy` with 0 warnings,
  `cargo test`; 0 GDScript errors or warnings in the editor; no magic numbers for tuning values in
  the new Rust or GDScript (`grep` the new files for the `tuning.json` numbers).
- [X] T045 [P] Update `docs/assets-log.md` (still no outside asset; the stage's shapes are made in
  the project) and add a "Found while implementing" section to `research.md`.
- [X] T046 (owner) Playtest: play the stage three times from the start without F10 (quickstart 19,
  SC-001); record the owner's verdict.
- [ ] T047 Update `docs/project-brief.md` and the live brief: M6 split into M6a (done) and M6b (the
  boss), the status line, and the owner's verdict; then commit by logical change and show
  `git log --oneline -n 5`.

---

## Dependencies & execution order

- **Phase 1** → **Phase 2** → **US1 (Phase 3)** → **US2 (Phase 4)** → **US3 (Phase 5)** →
  **US4 (Phase 6)** → **US5 (Phase 7)** → **Polish (Phase 8)**.
- US1 needs the whole foundation (the view span above all). US2 needs US1's `Stage`, camera and
  scene. US3 needs US2's `Finished` state. US4's merge and F10 need US2's rule; its overlay needs
  US1's scene. US5 checks everything.
- Within a story: tests (failing) → Rust → scene → GDScript → check script → by eye.

## Parallel opportunities

- T004 beside T002–T003.
- T005, T006, T007, T008: four test files, all independent.
- T016 and T017; T022 beside T021 once `stage.tscn` exists for the export flag only.
- T029 (GO sign) beside T028 (stage rule).
- T034 and T035 (both in `stage.rs` tests, written together but independent of each other's code).
- T045 beside T044.

### Example: Phase 2 tests

```text
T005 view.rs tests      T006 tuning.rs stage tests
T007 run.rs tests       T008 wave_director.rs finite tests
```

## Implementation strategy

- **MVP = US1** after the foundation: a stage the hero can walk through with depth, already more
  than Ashen Stand's one screen. Stop and play it before the locks.
- Then US2 makes it a brawler stage, US3 makes it a run, US4 makes it tunable, US5 proves it.
- Commit at each checkpoint, one logical change per commit; push only when the owner asks.

## Notes

- Ashen Stand (`arena.tscn`) must play as in M5b after every phase; it is the regression baseline.
- Every new `#[func]`, signal and public item gets a `///` doc; every new GDScript a `##` doc.
- Never call back into the `Stage` from its signals' handlers, nor into the director from
  `waves_finished`'s.

## Implementation notes

- T003, T021, T023–T025 were handed to the agent (owner's choice at `/speckit-implement`): the
  hero's extraction and the whole stage scene are built by rerunnable headless builder scripts,
  as the plan's Complexity Tracking allows.
- T017: the left-behind rule is one `ViewSpan::left_behind` shared by potions and the training
  dummy, so its tests live in `rust/src/view.rs` rather than twice in `potion.rs` and
  `training_dummy.rs`.
- T020: the dummy now clamps to the screen only while a blow slides it; clamping every tick would
  have let the camera drag it along (research, "Found while implementing").
- T033: the scripted same-frame death was not built (nothing exposes a way to set health to 1);
  the rule is covered by `RunRecord`'s tests of both orders and the `Stage`'s `is_playing()` guard.
- T043: the release export runs cleanly; pressing F1 and F10 in it is left to the owner's sitting
  (no key-sending tool on this machine).
- Not in the task list, found and fixed: rims and the debug lane bars assumed a screen at x 0
  (`silhouette.gd`, `debug_markers.gd`).
