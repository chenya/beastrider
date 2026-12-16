---

description: "Task list for M9d The Ash Warlord"
---

# Tasks: M9d The Ash Warlord

**Input**: Design documents from `specs/017-m9d-the-ash-warlord/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: The plan asks for Rust unit tests of the new getters and for a Warlord version of each in-game
check, in `godot/tools/checks/`. The in-game checks need the finished rig, so they follow the clips.

**Organization**: By user story, after the shared animator is split and proven. US4, the painting, comes first
because every other story needs its pieces. Then US1 (the Warlord fights), US2 (the warnings), US3 (phase two)
and US5 (nothing else changed, still fast).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on unfinished tasks)
- **[Story]**: The user story it belongs to (US1–US5 from spec.md)
- **(owner)**: Needs the owner: an approval, a judgement by eye or play, or the UHD 630
- **(gate)**: No later task starts until the owner's answer is recorded

## Path Conventions

Paths are from the repository root. Checks run in a visible 1280×720 window, never `--headless`, one at a time;
the placing tool and the clip builder run headless. Images, previews, screenshots, recordings and anything named
`*_wip*` are never committed. A `-s` script must not name a class that uses an autoload; call its methods by name.

**Not edited in any task**: the files under "Not edited" in [plan.md](plan.md). If one must change, stop and
record it first in Complexity Tracking there, then run every grunt and brute check again.

---

## Phase 1: Setup

**Purpose**: M9c's behaviour on record before anything changes.

- [ ] T001 Run `git fetch` and confirm that `git diff --stat origin/main -- rust godot` is empty. Then run
  `fight_trace.gd`, `hero_trace.gd`, `arena_boxes.gd`, `beast_boxes.gd`, `boss_fight.gd`, `grunt_clips.gd` and
  `other_looks.gd` from `godot/tools/checks/` with `--fixed-fps 60 --disable-vsync`, and save their output and
  pictures as the M9c baseline in `specs/017-m9d-the-ash-warlord/screenshots/baseline/`, which git ignores and a reboot
  does not clear. Run `fight_trace.gd` twice, and note in
  `specs/017-m9d-the-ash-warlord/research.md` which lines about the boss repeat exactly: its pauses are random,
  so only those can be compared later.
- [ ] T002 Write a small script in `specs/017-m9d-the-ash-warlord/screenshots/baseline/`, never committed, that prints `Boss.hurtbox()` and
  `Boss.attack_box()` relative to the boss's position while it stands, Cleaves and Charges, facing each way, and
  saves a picture of `godot/world/boss.tscn` in each with the F2 boxes on. Save its output with the baseline (FR-016, SC-010).
- [ ] T003 Run every other check in `godot/tools/checks/` unedited, except those that only save pictures or
  recordings, and note each result in `specs/017-m9d-the-ash-warlord/research.md`, so a later failure is known to
  be new.

**Checkpoint**: There is a baseline to compare with.

---

## Phase 2: Foundational

**Purpose**: What the rules report, and one animator that can follow two classes. The game looks the same after
this phase.

**⚠️ CRITICAL**: T011 must pass before any other code is built on the split.

- [ ] T004 In `rust/src/boss.rs`, add the exported enum `BossAction` with the 15 values and numbers in
  [boss-state.md](contracts/boss-state.md), an exhaustive conversion from `BossMode`, and the `#[func]`s `mode()`
  and `mode_progress()`: "`Entering`, `ChargeBackOff` and `Charging` have no length and read 0"; "a part of length 0
  reads 1"; it restarts with each part of the Cleave; in `Dying` it equals `dying_progress()`. Unit-test every mode's
  value, every `BossStatus` value (unchanged), and the progress at the start, middle and end of each timed part.
- [ ] T005 In `rust/src/boss.rs`, add a private `velocity` field, written once per step and read by no rule, and the
  `#[func] velocity()`: "its own walk or run in its last step, in px/s, after the lane and edge clamps", zero when it
  did not move itself, knockback not included. Clear it as well where `physics_process` returns early because every hero
  has fallen, or it would keep its last value. Change no existing getter. Run `cargo fmt --check`, `cargo clippy`
  and `cargo test`.
