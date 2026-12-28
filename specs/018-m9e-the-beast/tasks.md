---

description: "Task list for M9e The Beast"
---

# Tasks: M9e The Beast

**Input**: Design documents from `specs/018-m9e-the-beast/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: The spec asks for the existing in-game checks to pass unedited and allows new beast checks beside
them (FR-025); the plan names eight (R13). They need the finished rig, so they follow the clips. The one Rust
getter is checked by the build and by the seat check, as `Enemy.ridden_beast()` is.

**Organization**: By user story, after the rider seating is in place and proven. US4, the painting, comes
first because every other story needs its pieces. Then US1 (a grunt rides the painted beast), US2 (riders sit
on the saddle), US3 (stealing still feels like a reward) and US5 (nothing else changed, still fast).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on unfinished tasks)
- **[Story]**: The user story it belongs to (US1–US5 from spec.md)
- **(owner)**: Needs the owner: an approval, a judgement by eye or play, or the UHD 630
- **(gate)**: No later task starts until the owner's answer is recorded

## Path Conventions

Paths are from the repository root. Checks run in a visible 1280×720 window, never `--headless`, one at a time,
with `--fixed-fps 60 --disable-vsync` (the frame-rate check without them). The placing tool and the clip builders
run headless. Images, previews, screenshots, recordings and anything named `*_wip*` are never committed. A `-s`
script must not name a class that uses an autoload; call its methods by name. Before a check calls
`skip_to_next_encounter()` or `skip_to_boss()` after a scene change, wait until `HitStop.is_frozen()` and
`Run.is_cast_frozen()` are false, then two steps.

**Not edited in any task**: the files under "Not edited" in [plan.md](plan.md). If one must change, stop and
record it first in Complexity Tracking there, then run every earlier character's checks again.

---

## Phase 1: Setup

**Purpose**: M9d's behaviour on record before anything changes.

- [X] T001 Run `git fetch` and confirm that `git diff --stat origin/main -- rust godot` is empty. Run
  `fight_trace.gd`, `hero_trace.gd`, `arena_boxes.gd`, `beast_boxes.gd`, `grunt_clips.gd`, `hero_clips.gd`,
  `grunt_rider.gd -- out=<folder>` and `other_looks.gd -- out=<folder>` from `godot/tools/checks/`. Save their
  output and pictures as the M9d baseline in `specs/018-m9e-the-beast/screenshots/baseline/`, which git ignores.
  Run `fight_trace.gd` twice and note in `specs/018-m9e-the-beast/research.md` which beast and rider lines repeat
  exactly, so only those are compared later.
- [X] T002 Write a small script in `specs/018-m9e-the-beast/screenshots/baseline/`, never committed, that prints a
  riding hero's and a riding grunt's `hurtbox()` relative to the beast's position, and the tail sweep's attack box
  during the active part, under each rider and facing each way. It also saves a picture of each with the F2 boxes
  on. Save its output with the baseline (FR-016, SC-008).
- [X] T003 Copy `godot/world/grunt_clips.tres` and `godot/world/hero.tscn` into the baseline folder, for the clip
  comparisons in T009, T010 and T027.
- [X] T004 Run every other check in `godot/tools/checks/` unedited, except those that only save pictures,
  recordings or the frame rate. Note each result in `specs/018-m9e-the-beast/research.md`, so a later failure is
  known to be new.

**Checkpoint**: There is a baseline to compare with.

---

## Phase 2: Foundational

**Purpose**: A way for both kinds of rider to sit on a seat, and a rider's far leg that can be hidden. The game
looks the same after this phase, apart from a rider's far leg on the silhouette beast.

**⚠️ CRITICAL**: T011 must pass before anything else is built on the seating.

- [X] T005 In `rust/src/hero.rs`, add the documented `#[func] ridden_beast() -> Option<Gd<Beast>>` from
  [rider-seat.md](contracts/rider-seat.md): "the beast it rides, so its drawing can sit on the saddle (M9e); null on
  foot", through the existing `mount` field and `beast_by_id`, with no other effect. Run `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings` and `cargo test`.
