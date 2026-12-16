# Feature Specification: M9d The Ash Warlord

**Feature Branch**: `feat/m9d-the-ash-warlord`

**Created**: 2026-12-16

**Status**: Draft

**Input**: User description: "feat/m9d-the-ash-warlord: The Ash Warlord becomes a painted, animated boss
whose every attack stays readable, using the shared painted-enemy parts wherever they fit." (full
description, pipeline steps, acceptance checks and out-of-scope list as given by the owner in the
`/speckit-specify` request; the Warlord's brief is "The Ash Warlord (M9d)" in
`docs/art-bible.md`)

> **Note on technology and tool names.** A few requirements below name the image editor, file
> locations, the shared enemy parts and the in-game checks. These are the owner's own pipeline and
> acceptance checks 7, 10 and 11, and constitution Principles III, IV and VI, not choices made by this
> spec. Every *how* is left to the plan.

## Clarifications

### Session 2026-12-16

- Q: During the change to phase two, when should the orange glow show: the phase shift, the Summon, both
  or neither? → A: Neither. The Summon has its own pose but no glow, because it is not a hit; the phase
  shift is marked by its pose and the crimson seams. (First answered "the Summon only"; the owner changed it
  in the `/speckit-plan` request the same day.)
- Q: How tall should the painted Warlord stand, from its feet to the tip of its crown? → A: 230 to 245 px,
  as the silhouette does today.
- Q: Does the owner want to see the Warlord move in the game before the rest of its animations are made?
  → A: Yes, a second approval: the walk, the Cleave's wind-up and the levelled Charge pose, beside the
  hero; the other animations wait for it.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The painted Warlord fights as before (Priority: P1)

The owner reaches the final encounter and a tall painted warlord walks in: soot-black armour, a horned
crown, a ragged ash-grey cloak, a long polearm in both hands. It stands upright and unhurried between
attacks, strides after the hero, recoils when a blow staggers it, and ignores blows once it attacks.
Beaten, it sinks to its knees and fades. Its cloak sways as it moves. The fight itself is the one the
owner already knows.

**Why this priority**: This is the milestone. The stage's climax is the last fighter on foot still drawn
as a silhouette.

**Independent Test**: Play the final encounter from the entrance to Stage Clear, hitting the Warlord
between and during its attacks, and compare the fight with M9c.

**Acceptance Scenarios**:

1. **Given** the Warlord enters, waits, walks, attacks, is staggered, changes phase or dies, **When** it
   is drawn, **Then** it is the painted Warlord in an animation that fits what it is doing, and no
   silhouette piece or code-drawn rim is left on it.
2. **Given** any Warlord animation, **When** it reaches its widest pose, **Then** no gap or seam shows
   at any joint, and the far hand is on the polearm's haft, facing left or right.
3. **Given** the Warlord walks in or approaches, **When** the owner watches its feet, **Then** they do
   not visibly skate, and the cloak sways with the movement.
4. **Given** a blow staggers it between attacks, **When** it is stunned, **Then** it recoils and is back
   in its stance when the stun ends.
5. **Given** a blow lands during an attack, the phase shift or the Summon, **When** the white flash
   plays, **Then** it covers every painted piece, and neither the pose nor the timing changes.
6. **Given** its health reaches zero at any moment, **When** it falls, **Then** it sinks to its knees
   without first standing upright and has faded by the time it is removed.
7. **Given** the F2 boxes are on, **When** it stands, Cleaves and Charges, **Then** its hurtbox and
   attack boxes have their M9c sizes and positions.

---

### User Story 2 - Every attack can be seen coming (Priority: P1)

Each attack that can hurt announces itself with its own pose and an ember glow on both arms and the
polearm. The Cleave is a slow, wide draw-back. For the Charge the Warlord backs off, lines up, crouches and
levels the polearm at where it will run. The Summon hurts nobody by itself, so it has only its pose: the
polearm raised high, without the glow.

**Why this priority**: The painted Warlord loses the flaring rim and the lean that warn of its attacks
today. A weaker warning makes the hardest fight in the game unfair.

**Independent Test**: Watch ten attacks and name each before it lands or runs; then play full runs from
the stage start until the Warlord is beaten, and judge every defeat.

**Acceptance Scenarios**:

1. **Given** the Warlord winds up a Cleave or a Charge, or raises the polearm for the Summon, **When** the
   owner glances at it, **Then** the pose alone tells which it is, and the arms and polearm glow ember for
   the Cleave and the Charge only.