- [ ] T006 [P] Create `godot/world/anim_source.gd` (`class_name AnimSource extends RefCounted`) with
  `NO_TELEGRAPH := -1.0` and the six methods in [animation-source.md](contracts/animation-source.md), each with its
  safe answer (idle, no telegraph).
- [ ] T007 [P] Add `run_reference_speed` (default 100) to `godot/world/enemy_visual_config.gd`, with a doc comment.
  Do not edit `godot/world/grunt_visual.tres` or `godot/world/brute_visual.tres`.
- [ ] T008 Create `godot/world/enemy_anim_source.gd` (`class_name EnemyAnimSource extends AnimSource`), made with the
  `Enemy` and its config. Move `_role_for`, `_down_role`, `_death_role`, `_is_swinging`, `_scrub_to`, `_rate`, the
  wind-up test of `_glow_for` and the `EnemyState` numbers out of `godot/world/enemy_animator.gd` as they are; the
  shown role and position now arrive as arguments.
- [ ] T009 Reduce `godot/world/enemy_animator.gd` to the core: `var source: AnimSource`, `pose(delta)`, the clip
  fallback, scrubbing, looping, blending, freezing, loop offsets and the glow sprites. Glow level: 0 for
  `NO_TELEGRAPH`, 1 if the ramp is 0, else `min(progress ÷ ramp, 1)`. It names no fighter class. `config`,
  `glow_level()` and `set_glow_hidden()` stay as they are.
- [ ] T010 In `godot/world/painted_enemy_body.gd`, give the animator an `EnemyAnimSource` when ready and call
  `pose(delta)`. Change nothing else there, and do not edit `grunt.tscn` or `brute.tscn`.
- [ ] T011 Prove the split: every `grunt_*` and `brute_*` check in `godot/tools/checks/` passes unedited as in T003;
  `fight_trace.gd` and `arena_boxes.gd` equal the baseline; the brute, the dummy and the beast in `other_looks.gd`
  match T001 apart from torch flicker, camera shake and drop colours; the language server reports no GDScript
  warnings. Record the results in `specs/017-m9d-the-ash-warlord/research.md`.

**Checkpoint**: One animator, two sources possible, grunts and brutes unchanged.

---

## Phase 3: User Story 4 - The Warlord is painted to the owner's approval (Priority: P1)

**Goal**: Twelve approved pieces and their seam images in `godot/art/warlord/`, stored and logged.

**Independent Test**: The approval is dated before the first export; the reassembled preview has no gaps;
`git ls-files '*.png' '*.xcf'` lists nothing new (quickstart 2 and 12). The story's second approval is T023, because
it needs the rig.