- [X] T006 [P] Create `godot/world/rider_seat.gd` (`class_name RiderSeat`, static, presentation only) with
  `place(body, shape, hips, beast)` as in [rider-seat.md](contracts/rider-seat.md). When ridden, set
  `shape.position = body.global_transform.affine_inverse() * seat.global_position − hips.position`, with `seat`
  from `beast.get_node_or_null(^"%Seat")`. With no seat, or on foot, set `shape.position = Vector2.ZERO`.
- [X] T007 In `godot/world/hero_body.gd`, call `RiderSeat.place(self, $Shape, $Shape/Hips, _hero.ridden_beast())`
  in `_process` after the lift. Give the body a `process_priority` above the beast body's. Change nothing else.
- [X] T008 In `godot/world/painted_enemy_body.gd`, call `RiderSeat.place(self, $Shape, $Shape/Hips,
  _enemy.ridden_beast())` in `_process` after the lift and bob. Give the body a `process_priority` above the beast
  body's. Change nothing else; the brute and the Warlord never ride, so for them `Shape` stays at zero.
- [X] T009 [P] In `godot/tools/build_grunt_clips.gd`, add a `Shape/Hips/LegFar:visible` track to every clip: false
  in `ride` and `ride_sweep`, true everywhere else. Run the builder. Compare `godot/world/grunt_clips.tres` with
  T003's copy: only the new track differs.
- [X] T010 [P] Write `godot/tools/hero_ride_legs.gd`, a headless tool that is safe to run again, which adds a
  `Shape/Hips/LegBack:visible` track to every clip in `godot/world/hero.tscn`: false in `ride` and `ride_sweep`,
  true everywhere else. It replaces that track if it is already there, so it can be run again, and saves nothing
  if a clip is missing. Run it. Compare `hero.tscn` with T003's copy: only
  the new track differs.
- [X] T011 Prove the seating does no harm.
  - Every check from T004 passes unedited, `grunt_rider.gd` included.
  - `fight_trace.gd`, `hero_trace.gd`, `arena_boxes.gd` and `beast_boxes.gd` equal the baseline.
  - The language server reports no GDScript warnings.
  - A mounted hero and grunt have `Shape.position` at zero (the silhouette has no seat), and the far leg is hidden
    only while riding.
  - Record the results in `specs/018-m9e-the-beast/research.md`.

**Checkpoint**: Riders can be seated as soon as a beast has a seat; every earlier check still passes.

---

## Phase 3: User Story 4 - The beast is painted to the owner's approval (Priority: P1)

**Goal**: Sixteen approved pieces in `godot/art/beast/`, stored and logged.

**Independent Test**: The approval is dated before the first export; the reassembled preview has no gaps;
`git ls-files '*.png' '*.xcf'` lists nothing new (quickstart 5.1). The story's second approval is T028, because
it needs the rig.

- [X] T012 [US4] Do pass 1 in GIMP over MCP, following "The beast (M9e)" in `docs/art-bible.md`.
  - Open the pieces in `godot/art/hero/`, `grunt/`, `brute/` and `warlord/` as style references.
  - Paint a strict side view facing right, unridden and standing, at twice in-game size: 260 to 290 px to the
    top of the back or head.
  - Paint one layer per piece, each past its joints: `head` (jaw and rein), `neck`, `torso` (saddle and girth),
    `forelimb_near`, `forelimb_far`, `thigh_near`, `shin_near`, `foot_near`, `thigh_far`, `shin_far`,
    `foot_far`, `tail_base`, `tail_upper`, `tail_mid`, `tail_lower`, `tail_tip`.
  - "No ember orange or red on the tail; no blue; no yellow eye glints; no crimson."
  - Save as `art/source/beast_layers.xcf`. Export no piece.
