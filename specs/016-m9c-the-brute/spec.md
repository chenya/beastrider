# Feature Specification: M9c The Brute

**Feature Branch**: `feat/m9c-the-brute`

**Created**: 2026-12-15

**Status**: Draft

**Input**: User description: "feat/m9c-the-brute: The brute becomes a painted, animated enemy using the
shared enemy rig, animator and glow from M9b, with heavier movement of its own." (full description,
pipeline steps, acceptance checks and out-of-scope list as given by the owner in the
`/speckit-specify` request; the brute's brief is "The brute (M9c)" in `docs/art-bible.md`)

> **Note on technology and tool names.** A few requirements below name the image editor, file
> locations, the shared enemy parts and the in-game checks. These are the owner's own pipeline and
> acceptance checks 7, 10 and 11, and constitution Principles III, IV and VI, not choices made by this
> spec. Every *how* is left to the plan.

## Clarifications

### Session 2026-12-15

- Q: How far may the painted brute's arms and shoulders stick out past its hurtbox when it stands at
  rest? → A: Up to 8 px on each side, as the silhouette brute's do today; the head and body stay inside
  the hurtbox, and the club is free.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The painted brute fights as before (Priority: P1)

The owner plays the stage and every brute is a massive painted figure with heavy shoulders, a bald
head on a thick neck and an iron-banded club, lit by the dusk sky like the hero and the grunts. It walks in with a
slow, heavy stride, sways while waiting its turn, hauls its club back, swings, and takes a long
recovery. Blows barely move it. The spell fells it hard; it lies still and heaves itself up. Killed,
it topples and fades. The fight itself is the one the owner already knows.

**Why this priority**: This is the milestone. The brute is the last common enemy still drawn as a
silhouette, and it looks unfinished in every mixed wave.

**Independent Test**: Play the stage from the start through encounter 3; let brutes wait, strike, be
hit, be knocked down by the spell and die, and compare the fight with M9b.

**Acceptance Scenarios**:

1. **Given** a brute enters, waits, approaches, attacks, retreats, is hit, is knocked down or dies,
   **When** it is drawn, **Then** it is the painted brute in an animation that fits what it is doing,
   and no silhouette piece or code-drawn rim is left on it.
2. **Given** any brute animation, **When** it reaches its widest pose, **Then** no gap or seam shows
   at any joint or at the club's grip, facing left or right.
3. **Given** a brute and a grunt walk side by side, **When** the owner watches them, **Then** the
   brute's stride is clearly slower and heavier, and its planted feet do not visibly skate.
4. **Given** a brute is hit outside its attack, **When** it is stunned, **Then** it shudders briefly
   and settles, instead of staggering as a grunt does.
5. **Given** the spell knocks a brute flat, **When** its knockdown runs, **Then** it falls hard, lies
   still and is back on its feet by the moment it can act again.
6. **Given** every hero has fallen, **When** a brute is left with nobody to fight, **Then** it stands
   idle, visibly calmer than when waiting its turn.
7. **Given** the F2 boxes are on, **When** a brute stands and attacks, **Then** its hurtbox and attack
   box have their M9b sizes and positions.

---

### User Story 2 - Every brute blow can be seen coming (Priority: P1)

A brute hits harder than any other common enemy and cannot be stopped once it swings. Before every
strike it hauls the club far back while its near arm and club glow ember. In a mixed wave the owner
sees at once who is attacking, and whether it is a brute or a grunt.

**Why this priority**: The painted brute loses the rim that flared on its wind-up. If the new warning
is weaker, the fight becomes unfair, and play must not change.

**Independent Test**: Fight a mixed wave and watch the wind-ups; hit a brute repeatedly during its
attack; then play three runs from the stage start and judge every hit taken from a brute.

**Acceptance Scenarios**:

1. **Given** brutes and grunts on screen, **When** one of them winds up, **Then** the owner can tell
   at a glance which enemy it is and which kind.
2. **Given** a brute is winding up, **When** the strike begins, **Then** the glow ends, and the club's
   widest arc falls within the time the blow can land.
3. **Given** a brute is hit during its attack, **When** the white flash plays, **Then** it covers every
   painted piece, the pose and timing of the attack do not change, and during a wind-up the glow is
   back as soon as the flash ends.
