---

description: "Task list for M9a The Painted Hero"
---

# Tasks: M9a The Painted Hero

**Input**: Design documents from `specs/014-m9a-the-painted-hero/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: Rust unit tests for the three new look values (defaults when absent, each bad value
rejected with its field named), written before the code and failing first. The rest is verified
by windowed check scripts (boxes against M8, flash, tint, F5, widest poses, the outline, frame
rate), by rerunning the M8, M7, M6b, M6a and arena check scripts, and by the owner's eye and play
([research.md R9](research.md), [quickstart.md](quickstart.md)).

**Organization**: Tasks are grouped by user story: US1 the painted hero fights as before, US2 two
heroes told apart, US3 the art pipeline (all P1), then US4 readable and fast (P2). The look
values, shaders, sprite support and the placing tool are foundational and are built and proven
on stand-in pieces before any painted art exists ([R10](research.md)). US3 comes before US1 in
the phase order: US1 swaps in the art US3 produces.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on unfinished tasks)
- **[Story]**: Which user story the task belongs to (US1–US4 from spec.md)
- **(owner)**: Needs the owner: an approval, a hand edit, a judgement by eye or play, or the
  UHD 630.
- **(gate)**: Nothing after it starts until the owner has given the recorded answer.

## Path Conventions

`rust/` (the crate), `godot/` (the project), `art/source/` (the owner's keeper, outside the
project). Run Rust commands from `rust/`. Pixel, look and timing checks need a windowed
1280×720 run, not `--headless`; the placing tool runs headless. Check scripts are `SceneTree`
scripts in the session scratchpad (`m9a/`), as in earlier milestones. GIMP work goes through the
gimp3-mcp tools; previews go to the scratchpad and are shown to the owner, never committed. Never
`cargo build` while a windowed check runs (M8 finding).

---

## Phase 1: Setup

**Purpose**: Files and git rules for art that will exist later.

- [ ] T001 Add `art/source/*.png` and `specs/*/screenshots/` to `.gitignore` (the keeper and check
  screenshots stay out of git, clarified); create `godot/art/hero/` and `godot/tools/rigs/`.
- [ ] T002 [P] Exclude `tools/*` from the Linux preset's export in `godot/export_presets.cfg` (the
  placing tool is not part of the game).

---

## Phase 2: Foundational (blocks every story)

**Purpose**: Everything the painted hero needs except the painting: look values, shaders, sprite
pieces in `Silhouette`, `HeroLook`, the placing tool, all proven on stand-in pieces.

**⚠️ CRITICAL**: The real art swap (US1) needs all of this.

### Look values (Rust, tests first)

- [ ] T003 Write failing tests in `rust/src/tuning.rs` for the three optional look values
  ([contract](contracts/tuning-data.md)): absent → `tint_color` white, `tint_strength` 0,
  `hero_world_rim` 0; present → read back; rejected with the field named:
  `look.players[i].tint_strength` outside "0 to 1", `look.hero_world_rim` below "0 or more",
  `look.players[i].tint_color` not a colour.
- [ ] T004 Implement them in `rust/src/tuning.rs`: key constants, raw fields (optional), checks,
  `PlayerLook.tint_color` and `tint_strength`, `LookTuning.hero_world_rim`, `for_tests` values;
  make T003 pass. No other section changes.
- [ ] T005 Add `#[func]` getters `player_tint_color(index)`, `player_tint_strength(index)` and
  `hero_world_rim()` to `rust/src/tuning_store.rs`, with defaults when no tuning is loaded, as
  `player_rim_color`.
- [ ] T006 Add the values to `godot/data/tuning.json`: `look.hero_world_rim: 0`; player 1
  `tint_color "#ffffff"`, `tint_strength 0`; player 2 `tint_color "#5a8fd8"`, `tint_strength 0.8`.
  Run `cargo fmt --check`, `cargo clippy` (0 warnings), `cargo test`.

### Shaders and scripts

- [ ] T007 [P] Write `godot/world/painted_piece.gdshader` per the
  [look contract](contracts/hero-look.md): `render_mode unshaded`; material `mask`; instance
  `flash_amount`, `tint_color`, `tint_strength`; texture × vertex colour, then the masked
  luminance-keeping recolour by `mask × tint_strength`, then the flash toward bone (the colour in
  `flash.gdshader`). Comment it as `flash.gdshader` is.
- [ ] T008 [P] Write `godot/world/rim_fill.gdshader`: the texture's alpha in the vertex colour.
- [ ] T009 Extend `godot/world/silhouette.gd`: collect `Sprite2D` pieces as well as `Polygon2D`, in
  tree order; recolour only `Polygon2D`s; a `Sprite2D` piece's rim copy is a `Sprite2D` with its
  texture, `offset`, `centered = false` and a `rim_fill` material, placed as today; hide `Rim`
  when the rim width is 0. Enemies, the dummy, the boss and the beast must look exactly as at M8.
- [ ] T010 [P] Write `godot/world/hero_look.gd` (`class_name HeroLook`, child of the hero's
  `Body`): collect every `Art` sprite under `Shape`; each frame set `tint_color` and
  `tint_strength` instance uniforms from `Tuning` for the hero's player index; `set_flash(amount)`
  sets `flash_amount` on every piece. No game state.
- [ ] T011 Change `godot/world/hero_body.gd`: `_rim_width()` returns `Tuning.hero_world_rim()`;
  the flash goes to `HeroLook.set_flash` (override the flash setter of `godot/world/hit_flash.gd`,
  making it overridable there without changing enemies); rim copies keep the player's `rim_color`
  and `weapon_tint`; lift, blink, fade and facing unchanged.

### The placing tool

- [ ] T012 [P] Write `godot/tools/rigs/hero.json` per the
  [art files contract](contracts/art-files.md): scene, art folder, prefix `hero`,
  `authored_height` 96, the hip key track, and for each of the nine pieces its pivot path, parent
  piece and `rest_direction` (and `copy_of` for the three far pieces), read from the M5b pieces in
  `godot/world/hero.tscn` ([R2](research.md)).
- [ ] T013 Write `godot/tools/apply_cutout_art.gd` (headless `SceneTree` script) per
  [R4](research.md) and the contract: read the rig map and `pivots.txt` (stop with the name on a
  missing or unknown piece); `s = authored_height / figure_height`; per piece turn the pivot→end
  bone onto `rest_direction`, set `Art` (`Sprite2D`, `centered = false`, linear filter) texture,
  `offset = −pivot`, rotation and `scale = s`, create the piece's `painted_piece` material with its
  mask inside the scene (not local to each scene), reusing it if already there; convert pieces'
  pivots from `Polygon2D` to `Node2D` keeping name, transform and children; remove `Cape`,
  `TorsoPiece`, `Helm`, `HornBack`, `HornFront`, `AxeHaft`, `AxeHead`; order children so the draw
  order is far leg, near leg, far arm, torso, head, near upper arm, axe, near forearm
  ([R3](research.md)); set child pivot positions from the pivots' places in the figure turned by
  the parent's rest angle, far pieces at their M5b offset from their near piece; shift every clip's
  `Shape/Hips:position` keys by the hip-height change; add `HeroLook` under `Body` if missing;
  print each change; save only if no error.
- [ ] T014 Prove the tool on stand-ins: render each M5b piece of the hero to a PNG at twice size
  (a scratchpad script), write a stand-in `pivots.txt` and blank masks into a temporary
  `godot/art/_standin/`, import them (`godot --headless --path godot --import`), run the tool
  against a temporary copy of `hero.tscn` with a stand-in rig
  map, and check in a windowed run that the stand-in hero matches the M8 silhouette's pose in
  every clip (pieces within 1 px of their M8 places at sampled frames), the flash covers every
  piece, and a test tint shows only where a test mask is white. Then delete the stand-ins and the
  copy. Record the result in `research.md`.

**Checkpoint**: The code is ready for painted art; the game still plays and looks as at M8.

---

## Phase 3: User Story 3 - The art pipeline, proven on one character (Priority: P1)

**Goal**: Nine painted pieces, their masks and `pivots.txt` in `godot/art/hero/`, from the
owner's keeper, with the cut lines approved before export and every hand step recorded.

**Independent Test**: The folder holds exactly nine pieces, nine masks and `pivots.txt`; the
reassembled preview shows no gaps; the assets log lists everything; no source image is in git
(quickstart 1, 2, 12).

- [ ] T015 [US3] Check `art/source/hero_source.png` and `art/source/hero_source.txt` exist; if
  not, stop and ask the owner to generate the keeper with the art bible's prompt.
- [ ] T016 [US3] (owner) Confirm the keeper passes all seven "Pick the keeper" checks in
  `docs/art-bible.md`; record the answer in `research.md`.
- [ ] T017 [US3] Pass 1 in GIMP over MCP ([R1](research.md)): open the keeper, remove the
  background to full transparency with slightly feathered edges, and draw every piece's proposed
  cut line (head, torso, near upper arm, near forearm with fist, near leg, axe; the far pieces are
  copies) in a bright colour, labelled, on one preview image in the scratchpad. Export nothing.
  Show the preview to the owner.
- [ ] T018 [US3] (owner) (gate) Approve or correct the cut lines; redo T017's preview until
  approved. Record the approval (and any corrections) in `research.md`. No later art task starts
  before this.
- [ ] T019 [US3] Pass 2 in GIMP over MCP: each piece on its own layer, extended about 10% past its
  joint from the image beyond the cut; the axe cut off at the fist with its haft continued through
  the fist's area; the far upper arm, far forearm and far leg from copies of the near ones, about
  30% darker and a little cooler; all layers scaled together so the figure is 192 px tall; export
  the nine `hero_<piece>.png` as transparent sRGB PNGs into `godot/art/hero/`.
- [ ] T020 [US3] Write `godot/art/hero/pivots.txt` per the [contract](contracts/art-files.md):
  `figure_height 192` and one line per piece with its pivot, end and origin; show the owner a
  reassembled preview of the nine pieces in the source pose (scratchpad).
- [ ] T021 [US3] Make the nine masks in GIMP over MCP: `godot/art/hero/hero_<piece>_mask.png`,
  each the size of its piece, greyscale, white on cloth, fur trim and painted rim light, black
  elsewhere; show the owner the masks over their pieces.
- [ ] T022 [US3] (owner) Touch up joint seams in the pieces by hand (Krita or GIMP), keeping their
  size and pivots; tell the agent when done.
- [ ] T023 [US3] Set the import of every PNG in `godot/art/hero/` to lossless
  (`compress/mode=0`), no mipmaps; reimport; commit the `.import` files with the PNGs. Confirm the
  folder holds only the nine pieces, nine masks and `pivots.txt`.
- [ ] T024 [P] [US3] Add the keeper's row to `docs/assets-log.md` ([data model](data-model.md)):
  the source image and the nine pieces and masks, the tool and model version, the date, the
  prompt pointer `art/source/hero_source.txt`, the tool's terms for generated images with a link
  (the owner names the tool; checked that day), the edits and any hand steps, where used.
- [ ] T025 [US3] For each step of T017–T021 the agent could not do well enough and the owner did by
  hand: record it in `research.md` ("Found while implementing": step, why, rough time). Leave
  `docs/art-bible.md` for T040.

**Checkpoint**: The art is ready to swap in.

---

## Phase 4: User Story 1 - The painted hero fights as before (Priority: P1) 🎯 MVP

**Goal**: The painted hero in every animation, solo, on foot and mounted, with M8's boxes,
timing and fight, no seams, flashing whole.

**Independent Test**: Play the stage solo through encounter 3, ride, cast, take hits, die; F2's
boxes match M8 (quickstart 3–7, 9).

- [ ] T026 [US1] Import the art (`godot --headless --path godot --import`), then run
  `godot/tools/apply_cutout_art.gd` with `res://tools/rigs/hero.json` on
  `godot/world/hero.tscn`; review the scene diff (only `Art` sprites, pivot types, joint
  positions, the removed decorative pieces, `HeroLook`, and shifted `Shape/Hips:position` keys).
- [ ] T027 [US1] Check script (scratchpad `m9a/`): no `Polygon2D` under the hero's `Shape`; each
  of the nine pivots has one `Art` with a texture and a `painted_piece` material; every clip plays;
  the feet stay on the ground line in every clip (hip shift right).
- [ ] T028 [US1] Check script: F2's boxes against M8 to within 1 px (hurtbox standing, attack box
  during a swing, mounted hurtbox and the sweep box), and a scripted fight on the M8 tuning file
  gives the same damage, reach, speeds and phase timings as at M8 (SC-003, SC-004).
- [ ] T029 [US1] Check script: a hit sets `flash_amount` to 1 on all nine pieces and back to 0
  (SC-007).
- [ ] T030 [US1] Check script: sample every clip across its length, keep the widest pose (largest
  painted bounds), and save screenshots facing right and left to
  `specs/014-m9a-the-painted-hero/screenshots/` (git-ignored).
- [ ] T031 [US1] Where a widest pose shows a gap, fix it by more overlap in that piece (back to
  T019/T022 for that piece) rather than limiting the motion; rerun T026 and T030.
- [ ] T032 [US1] (owner) Look at the screenshots and play solo (quickstart 4–5, 7, 9): no seam at
  the neck, shoulders, elbows, hips or axe grip in any pose, facing either way; the flash covers
  the whole hero; the boxes fit.
- [ ] T033 [US1] (owner) Facing left (quickstart 6): judge by eye; if it looks wrong, raise
  `look.hero_world_rim` with F5 until it looks right and keep that value in
  `godot/data/tuning.json`; record the verdict in `research.md`.

**Checkpoint**: The painted hero plays solo exactly as the silhouette did.

---

## Phase 5: User Story 2 - Two heroes told apart at a glance (Priority: P1)

**Goal**: Player 2's hero shows the blue tint on cloth, fur trim and painted rim, retunable with F5.

**Independent Test**: Join player 2; side by side and in encounter 3 each hero is recognisable;
an F5 change applies and a bad value is rejected (quickstart 8).

- [ ] T034 [US2] Check script: with player 2 joined, its nine pieces carry `tint_strength` 0.8 and
  player 1's carry 0, in idle, mounted, hit, casting and fallen; screenshots of both side by side
  saved to `screenshots/`.
- [ ] T035 [US2] Check script: change `look.players[1].tint_strength` and `tint_color` in a
  backed-up `godot/data/tuning.json`, reload: the new values reach the pieces within a frame;
  `tint_strength` 2, `hero_world_rim` −1 and a bad `tint_color` are each rejected with the
  field named and the previous look kept; restore the file (SC-006).
- [ ] T036 [US2] (owner) Co-op by eye (quickstart 8): player 2's cloth, fur and rim are blue,
  skin, metal and leather match player 1's; retune the tint with F5 if wanted and keep the values
  in `godot/data/tuning.json`.

**Checkpoint**: Co-op works with the painted hero.

---

## Phase 6: User Story 4 - Still readable, still fast (Priority: P2)

**Goal**: The painted heroes stand out at dusk, read as an outline, and the game holds 60 fps.

**Independent Test**: Quickstart 10–11.

- [ ] T037 [US4] Check script: in encounter 3 with both heroes, save a screenshot, and one with each
  hero's `Body.modulate` black (the outline), to `screenshots/`.
- [ ] T038 [US4] Frame-rate probe (the M8 probe adapted): two painted heroes, encounter 3 with its
  beast rider and the two-player extras, a cast, F1 open, 30 s; record the result in `research.md`.
- [ ] T039 [US4] (owner) Look at the screenshots and play encounter 3 in co-op on the UHD 630 for a
  minute with a cast (quickstart 10–11): each hero stands out, the outline shows the horns, axe
  and stance, 60 fps; record the result in `research.md`.

---

## Phase 7: Polish & cross-cutting

- [ ] T040 Write every hand step from T025 into `docs/art-bible.md` so the recipe reads as it was
  done; if none, note in `research.md` that the recipe ran as written (FR-015a, SC-012).
- [ ] T041 Rerun every check: the M9a scripts, M8's (`m8/`), M7's, M6b's, the M6a stage scripts and
  the arena suite; 0 panics and 0 script errors in every log. Adapt a stale check only where it
  depended on the hero's Polygon2D pieces, and record each adaptation.
- [ ] T042 Quality Gate: `cargo fmt --check`, `cargo build`, `cargo clippy` 0 warnings,
  `cargo test`; 0 GDScript warnings in every changed script (language server); `git status` shows
  no PNG under `art/source/` or `screenshots/`.
- [ ] T043 Rebuild the release export: it runs cleanly, the painted hero and player 2's tint show,
  `tools/` is not in the export, F1–F12 and Shift+F3 do nothing.
- [ ] T044 (owner) Play the release build solo and in co-op: the painted hero plays as before.
- [ ] T045 Fill "Found while implementing" in `research.md`.
- [ ] T046 After the merge: update `docs/project-brief.md` and the live brief (M9a done, what was
  learned about the recipe, M9b next); commit by logical change.

---

## Dependencies & Execution Order

- **Setup (T001–T002)** → **Foundational (T003–T014)** → **US3 (T015–T025)** → **US1 (T026–T033)**
  → **US2 (T034–T036)** and **US4 (T037–T039)** → **Polish (T040–T046)**.
- T003 before T004 (tests first); T004 → T005 → T006.
- T007, T008 before T009; T010 before T011; T012 before T013; T009–T013 before T014.
- **T018 is a gate**: T019–T025 wait for the owner's recorded approval.
- T022 (owner touch-up) before T023; T019–T023 before T026.
- US2 and US4 need US1's swap (T026); they can run side by side.
- T031 loops back to T019/T022 for one piece at a time.

### Parallel opportunities

- T001 and T002; T007, T008, T010 and T012 (different files); T003 alongside T007–T012.
- T024 (assets log) alongside T023.
- T034–T035 and T037–T038 once T026 is done.

## Implementation Strategy

1. **Code first** (Phases 1–2): build and prove everything on stand-ins while the owner makes the
   keeper; commit at the checkpoint when the owner asks.
2. **Art** (Phase 3) with the approval gate; commit the pieces, masks, pivots and log.
3. **MVP = US1** (Phase 4): the painted hero solo; the owner's seam and facing checks.
4. **Co-op and checks** (Phases 5–6), then **polish** (Phase 7).
5. Commit at each checkpoint when the owner asks; push only when asked.