2. **Given** the Cleave's wind-up ends, **When** the sweep starts, **Then** the glow ends, and the
   sweep's widest arc falls within the time the blow can land.
3. **Given** the Charge's wind-up, **When** the polearm is levelled, **Then** it points the way the
   Warlord will run, for the whole wind-up.
4. **Given** the Charge runs, **When** the owner watches it, **Then** the legs keep pace with its actual
   speed, and at the far edge it staggers visibly for as long as it is stunned.
5. **Given** the Warlord's phase times, its speeds or the glow's look values are changed in the tuning
   data, **When** F5 is pressed, **Then** its animations and glow follow the new values.
6. **Given** runs from the stage start, **When** the owner fights the Warlord, **Then** they beat it
   within six attempts and judge every defeat fair; if not, poses or glows are retuned before moving on.

---

### User Story 3 - Phase two looks angrier, not about to strike (Priority: P1)

At half health the Warlord pulls itself up, and the cracks in its crown and the seams of its armour
begin to smoulder crimson. They stay lit until it falls. The player sees that the fight has changed, and
never takes the crimson for the orange warning of an attack.

**Why this priority**: The two glows share one figure. If they can be confused, the player either dodges
nothing or misses a real warning.

**Independent Test**: Bring the Warlord to half health, watch it through every phase-two action, and
tell from pictures whether an attack is coming.

**Acceptance Scenarios**:

1. **Given** phase one, **When** the Warlord is drawn, **Then** the crimson in its cracks and seams is
   dull paint and does not glow.
2. **Given** phase two begins, **When** the phase shift plays, **Then** its pose differs from every
   attack's wind-up, the seams light up, and no ember glow shows.
3. **Given** phase two, **When** the Warlord does anything, facing either way, **Then** the seam glow is
   visible and steady, apart from the moment a white flash covers it and the final fade.
4. **Given** pictures of phase two with and without an attack's wind-up, **When** the owner looks at
   each, **Then** they say correctly every time whether an attack is coming.

---

### User Story 4 - The Warlord is painted to the owner's approval (Priority: P1)

The coding agent paints the Warlord from the brief, one layer per rig piece, with the painted hero,
grunt and brute as style references. The owner sees it beside all three, sees all four filled solid
black, sees it standing in the stage at its real size beside a brute and the hero, and reads its
measurements, then approves it or asks for changes. Only after that is anything exported. The owner then
sees a first few moves in the game and approves those too, before the other animations are made.

**Why this priority**: The brute was approved on a still preview and had to be repainted once it stood
in the game. Seeing the Warlord in the stage first avoids doing every later step twice.

**Independent Test**: Check the owner's approval was recorded before any export, and the approval of the
first moves before the other animations, then check the reassembled preview, the stored images and the
assets log.

**Acceptance Scenarios**:

1. **Given** the Warlord is painted, **When** the first pass ends, **Then** the owner has the preview
   beside the hero, a grunt and a brute, the solid-black preview, the picture in the stage at real scale
   and the measurements against the hurtbox, and nothing has been exported to the game's art folder.
2. **Given** the solid-black preview, **When** the owner glances at it, **Then** hero, grunt, brute and
   Warlord are told apart at once.
3. **Given** the owner approves, **When** the second pass ends, **Then** every piece and the seam art
   exist with their pivots, and a reassembled preview shows no gaps.
4. **Given** the exported pieces are placed in the rig, **When** the walk, the Cleave's wind-up and the
   levelled Charge pose are ready, **Then** the owner sees them in the game beside the hero, and no other
   animation is made until the owner approves them.
5. **Given** the finished art, **When** the repository is inspected, **Then** it holds no image and no
   temporary preview scene, and it lists each image's place in the owner's Google Drive, its checksum
   and its assets-log entry.

---

### User Story 5 - One shared animator, and a game as fast as before (Priority: P2)

The Warlord uses the shared rig, glow, flash and way of building clips. The shared animator learns to
follow a boss's own attacks, and is not copied. Every other character looks and behaves as before, and
the boss fight still runs at full speed.

**Why this priority**: It protects the finished characters and the beast's milestone, and can be checked
only once the Warlord is in.

**Independent Test**: Review the list of changed files; run the in-game checks; then run the heaviest
boss scene on the UHD 630 with the F1 overlay open.