4. **Given** the spell knocks a brute down or it is killed during its wind-up, **When** the wind-up
   stops, **Then** the glow stops with it.
5. **Given** the brute's phase times or the glow's look values are changed in the tuning data,
   **When** F5 is pressed, **Then** its animation and glow follow the new values.
6. **Given** three runs from the stage start, **When** the owner judges every hit taken from a brute,
   **Then** each could be seen coming; if not, the glow or the pose is retuned before moving on.

---

### User Story 3 - The brute is painted to the owner's approval (Priority: P1)

The coding agent paints the brute from the brief, one layer per rig piece, with the painted hero and
grunt as style references. The owner sees it beside the hero and a grunt, sees all three filled solid
black, sees a rough glowing wind-up, and reads its measurements, then approves it or asks for changes.
Only after that are the pieces exported, placed in the rig and logged.

**Why this priority**: A painting the owner rejects after export means redoing every later step.

**Independent Test**: Check the owner's approval was recorded before any export, then check the
reassembled preview, the stored images and the assets log.

**Acceptance Scenarios**:

1. **Given** the brute is painted, **When** the first pass ends, **Then** the owner has the preview
   beside the hero and a grunt, the solid-black preview, the rough wind-up and the measurements
   against the hurtbox, overhang on each side included, and nothing has been exported.
2. **Given** the solid-black preview, **When** the owner glances at it, **Then** hero, grunt and brute
   are told apart at once.
3. **Given** the owner approves, **When** the second pass ends, **Then** every piece exists with its
   pivot, and a reassembled preview shows no gaps.
4. **Given** the finished pieces, **When** the repository is inspected, **Then** it holds no image, and
   it lists each image's place in the owner's Google Drive, its checksum and its assets-log entry.

---

### User Story 4 - The shared enemy parts hold up, and the game stays fast (Priority: P2)

M9b promised that a new painted enemy needs only its art, a rig map, clips and one config file. The
brute is the first real test. Everything else looks and behaves as before, and the game still runs at
full speed in its largest mixed wave.

**Why this priority**: It protects the rest of the character track and the target hardware, and is
checked once the brute is in.

**Independent Test**: Review the list of changed files; run the in-game checks; fight the grunts, the
beast and the Warlord; then run the heaviest scene on the UHD 630 with the F1 overlay open.

**Acceptance Scenarios**:

1. **Given** the finished milestone, **When** its changed files are reviewed, **Then** no shared enemy
   part has changed, or each change is recorded with its reason in the plan's Complexity Tracking.
2. **Given** the in-game checks from M9b, **When** they are run unedited, **Then** they all pass.
3. **Given** the hero, the grunts, the Warlord and the beast, **When** they move, attack, are hit and
   die, **Then** they look and behave exactly as in M9b.
4. **Given** the heaviest scene in FR-020, **When** run on the UHD 630 with V-Sync on, **Then** the
   game holds 60 fps.

---

### Edge Cases

- **Many fast blows during a wind-up.** Each white flash hides the glow for a moment. The raised club
  must announce the blow by itself, and the glow must show between flashes.
- **Hit while already stunned.** The shudder starts again with the new stun.
- **Knocked down again while lying, or killed while down.** The brute stays on the ground; it never
  pops upright first, and one nearly back on its feet never snaps flat.
- **Killed mid-swing.** The topple starts at once, and the fade still ends when the brute is removed.
- **Play frozen.** During the impact freeze and the spell's cast, pose and glow hold still.
- **Very short or very long phases.** A tuned phase time still shows the whole phase from its first
  pose to its last.
- **Slow and sideways movement.** Drifting at a waiting spot or moving in depth only does not play a
  full forward stride.
- **Crowding.** A brute's broad body and raised club may overlap grunts. The attacker must still be
  easy to pick out.
- **At the screen's edge.** A brute winding up close to the edge still shows enough of its body and
  glow to be noticed.
- **Facing left.** The painted light is mirrored plainly, as accepted for the hero and the grunt; the
  glow stays on the same arm and club.
- **Missing images.** A fresh clone has no brute art until the images are copied in, as for the hero
  and the grunt; `docs/art-files.md` says so.
- **Release builds.** The painted brute and its telegraph work in the release export as in the editor.

## Requirements *(mandatory)*

### Functional Requirements

**The painted brute**

