---

description: "Task list for M9c The Brute"
---

# Tasks: M9c The Brute

**Input**: Design documents from `specs/016-m9c-the-brute/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/brute-rig.md](contracts/brute-rig.md),
[quickstart.md](quickstart.md)

**Tests**: The plan asks for a brute version of each grunt check, in `godot/tools/checks/`. They need the
finished rig, so they follow the clips. No Rust test is added, because no Rust changes.

**Organization**: By user story. US3, the painting, comes first because every other story needs its pieces.
Then US1 (the brute fights), US2 (the telegraph) and US4 (nothing shared changed, still fast).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on unfinished tasks)
- **[Story]**: The user story it belongs to (US1–US4 from spec.md)
- **(owner)**: Needs the owner: an approval, a judgement by eye or play, or the UHD 630
- **(gate)**: No later task starts until the owner's answer is recorded

## Path Conventions

Paths are from the repository root. Checks run in a visible 1280×720 window, never `--headless`; the placing
tool and the clip builder run headless. Images, previews, screenshots and recordings are never committed. A
`-s` script must not name a class that uses an autoload; call its methods by name.

**Not edited in any task**, but for the one exception in T027: `rust/`, `godot/data/tuning.json`, `godot/tools/apply_cutout_art.gd`,
`godot/tools/build_grunt_clips.gd`, every existing script and `.tres` in `godot/world/`, and every existing
check. If one must change, stop and record it first in Complexity Tracking in [plan.md](plan.md), keep the
grunt identical, and run every grunt check again.

---

## Phase 1: Setup

**Purpose**: M9b's behaviour on record before anything changes.

- [X] T001 Run `fight_trace.gd`, `arena_boxes.gd` and `other_looks.gd` from `godot/tools/checks/` on the
  current code with `--fixed-fps 60 --disable-vsync`, and save their output and pictures outside the
  repository as the M9b baseline. First run `git fetch` and confirm that
  `git diff --stat origin/main -- rust godot` is empty (the local `main` may be out of date).
- [X] T002 Run every other check in `godot/tools/checks/` unedited, except the ones that only save pictures
  or recordings, and note each result in `specs/016-m9c-the-brute/research.md`, so a later failure is known
  to be new.

**Checkpoint**: There is a baseline to compare with.

---

## Phase 2: Foundational

No tasks. M9b already built the shared rig, animator, look, glow and placing tool.

---

## Phase 3: User Story 3 - The brute is painted to the owner's approval (Priority: P1)

**Goal**: Eleven approved pieces in `godot/art/brute/`, stored in Google Drive and logged.

**Independent Test**: The approval is dated before the first export; the reassembled preview has no gaps;
`git ls-files '*.png' '*.xcf'` lists nothing new (quickstart 1 and 10).

- [X] T003 [US3] Pass 1 in GIMP over MCP, following "The brute (M9c)" in `docs/art-bible.md`, with the pieces
  in `godot/art/hero/` and `godot/art/grunt/` open as style references. Strict side view facing right, in the
  brief's resting pose, one layer per piece: `head`, `torso`, `arm_upper_near`, `arm_lower_near`,
  `arm_upper_far`, `arm_lower_far`, `thigh_near`, `shin_near`, `thigh_far`, `shin_far`, `club`. Figure 240 to
  260 px tall in art pixels; paint each piece past its joints, with a round disc at each knee and elbow. No
  orange or red on the near arm or the club. Save the layers as `art/source/brute_layers.xcf`. Export no piece.
- [X] T004 [US3] Show the owner, from the scratchpad: the brute beside the hero and a grunt at one scale; all
  three filled solid black; a rough wind-up with the near arm and the club raised behind the shoulder and
  tinted ember orange. Report, in game pixels measured on painted pixels: the height ("120 to 130"), the
  body, which is the head and the torso below the shoulder armour's lower edge ("at least 48 wide, and inside the
  box, `x` from −36 to 36"), the arms and the torso from that edge up ("inside `x` from −44 to 44"), the height of
  that edge, and the club's reach at full stretch (about 110 from the body's centre).
- [X] T005 [US3] (owner) (gate) Approve the painting or ask for changes; repeat T003 and T004 until approved.
  Write the date, the measurements and any corrections into `specs/016-m9c-the-brute/research.md`. **No later
  task starts before this.**
- [X] T006 [US3] Pass 2 in GIMP: make sure every piece continues past its joint and the club's grip runs
  through the fist; export the eleven `brute_<piece>.png` files to `godot/art/brute/` as transparent sRGB, no
  colour profile, at one shared scale. No masks.
- [X] T007 [US3] Write `godot/art/brute/pivots.txt` (format in
  `specs/014-m9a-the-painted-hero/contracts/art-files.md`; "every piece has one line") and
  `godot/tools/rigs/brute.json` with the keys and values in [the rig contract](contracts/brute-rig.md): the
  approved `authored_height`, the seven silhouette polygons under `remove`, the pivots and parents in
  [the data model](data-model.md), each `rest_direction` the painted bone's own, and the draw order of the
  approved painting.
- [X] T008 [US3] (owner) Show the reassembled preview made from the exported files and `pivots.txt`, at rest
  and with every joint turned 40° both ways. Fix any gap before going on.
- [X] T009 [US3] Import the pieces (lossless, no mipmaps, as in `godot/art/grunt/*.import`) and confirm that
  `git status` shows only the `.import` files, `pivots.txt` and the rig map.
- [X] T010 [US3] Upload the eleven pieces to a new `brute` folder in the owner's Google Drive art folder, and
  `brute_layers.xcf` to its `source` folder. Add both to `docs/art-files.md`, extend its checksum command to
  cover `godot/art/brute/`, refresh `docs/art-files.sha256`, and add the entry to `docs/assets-log.md`.

**Checkpoint**: The art is approved, stored and ready to place.

---

## Phase 4: User Story 1 - The painted brute fights as before (Priority: P1) 🎯 MVP

**Goal**: Every brute is painted and animated, with play unchanged.

**Independent Test**: Play from the start through encounter 3; brutes wait, strike, are hit, are knocked down
and die, and the fight matches M9b (quickstart 2, 3, 4, 6).

- [X] T011 [US1] Build the painted rig in a working copy, `godot/world/brute_wip.tscn` (never committed), so the
  game keeps its silhouette brute until T017. Point `godot/tools/rigs/brute.json` at the copy, run the placing
  tool, set the body script to `painted_enemy_body.gd`, and add `Clips` (manual) and `EnemyAnimator`. The
  `Body` polygon, `authored_size` and `HealthBar` (`body_height` 140) stay as they are. Remove the two empty
  flash values a headless save adds. Run the tool again: nothing changes.
- [X] T012 [US1] Create `godot/world/brute_visual.tres` per [the data model](data-model.md): the eleven clips by
  role, "no `ride`, no `ride_sweep`", `walk_min_speed` 60, and `glow_pieces` with the pivots of
  `arm_upper_near`, `arm_lower_near` and `club`. Set it as the `config` of `EnemyAnimator` in
  `godot/world/brute_wip.tscn`.
- [X] T013 [US1] Copy `godot/tools/build_grunt_clips.gd` to `godot/tools/build_brute_clips.gd` and make it the
  brute's: the joint table from the placed rig, the tracks in [the rig contract](contracts/brute-rig.md)
  (`Club` for `Blade`, `ArmFar/ForearmFar` added, the leg indexes moved to match), output
  `res://world/brute_clips.tres`, no riding clips, and its doc comment. Start with `idle` (slack, deep slow
  breaths), `waiting` (feet planted, a slow sway of the whole bulk) and `walk` (short, heavy, dipping steps;
  planted foot moving back at about 100 px/s). Put the printed speed in `walk_reference_speed` in
  `godot/world/brute_visual.tres`, set the saved `brute_clips.tres` as the library of `Clips` in
  `godot/world/brute_wip.tscn`, and confirm that the working copy plays `walk`.
- [X] T014 [US1] Add the attack poses to `godot/tools/build_brute_clips.gd`: `wind_up` ("the club behind and above
  the shoulder from half-way on", then a slow last draw that hangs), `strike` (overhead; "widest a quarter of
  the way through") and `recovery` (the club stays down for about the first half, then is dragged back; ends
  in the ready pose).
- [X] T015 [US1] Add `hit_stun` to `godot/tools/build_brute_clips.gd`: "starts at its strongest pose; both feet
  stay planted", one swing back, settled by the end. It lasts 0.1 s, after a 0.06 s freeze on its first pose
  ([research R5](research.md)).
- [X] T016 [US1] Add `knocked_down` (a stiff fall with one small bounce, lying still, a heave up on both arms),
  `knocked_again` (the same, starting on the ground), `dying` (starts in a low crouch, then buckles and
  topples) and `dying_lying` to `godot/tools/build_brute_clips.gd`, and set `rise_from` in
  `godot/world/brute_visual.tres`. The builder saves eleven clips and reports no foot out of reach.
- [X] T017 [US1] Swap in one step: replace `godot/world/brute.tscn` with the working copy, keeping its scene name
  and `kind = "Brute"`, point `godot/tools/rigs/brute.json` at `brute.tscn`, and delete `brute_wip.tscn`.
- [X] T018 [US1] Write `godot/tools/checks/brute_check.gd`, extending `grunt_check.gd` without changing it: a brute
  to fight and the brute's own glow paths, under names of its own because a parent's constants cannot be
  replaced.
- [X] T019 [P] [US1] Write `godot/tools/checks/brute_clips.gd`: a picture of every clip at its widest pose, facing
  right and left, into `specs/016-m9c-the-brute/screenshots/`, and the resting sizes of T004 measured on the
  placed rig's painted pixels (SC-009). Look at each picture and fix any gap.
- [X] T020 [P] [US1] Write `godot/tools/checks/brute_motion.gd`: planted-foot drift at most 2 px in a steady walk;
  backwards steps when backing off; the shuffle when drifting or moving only in depth; no stride when slid by a
  blow; waiting brutes not in step; idle after the run ends.
- [X] T021 [P] [US1] Write `godot/tools/checks/brute_states.gd`: each state shows its clip and timed clips match
  the rules' progress, at today's tuning and after phase times are changed and reloaded; the widest reach falls
  while the blow can land; a brute struck in its wind-up, strike and recovery keeps its pose and timing; a
  second spell does not replay the fall; killed while down stays down; after `rise_from` neither snaps flat;
  both freezes hold the pose; the same in Ashen Stand, for an extra co-op brute and for one sent with F7.
- [X] T022 [P] [US1] Write `godot/tools/checks/brute_flash.gd`: a hit sets the flash on all eleven pieces and it
  fades to 0; another brute does not flash; struck in its wind-up, the glow is hidden under the flash and is
  back on the first frame after it.
- [X] T023 [US1] Run `fight_trace.gd` and `arena_boxes.gd` from `godot/tools/checks/` and compare with T001: brute
  boxes within 1 px, and the same damage, reach, speeds and timing.
- [X] T024 [US1] (owner) Play from the start through encounter 3 and judge the animations: heavier and slower than
  the grunt, a shudder when hit while waiting. Adjust the poses in `godot/tools/build_brute_clips.gd` until they
  read well, and rerun T019 to T022 after changes.

**Checkpoint**: The painted brute fights, with its glow already lit by the shared animator.

---

## Phase 5: User Story 2 - Every brute blow can be seen coming (Priority: P1)

**Goal**: The raised club and the glow warn clearly, in a crowd and under blows.

**Independent Test**: Name the attacker in mixed waves, then play three full runs (quickstart 5 and 8).

- [X] T025 [P] [US2] Write `godot/tools/checks/brute_glow.gd`: three pieces glow; full strength by the tuned share of
  the wind-up, then held; 0 on the first step the blow can land; 0 at once when knocked down or killed; off when
  the last hero falls; held through both freezes; follows a changed wind-up time after a reload; two brutes each
  show their own.
- [X] T026 [P] [US2] Write `godot/tools/checks/brute_crowd.gd`, a scripted mixed wave with at least two brutes and
  four grunts, and record it with `--write-movie` to `specs/016-m9c-the-brute/screenshots/crowd.avi`.
  Also save a picture of a brute in full wind-up as close to each edge of the screen as it attacks from: "enough of
  its body and glow to be noticed".
- [X] T027 [US2] (owner) In mixed waves, name the attacking enemy and its kind before the strike lands, in ten
  wind-ups, at least five of them by brutes. Then play three runs from the stage start and judge every hit taken
  from a brute. If one could not be seen coming, change the pose first, then darken the paint (a change to the
  approved art, so show it), and never the fight's tuning ([research R6](research.md)). Only if both fail, ask the
  owner for an explicit yes to change the shared glow values in `godot/data/tuning.json`: that changes the grunt's
  look too, so show both, record it in Complexity Tracking in `specs/016-m9c-the-brute/plan.md`, and run the
  grunt's checks again. Judge the picture from T026 of a brute winding up at the screen's edge as well. Record the result in `specs/016-m9c-the-brute/research.md`.

**Checkpoint**: The brute is finished and playable.

---

## Phase 6: User Story 4 - The shared enemy parts hold up, and the game stays fast (Priority: P2)

**Goal**: M9b's promise proven, everything else untouched, 60 fps.

**Independent Test**: The list of changed files, the existing checks and the frame rate (quickstart 7 and 9).

- [X] T028 [US4] Confirm that `git diff --stat origin/main -- rust godot` lists only files in the plan's "Source Code"
  tree, and that no existing shared script, material, tool or check is among them. Anything else goes into
  Complexity Tracking in `specs/016-m9c-the-brute/plan.md` with its reason, or is undone.
- [X] T029 [US4] Run every existing check in `godot/tools/checks/` unedited; all pass, as in T002. Run
  `other_looks.gd` and compare with T001: the Warlord, the beast and the dummy match apart from torch flicker,
  camera shake and drop colours. The brute's pictures differ, as intended.
- [X] T030 [P] [US4] Write `godot/tools/checks/brute_fps.gd`: six grunts and four brutes, two heroes, the beast and a
  cast every five seconds, with the F1 overlay open, for one minute.
- [ ] T031 [US4] (owner) Run T030 on the UHD 630 with V-Sync on, in a visible window: 60 fps. Record it in
  `specs/016-m9c-the-brute/research.md`.

**Checkpoint**: The Warlord's milestone can rely on the shared parts.

---

## Phase 7: Polish

- [X] T032 [P] Write what differed from the recipe into `docs/art-bible.md` ("How the brute was made"). Keep the live art bible in step if the owner agrees.
- [X] T033 Run the Quality Gate: `cargo fmt --check`, `cargo build`, `cargo clippy` with no warnings, `cargo test`,
  and no GDScript errors or warnings from `godot/tools/checks/lsp_check.py`.
- [ ] T034 (owner) Export the release build and play a wave with a brute: art, glow and clips work, and the export
  has no `tools/` files.
- [ ] T035 Go through [quickstart.md](quickstart.md) and SC-001 to SC-014 in [spec.md](spec.md), and review against
  Principles I to VIII. Record the results in `specs/016-m9c-the-brute/research.md`.
- [ ] T036 Mark M9c done in `docs/project-brief.md` once the owner has accepted it.

---

## Dependencies & Execution Order

```text
Setup (T001–T002)
  └─ US3 painting (T003–T010), gate at T005
       └─ US1 the brute fights (T011–T024), swap at T017
            ├─ US2 telegraph (T025–T027)
            └─ US4 shared and fast (T028–T031; T028 and T029 again if US2 changes anything)
                 └─ Polish (T032–T036)
```

- **The gate**: nothing after T005 starts without the owner's approval, not even code.
- T013 to T016 edit the same builder, so they run one after another.
- T018 comes before every other brute check except `brute_clips.gd`, which stands alone.

## Parallel Opportunities

- **US1**: T019 to T022 are separate files, once T017 and T018 are done.
- **US2 with US4**: T025, T026 and T030 are separate files and can be written together.
- Windowed checks share the tuning file, so write them in parallel but **run them one at a time**.

```text
# After T018:
T019, T020, T021, T022     (one check script each)
# After T024:
T025, T026, T030           (one check script each)
```

## Implementation Strategy

1. **Baseline**: Phase 1. The game is not touched.
2. **The painting**: Phase 3, up to the owner's approval, then export.
3. **MVP**: US1. The silhouette brute stays in the game until the one-step swap at T017, so the game is playable
   throughout. The glow comes with the config, so the brute never fights without a telegraph.
4. **Then** judge the telegraph (US2), prove nothing else moved (US4), and polish.

Stop at any checkpoint to validate.
