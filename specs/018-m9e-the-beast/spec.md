# Feature Specification: M9e The Beast

**Feature Branch**: `feat/m9e-the-beast`

**Created**: 2026-12-17

**Status**: Draft

**Input**: User description: "feat/m9e-the-beast: The beast becomes a painted, animated creature that heroes
and grunts visibly ride, completing the painted cast." (full description, pipeline steps, acceptance checks
and out-of-scope list as given by the owner in the `/speckit-specify` request; the beast's brief is "The
beast (M9e)" in `docs/art-bible.md`)

> **Note on technology and tool names.** A few requirements below name file locations, the shared painted
> parts and the in-game checks. These are the owner's own pipeline and acceptance checks 8, 11 and 12, and
> constitution Principles III, IV and VI, not choices made by this spec. Every *how* is left to the plan.

## Clarifications

### Session 2026-12-17

- Q: Do you want to see the beast moving in the game with riders on it before the rest of its animations
  are made? → A: Yes, a second approval: the walk under a grunt and under a hero, and the sweep's wind-up,
  in the game with riders seated; the other animations wait for it.
- Q: Under a hero the beast moves at 380 px a second, more than twice the grunt's 170. Should it use one walk
  played faster, or a separate run with a different gait? → A: A separate run: the beast walks under a grunt
  and runs under a hero, each keeping pace with its own speed.
- Q: When a grunt on the beast winds up a sweep, should its own arm and blade keep glowing as well as the
  tail, or should only the tail glow? → A: Both: the grunt's arm and blade glow as today, and the tail glows
  too.

### Session 2026-12-25

- Q: Moving only up or down the lane, a striding beast's planted feet slide about 59 px a step. Should it
  step in place there, as the grunts and brutes do, or keep striding and accept the slide? → A: Step in
  place when moving only up or down the lane.

### Session 2026-12-27

- Q: At the screen's edge the beast keeps its rider 100 px in, so a potion an enemy left by the edge cannot
  be reached while riding. Should riding over a potion collect it, should potions drop clear of the edge,
  or should the beast go partly off screen? → A: Riding over a potion collects it: a rider reaches potions
  with the beast's body as well as its own.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A grunt rides in on the painted beast (Priority: P1)

In the third encounter a grunt rides in on a painted, low-slung reptile: a heavy head on a thick neck, bone
spines, bird-like hind legs and a long, heavy tail. It strides with a heavy, rolling gait that matches its
speed, and its tail swings slightly as it walks. The grunt sits on a crude leather saddle. When the grunt
attacks, the beast plants its feet, curls its tail back with an ember glow along it, then whips it round in a
wide arc and settles. The fight is the one the owner knows from M8.

**Why this priority**: This is the milestone. The beast is the game's namesake and the last silhouette.

**Independent Test**: Play the third encounter from the beast's entry until the grunt is knocked off, letting
it sweep several times, and compare with M9d.

**Acceptance Scenarios**:

1. **Given** the beast enters, walks, sweeps or stands, **When** it is drawn, **Then** it is the painted beast
   in an animation that fits what it is doing, and no silhouette piece or code-drawn rim is left on it.
2. **Given** any beast animation, **When** it reaches its widest pose, **Then** no gap or seam shows at any
   joint, facing left or right, and the tail bends along its length through the sweep.
3. **Given** the beast walks, **When** the owner watches its feet, **Then** they do not visibly skate, and the
   tail sways with the stride.
4. **Given** the grunt winds up a sweep, **When** the owner glances at the beast, **Then** it has planted its
   feet, its tail is drawn back, and the tail glows ember until the sweep begins.
5. **Given** the sweep is under way, **When** the tail is at full stretch, **Then** it reaches about as far as
   the sweep can hit, and never visibly past it.
6. **Given** the F2 boxes are on, **When** the beast is ridden and sweeps, **Then** the rider's hurtbox and the
   sweep's attack box have their M9d sizes and positions.

---

### User Story 2 - Riders sit on the painted saddle (Priority: P1)

The grunt, and later a hero who steals the beast, sits on the painted saddle with legs either side of the
flank, holding the reins. The rider moves with the beast's stride and leans into each tail sweep, and never
floats above the saddle or sinks into it. In co-op either hero can ride, and player 2's blue still shows on
the rider.

**Why this priority**: A mount that its rider does not sit on breaks the picture the whole game is named
after.

**Independent Test**: Ride the beast solo and in co-op with each hero, walking, turning and sweeping, and
watch a grunt ride it; then compare still pictures of every beast pose with each rider on it.

**Acceptance Scenarios**:

1. **Given** a hero or a grunt rides the beast, **When** the beast stands, walks, runs or sweeps, facing either way,
   **Then** the rider's hips stay on the painted seat, with no gap and no overlap the owner can see.
2. **Given** the beast sweeps, **When** the rider leans, **Then** the lean follows the beast's turn into the
   sweep, from the wind-up through the recovery.
3. **Given** player 2 rides, **When** the owner looks at the rider, **Then** player 2's blue shows as it does
   on foot.
4. **Given** the seat had to be drawn at a different height from the tuned saddle height, **When** F2 is on,
   **Then** only the rider's picture moved; the rider's hurtbox is where it was in M9d.

---

### User Story 3 - Stealing the beast still feels like a reward (Priority: P1)

The owner knocks the grunt off. The beast stands idle where it was left, snorting and shifting its weight.
The owner climbs on and rides it faster than the grunt did, and each press sweeps the tail in the hero's
quicker timing, without the ember glow, as the hero's own axe never glowed.

**Why this priority**: The beast exists to be stolen. If the painted version makes riding feel slower,
floatier or less powerful, the milestone has failed even if every picture is right.

**Independent Test**: Play the stage solo and in co-op, steal the beast every time, and judge whether it
still feels like a reward and whether every grunt sweep could be seen coming.

**Acceptance Scenarios**:

1. **Given** the rider is knocked off, **When** the beast is left alone, **Then** it switches to its idle,
   which reads as alive (breathing, a snort, a shift of weight) but stays on the spot.
2. **Given** a hero mounts, **When** the hero moves the beast, **Then** it runs, with a longer, faster gait
   than its walk under a grunt, keeping pace with the hero speed without the feet skating.
3. **Given** a hero sweeps, **When** the wind-up plays, **Then** the pose shows, in the hero's shorter time,
   and there is no ember glow on the tail.
4. **Given** the owner plays the stage solo and in co-op, **When** they ride the beast, **Then** they judge that
   riding still feels like a reward, every grunt sweep could be seen coming, and the tail never seemed to hit
   beyond its reach; if not, poses or glows are retuned before moving on.

---

### User Story 4 - The beast is painted to the owner's approval (Priority: P1)

The coding agent paints the beast from the brief, one layer per rig piece, with the painted hero, grunt,
brute and Warlord as style references. The owner sees it beside all four, sees all five filled solid black,
sees the painted hero and grunt seated on it, sees it standing in the stage at real size, and reads its
measurements, then approves it or asks for changes. Only then is anything exported. The owner then sees
the first moves in the game with riders on it and approves those too, before the other animations are made.

**Why this priority**: The beast is judged with a rider on it. A seat in the wrong place or a tail of the
wrong length is cheap to fix in the painting and expensive once the clips exist.

**Independent Test**: Check the owner's approval was recorded before any export, and the approval of the
first moves before the other animations, then check the reassembled preview, the stored images and the assets
log.

**Acceptance Scenarios**:

1. **Given** the beast is painted, **When** the first pass ends, **Then** the owner has the preview beside the
   four other characters, the solid-black preview, the hero and the grunt seated on it, the picture in the
   stage at real scale, and the measurements, and nothing has been exported to the game's art folder.
2. **Given** the solid-black preview, **When** the owner glances at it, **Then** all five characters are told
   apart at once, and the beast's tail is its most recognisable shape.
3. **Given** the owner approves, **When** the second pass ends, **Then** every piece exists with its pivot, the
   rig map includes the seat point, and a reassembled preview with every joint turned both ways shows no gaps.
4. **Given** the exported pieces are placed in the rig, **When** the walk, the run and the sweep's wind-up are
   ready, **Then** the owner sees the walk under a grunt, the run under a hero and the wind-up, in the game
   with the riders seated, and no other animation is made until the owner approves them.
5. **Given** the finished art, **When** the repository is inspected, **Then** it holds no image and no temporary
   preview scene, and it lists each image's place in the owner's Google Drive, its checksum and its assets-log
   entry.

---

### User Story 5 - Shared parts, the rest of the cast, and the frame rate unchanged (Priority: P2)

The beast uses the shared rig, glow, flash, clip-building approach and the animation source adapter M9d
introduced, adding only a source of its own. The hero, grunts, brutes and the Warlord look and behave as in
M9d, and the game still runs at full speed.

**Why this priority**: It protects four finished characters and can be checked only once the beast is in.

**Independent Test**: Review the list of changed files; run the in-game checks; then run the heaviest scene
in FR-024 on the UHD 630 with the F1 overlay open.