- [X] T013 [US4] From `art/source/beast_layers.xcf`, show the owner, with previews kept in the scratchpad:
  - the beast beside the hero, a grunt, a brute and the Warlord at one scale;
  - all five filled solid black.

  Report, in game pixels measured on painted pixels:
  - the height ("100 to 115 px");
  - the body without the tail ("at least 133 px wide, inside x −100..100");
  - the seat's height above the feet ("66 to 74 px");
  - the tail's length from the body's centre at full stretch ("135 to 160 px").
- [X] T014 [US4] Show the painted hero and, separately, the painted grunt in their `ride` pose, with their hips on
  the seat point, the far leg hidden and the near leg over the flank.
- [X] T015 [US4] Put the assembled painting, unrigged, into a temporary scene `godot/world/beast_preview_wip.tscn`
  at its in-game size on the stage, with a hero and a grunt seated on it, and show the owner a screenshot. Delete the
  scene, its images and their `.import` files afterwards; never commit them.
- [X] T016 [US4] (owner) (gate) Approve the painting or ask for changes; repeat T012 to T015 until approved. Write
  the date, the measurements and any corrections into `specs/018-m9e-the-beast/research.md`. **No later task
  starts before this.**
- [X] T017 [US4] Do pass 2 in GIMP. Make sure every piece continues past its joint. Export the sixteen
  `beast_<piece>.png` files to `godot/art/beast/` as transparent sRGB, with no colour profile, at one shared scale,
  with no masks.
- [X] T018 [US4] Write `godot/art/beast/pivots.txt` in the M9a format
  (`specs/014-m9a-the-painted-hero/contracts/art-files.md`). Write `godot/tools/rigs/beast.json` as in
  [beast-rig.md](contracts/beast-rig.md):
  - the approved `authored_height`;
  - `stand_on` set to `["thigh_near", "shin_near"]`: the placing tool treats the last piece as pointing down, so a
    flat foot must not be in the chain;
  - under `remove`: `Shape/LegBack`, `Shape/Torso`, `Shape/Head`, `Shape/Arm`, `Shape/LegFront` and
    `Shape/TailPivot` (its `Tail` goes with it);
  - the pivots and parents from [the data model](data-model.md), each `rest_direction` the painted bone's own;
  - the draw order: far leg and far forelimb behind the torso, the tail behind the torso, the near leg and near
    forelimb in front;
  - `"seat": [x, y]`, in the painting's pixels.
- [X] T019 [US4] (owner) Show the reassembled preview made from the files in `godot/art/beast/`, at rest and with
  every joint turned 40° both ways. Fix any gap before going on.
- [X] T020 [US4] Import the images (lossless, no mipmaps, as in `godot/art/warlord/*.import`). Confirm that
  `git status` shows only the `.import` files, `pivots.txt` and the rig map.
- [X] T021 [US4] Upload the pieces to a new `beast` folder in the owner's Google Drive art folder, and
  `beast_layers.xcf` to its `source` folder.
  - Add both to `docs/art-files.md` and name the beast in its "After a fresh clone" note.
  - Extend its checksum command to cover `godot/art/beast/` and refresh `docs/art-files.sha256`.
  - Add the entry to `docs/assets-log.md`.

**Checkpoint**: The art is approved, stored and ready to place.

---

## Phase 4: User Story 1 - A grunt rides in on the painted beast (Priority: P1) 🎯 MVP

**Goal**: The beast is painted and animated, ridden by a grunt, with play unchanged.

**Independent Test**: Play the third encounter from the beast's entry until the grunt is knocked off, letting it
sweep several times, and compare with M9d (quickstart 3 and 5.3).

### First moves, then the owner's second approval