- **FR-001**: Every brute in the game (stage encounters, Ashen Stand, extra co-op brutes, the spawn
  cheat) MUST be drawn from the painted brute pieces, with no silhouette piece or code-drawn rim left.
- **FR-002**: The brute MUST have these animations: idle, walk, waiting, wind-up, strike, recovery,
  hit-stun, knocked down and getting up, and dying; each MUST be readable. Waiting MUST show a slow
  sway, and idle MUST be calmer, shown when no hero is left to fight.
- **FR-003**: No gap or seam MUST show at any joint or at the club's grip at the widest pose of any
  animation, facing either way.
- **FR-004**: The brute's movement MUST read as heavier and slower than the grunt's: short, heavy,
  dipping steps, a wind-up that hauls the club far back, a heavy swing, and a long recovery.
- **FR-005**: The walk MUST follow the brute's actual speed so its feet do not visibly skate.
- **FR-006**: When stunned, the brute MUST show a short, small shudder, not a stagger. The stun's
  length is the rules' and MUST NOT change; the shudder settles within it.
- **FR-007**: Every animation MUST follow the rules' modes and phase timing, including times changed
  with F5: the strike's widest arc MUST fall within the time the blow can land, getting up MUST finish
  within the knockdown time, and dying MUST finish within the fade time.
- **FR-008**: The white hit flash MUST cover every painted piece, including the club.

**The telegraph**

- **FR-009**: Every brute wind-up MUST show the club hauled back and an ember glow on the near arm and
  the club. The glow MUST behave as the grunt's does and use the same look values, applied with F5. It
  MUST appear only for a wind-up and end at once when the strike begins or the wind-up is broken off.
- **FR-010**: A blow landed during a brute's attack MUST NOT change the attack's pose or timing, and
  the glow of a wind-up MUST return as soon as the white flash ends.
- **FR-011**: If the playtest finds a brute hit that could not be seen coming, the glow or the pose is
  changed, not the fight's tuning. The pose and the brute's paint come first. Changing the shared glow
  values also changes the grunt, so it needs the owner's explicit yes; it is the only exception to FR-014.

**Play unchanged**

- **FR-012**: Brute hurtboxes and attack boxes MUST keep their M9b sizes and positions, and the fight's
  tuning and enemy behaviour MUST NOT change.
- **FR-013**: The painted brute's body, at rest and without its arms and club, MUST fill at least two
  thirds of its hurtbox's width, and the brute MUST stand 120 to 130 px tall with its feet at the
  bottom of its hurtbox. At rest its head and body MUST stay inside the hurtbox's width; its arms and
  shoulder armour MAY pass it by at most 8 px on each side, and the club is free (clarified).
- **FR-014**: The hero, the grunts, the Warlord, the beast and the training dummy MUST look and behave
  exactly as in M9b.

**The art pipeline**

- **FR-015**: The brute MUST be painted from the brief in `docs/art-bible.md`, one layer per rig piece,
  with the painted hero and grunt as style references.
- **FR-016**: Nothing MUST be exported before the owner has seen the brute beside the hero and a grunt,
  all three filled solid black, a rough glowing wind-up, and its measurements against its hurtbox and
  the attack's reach, and has approved it.
- **FR-017**: After approval, the pieces MUST be exported to `godot/art/brute/` at the shared scale,
  with a pivot list and a rig map, and a reassembled preview MUST be shown.
- **FR-018**: Images MUST NOT be committed. They are stored in the owner's Google Drive, with links and
  checksums in `docs/art-files.md` and its checksum list, and logged in `docs/assets-log.md`; the
  layered source painting is stored with them.

**Shared parts and quality**