**Acceptance Scenarios**:

1. **Given** the finished milestone, **When** its changed files are reviewed, **Then** no shared part has
   changed apart from adding the beast's source, or the change is recorded with its reason in the plan's
   Complexity Tracking and every earlier character's checks were run again after it.
2. **Given** the in-game checks from M9d, **When** they are run unedited, **Then** they all pass.
3. **Given** the hero, the grunts, the brutes and the Warlord, **When** they move, attack, are hit and die,
   **Then** they look and behave exactly as in M9d, apart from where a rider sits on the beast.
4. **Given** the scene in FR-024, **When** run on the UHD 630 with V-Sync on, **Then** the game holds 60 fps.

---

### Edge Cases

- **Rider thrown mid-sweep.** The rules end the sweep and the ride at once: the glow ends that frame, and
  the beast cuts to its riderless idle, as every enemy's reactions cut. The throw always comes from a blow
  or the spell, so the cut shows after the impact or cast freeze.
- **Mounting.** There is no climbing animation (M8: a button press, no jump). The beast goes from idle to
  ridden with a short blend, and the rider is on the seat from the first frame.
- **Turning.** The beast faces the way its rider faces. It never turns during a sweep's wind-up, because the
  rider cannot; a turn while walking does not leave the rider off the seat for a frame.
- **Moving in depth only.** Moving only up or down the lane, the beast steps in place at that speed, its
  planted feet still; on a slant it strides at its speed along the lane. Held at the edge of the view, it
  stands rather than striding in place.
- **The tail at the screen's edge or over the HUD.** At full stretch the tail may leave the screen or pass a
  fighter; the wind-up must still read from the body, the planted feet and the drawn-back tail base.
- **Overlap with fighters.** The beast is drawn by depth like everyone else; its tail through the sweep may
  pass in front of or behind other fighters, as the silhouette's did.
- **Many fast blows on a grunt rider during the wind-up.** The first hit throws the grunt off, so the sweep
  ends; there is no flash on the beast, which cannot be hurt.
- **The grunt rider's own glow** (clarified). The grunt's arm and blade keep the glow they show in the
  sweep's wind-up in M9d; the tail's glow is added, not swapped for it. Both start and end together.
- **Every hero has fallen.** A grunt rider stops sweeping; the beast stands or walks without glowing.
- **Left behind.** An idle beast that the camera leaves behind is removed as in M8, and is never seen half
  drawn.
- **Play frozen.** During the impact freeze and the spell's cast, the beast's pose, tail and glow hold still.
- **Very short or very long sweep phases.** A tuned phase time still shows the whole phase from its first pose
  to its last, including the hero's 0.15-second wind-up.
- **Facing left.** The painted light is mirrored plainly, as accepted for the others; the glow stays on the
  tail.
- **Missing images.** A fresh clone has no beast art until the images are copied in; `docs/art-files.md` says
  so.
- **Release builds.** The painted beast, its glow and its riders work in the release export as in the editor.

## Requirements *(mandatory)*

### Functional Requirements

**The painted beast**

- **FR-001**: The beast MUST be drawn from its painted pieces wherever it appears, with no silhouette piece or
  code-drawn rim left.
- **FR-002**: The beast MUST have these animations, each readable: idle (riderless), stand (ridden and
  still), walk (under a grunt), run (under a hero), steps in place (moving only up or down the lane), and the
  tail sweep's wind-up, sweep and recovery.
- **FR-003**: No gap or seam MUST show at any joint at the widest pose of any animation, facing either way,
  and the tail MUST visibly bend along its length through the sweep, not swing as one stiff piece.