**Acceptance Scenarios**:

1. **Given** the finished milestone, **When** its changed files are reviewed, **Then** the only changed
   shared part is the animator's support for the boss, or any other change is recorded with its reason
   in the plan's Complexity Tracking, and no second animator exists.
2. **Given** the in-game checks from M9c, **When** they are run unedited, **Then** they all pass.
3. **Given** the hero, the grunts, the brutes and the beast, **When** they move, attack, are hit and die,
   **Then** they look and behave exactly as in M9c.
4. **Given** the heaviest boss scene in FR-024, **When** run on the UHD 630 with V-Sync on, **Then** the
   game holds 60 fps.

---

### Edge Cases

- **Half health reached during an attack.** The attack finishes first; the seams light up when phase two
  begins, not at the blow.
- **Killed from phase one in one blow.** It dies without the seams ever lighting.
- **Blows while it cannot be staggered.** Just after a stagger, and when the spell hits, it flashes and
  takes damage but does not recoil. A blow during a recoil does not restart it.
- **Staggered while stunned after a Charge.** The recoil takes over from the stagger at the edge without
  snapping upright first.
- **Many fast blows during a wind-up.** Each white flash hides the glow for a moment. The pose must
  announce the attack by itself, and the glow must show between flashes.
- **The levelled polearm goes ahead of the blow.** The Charge hurts where the Warlord's body is, so the
  polearm reaches a hero in its path an instant before the hit lands. The boxes do not change; the pose
  must keep that gap too short to notice: the tip at most 90 px past the front of the hurtbox, a tenth of a second
  at the run's speed.
- **At the screen's edge.** The Cleave's draw-back or the end of a Charge may put the polearm off screen;
  enough of the body and the glowing arms must remain visible.
- **The polearm raised high.** From the far side of the lane the blade may reach the top of the screen or
  the HUD; the pose must still read from the body and arms.
- **Already at the edge, or already lined up.** The back-off or the line-up may last no time at all, and
  the crouch must still read from the first moment.
- **Moving in depth only.** Lining up for a Charge does not play a full forward stride.
- **The hero changes sides.** The Warlord turns between attacks and never during a wind-up.
- **Every hero has fallen.** It stops attacking, stands idle and no longer glows ember; in phase two the
  seams stay lit.
- **Play frozen.** During the impact freeze and the spell's cast, pose, cloak and glows hold still.
- **Very short or very long phases.** A tuned phase time still shows the whole phase from its first pose
  to its last.
- **Facing left.** The painted light is mirrored plainly, as accepted for the others; the glows stay on
  the same pieces.
- **Missing images.** A fresh clone has no Warlord art until the images are copied in;
  `docs/art-files.md` says so.
- **Release builds.** The painted Warlord and both glows work in the release export as in the editor.

## Requirements *(mandatory)*

### Functional Requirements

**The painted Warlord**

- **FR-001**: The Ash Warlord MUST be drawn from its painted pieces wherever it appears, with no
  silhouette piece, lean or code-drawn rim left.
- **FR-002**: The Warlord MUST have these animations, each readable: entry, idle, walk; Cleave wind-up,
  strike and recovery; Charge back-off, align, wind-up, run and stagger; Summon; recoil between attacks;
  phase shift; and death.
- **FR-003**: No gap or seam MUST show at any joint at the widest pose of any animation, facing either
  way, and the far hand MUST stay on the polearm's haft in every pose.
- **FR-004**: The cloak MUST sway as the Warlord moves and settle when it stands.
- **FR-005**: The entry, the walk and the back-off MUST follow the Warlord's actual speed so its feet do
  not visibly skate, and the run's steps MUST keep pace with the Charge's actual speed.
- **FR-006**: The Warlord MUST recoil when, and only when, the rules stagger it. A blow the rules do not
  let stagger it MUST change neither its pose nor its timing.
- **FR-007**: Every animation MUST follow the rules' modes and phase timing, including times and speeds
  changed with F5. The Cleave's widest arc MUST fall within the time the blow can land, and the death
  MUST finish within the tuned death time.
- **FR-008**: The white hit flash MUST cover every painted piece, including the polearm, the cloak and
  the seams.
- **FR-009**: At the Cleave's widest arc the blade MUST reach about as far in front as the blow does
  (205 px from the body's centre at today's tuning).

**The warnings**