- [X] T022 [US1] Run `godot/tools/apply_cutout_art.gd` with `res://tools/rigs/beast.json` on
  `godot/world/beast.tscn`. Then add to the scene:
  - `Shape/Bob` (`Marker2D`);
  - `%Seat` (`Marker2D`, unique name) under `Shape/Hips/Torso`, at `(seat − torso pivot) × authored_height ÷
    figure_height`;
  - `TailEnd` (`Marker2D`) under `TailTip`, at the end of its painting;
  - `Look` (`PaintedLook`), `Clips` (`AnimationPlayer`) and `EnemyAnimator` under `Body`.

  `Body` stays the 200 × 150 box. Check that no `Polygon2D` is left under `Shape`. Because `stand_on` stops at
  the shin, raise `Shape/Hips` by the near ankle's height above the sole, so the near foot's sole rests on the
  bottom of the box at rest, and print both heights.
- [X] T023 [P] [US1] Create `godot/world/beast_visual.tres` (an `EnemyVisualConfig`) as in the data model:
  - `player_path` `../Clips`;
  - the seven roles mapped to `beast_idle`, `beast_stand`, `beast_walk`, `beast_run`, `beast_tail_wind_up`,
    `beast_tail_sweep`, `beast_tail_recover` (and, since 2026-12-25, `march` to `beast_march`);
  - `walk_min_speed` 0 (20 since 2026-12-25);
  - `glow_pieces` the five tail pieces, `Shape/Hips/Torso/TailBase` to `.../TailTip`.
- [X] T024 [P] [US1] Create `godot/world/beast_anim_source.gd` (`class_name BeastAnimSource extends AnimSource`) as
  in [beast-rig.md](contracts/beast-rig.md).
  - The sweep phase wins over moving.
  - "Moving" means `velocity().length()` over 1 px/s.
  - A grunt's beast walks and a hero's beast runs.
  - `telegraph_progress()` is non-zero only in the wind-up, with `is_enemy_ridden()` and `Run.is_playing()`.
  - It keeps no state.
- [X] T025 [US1] Rewrite `godot/world/beast_body.gd` for the painted beast, as in the contract.
  - It still extends `Silhouette`.
  - It gives the animator `BeastAnimSource` and poses it in `_pose`, then sets
    `Shape.position.y = Bob.position.y × bob_amount()`.
  - It has no flaring rim, a world rim at `look.enemy_world_rim`, the facing mirror, and no flash.
  - Its doc comment says what it reads.
- [X] T026 [US1] Create `godot/tools/build_beast_clips.gd` with the structure of `build_grunt_clips.gd`, writing
  `godot/world/beast_clips.tres`. It needs:
  - a three-segment leg solver: thigh and shin reach the ankle, and the planted foot stays flat;
  - the standing hip height read from `Shape/Hips` in `godot/world/beast.tscn` after T022, so every planted
    foot's sole sits on y = 0 (the bottom of the box) in every clip;
  - gaits from cycle, stance, travel and lift;
  - every clip keying the same tracks, `Shape/Bob:position:y` included, as a share from 0 to −1;
  - a tail sway with a delay from base to tip.

  Build `beast_walk`, `beast_run` and `beast_tail_wind_up` first (planted feet, tail drawn back and up), and
  `beast_stand` as a still placeholder. Put the walk's and run's reference speeds in `beast_visual.tres`, aiming
  near 170 and 380 px/s.
- [X] T027 [US2] Before the second approval, pose the near thigh and shin astride the painted flank, with the
  foot hanging below the saddle, in `ride` and `ride_sweep`:
  - for the grunt, in `godot/tools/build_grunt_clips.gd`, then rebuild;
  - for the hero, in `godot/tools/hero_ride_legs.gd`, which replaces its own track and poses rather than adding
    them again, then run it again on `godot/world/hero.tscn`.

  Leave the lean and timing alone. Compare both files with T003's copies: only `ride`, `ride_sweep` and the
  `visible` track differ. This belongs to US2 but comes here, so that the owner judges the seat in T028 with the
  final leg pose.