- **FR-004**: Under a grunt the beast MUST walk, and under a hero it MUST run, each following the beast's
  actual speed along the lane (170 and 380 px/s at today's tuning, and as changed with F5) so its feet do
  not visibly skate; moving only up or down the lane it MUST step in place; the tail MUST sway with the
  stride.
- **FR-005**: The idle MUST show breathing, an occasional snort and a shift of weight, and MUST stay on the
  spot.
- **FR-006**: In the sweep's wind-up the beast MUST plant its feet and draw its tail back; in the sweep it MUST
  whip the tail round in a wide arc; in the recovery it MUST settle back to its stance.
- **FR-007**: Every animation MUST follow the rules' beast and rider states and the sweep's phase timing, for
  both the grunt's and the hero's sweep times, including times and speeds changed with F5.
- **FR-008**: At full stretch in the sweep, the tail's tip MUST reach within 15 px of the sweep's outer edge
  (150 px from the beast's centre at today's tuning) and MUST NOT pass it by more than 10 px.

**The warning**

- **FR-009**: Under a grunt rider, the tail MUST glow ember along its length through the whole wind-up, and
  the glow MUST end at once when the sweep begins, the rider is thrown or the run ends. It MUST use the shared
  glow look values, applied with F5. The grunt rider's own arm and blade glow MUST stay as in M9d, starting
  and ending with the tail's.
- **FR-010**: Under a hero rider, the wind-up pose MUST show without any glow.
- **FR-011**: If the playtest finds a grunt sweep that could not be seen coming, the pose or the glow is
  changed, not the fight's tuning. Changing the shared glow values also changes the other enemies, so it needs
  the owner's explicit yes.

**Riders**

- **FR-012**: A hero or a grunt riding the beast MUST sit with their hips on the painted seat in every beast
  pose, facing either way, with no visible floating or sinking, their near leg in front of the flank and
  their far leg hidden behind it.
- **FR-013**: The rider's lean through the sweep MUST follow the beast's turn into the sweep from the wind-up
  through the recovery.
- **FR-014**: Player 2's blue MUST still show on a riding hero.
- **FR-015**: Any adjustment that seats the rider on the painted saddle MUST move only the rider's picture,
  never a hurtbox, and MUST NOT change the tuned saddle height.

**Play unchanged**

- **FR-016**: The rider hurtboxes, the sweep's attack box, the beast's body box and every fight value MUST
  keep their M9d sizes, positions and values. Who may ride, mounting, throwing and despawning MUST NOT change.
- **FR-016a**: The one rule the owner changed (2026-12-27): a hero riding the beast MUST collect a potion that
  the beast's body box (200 by 150 px over its feet) covers, at about the rider's depth, as well as one its
  own hurtbox covers, so a potion by the screen's edge can be ridden over and collected. Nothing else about
  potions changes, and the body box still hits and is hit by nothing.
- **FR-017**: The beast's body, at rest and without its tail, MUST fill at least two thirds of its 200 px body
  box's width (133 px) and stay inside it, and stand 100 to 115 px tall with its feet at the bottom of the
  box. The saddle's seat MUST be at the tuned saddle height (70 px above the feet) within 4 px, at rest.
- **FR-018**: The hero, the grunts, the brutes and the Warlord MUST look and behave exactly as in M9d, apart
  from where a rider is drawn on the beast.

**The art pipeline**

- **FR-019**: The beast MUST be painted from the brief, one layer per rig piece, with the painted hero, grunt,
  brute and Warlord as style references.
- **FR-020**: Nothing MUST be exported to the game's art folder before the owner has seen the beast beside
  the other four, all five filled solid black, the painted hero and grunt seated on it, and the beast at real
  scale in the stage with a hero and a grunt seated on it, with its body measured against its body box and
  its tail against the sweep's reach, and has approved it. The temporary scene used for this MUST NOT be
  committed.
- **FR-021**: After approval, the pieces MUST be exported to `godot/art/beast/` at the shared scale, with a
  pivot list and a rig map that includes the seat point, and a reassembled preview with every joint turned
  both ways MUST be shown.
- **FR-021a**: Before any other animation is made, the owner MUST see the walk under a grunt, the run under
  a hero and the sweep's wind-up, in the game with the riders seated, and approve them. A change of shape
  asked for here goes back to the painting and is approved again before its export.
- **FR-022**: Images MUST NOT be committed. They are stored in the owner's Google Drive, with links and
  checksums in `docs/art-files.md` and its checksum list, and logged in `docs/assets-log.md`; the layered
  source painting is stored with them.

**Shared parts and quality**

- **FR-023**: The beast MUST use the shared rig, glow and clip-building approach and the M9d animation
  source adapter, adding a beast source of its own. Any other change to a shared part MUST be recorded with
  its reason in the plan's Complexity Tracking, and every earlier character's checks MUST be run again after
  it.
- **FR-024**: The game MUST hold 60 fps at 1280x720 with V-Sync on, on the UHD 630, with the ridden beast, two
  heroes, the largest encounter and a spell cast.
- **FR-025**: The in-game checks in `godot/tools/checks/` MUST pass unedited; new checks for the beast MAY be
  added beside them. The one exception is a case added to `beast_thrown_off.gd` for FR-016a; its earlier
  cases are unchanged.
- **FR-026**: The Quality Gate MUST pass: formatting, build and lint with no warnings, every test, and no
  script errors or warnings.

### Key Entities

- **Beast painting**: the layered source painting the owner approves; every piece comes from it.
- **Piece**: one painted image the rig poses: head with jaw and rein, neck, torso with saddle and girth, near
  and far forelimbs, near and far thighs, shins and feet, and the tail's base, middle and tip (three, set
  in the `/speckit-plan` request, so the tail curves).