- [ ] T012 [US4] Pass 1 in GIMP over MCP, following "The Ash Warlord (M9d)" in `docs/art-bible.md`, with the pieces
  in `godot/art/hero/`, `godot/art/grunt/` and `godot/art/brute/` open as style references. Strict side view facing
  right, upright, polearm vertical in both hands, at twice in-game size (460 to 490 px tall to the crown's tip). One
  layer per piece: `head` (with crown), `torso`, `cloak`, `arm_upper_near`, `arm_lower_near`, `arm_upper_far`,
  `arm_lower_far`, `thigh_near`, `shin_near`, `thigh_far`, `shin_far`, `polearm`; and a separate seam layer for the
  crown's cracks and the armour's seams. Paint the dull, unlit crimson into the pieces too. Paint each piece past its
  joints. Place the near fist so that it is at most 150 px in game (300 px in the painting) from the polearm's tip, with
  the upright tip still above the crown: the levelled polearm's 90 px limit depends on it. "No orange or red on an arm or the polearm", and no seams on the arms, polearm or cloak. Save as
  `art/source/warlord_layers.xcf`. Export no piece.
- [ ] T013 [US4] From `art/source/warlord_layers.xcf`, show the owner, with previews kept in the scratchpad: the Warlord beside the hero, a grunt and a brute at one scale;
  all four filled solid black; rough poses of the Cleave's draw-back and the levelled Charge with the arms and polearm
  tinted ember, one of them with the seams lit crimson. Report, in game pixels measured on painted pixels: the height
  ("230 to 245 tall to the crown's tip"), the body, which is the head and the torso below the shoulder armour's lower
  edge ("at least 74 wide and inside the box, `x` from −55 to 55"), the arms, shoulder armour and cloak ("inside `x`
  from −63 to 63"), the height of that edge, the distance
  from the near fist to the polearm's tip ("at most 150"), the blade's reach at full stretch (205 from the body's
  centre), and how far the levelled polearm's tip passes the front of the hurtbox ("at most 90 px").
- [ ] T014 [US4] Put the assembled painting, unrigged, into a temporary scene `godot/world/warlord_preview_wip.tscn`
  at its in-game size in the stage, beside a brute and the hero, and show the owner a screenshot. Delete the scene, its
  image and the image's `.import` file afterwards; never commit them.
- [ ] T015 [US4] (owner) (gate) Approve the painting or ask for changes; repeat T012 to T014 until approved. Write the
  date, the measurements and any corrections into `specs/017-m9d-the-ash-warlord/research.md`. **No later task starts
  before this.**
- [ ] T016 [US4] Pass 2 in GIMP: make sure every piece continues past its joint and the haft runs through both fists;
  export the twelve `warlord_<piece>.png` files to `godot/art/warlord/` as transparent sRGB, no colour profile, at one
  shared scale, no masks. Cut the seam layer along the same lines into one `warlord_<piece>_seams.png` for each piece
  that has seams (`head` and `torso` always): "the same canvas as its piece, transparent but for the seams", painted
  light so the tuned colour decides the hue.
- [ ] T017 [US4] Write `godot/art/warlord/pivots.txt` (format in
  `specs/014-m9a-the-painted-hero/contracts/art-files.md`; one line per piece, none for the seam images) and
  `godot/tools/rigs/warlord.json` as in [the rig contract](contracts/warlord-rig.md): the approved `authored_height`,
  the nine silhouette polygons under `remove`, the pivots and parents in [the data model](data-model.md), each
  `rest_direction` the painted bone's own, and the draw order, with the cloak first under `Shape/Hips`.
- [ ] T018 [US4] (owner) Show the reassembled preview made from the files in `godot/art/warlord/`, at rest, with every
  joint turned 40° both ways, and with the seams lit. Fix any gap or misplaced seam before going on.
- [ ] T019 [US4] Import the images (lossless, no mipmaps, as in `godot/art/brute/*.import`) and confirm that
  `git status` shows only the `.import` files, `pivots.txt` and the rig map.
- [ ] T020 [US4] Upload the pieces and seam images to a new `warlord` folder in the owner's Google Drive art folder, and
  `warlord_layers.xcf` to its `source` folder. Add both to `docs/art-files.md`, extend its checksum command to cover
  `godot/art/warlord/`, name the Warlord in its "After a fresh clone" note, refresh `docs/art-files.sha256`, and
  add the entry to `docs/assets-log.md`.

**Checkpoint**: The art is approved, stored and ready to place.

---

## Phase 4: User Story 1 - The painted Warlord fights as before (Priority: P1) 🎯 MVP

**Goal**: The Warlord is painted and animated, with the fight unchanged.

**Independent Test**: Play the final encounter from the entrance to Stage Clear, hitting the Warlord between and during
its attacks, and compare it with M9c (quickstart 3 to 6 and 9).

### First moves, then the owner's second approval

- [ ] T021 [US1] Create `godot/world/boss_anim_source.gd` with the full table in
  [animation-source.md](contracts/animation-source.md), and `godot/world/warlord_visual.tres` with the fifteen clips by
  role and `glow_pieces` for "both upper arms, both forearms and the polearm". Then build the rig in a working copy,
  `godot/world/boss_wip.tscn`, so the game keeps its silhouette until T030. Point `godot/tools/rigs/warlord.json` at the
  copy (leave that change uncommitted until T030, or git would hold a path to a file it does not have), run the placing tool, and add `Look`, `Clips` (manual) and `EnemyAnimator` with `warlord_visual.tres` as its
  `config`, which it reads as soon as it is ready. Write the new body from [the rig contract](contracts/warlord-rig.md) as
  `godot/world/boss_body_wip.gd`, without the seams: source, pose, flash, mirroring, rim off, and the fade that starts
  half-way through `dying_progress()`. The `Body` polygon and `authored_size` stay 110×230. Remove the two empty flash
  values a headless save adds. Run the tool again: nothing changes.
- [ ] T022 [US1] Create `godot/tools/build_warlord_clips.gd`, copied from `build_grunt_clips.gd`: the joint
  table from the placed rig; tracks for the far forearm, the polearm, and the cloak's position and turn, which keep it
  on the shoulders; output `res://world/warlord_clips.tres`; and the far arm solved at every key from a grip point on
  the haft, reporting any hand "more than 3 px" off. Add three clips: `walk` (long, unhurried), `cleave_wind_up`
  (drawn wide and back, then hanging) and `charge_wind_up` ("polearm level from the first frame, sinking into a deep
  crouch", the tip within the 90 px limit in [the data model](data-model.md)), and the painted rest pose as a one-key
  `idle`, which missing clips fall back to until T024. Put the printed walk speed in `walk_reference_speed` in
  `godot/world/warlord_visual.tres`, and set the saved library on `Clips` in `godot/world/boss_wip.tscn`.
- [ ] T023 [US1] (owner) (gate) Show those three moves of `godot/world/boss_wip.tscn` in the stage beside the hero,
  facing both ways, with the ember glow, as pictures and a short recording (FR-021a). A script in the scratchpad opens
  `godot/stage.tscn` and sets the `Stage`'s `boss_scene` to the working copy before the boss encounter; the stage's own
  file is not edited. Repeat T022 until approved; a
  change of shape goes back to T012 and is approved again at T015 before its export. Record the date in
  `specs/017-m9d-the-ash-warlord/research.md`. **No other clip is made before this.**

### The other animations

- [ ] T024 [US1] Add the real `idle` (upright, slow breath), `shuffle` (small steps in the idle stance) and `back_off`
  (back-stepping at the walk's ground speed, polearm across the body) to `godot/tools/build_warlord_clips.gd`. Set
  `walk_min_speed` in `godot/world/warlord_visual.tres` "below the 90 px/s entry".
- [ ] T025 [US1] Add `cleave_strike` (the blade 205 px from the body's centre at its widest, which falls inside the
  active time) and `cleave_recovery` (low in front, hauled back) to `godot/tools/build_warlord_clips.gd`. Clips that
  follow each other meet, and the recovery ends in the idle stance.
- [ ] T026 [US1] Add `align` (small steps, knees bending, polearm only half lowered, because the facing is not locked
  yet), `run` (polearm level, its tip within the same 90 px limit) and `charge_stagger` (rocks, propped on the polearm, then straightens) to
  `godot/tools/build_warlord_clips.gd`. Put the printed run speed in `run_reference_speed` in
  `godot/world/warlord_visual.tres`.
- [ ] T027 [US1] Add `summon` (raised high in both hands, and held), `recoil` (starts bent back, returns to stance),
  `phase_shift` (pulls itself up, chest open, polearm low) and `dying` (knees give, sinks to them, head bows) to
  `godot/tools/build_warlord_clips.gd`. "`recoil` and `dying` start with bent knees." The builder saves fifteen clips
  and reports no foot and no far hand out of reach.
- [ ] T028 [P] [US1] Write `godot/world/warlord_cloak.gd` as in [the rig contract](contracts/warlord-rig.md): a damped,
  limited spring that turns the cloak's `Art` child, never the pivot, following the boss's velocity; still during the
  impact freeze and the cast. Attach it in `godot/world/boss_wip.tscn`.
- [ ] T029 [US1] Compare `cleave_wind_up`, `charge_wind_up`, `summon` and `phase_shift` filled solid black, side by side,
  and change poses in `godot/tools/build_warlord_clips.gd` until no two look alike (FR-010).
- [ ] T030 [US1] Swap in one step: replace `godot/world/boss.tscn` and `godot/world/boss_body.gd` with the working
  copies, keeping the scene's root name and the script's `.uid`; make the scene
  refer to `boss_body.gd`, not the `_wip` script, and reopen it to confirm; point `godot/tools/rigs/warlord.json` at `boss.tscn`;
  delete both `_wip` files. In the same commit remove `boss_phase_two_rim_color` and `boss_lean_degrees` from
  `godot/data/tuning.json`, `rust/src/tuning.rs` (with the `lean_angle` rule and their tests) and
  `rust/src/tuning_store.rs`.

### Checks

- [ ] T031 [US1] Write `godot/tools/checks/warlord_check.gd`, extending `grunt_check.gd` without changing it: the boss
  fight reached on the stage, a wait for a given `mode()`, what each mode should show, and the Warlord's own glow
  paths, under names of its own.
- [ ] T032 [P] [US1] Write `godot/tools/checks/warlord_clips.gd`: a picture of every clip at its widest pose, facing
  right and left, in phases one and two, into `specs/017-m9d-the-ash-warlord/screenshots/`, and the resting sizes of
  T013 measured on the placed rig (SC-011). Look at each picture: no gap, the far hand on the haft, the cloak on the
  shoulders (SC-002).
- [ ] T033 [P] [US1] Write `godot/tools/checks/warlord_motion.gd`: planted-foot drift at most 2 px in a steady entry,
  walk and back-off; the shuffle when moving only in depth; the run's pace fits the Charge today and after its speed is
  changed and reloaded; `velocity()` matches the positions, leaves knockback out and is zero once every hero has fallen; the cloak swings, settles and holds
  still in both freezes.
- [ ] T034 [P] [US1] Write `godot/tools/checks/warlord_states.gd`: every mode shows its clip, timed clips match
  `mode_progress()`, today and after phase times are changed and reloaded; the Cleave is widest while the blow can
  land; blows during an attack, the phase shift and the Summon change neither pose nor timing; a recoil during the
  Charge's stagger and a death in any mode start bent; the polearm is level and points at the run from the first frame
  of the Charge's wind-up, even when the back-off and line-up took no time; its tip is at most 90 px past
  the front of the hurtbox in the wind-up and the run; idle once every hero has fallen.
- [ ] T035 [P] [US1] Write `godot/tools/checks/warlord_flash.gd`: a hit sets the flash on all twelve pieces and it fades
  to 0; struck in a wind-up, the glow is hidden under the flash and is back on the first frame after it.
- [ ] T036 [US1] Run T002's script and `fight_trace.gd`, `boss_fight.gd` from `godot/tools/checks/` and compare with
  T001 and T002: boxes within 1 px, and the same damage, reach, speeds and timing.
- [ ] T037 [US1] (owner) Play the final encounter from the entrance to Stage Clear and judge the animations: upright,
  deliberate, never flailing. Adjust poses in `godot/tools/build_warlord_clips.gd` until they read well, and rerun T032
  to T036 after changes.

**Checkpoint**: The painted Warlord fights, with its ember glow already lit by the shared animator. Phase two has no
sign of its own until US3, so the branch is not ready to merge yet.

---

## Phase 5: User Story 3 - Phase two looks angrier, not about to strike (Priority: P1)

**Goal**: Crimson cracks and seams, lit from phase two on and never taken for a warning.

**Independent Test**: F12, then watch every phase-two action (quickstart 7). Before US2's playtest, because the owner
must judge the warnings with both glows in place.

- [ ] T038 [US3] Add to the `look` section in `rust/src/tuning.rs`, `rust/src/tuning_store.rs` and
  `godot/data/tuning.json`: `boss_seam_color` `#d81030` (a colour), `boss_seam_strength` 1.2 ("0 or more") and the
  optional `boss_seam_pulse` 0 ("0 to 0.5, optional, default 0"), with their tests. The pulse needs a rule of its own,
  because `fraction` accepts up to 1; test that 0.5 passes and 0.6 is rejected. Add the text field
  `boss_seam_note` to `godot/data/tuning.json` only, naming both colours and the rule that the crimson must stay clearly
  redder than `telegraph_glow_color` `#ff8a3c`. Confirm that F5 accepts the file.
- [ ] T039 [US3] Create `godot/world/warlord_seams.tres` (additive, unshaded) and `godot/world/warlord_seams.gd` as in
  [the rig contract](contracts/warlord-rig.md): `Seam` sprites made once the body is ready, under each listed piece's
  `Art`, with its offset; "phase one 0; in the phase shift the larger of the level now and `mode_progress()`; then 1;
  unchanged while dying"; hidden under the white flash; values read every step.
- [ ] T040 [US3] Add the `Seams` node with its images to `godot/world/boss.tscn`, and in `godot/world/boss_body.gd` call
  `show_level` after the pose and hide the seams with the glow during a flash. `godot/world/painted_look.gd` and
  `godot/world/silhouette.gd` are not edited.
- [ ] T041 [US3] Write `godot/tools/checks/warlord_seams.gd`: dark in phase one; nothing lit by a threshold crossed
  mid-attack until the attack is over; rising through the shift; steady at full in every later mode, facing either way,
  and after every hero has fallen; never lit when killed from phase one; new values shown after a reload. Extend
  `warlord_flash.gd` to the seams. Save a picture of a phase-two Cleave wind-up with crimson and orange side by side.
  Then run `warlord_clips.gd` again, because T032's phase-two pictures were taken before the seams existed, and look at
  each one for a seam out of place.
- [ ] T042 [US3] (owner) Judge that picture and the fight in phase two. Tune the seam values in
  `godot/data/tuning.json` (and the note with them) until the two glows cannot be confused. Then, for ten phase-two
  pictures, at least four of them of a wind-up, say whether an attack is coming: all ten right (SC-006). Record it in
  `specs/017-m9d-the-ash-warlord/research.md`.

**Checkpoint**: Both glows are in the game and cannot be confused.

---

## Phase 6: User Story 2 - Every attack can be seen coming (Priority: P1)

**Goal**: The Cleave and the Charge warn clearly, and the Summon is told by its pose alone.

**Independent Test**: Name ten wind-ups, then play from the stage start until the Warlord is beaten (quickstart 7, 8
and 10).

- [ ] T043 [P] [US2] Write `godot/tools/checks/warlord_glow.gd`: five pieces glow in the Cleave's and the Charge's
  wind-up and in no other mode, "the Summon and the phase shift included"; full strength by the tuned share, then held;
  0 on the first step the blow can land or the run begins; 0 at once on death and when the last hero falls; held through
  both freezes; follows changed wind-up times after a reload.
- [ ] T044 [P] [US2] Write `godot/tools/checks/warlord_record.gd` and record the warnings of the Cleave, the Charge and
  the Summon, in both phases and facing each way, with `--write-movie` to
  `specs/017-m9d-the-ash-warlord/screenshots/telegraphs.avi`. Also save a picture of a wind-up at each edge of the screen
  and of the Summon at the far side of the lane: body and arms still tell what is coming.
- [ ] T045 [US2] (owner) Name the attack before it lands or runs in ten wind-ups, at least three Cleaves and three
  Charges, and the Charge's direction every time (SC-004). Then play from the stage start: the Warlord beaten within six
  attempts, and every defeat fair (SC-005). If an attack could not be seen coming, change the pose first, then darken the
  paint (a change to the approved art: show it, then repeat T016, T019 and T020 for it), and never the fight's tuning. Changing the shared glow values needs
  the owner's explicit yes, a row in Complexity Tracking in `specs/017-m9d-the-ash-warlord/plan.md` and every grunt and
  brute check again (FR-013). Record the result in `specs/017-m9d-the-ash-warlord/research.md`.

**Checkpoint**: The Warlord is finished and playable.

---

## Phase 7: User Story 5 - One shared animator, and a game as fast as before (Priority: P2)

**Goal**: Everything else untouched, 60 fps.

**Independent Test**: The list of changed files, the existing checks and the frame rate (quickstart 9 and 11).

- [ ] T046 [US5] Confirm that `git diff --stat origin/main -- rust godot` lists only files in the plan's "Source Code"
  tree, and that no shared part changed beyond those in Complexity Tracking in
  `specs/017-m9d-the-ash-warlord/plan.md`. Anything else goes there with its reason, or is undone.
- [ ] T047 [US5] Run every check from M9c in `godot/tools/checks/` unedited; all pass, as in T003. Run `other_looks.gd`
  and compare with T001: the brute, the beast and the dummy match apart from torch flicker, camera shake and drop
  colours; the hero and the grunts match in `hero_trace.gd`, `fight_trace.gd` and `grunt_clips.gd`. The Warlord's
  pictures differ, as intended.
- [ ] T048 [P] [US5] Write `godot/tools/checks/warlord_fps.gd`: phase two, two summoned grunts, two heroes and a cast
  every five seconds, with the F1 overlay open, for one minute.
- [ ] T049 [US5] (owner) Run T048 on the UHD 630 with V-Sync on, in a visible window, with no other heavy program
  running: 60 fps. Record it in `specs/017-m9d-the-ash-warlord/research.md`.

**Checkpoint**: The beast's milestone can rely on the shared parts.

---

## Phase 8: Polish

- [ ] T050 [P] Write what differed from the recipe into `docs/art-bible.md` ("How the Ash Warlord was made"). Keep the
  live art bible in step if the owner agrees.
- [ ] T051 Run the Quality Gate: `cargo fmt --check`, `cargo build`, `cargo clippy` with no warnings, `cargo test`, and
  no GDScript errors or warnings from `godot/tools/checks/lsp_check.py`.
- [ ] T052 (owner) Export the release build and play the boss fight into phase two: art, both glows and clips work, and
  the export has no `godot/tools/` files.
- [ ] T053 Go through [quickstart.md](quickstart.md) and SC-001 to SC-016 in [spec.md](spec.md), and review against
  Principles I to VIII. Record the results in `specs/017-m9d-the-ash-warlord/research.md`.
- [ ] T054 Mark M9d done in `docs/project-brief.md` once the owner has accepted it.

---

## Dependencies & Execution Order

```text
Setup (T001–T003)
  └─ Foundational: getters and the split animator (T004–T011), proven at T011
       └─ US4 painting (T012–T020), gate at T015
            └─ US1 the Warlord fights (T021–T037), gate at T023, swap at T030
                 └─ US3 phase two (T038–T042)
                      └─ US2 the warnings (T043–T045)
                           └─ US5 unchanged and fast (T046–T049)
                                └─ Polish (T050–T054)
```

- **First gate, T015**: nothing after it starts without the owner's approval, not even code.
- **Second gate, T023**: no other clip is made before it. It completes US4's fourth scenario.
- US3 comes before US2, although the spec lists it after: the owner can only judge the warnings fairly with the
  crimson lit.
- T004 and T005 edit the same file, as do T022 and T024 to T027, so each group runs in order.
- T031 comes before every other Warlord check.
- If US2 changes anything, T046 and T047 run after it, as listed.

## Parallel Opportunities

- **Foundational**: T006 and T007 are separate files; they can go beside T004 and T005.
- **US1**: T028 beside the clips; T032 to T035 once T031 is done.
- **US2 with US5**: T043, T044 and T048 are separate files.
- Windowed checks share the tuning file, so write them in parallel but **run them one at a time**.

```text
# After T003:
T004 → T005, T006, T007        (Rust beside two GDScript files)
# After T031:
T032, T033, T034, T035         (one check script each)
# After T042:
T043, T044, T048               (one check script each)
```

## Implementation Strategy

1. **Baseline and the split**: Phases 1 and 2. Nothing looks different, and grunts and brutes prove it.
2. **The painting**: Phase 3, up to the owner's approval, then export.
3. **First moves**: T021 to T023. If the shape is wrong in motion, only three clips are lost.
4. **MVP**: the rest of US1. The silhouette stays in the game until the one-step swap at T030, so the game is playable
   throughout, and the ember glow comes with the config.
5. **Then** light phase two (US3), judge the warnings (US2), prove nothing else moved (US5), and polish.

Stop at any checkpoint to validate.
