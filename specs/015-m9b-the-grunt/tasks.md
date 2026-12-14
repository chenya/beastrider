---

description: "Task list for M9b The Grunt"
---

# Tasks: M9b The Grunt

**Input**: Design documents from `specs/015-m9b-the-grunt/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: Rust unit tests for the new getters and look values, written first and failing first
([enemy-state](contracts/enemy-state.md), [tuning-data](contracts/tuning-data.md)). The rest is checked by
windowed scripts in `godot/tools/checks/` and by the owner's eye and play.

**Organization**: By user story. The code that needs no art comes first (Phase 2). Then US4, the painting,
because every other story needs its pieces. Then US1 and US2 (the grunt on foot, with its telegraph), and
last US3 and US5. If time runs out, only US3's rider tasks may move to a second part (clarified).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on unfinished tasks)
- **[Story]**: The user story it belongs to (US1–US5 from spec.md)
- **(owner)**: Needs the owner: an approval, a judgement by eye or play, or the UHD 630
- **(gate)**: No later task starts until the owner's answer is recorded

## Path Conventions

Paths are from the repository root. Run Rust commands from `rust/`. Checks run in a visible 1280×720
window, never `--headless`; the placing tool runs headless. Never run `cargo build` while a windowed check
runs. Images, previews, screenshots and recordings are never committed. A `-s` script must not name a class
that uses an autoload; call its methods by name.

---

## Phase 1: Setup

**Purpose**: A baseline to compare with, and the check scripts back in a durable place.

- [X] T001 Create `godot/tools/checks/` and recover into it, from the session logs, the scripts M9b reuses:
  `lsp_check.py`, `box_baseline.gd`, `fps_t039.gd`, `m6b/check_m6b_fight.gd`, `m8/check_m8_us1.gd` to
  `check_m8_us4.gd`, `m9a/check_t027.gd`, `m9a/shots_t030.gd` and `m9a/trace_t028.gd`. Rename them for what
  they check, drop paths into the old temporary folder, and adapt them to the M9a scenes until each passes
  on the current code. List any that could not be recovered in `specs/015-m9b-the-grunt/research.md`.
- [X] T002 Make the M9a baseline: a git worktree of `main` in the scratchpad, with the hero's images copied
  in and built. Run the recovered scripts there and save their output outside the repository: grunt
  hurtboxes and attack boxes on foot, the mounted grunt's hurtbox and tail-sweep box, the scripted fight
  (damage, reach, speeds, timing), and screenshots of the brute, the Warlord, the beast and the dummy
  standing, moving, winding up, striking, hit and dying.

**Checkpoint**: M9a's behaviour is on record before anything changes.

---

## Phase 2: Foundational (blocks US1, US2, US3 and US5)

**Purpose**: Everything that needs no grunt art. The game still looks and plays as in M9a afterwards.

### What Rust exposes (tests first)

- [X] T003 Write failing tests in `rust/src/fighter.rs` for `Countdown::progress()`: "0 at the start, 1
  when it has run out, and 1 for a length of 0", halfway, and past the end. In `rust/src/enemy.rs`, test
  that every `EnemyMode` maps to its `EnemyState` value (`ENTERING` 0, `WAITING` 1, `RETREATING` 2,
  `APPROACHING` 3, `WIND_UP` 4, `ACTIVE` 5, `RECOVERY` 6, `HIT_STUN` 7, `KNOCKED_DOWN` 8, `DYING` 9), and
  that progress is right for each timed mode and 0 for the others.
- [X] T004 Make T003 pass: `Countdown` keeps its starting length and gains `progress()` in
  `rust/src/fighter.rs`; `EnemyState` and the `#[func]` methods `state()` and `phase_progress()` in
  `rust/src/enemy.rs`. Matches are exhaustive. No rule changes.
- [X] T005 Add the `#[func]` methods `velocity()`, `facing_x()` and `ridden_beast()` to
  `rust/src/enemy.rs` per [enemy-state](contracts/enemy-state.md). Velocity is the enemy's own walk after
  the lane clamp, set every step: "Zero when it did not walk: attacking, stunned, knocked down, dying, or
  frozen out because the run is over. Knockback and crowd separation are not included."

### Look values (tests first)

- [X] T006 Write failing tests in `rust/src/tuning.rs` for the four look values
  ([tuning-data](contracts/tuning-data.md)), each bad value rejected with its field named:
  `look.telegraph_glow_color` "a colour string, `#rrggbb`", `look.telegraph_glow_strength` "number, 0 or
  more", `look.telegraph_glow_ramp` "number, 0 to 1", `look.enemy_world_rim` "number, 0 or more". The
  first three are required; the last is optional with default 0.