- **FR-010**: The Cleave's wind-up, the Charge's wind-up and the Summon MUST each show a pose unlike the
  others'. The two wind-ups MUST also show the ember glow on both arms and the polearm. The glow MUST use
  the shared look values, applied with F5.
- **FR-011**: The ember glow MUST appear only in the Cleave's and the Charge's wind-up and end at once when
  the blow or the charge begins, the Warlord dies or the run ends. Nothing else MUST show it, the Summon
  and the phase shift included.
- **FR-012**: In the Charge's wind-up the polearm MUST be levelled in the direction of the coming run
  from the start of the pose to its end.
- **FR-013**: If the playtest finds an attack that could not be seen coming, the pose or the glow is
  changed, not the fight's tuning. Changing the shared glow values also changes the grunts and brutes, so
  it needs the owner's explicit yes.

**Phase two**

- **FR-014**: From the moment phase two begins until the Warlord is gone, its crown cracks and armour
  seams MUST glow crimson, steadily, in every pose. Only a white flash MAY cover the glow and only the
  final fade MAY dim it. In phase one they MUST NOT glow.
- **FR-015**: The seam glow MUST be clearly redder and steadier than the ember glow and MUST stay off
  the arms and the polearm. Its colour and strength MUST be adjustable without changing code.

**Play unchanged**

- **FR-016**: The Warlord's hurtbox and attack boxes MUST keep their M9c sizes and positions. The fight's
  tuning, the Warlord's decisions, its banner, its health bar and the darkened screen MUST NOT change.
- **FR-017**: The Warlord's body, at rest and without its arms, cloak and polearm, MUST fill at least two
  thirds of its hurtbox's width (74 of 110 px) and stay inside it. Its arms, shoulder armour and cloak MAY
  pass the hurtbox at rest by at most 8 px on each side; the polearm is free. It MUST stand 230 to 245 px
  tall to the tip of its crown, with its feet at the bottom of its hurtbox.
- **FR-018**: The hero, the grunts, the brutes, the beast and the training dummy MUST look and behave
  exactly as in M9c.

**The art pipeline**

- **FR-019**: The Warlord MUST be painted from the brief, one layer per rig piece, with the crown's and
  armour's seams on a layer of their own, and the painted hero, grunt and brute as style references.
- **FR-020**: Nothing MUST be exported to the game's art folder before the owner has seen the Warlord
  beside the hero, a grunt and a brute, all four filled solid black, and at real scale in the stage beside
  a brute and the hero, with its body width measured against its hurtbox, and has approved it. The
  temporary scene used for this MUST NOT be committed.
- **FR-021**: After approval, the pieces and the seam art MUST be exported to `godot/art/warlord/` at the
  shared scale, with a pivot list and a rig map, and a reassembled preview MUST be shown.
- **FR-021a**: Before any other animation is made, the owner MUST see the walk, the Cleave's wind-up and
  the levelled Charge pose in the game beside the hero, and approve them. A change of shape asked for here
  goes back to the painting and is approved again before its export.
- **FR-022**: Images MUST NOT be committed. They are stored in the owner's Google Drive, with links and
  checksums in `docs/art-files.md` and its checksum list, and logged in `docs/assets-log.md`; the layered
  source painting is stored with them.

**Shared parts and quality**

- **FR-023**: The Warlord MUST use the shared enemy rig, animator, glow, flash and clip-building
  approach. The animator MUST learn to follow the boss's modes without being copied. That change, and any
  other change to a shared part, MUST be recorded with its reason in the plan's Complexity Tracking.
- **FR-024**: The game MUST hold 60 fps at 1280x720 with V-Sync on, on the UHD 630, in phase two with two
  summoned grunts, two heroes and a spell cast.
- **FR-025**: The in-game checks in `godot/tools/checks/` MUST pass unedited, the grunt's and the brute's
  included; new checks for the Warlord MAY be added beside them.
- **FR-026**: The Quality Gate MUST pass: formatting, build and lint with no warnings, every test, and no
  script errors or warnings.

### Key Entities

- **Warlord painting**: the layered source painting the owner approves; every piece comes from it.
- **Piece**: one painted image the rig poses: head with crown, torso with armour, cloak, near and far
  upper arms, near and far forearms with fists, near and far thighs, near and far shins, and the polearm.
- **Seam art**: the crimson cracks and seams of the crown and the armour, kept apart from the pieces so
  that they can glow.