- [X] T028 [US1] (owner) (gate) In the game, show the owner:
  - the walk under a grunt;
  - the run under a hero;
  - the sweep's wind-up under a grunt (with the tail's glow) and under a hero (without);

  all with the riders seated, facing both ways. Approve them or ask for changes. A change of shape goes back to
  T012 and is approved again before its export. Record it in `specs/018-m9e-the-beast/research.md`. **No other clip
  is made before this** (FR-021a).

### The other animations

- [X] T029 [US1] In `godot/tools/build_beast_clips.gd`, add:
  - `beast_idle`: breathing, one snort and one shift of weight in the loop, on the spot;
  - `beast_stand`: calm breathing under a rider;
  - `beast_tail_sweep`: feet planted, the beast spinning right round so the tail lashes out where it faced, the
    middle and tip lagging, so the tail passes both sides;
  - `beast_tail_recover`: settling back to `stand`'s rest pose.

  The three sweep clips start and end on `stand`'s rest pose at the tail. Rebuild `godot/world/beast_clips.tres` and
  check that running the builder twice gives the same file.
- [X] T030 [US1] Write `godot/tools/checks/beast_check.gd`, the shared base for the beast checks: a fresh stage, a
  lone beast rider in the first encounter (tuning changed and put back), helpers to mount a hero, cross sides and
  read the clip and its position. Then write `godot/tools/checks/beast_clips.gd`:
  - every clip at its widest pose, both facings, has no gap at any joint;
  - feet on the ground within 1 px: both soles in `beast_stand`, and each planted sole at every planted moment of
    `beast_walk` and `beast_run`;
  - in `beast_stand`: height 100 to 115 px; body without the tail at least 133 px wide inside x −100..100; seat
    66 to 74 px above the feet;
  - at the widest point of `beast_tail_sweep`, `TailEnd` is 135 to 160 px from the body's centre (FR-008, SC-006).
- [X] T031 [P] [US1] Write `godot/tools/checks/beast_motion.gd`: a planted foot drifts no more than 2 px against the
  ground in a steady walk under a grunt and a steady run under a hero, either way and on a slant, and stepping
  in place moving only up or down the lane; held at the view's edge it stands (SC-003).
- [X] T032 [P] [US1] Write `godot/tools/checks/beast_states.gd`, checking the clip on every step:
  - riderless → `idle`; ridden and still → `stand`; walk or run by rider;
  - the sweep clips match `sweep_phase()` and `sweep_progress()` under both riders;
  - a thrown rider cuts to `idle`;
  - everything holds still in the impact and cast freezes;
  - once every hero has fallen, a grunt-ridden beast starts no sweep and stands or walks;
  - the same after the grunt's and the hero's sweep times and both speeds are changed with F5 (FR-007, SC-007).
- [X] T033 [US1] Run T030 to T032 and every check from T004 unedited; fix the clips until all pass. Record the
  results in `specs/018-m9e-the-beast/research.md`.
- [X] T034 [US1] (owner) Play the third encounter from the beast's entry until the grunt is knocked off, and compare
  with M9d: the gait matches the speed, the tail sways, the sweep reads, and no silhouette piece is left.
  - 2026-12-27: the owner found that a rider could not collect a potion by the screen's edge; fixed by
    letting a rider collect with the beast's body (FR-016a, research "Potions by the screen's edge").
  - 2026-12-27: with that fixed, the owner played it again and went on ("continue").

**Checkpoint**: The painted beast carries a grunt through every state, and play is unchanged.

---

## Phase 5: User Story 2 - Riders sit on the painted saddle (Priority: P1)

**Goal**: Hero and grunt riders sit on the seat in every pose, both facings, with the near leg over the flank
(posed in T027, before the second approval).

**Independent Test**: Ride solo and in co-op with each hero, walking, turning and sweeping; watch a grunt ride; then
compare stills of every beast pose with each rider (quickstart 3, `beast_seat`).