- [X] T007 Make T006 pass in `rust/src/tuning.rs` (the `look_section!` lists), add the four getters to
  `rust/src/tuning_store.rs`, and add the starting values to `godot/data/tuning.json`: `"#ff8a3c"`, 1.5,
  0.22 and 0. Run `cargo fmt --check`, `cargo clippy` and `cargo test`.

### Shared scripts and materials

- [X] T008 [P] Create the shared materials `godot/world/painted_piece.tres` (the `painted_piece` shader, no
  mask) and `godot/world/telegraph_glow.tres` (`CanvasItemMaterial`, additive blend, unshaded).
- [X] T009 [P] Write `godot/world/painted_look.gd` (`PaintedLook`): collects every `Art` sprite under
  `Shape`, `set_flash(amount)`, `pieces()`. Make `godot/world/hero_look.gd` extend it and keep only the
  player tint. The hero must look and flash as before.
- [X] T010 [P] Write `godot/world/enemy_visual_config.gd` (`EnemyVisualConfig`, a `Resource`) with the fields
  and rules in [the data model](data-model.md): `player_path`, `clips` ("a missing role falls back to
  `idle`"), `walk_reference_speed` ("above 0"), `walk_min_speed` ("0 or more; below it the enemy shuffles"),
  `rise_from` ("0 to 1") and `glow_pieces`.
- [X] T011 Write `godot/world/enemy_animator.gd` (`EnemyAnimator`) per
  [enemy-animator](contracts/enemy-animator.md), without the glow: choosing the clip, placing it by
  progress, the walk forwards and backwards, the shuffle, start offsets, blending between loops only,
  `knocked_again` and `dying_lying` (the 5% margin and `rise_from`), idle when the run is not playing, and
  holding still during both freezes. It names no creature and keeps no record of what the enemy was doing.
  Depends on T004, T005, T010.
- [X] T012 Write `godot/world/painted_enemy_body.gd`, extending `res://world/enemy_body.gd`: no rim flare,
  no knocked-down flattening, flips to `facing_x()`, rim width from `Tuning.enemy_world_rim()`, flash to
  `PaintedLook`, and calls the animator from `_pose`. Leave `enemy_body.gd`, `silhouette.gd`,
  `beast_body.gd` and `boss_body.gd` unedited. Depends on T007, T009, T011.

### The placing tool

- [X] T013 Add the optional rig-map keys to `godot/tools/apply_cutout_art.gd` per
  [enemy-rig](contracts/enemy-rig.md): `animator`, `look_name`, `look_script`, `masks`, `clips`, `nodes`
  and `stand_on`, with the named errors. Without them it behaves as today. Update its doc comment.
- [X] T014 Prove the hero is unaffected: in a scratchpad copy of the project, run the tool on `hero.tscn`
  from commit `4fdd0aa` and compare with today's scene, ignoring random ids. Expect no difference. Run it
  once per new error and confirm it names the problem and saves nothing.

**Checkpoint**: `cargo test` passes, there are no GDScript warnings, and the game is unchanged to look at.

---

## Phase 3: User Story 4 - The grunt is painted to the owner's approval (Priority: P1)

**Goal**: Ten approved pieces in `godot/art/grunt/`, stored in Google Drive and logged.

**Independent Test**: The approval is dated before the first export; the reassembled preview has no gaps;
`git ls-files '*.png' '*.xcf'` lists nothing new (quickstart 1 and 14).

- [X] T015 [US4] Pass 1 in GIMP over MCP, following "The grunt (M9b)" in `docs/art-bible.md`, with the pieces
  in `godot/art/hero/` open as the style reference. Strict side view facing right, one layer per piece:
  `head`, `torso`, `arm_upper_near`, `arm_lower_near`, `arm_far`, `thigh_near`, `shin_near`, `thigh_far`,
  `shin_far`, `blade`. Figure 164 to 170 px tall, torso at least 70 px wide, a round disc of paint at each
  knee. Save the layers as `art/source/grunt_layers.xcf`. Export no piece.
- [X] T016 [US4] Show the owner, from the scratchpad: the assembled grunt beside the hero at the same scale,
  the grunt filled solid black, and its torso width and full height in game pixels against the 52×100
  hurtbox ("torso at least 35 px wide", "82 to 85 px tall").
- [X] T017 [US4] (owner) (gate) Approve the painting or ask for changes; repeat T015 and T016 until approved.
  Write the date and any corrections into `specs/015-m9b-the-grunt/research.md`. **No later task starts
  before this.**
- [X] T018 [US4] Pass 2 in GIMP: make sure every piece continues past its joint and the blade's grip runs
  through the fist; export the ten `grunt_<piece>.png` files to `godot/art/grunt/` as transparent sRGB, no
  colour profile, at one shared scale. No masks.
- [X] T019 [US4] Write `godot/art/grunt/pivots.txt` (format in
  `specs/014-m9a-the-painted-hero/contracts/art-files.md`) and `godot/tools/rigs/grunt.json`:
  `authored_height` about 84, `masks` false, `clips` `"external"`, `nodes` with `Shape/Hips`, `stand_on`
  thigh then shin, the pivots and parents in [the data model](data-model.md), the old silhouette pieces
  under `remove`, and the draw order far leg, near leg, far arm, torso, head, near upper arm, blade, near
  forearm.
- [X] T020 [US4] (owner) Show the reassembled preview made from the exported files and `pivots.txt`, at rest
  and with each joint turned 40° both ways. Fix any gap before going on.
- [X] T021 [US4] Import the pieces (lossless, no mipmaps, as the hero's `.import` files) and confirm that
  `git status` shows only the `.import` files, `pivots.txt` and the rig map.
- [X] T022 [US4] Upload the ten pieces to a new `grunt` folder in the owner's Google Drive art folder, and
  `grunt_layers.xcf` to its `source` folder. Add both to `docs/art-files.md`, extend its checksum command to
  cover `godot/art/grunt/`, refresh `docs/art-files.sha256`, and add the entry to `docs/assets-log.md`.

**Checkpoint**: The art is approved, stored and ready to place.

---

## Phase 4: User Story 1 - The painted grunt fights as before (Priority: P1) 🎯 MVP

**Goal**: Every grunt on foot is painted and animated, with play unchanged.

**Independent Test**: Play from the start through encounter 2; grunts wait, strike, are hit, are knocked down
and die, and the fight matches M9a (quickstart 2, 3, 4, 6, 7, 10).

- [X] T023 [US1] Build the painted rig in a working copy, `godot/world/grunt_wip.tscn` (never committed), so
  the game keeps its silhouette grunt until T026. Point `godot/tools/rigs/grunt.json` at the copy, run the
  placing tool with it, set the body script to `painted_enemy_body.gd`, and add `Clips` (manual)
  and `EnemyAnimator`. Create `godot/world/grunt_visual.tres`. The `Body` polygon, `authored_size` and
  `HealthBar` stay as they are. Run the tool again: nothing changes.
- [X] T024 [US1] Make the looping clips `idle`, `walk` and `waiting` in `godot/world/grunt_clips.tres`.
  Every clip keys every pivot. `idle` is calm breathing; `waiting` is tense and restless, with the blade
  ready. Planted feet move at a steady speed in `walk`; set `walk_reference_speed` from that speed and
  `walk_min_speed` to 60 in `godot/world/grunt_visual.tres`.
- [X] T025 [US1] Add the attack clips `wind_up` (the blade clearly drawn back), `strike` (widest arc a
  quarter of the way through) and `recovery` (ends in the waiting pose) to `godot/world/grunt_clips.tres`.
- [X] T026 [US1] Add `hit_stun`, `knocked_down` (fall, lie still, scramble up by the end), `knocked_again`
  (the same, starting on the ground), `dying` (starts in a low crouch) and `dying_lying` to
  `godot/world/grunt_clips.tres`, and set `rise_from` in `godot/world/grunt_visual.tres`. Then swap in one
  step: replace `godot/world/grunt.tscn` with the working copy, point `godot/tools/rigs/grunt.json` at
  `grunt.tscn`, and delete `grunt_wip.tscn`.
- [X] T027 [US1] Write `godot/tools/checks/grunt_clips.gd`: a screenshot of every clip at its widest pose,
  facing right and left, into `specs/015-m9b-the-grunt/screenshots/`. Look at each one and fix any gap.
- [X] T028 [P] [US1] Write `godot/tools/checks/grunt_motion.gd`: planted-foot drift at most 2 px in a steady
  walk; backwards steps when retreating; the shuffle when drifting or moving only in depth; no stride during
  knockback; waiting grunts not in step with each other. Check `velocity()` itself too: the tuned speed
  while walking, and zero in a knockback slide, while attacking and after the run ends.
- [X] T029 [P] [US1] Write `godot/tools/checks/grunt_states.gd`: each mode shows its clip; timed clips match
  Rust's progress at today's tuning and after phase times are changed and reloaded; the widest arc is inside
  the active part; getting up ends with `magic.knockdown_time`; a second spell does not replay the fall;
  killed while down stays down; killed or hit by a second spell after `rise_from` does not snap flat; both
  freezes hold the pose; idle after the last hero falls.
- [X] T030 [P] [US1] Write `godot/tools/checks/grunt_flash.gd`: a hit sets `flash_amount` on all ten pieces
  and it returns to 0; one grunt's flash does not show on another.
- [X] T031 [US1] Compare with the baseline from T002: on-foot grunt hurtboxes and attack boxes within 1 px,
  and the same damage, reach, speeds and timing in the scripted fight.
- [X] T032 [US1] (owner) Play from the start through encounter 2 and judge the animations. Adjust
  the poses in `godot/tools/build_grunt_clips.gd` and run it until they read well, and rerun T027 to
  T029 after changes.

**Checkpoint**: The painted grunt fights on foot. It has its drawn-back pose but no glow, so US2 follows at
once.

---

## Phase 5: User Story 2 - Every grunt attack can be seen coming (Priority: P1)

**Goal**: The ember glow on the striking arm and blade, tuned live.

**Independent Test**: Three or more grunts surround the hero and the attacker is easy to pick out; then three
full runs (quickstart 5, 6, 9, 11).

- [X] T033 [US2] Add the glow to `godot/world/enemy_animator.gd` per
  [enemy-animator](contracts/enemy-animator.md): a `Glow` sprite under each glowing piece's `Art`, made after
  the rim copies are collected and drawn with `telegraph_glow.tres`; level "`1` if the ramp is 0, else
  `min(phase_progress() ÷ ramp, 1)`" in `WIND_UP` and 0 otherwise; hidden at 0; `glow_level()` and
  `set_glow_hidden()`. Colour, strength and ramp are read from `Tuning` every step.
- [X] T034 [US2] List the near upper arm, near forearm and blade under `glow_pieces` in
  `godot/world/grunt_visual.tres`, and hide the glow during the white flash in
  `godot/world/painted_enemy_body.gd`.
- [X] T035 [US2] Write `godot/tools/checks/grunt_glow.gd`: full strength by `ramp` × wind-up time, held, and 0
  on the first active step; 0 at once when hit, knocked down or killed; off after the last hero falls; held
  during both freezes; two grunts winding up each show their own; each look value changes on the step after
  a reload, and each bad value is rejected by name with the look kept.
- [X] T036 [US2] Write `godot/tools/checks/grunt_crowd.gd`, a scripted crowded wave, and record it with
  `--write-movie` to `specs/015-m9b-the-grunt/screenshots/crowd.avi` (quickstart 11).
- [X] T037 [US2] (owner) With three or more grunts on screen, name the attacker before each of ten strikes
  lands. Then play three runs from the stage start and judge every hit taken from a grunt. If one could not
  be seen coming, change the glow values in `godot/data/tuning.json` or the `wind_up` pose, never the fight's
  tuning, and play again. Record the result in `specs/015-m9b-the-grunt/research.md`.

**Checkpoint**: The grunt on foot is finished and playable, summoned grunts included.

---

## Phase 6: User Story 3 - Riders and summoned grunts match (Priority: P2)

**Goal**: The rider sits, bobs and leans; summoned grunts are confirmed.

**Independent Test**: Encounter 3 until the rider is thrown off, then the Warlord fight until it summons
(quickstart 8).

- [X] T038 [US3] Add `ride` (seated, knees bent) and `ride_sweep` ("one clip, a third each for wind-up,
  active and recovery", leaning into the sweep) to `godot/world/grunt_clips.tres`.
- [X] T039 [US3] In `godot/world/painted_enemy_body.gd`, add the ridden beast's bob (its `Body/Shape`
  height times its body's scale) to the rider's height after the beast has moved. `godot/world/beast_body.gd`
  stays unedited.
- [X] T040 [US3] Write `godot/tools/checks/grunt_rider.gd`: the rider stays within 1 px of the saddle through
  the bob; the lean matches the sweep's progress; the arm and blade glow only in the sweep's wind-up; thrown
  off, no riding pose is left; killed or knocked off, it goes straight to its on-foot clips. Compare the
  mounted hurtbox and the tail-sweep box with the baseline from T002, within 1 px. Add mounted screenshots,
  both facings.
- [X] T041 [US3] Check the Warlord fight and one wave of Ashen Stand with
  `godot/tools/checks/grunt_states.gd` and `godot/tools/checks/grunt_glow.gd`: the grunts in both use the
  same scene, clips and glow.
- [X] T042 [US3] (owner) Play encounter 3 and the Warlord fight and judge the rider and the summoned grunts.

**Checkpoint**: No silhouette grunt is left in the game.

---

## Phase 7: User Story 5 - Ready for the brute, and still fast (Priority: P2)

**Goal**: Shared parts proven shared, other enemies untouched, 60 fps.

**Independent Test**: The review finds nothing about the grunt in shared files; the comparison and frame-rate
checks pass (quickstart 10, 12).

- [X] T043 [US5] Review `godot/world/painted_look.gd`, `painted_enemy_body.gd`, `enemy_animator.gd`,
  `enemy_visual_config.gd` and `godot/tools/apply_cutout_art.gd`: no grunt name, pivot path, clip name or
  number. Then point a scratchpad copy of `brute.tscn` at the shared scripts with a stand-in rig map and
  clips, and confirm it animates and glows with no shared file edited.
- [X] T044 [US5] Compare the brute, the Warlord, the beast and the dummy with T002's baseline screenshots and
  scripted fight, rim flares included. Confirm that `git diff main --stat` lists none of their scenes or
  scripts.
- [X] T045 [US5] Write `godot/tools/checks/grunt_fps.gd`: ten painted grunts, two heroes, the beast and
  repeated casts, with the F1 overlay open, for one minute.
- [X] T046 [US5] (owner) Run T045 on the UHD 630 with V-Sync on, in a visible window: 60 fps. Only if it falls
  below, pack the pieces into one atlas and record the change and the measurement in Complexity Tracking in
  `specs/015-m9b-the-grunt/plan.md`.

**Checkpoint**: M9c can start from data alone.

---

## Phase 8: Polish

- [X] T047 [P] Write what differed from the recipe into `docs/art-bible.md` ("How the grunt was made"), and
  keep the live art bible in step if the owner agrees.
- [X] T048 Run the Quality Gate: `cargo fmt --check`, `cargo build`, `cargo clippy` with no warnings,
  `cargo test`, and no GDScript errors or warnings from `godot/tools/checks/lsp_check.py`.
- [X] T049 (owner) Export the release build and play one wave: painted grunts, glow and clips work, and the
  export has no `tools/` files.
- [X] T050 Go through [quickstart.md](quickstart.md) and every success criterion in [spec.md](spec.md), and
  review against Principles I to VIII. Record the results in `specs/015-m9b-the-grunt/research.md`.
- [X] T051 Mark M9b done in `docs/project-brief.md` once the owner has accepted it, and remove the `main`
  worktree from T002.

---

## Dependencies & Execution Order

```text
Setup (T001–T002)
  └─ Foundational (T003–T014)
       └─ US4 painting (T015–T022), gate at T017
            └─ US1 on foot (T023–T032)
                 └─ US2 telegraph (T033–T037)
                      ├─ US3 rider (T038–T042)
                      └─ US5 shared and fast (T043–T046; T046 after US3, as it needs the rider's beast)
                           └─ Polish (T047–T051)
```

- **The gate**: Phases 1 and 2 come before the painting on purpose, so nothing after T017 starts without
  approval and no code waits for it.
- Within Phase 2: T003 → T004 → T005, T006 → T007, then T011 → T012; T013 → T014 stand apart.
- T024, T025, T026 and T038 edit the same clip library, so they run one after another.

## Parallel Opportunities

- **Phase 2**: T008, T009 and T010 together, beside the Rust work and T013.
- **US1**: T028, T029 and T030 once the clips exist.
- **US2 with US5**: T043 and T044 can run while US3 is being built.

```text
# Phase 2, after T001 and T002:
T003 → T004 → T005 → T006 → T007   (Rust)
T008, T009, T010                    (Godot, separate files)
T013 → T014                         (placing tool)
```

## Implementation Strategy

1. **Safe groundwork**: Phases 1 and 2. The game looks the same throughout.
2. **The painting**: Phase 3, up to the owner's approval, then export.
3. **MVP**: US1 with US2. US1 can be tested alone, but is not finished for play until the glow replaces the
   old telegraph.
4. **Then** the rider, the sharing and speed checks, and polish.

Stop at any checkpoint to validate. If two weeks are not enough, T038 to T040 and the rider half of T042
move to a second part; until then the rider falls back to `idle`, standing on the beast, so the split is the
owner's call.