- **Pivot list and rig map**: where each piece's joint is, how the pieces fit the beast's rig, and where the
  seat is.
- **Beast clips and config**: the beast's own animations, and the few values that tell the shared animator
  which clips to play, how fast the stride is and which pieces glow.
- **Beast and rider state**: whether the beast is idle or ridden, by whom, and how far through a sweep it is;
  the animations only read it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 0 silhouette parts remain on the beast, and all 8 animations in FR-002 are seen in play.
- **SC-002**: 0 visible gaps in any animation at its widest pose, facing left and right.
- **SC-003**: A planted foot drifts no more than 2 px against the ground during a steady walk under a grunt and a
  steady run under a hero, either way and on a slant, and while stepping in place up or down the lane.
- **SC-004**: In every beast pose, facing left and right, with a hero, player 2's hero and a grunt on it, the
  rider's hips are within 4 px of the painted seat.
- **SC-005**: The owner sees every grunt sweep coming in a ten-sweep check, and no hero sweep shows a glow.
- **SC-006**: The tail's tip at full stretch is 135 to 160 px from the beast's centre at today's tuning.
- **SC-007**: The sweep's three parts match the rules' phase timing in every sweep checked, under both
  riders, at today's tuning and after the phase times are changed with F5.
- **SC-008**: The rider hurtboxes and the sweep's attack box match M9d to within 1 px, and the same scripted
  ride gives the same damage, reach, speeds and timing as M9d.
- **SC-009**: At rest the beast meets every size in FR-017.
- **SC-010**: The scene in FR-024 holds 60 fps for one minute on the UHD 630.
- **SC-011**: The hero, the grunts, the brutes and the Warlord show no visible difference from M9d on foot.
- **SC-012**: The owner judges, after playing solo and in co-op, that stealing and riding the beast still
  feels like a reward and that the tail never seemed to hit beyond its reach.
- **SC-013**: The owner's approval of the painting is recorded before the first export, and of the first
  moves before any other animation is made; 0 images are in git,
  and every image has a Google Drive place, a checksum and an assets-log entry.
- **SC-014**: 0 unrecorded changes to the shared parts, 0 copies of the animator, and every M9d in-game check
  passes unedited.
- **SC-015**: The Quality Gate passes with 0 warnings.

## Assumptions

- **The brief** is "The beast (M9e)" in `docs/art-bible.md`, drafted on 2026-12-17 from the painted cast and
  the tuning data; it is committed with this spec.
- **"Low-slung reptile" and the brief agree.** The request's low-slung reptile is the brief's long, low,
  two-legged beast with small forelimbs; the brief's shape and piece list are used.
- **No glow under a hero is a deliberate change of look.** Today the silhouette's rim flares in the wind-up
  under either rider. The owner asks for no glow under a hero, as the hero's axe never glowed. Play does not
  change.
- **Riders already sit and lean.** The hero's and the grunt's riding and sweep-lean animations exist from M8,
  M9a and M9b and are reused; only where they are drawn on the beast may be adjusted, under FR-015.
- **The rider decides the gait** (clarified). A grunt's beast walks and a hero's beast runs; the beast never
  moves without a rider. Moving slowly, as when lining up in depth, a hero's beast still runs, slowed to its
  actual speed.
- **The beast cannot be hurt**, so it has no flash, recoil or death of its own, and no flash setup (decided
  in the `/speckit-plan` request).
- **The tail's reach is measured from the beast's centre**, as the sweep's box is: each half of the sweep
  starts at the beast's feet with no body width, so the box ends `tail.reach` (150 px) from the centre
  (measured in T002, decided by the owner during `/speckit-implement`). The painted tail is drawn to match
  the box. The painted tail has a fixed length, so it matches today's `tail.reach`; a later change to the
  reach would need the tail repainted or its pieces rescaled, which is outside this milestone.
- **The rider's seat may sit up to 4 px off the tuned saddle height**; past that the painting is changed, not
  the tuning.
- **No beast art exists yet**, so no pipeline step is skipped.
- **The image editor must be reachable** by the coding agent before painting starts, and the art images must
  be in place on the machine that runs the checks.
- **Target hardware is the Intel UHD 630**, with V-Sync on.
- **Out of scope**: more kinds of beast; enemies remounting; painting the stage or landforms; new moves;
  changes to hitboxes or tuning; sound.