- [X] T035 [US2] Write `godot/tools/checks/beast_seat.gd`. In every beast clip and every rider clip, facing both
  ways, for the hero, player 2's hero and a grunt, the rider's `Hips` stay within 4 px of `%Seat`. Off the beast,
  `Shape.position` is zero on the frame after the throw. Player 2's rider keeps its blue tint (FR-012 to FR-014,
  SC-004).
- [X] T036 [US2] Run T002's script again and compare with the baseline. The riders' hurtboxes and the tail's attack
  box match within 1 px, facing each way (FR-015, FR-016, SC-008). Run `grunt_rider.gd` unedited; it passes.
- [X] T037 [US2] (owner) Look at the seated pictures from T035 and ride the beast: no floating, sinking or far leg
  across the flank, and the lean follows the beast's turn into the sweep.

**Checkpoint**: Both kinds of rider sit on the painted saddle, and no hurtbox moved.

---

## Phase 6: User Story 3 - Stealing the beast still feels like a reward (Priority: P1)

**Goal**: Every grunt sweep can be seen coming, hero sweeps never glow, and riding still feels good.

**Independent Test**: The ten-sweep check and the solo and co-op playtest (quickstart 5.3 and 5.4).

- [X] T038 [P] [US3] Write `godot/tools/checks/beast_glow.gd`, checking that:
  - the tail's three glows show only in a grunt rider's wind-up, swelling over `look.telegraph_glow_ramp`;
  - they end on the step the sweep begins, the rider is thrown or the run ends;
  - the grunt's own arm and blade glow start and end with them;
  - under a hero there is no glow at any step;
  - once every hero has fallen, the tail does not glow (FR-009, FR-010).
- [X] T039 [P] [US3] Write `godot/tools/checks/beast_record.gd` (`-- out=<folder>`). It saves:
  - a picture of every beast clip at its widest pose, with and without riders, both facings;
  - a recording of a grunt-ridden sweep with its glow and of a hero-ridden sweep without, as mp4 through
    `gst-launch-1.0`.

  Keep them in `specs/018-m9e-the-beast/screenshots/`.
- [X] T040 [US3] (owner) Ten grunt sweeps: each is seen coming; then hero sweeps: none glows (SC-005). Record in
  `specs/018-m9e-the-beast/research.md`.
- [X] T041 [US3] (owner) Play the stage solo and in co-op, stealing the beast each time. Stealing and riding must
  still feel like a reward, every grunt sweep must be seen coming, and the tail must never seem to hit beyond its
  reach (SC-012). If not, change poses or glows, not the fight's tuning; changing the shared glow values needs the
  owner's explicit yes (FR-011). Repeat T033 after any change. Record the verdict.

**Checkpoint**: The owner judges riding as good as in M8.

---

## Phase 7: User Story 5 - Shared parts, the rest of the cast, and the frame rate unchanged (Priority: P2)

**Goal**: Everything else untouched, 60 fps.

**Independent Test**: The list of changed files, the existing checks and the frame rate (quickstart 2 and 3).

- [X] T042 [US5] Confirm that `git diff --stat origin/main -- rust godot` lists only files in the plan's "Source
  Code" tree, and that no shared part changed beyond those in Complexity Tracking in
  `specs/018-m9e-the-beast/plan.md`. Anything else goes there with its reason, or is undone.
- [X] T043 [US5] Run every check from M9d in `godot/tools/checks/` unedited; all pass, as in T004.
  - Compare `fight_trace.gd`, `hero_trace.gd`, `arena_boxes.gd`, `beast_boxes.gd`, `grunt_clips.gd` and
    `hero_clips.gd` with T001.
  - Run `other_looks.gd` and compare it with T001: the hero, the grunts, the brutes and the Warlord on foot match,
    apart from torch flicker, camera shake and drop colours. Only the beast and the riders on it differ, as intended
    (FR-018, SC-011).