- **FR-019**: The shared enemy rig, animator, look and glow MUST be used as they are. The brute adds
  only its art, rig map, clips (with the script that builds them, started from a copy of the grunt's)
  and config file, and its own scene is switched over to them. Any change to a shared part MUST be
  recorded with its reason in the plan's Complexity Tracking.
- **FR-020**: The game MUST hold 60 fps at 1280x720 with V-Sync on, on the UHD 630, in the largest mixed
  wave the game allows, with two painted heroes, the beast and a spell cast.
- **FR-021**: The in-game checks in `godot/tools/checks/` MUST pass unedited; new checks for the brute
  MAY be added beside them.
- **FR-022**: The Quality Gate MUST pass: formatting, build and lint with no warnings, every test, and
  no script errors or warnings.

### Key Entities

- **Brute painting**: the layered source painting the owner approves; every piece comes from it.
- **Piece**: one painted image the rig poses: head, torso, near and far upper arms, near and far
  forearms with fists, near and far thighs, near and far shins, and the club.
- **Pivot list and rig map**: where each piece's joint is, and how the pieces fit the brute's rig.
- **Brute clips and config**: the brute's own animations, and the few values that tell the shared
  animator which clips to play, how fast the stride is and which pieces glow.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 0 silhouette brutes remain anywhere in the game, and all 9 animations in FR-002 are seen
  in play.
- **SC-002**: 0 visible gaps or seams in any animation at its widest pose, facing left and right.
- **SC-003**: A planted foot drifts no more than 2 px against the ground during a steady forward walk.
- **SC-004**: In mixed waves, the owner names the attacking enemy and its kind before the strike lands,
  every time, across ten wind-ups that include at least five by brutes.
- **SC-005**: In three runs from the stage start, the owner judges 100% of the hits taken from brutes
  to have been visible in advance.
- **SC-006**: The strike's widest arc falls within the time the blow can land in every attack checked,
  both at today's tuning and after the phase times are changed with F5.
- **SC-007**: In every attack checked, a brute hit mid-attack strikes at the same moment as one left
  alone, and a wind-up's glow is back on the first frame after the flash.
- **SC-008**: Brute hurtboxes and attack boxes match M9b to within 1 px, and the same scripted fight
  gives the same damage, reach, speeds and timing as M9b.
- **SC-009**: At rest the brute's body fills at least 48 px of its 72 px hurtbox width, its arms and
  shoulder armour pass the hurtbox by no more than 8 px on either side, and it stands 120 to 130 px
  tall.
- **SC-010**: The heaviest scene in FR-020 holds 60 fps for one minute on the UHD 630.
- **SC-011**: The hero, the grunts, the Warlord and the beast show no visible difference from M9b.
- **SC-012**: The owner's approval is recorded before the first export; 0 images are in git, and every
  image has a Google Drive place, a checksum and an assets-log entry.
- **SC-013**: 0 unrecorded changes to the shared enemy parts, and every M9b in-game check passes
  unedited.
- **SC-014**: The Quality Gate passes with 0 warnings.

## Assumptions

- **One merged brief.** On 2026-12-15 the art bible held two briefs for the brute that differed in look,
  size and pieces, and the first differed from the request on the weapon and the hit reaction. The
  owner approved merging them, and "The brute (M9c)" in `docs/art-bible.md` and the live art bible is
  now the only one. It gives the brute hide armour, iron-banded forearms, one
  ember-red stripe of war paint on the face, and a studded, iron-banded club in the near hand alone.
- **No hump.** The first painting had slab shoulders rising into a hump and a sunken head, as the request
  said. After seeing it in the game on 2026-12-15 the owner rejected the huge upper back and approved a
  repaint: a natural back, a fitted hide vest, and the head on a thick neck. The sizes stay as specified.
- **Eleven pieces, as in the brief.** Unlike the grunt's, the far arm is two pieces, so the brute can
  push itself off the ground on both arms.
- **The red war paint stays on the face**, away from the near arm and the club, so it cannot be taken
  for the telegraph.
- **The first showing includes a rough glowing wind-up**, as the brief asks. No brute art exists yet, so
  no pipeline step is skipped.
- **The longer wind-up is already in the rules**: 0.7 seconds against the grunt's 0.45. The clips make
  it read; no time is changed.
- **The empty space above the head is accepted**: the hurtbox stays 140 px tall and the brute is drawn
  120 to 130 px tall, as the grunt is drawn shorter than its box.
- **The brute never rides the beast** and the Warlord summons only grunts, so it needs no riding
  animations.
- **The largest mixed wave** means the ten enemies the game allows on screen at once, at least three
  of them brutes. If the stage never gathers that mix by itself, it is set up with the existing cheats
  or a check.
- **The art images are in place** on the machine that runs the checks, as for the hero and the grunt.
- **The image editor must be reachable** by the coding agent before painting starts.
- **Target hardware is the Intel UHD 630**, with V-Sync on.
- **Out of scope**: painting or animating the Warlord or the beast; new brute behaviour; changes to
  hitboxes or tuning; sound.