- **Pivot list and rig map**: where each piece's joint is, and how the pieces fit the Warlord's rig.
- **Warlord clips and config**: the Warlord's own animations, and the few values that tell the shared
  animator which clips to play, how fast the strides are and which pieces glow.
- **Warlord mode**: what the rules say it is doing now and how far through it is; the animations only
  read it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 0 silhouette parts remain on the Warlord, and all 15 animations in FR-002 are seen in play.
- **SC-002**: 0 visible gaps in any animation at its widest pose, facing left and right, and the far hand
  is never more than 3 px off the haft.
- **SC-003**: A planted foot drifts no more than 2 px against the ground during a steady entry, walk and
  back-off.
- **SC-004**: The owner names the attack before it lands or runs in ten wind-ups out of ten, with at
  least three Cleaves and three Charges, and names the Charge's direction every time.
- **SC-005**: The owner beats the Warlord within six attempts from the stage start and judges 100% of the
  defeats fair, with every attack visible in advance.
- **SC-006**: Shown ten phase-two pictures, at least four of them of a wind-up, the owner says correctly
  for all ten whether an attack is coming.
- **SC-007**: The Cleave's widest arc falls within the time the blow can land in every Cleave checked, at
  today's tuning and after the phase times are changed with F5.
- **SC-008**: The run's steps keep pace with the Charge in every Charge checked, at today's speed and
  after it is changed with F5.
- **SC-009**: In every attack checked, a Warlord hit mid-attack strikes at the same moment as one left
  alone, and a wind-up's glow is back on the first frame after the flash.
- **SC-010**: The Warlord's hurtbox and attack boxes match M9c to within 1 px, and the same scripted boss
  fight gives the same damage, reach, speeds and timing as M9c.
- **SC-011**: At rest the Warlord meets every size in FR-017.
- **SC-012**: The scene in FR-024 holds 60 fps for one minute on the UHD 630.
- **SC-013**: The hero, the grunts, the brutes and the beast show no visible difference from M9c.
- **SC-014**: The owner's approval of the painting is recorded before the first export, and of the first
  moves before any other animation is made; 0 images are in git, and every
  image has a Google Drive place, a checksum and an assets-log entry.
- **SC-015**: 0 unrecorded changes to the shared enemy parts, 0 copies of the animator, and every M9c
  in-game check passes unedited.
- **SC-016**: The Quality Gate passes with 0 warnings.

## Assumptions

- **The brief** is "The Ash Warlord (M9d)" in `docs/art-bible.md`, copied word for word from the live art
  bible on 2026-12-16.
- **The crown does not break.** "Its crown cracks and armour seams smoulder" is read as the brief puts it:
  cracks are painted in the crown from the start, and in phase two they and the seams begin to glow.
- **"Slimmer than the brute" means in proportion.** Two thirds of its hurtbox makes the Warlord's body at
  least 74 px wide against the brute's 56, at nearly twice the height.
- **The height is today's** (clarified). The brief gives none. The silhouette stands 240 px to the tip of its crown, over
  a 230 px hurtbox, so the painting keeps to 230 to 245 px.
- **The 8 px limit is the brute's.** The silhouette's cloak passes the hurtbox by 7 px today.
- **The Summon does not glow, and the phase shift's flare goes** (clarified). The ember glow means "this is
  about to hurt", and the Summon is not a hit: the grunts it calls give their own warnings. Today the phase
  shift flares the rim and the Summon does not. This is the one exception to the request's acceptance
  check 3, "every attack's wind-up shows its pose and the ember glow".
- **The rules may tell more, and decide nothing new.** Today the Warlord reports the Cleave and every part of
  the Charge as one "attacking" state. The animations need to know which part it is and how far along it is,
  so the rules will report that. What the Warlord does, and when, stays the same.
- **Seam art in as many files as needed.** The brief exports one seam image, but the crown and the torso move
  separately. The plan may split it so that each part follows its piece.
- **Attempts are counted from the stage start**, as the request says; M6b counted them from the jump to the
  boss. Winning sooner than the third attempt also passes, since the owner now knows the fight.
- **No Warlord art exists yet**, so no pipeline step is skipped.
- **The image editor must be reachable** by the coding agent before painting starts, and the art images
  must be in place on the machine that runs the checks.
- **Target hardware is the Intel UHD 630**, with V-Sync on.
- **Out of scope**: painting or animating the beast; new boss behaviour or attacks; changes to hitboxes or
  the fight's tuning; sound.