- [X] T044 [P] [US5] Write `godot/tools/checks/beast_fps.gd` for the FR-024 scene, with the F1 overlay open, for one
  minute: the largest encounter, a grunt-ridden beast stolen by a hero, two heroes, and a cast every five seconds.
- [ ] T045 [US5] (owner) Run T044 on the UHD 630 with V-Sync on, in a visible window, with no other heavy program
  running: 60 fps (SC-010). Record it in `specs/018-m9e-the-beast/research.md`.

**Checkpoint**: The painted cast is complete, and the game is as fast as before.

---

## Phase 8: Polish

- [X] T046 [P] Write what differed from the recipe into `docs/art-bible.md` ("How the beast was made (M9e)"). Keep
  the live art bible in step if the owner agrees.
- [X] T047 Run the Quality Gate: `cargo fmt --check`, `cargo build`, `cargo clippy` with no warnings, `cargo test`,
  no GDScript errors or warnings from `godot/tools/checks/lsp_check.py`, and no GDScript line over 100 characters.
- [ ] T048 (owner) Export the release build and play the beast's encounter, riding the beast. The art, the glow, the
  seated riders and the clips must work, and the export must contain no `godot/tools/` files.
- [X] T049 Go through [quickstart.md](quickstart.md) and SC-001 to SC-015 in [spec.md](spec.md), and review against
  Principles I to VIII. Record the results in `specs/018-m9e-the-beast/research.md`.
- [ ] T050 Once the owner has accepted M9e, mark it done in `docs/project-brief.md`, along with the character design
  track.

---

## Dependencies & Execution Order

```text
Setup (T001–T004)
  └─ Foundational: getter, seat helper, far-leg tracks (T005–T011), proven at T011
       └─ US4 painting (T012–T021), gate at T016
            └─ US1 the painted beast (T022–T034), gate at T028
                 └─ US2 riders on the saddle (T035–T037; T027 runs inside US1)
                      └─ US3 stealing still a reward (T038–T041)
                           └─ US5 unchanged and fast (T042–T045)
                                └─ Polish (T046–T050)
```

- **First gate, T016**: nothing after it starts without the owner's approval, not even code.
- **Second gate, T028**: no other clip is made before it. It covers US4's fourth scenario.
- T007 and T008 need T005 and T006. T009 and T010 are independent of them.
- T025 needs T022 to T024. T026 needs T022.
- T030 comes before every other beast check, because they extend it.
- T027 changes the same files as T009 and T010, so it runs after them, and after T022 puts the beast's flank
  in the game.
- If US3's playtest changes anything, T033, T036 and T043 run again.

## Parallel Opportunities

- **Foundational**: T006, T009 and T010 are separate files, beside T005.
- **US1**: T023 and T024 beside each other after T022; T031 and T032 once T030 is done.
- **US3 with US5**: T038, T039 and T044 are separate files.
- Windowed checks share the tuning file, so write them in parallel but **run them one at a time**.

```text
# After T004:
T005, T006, T009, T010         (Rust beside three separate GDScript files)
# After T022:
T023, T024                     (config and source)
# After T030:
T031, T032                     (one check script each)
# After T037:
T038, T039, T044               (one check script each)
```

## Implementation Strategy

1. **Baseline and seating**: Phases 1 and 2. Nothing visible changes but a riding figure's far leg, and every
   earlier check proves it.
2. **The painting**: Phase 3, up to the owner's approval, then export.
3. **First moves**: T022 to T028. If the shape or the seat is wrong in motion, only three clips are lost.
4. **MVP**: the rest of US1. The painted beast replaces the silhouette at T022; a clip not yet made falls back to
   idle, so the game stays playable throughout.
5. **Then** seat the riders properly (US2), judge the warnings and the feel (US3), prove nothing else moved (US5),
   and polish.

Stop at any checkpoint to validate.
