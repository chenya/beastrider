# Feature Specification: M9b The Grunt

**Feature Branch**: `feat/m9b-the-grunt`

**Created**: 2026-12-13

**Status**: Draft

**Input**: User description: "m9b-the-grunt: The grunt becomes a painted, animated enemy, and the
game gains the shared enemy rig, animator and telegraph that the brute and the Warlord will reuse."
(full description, pipeline steps, acceptance checks and out-of-scope list as given by the owner in
the `/speckit-specify` request; the grunt's brief is "The grunt (M9b)" in `docs/art-bible.md`)

> **Note on technology and tool names.** A few requirements below name the image editor, file
> locations, the placement tool, and the split in which visual changes are presentation only. These
> are the owner's own pipeline and acceptance checks 12 and 13, and constitution Principles III, IV
> and VI, not choices made by this spec. Every *how* is left to the plan.

## Clarifications

### Session 2026-12-13

- Q: The brief makes the grunt about a head shorter than the hero, but its hurtbox is 100 px tall and
  the hero's 96 px; should it be drawn shorter than its box or fill it? → A: Shorter, 82 to 85 px, with
  the feet at the bottom of the box; the empty space above the hood is accepted.
- Q: How should the ember glow behave during the wind-up? → A: It rises quickly to full, in about 0.1
  seconds, then holds until the strike begins.
- Q: Should M9b be one milestone or split now into two? → A: One milestone, with the on-foot grunt
  finished and playable first; the beast rider is split off only if time runs out.
- Q: What should a grunt look like when it stands still but isn't waiting for its turn? → A: Two
  animations: waiting is tense and restless (shuffling, blade ready); idle is calm breathing, shown
  when there is nobody left to fight.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The painted grunt fights as before (Priority: P1)

The owner plays the stage and every grunt is a painted, hooded, hunched figure with a notched hooked
blade, lit by the dusk sky like the hero. It walks in with a stride that matches its speed, shuffles
and sways while waiting its turn, winds up, slashes, recovers, flinches when hit, falls flat and
scrambles up when the spell knocks it down, and crumples and fades when killed. The fight itself is
the one the owner already knows.

**Why this priority**: This is the milestone. The grunt is the enemy players see most, and it is the
one that now looks out of place beside the painted hero.

**Independent Test**: Play the stage from the start through encounter 2; let grunts wait, strike,
be hit, be knocked down by the spell and die, and compare the fight with M9a.

**Acceptance Scenarios**:

1. **Given** a grunt enters, waits, approaches, attacks, retreats, is hit, is knocked down or dies,
   **When** it is drawn, **Then** it is the painted grunt in an animation that fits what it is doing,
   and no silhouette piece or code-drawn rim is left on it.
2. **Given** any grunt animation, **When** it reaches its widest pose, **Then** no gap or seam shows
   at any joint or at the blade's grip, facing left or right.
3. **Given** a grunt walks at any speed, **When** its feet touch the ground, **Then** they do not
   visibly skate; a grunt standing at its waiting spot is restless, shuffling with its blade ready.
4. **Given** the spell knocks a grunt flat, **When** its knockdown runs, **Then** it falls, lies
   still and is back on its feet by the moment it can act again.
5. **Given** every hero has fallen, **When** a grunt is left with nobody to fight, **Then** it goes slack
   and breathes calmly, visibly different from waiting.
6. **Given** a grunt is hit, **When** the white flash plays, **Then** it covers every painted piece,
   including the blade.
7. **Given** the F2 boxes are on, **When** a grunt stands, attacks and rides, **Then** its hurtbox and
   attack boxes have their M9a sizes and positions.

---

### User Story 2 - Every grunt attack can be seen coming (Priority: P1)

Painted grunts no longer have the rim that flared on a wind-up. Instead, before every strike the
grunt draws its blade back and its striking arm and blade glow a warm ember colour. In a crowd, the
owner picks out the attacker at once and has the same time to react as before.

**Why this priority**: Without a telegraph at least as clear as the old one, the fight becomes
unfair, and play must not change. The brute and the Warlord will rely on the same telegraph.

**Independent Test**: Let three or more grunts surround the hero and watch wind-ups; then play three
runs from the stage start and judge every hit taken.

**Acceptance Scenarios**:

1. **Given** three or more grunts on screen, **When** one winds up, **Then** its drawn-back pose and
   glowing arm and blade make it easy to pick out from the others.
2. **Given** a grunt is winding up, **When** the strike begins, **Then** the blade's widest arc meets
   the moment the hit can land, and the glow ends as the strike begins.
3. **Given** a grunt is hit, knocked down or killed during its wind-up, **When** the wind-up stops,
   **Then** the glow stops with it and does not linger on the flinch, fall or death.
4. **Given** the glow's colour, strength or rise time is changed in the look section of the tuning data,
   **When** F5 is pressed, **Then** the next frame uses it; a bad value is rejected with its field
   named and the previous look kept.
5. **Given** the grunt's attack phase times are changed in the tuning data, **When** F5 is pressed,
   **Then** the next attack's animation and glow follow the new times.
6. **Given** three runs from the stage start, **When** the owner judges every hit taken from a grunt,
   **Then** each could be seen coming, at least as clearly as with the old rim flare.

---

### User Story 3 - Riders and summoned grunts match (Priority: P2)

In encounter 3 the grunt riding the beast is the same painted grunt, sitting in the saddle and leaning
into the tail sweep. The grunts the Ash Warlord summons look and move like every other grunt.

**Why this priority**: A silhouette grunt left in one place would break the new look, but the wave
grunts prove the art and the rig first.

**Independent Test**: Play encounter 3 until the rider has swept its tail and been thrown off; then
play the Warlord fight until it summons grunts.

**Acceptance Scenarios**:

1. **Given** a grunt rides the beast, **When** the pair moves and stands, **Then** the grunt sits on the
   beast with bent legs, not standing on it, and stays in place as the beast bobs.
2. **Given** the mounted grunt attacks, **When** the tail sweep winds up and lands, **Then** the rider
   leans into it in time with the sweep, its striking arm and blade glow through the wind-up, and the
   beast's own rim flare is unchanged.
3. **Given** the rider is thrown off, **When** it lands, **Then** it goes straight to its on-foot
   animations with no riding pose left over.
4. **Given** the Warlord summons grunts, **When** they enter and fight, **Then** they are the painted
   grunt with the same animations and telegraph.

---

### User Story 4 - The grunt is painted to the owner's approval (Priority: P1)

The coding agent paints the grunt from the brief, one layer per rig piece, with the painted hero as
the style reference. The owner sees it beside the hero, sees it filled solid black, and sees how its
body width and height compare with its hurtbox, then approves it or asks for changes. Only after that are the
pieces exported, placed in the rig and logged.

**Why this priority**: A painting the owner rejects after export means redoing every later step.

**Independent Test**: Check the owner's approval was recorded before any export, then check the
reassembled preview, the stored images and the assets log.

**Acceptance Scenarios**:

1. **Given** the grunt is painted, **When** the first pass ends, **Then** the owner has a preview beside
   the hero, a solid-black preview and the body's width and height against the hurtbox, and nothing has been
   exported.
2. **Given** the solid-black preview, **When** the owner glances at it, **Then** the hood and the hunch
   are recognisable.
3. **Given** the owner approves, **When** the second pass ends, **Then** every piece exists with its
   pivot, and a reassembled preview shows no gaps.
4. **Given** the finished pieces, **When** the repository is inspected, **Then** it holds no image, and
   it lists each image's place in the owner's Google Drive, its checksum and its assets-log entry.

---

### User Story 5 - Ready for the brute, and still fast (Priority: P2)

The rig, the animator and the telegraph are shared by enemies, so M9c can give the brute its own art
and clips without copying any of it. Until then the brute, the Warlord and the beast look and behave
as they did, and the game still runs at full speed with a screen full of painted grunts.

**Why this priority**: It protects the rest of the character track and the target hardware, and is
checked once the grunt is in.

**Independent Test**: Review that nothing grunt-specific sits in the shared parts; fight a brute, the
beast and the Warlord; then run the heaviest scene on the UHD 630 with the F1 overlay open.

**Acceptance Scenarios**:

1. **Given** the shared enemy parts, **When** they are reviewed, **Then** everything specific to the
   grunt is in its art, its rig map and its clips.
2. **Given** a brute, the Warlord and the beast, **When** they move, attack, are hit and die, **Then**
   they look and behave as in M9a, rim-flare telegraphs included.
3. **Given** ten painted grunts animating, two painted heroes, the beast and a spell cast, **When** run
   on the UHD 630 with V-Sync on, **Then** the game holds 60 fps.

---

### Edge Cases

- **Interrupted animation.** A grunt hit mid-stride, mid-wind-up or mid-recovery goes to its flinch
  at once; timing follows the rules, never the end of a clip.
- **Hit while already stunned.** The flinch starts again with the new stun.
- **Killed while knocked down or winding up.** The death cuts at once to a matching pose: lying if the
  grunt is still down, else a low crouch. It never pops upright first, a grunt nearly back on its feet
  never snaps flat, and the fade still ends when the grunt is removed.
- **Play frozen.** During the impact freeze and the spell's cast, the grunt's pose and glow hold
  still with the rest of play.
- **Very short or very long phases.** A tuned phase time, however short or long, still shows the whole
  phase from its first pose to its last.
- **Slow and sideways movement.** Drifting at a waiting spot, moving in depth only and being pushed
  back do not play a full forward stride.
- **A wind-up shorter than the glow's rise.** The glow still reaches full strength before the strike.
- **Many attackers.** In co-op more grunts may attack at once; each shows its own glow.
- **Facing left.** The painted light is mirrored plainly, as accepted for the hero in M9a; the glow
  stays on the same arm and blade.
- **Flash during a glow.** The white hit flash wins over the ember glow.
- **Tuning data missing or rejected.** The grunt keeps the last good look; F5 never leaves it
  invisible or half changed.
- **Missing images.** A fresh clone has no grunt art until the images are copied in, as for the hero;
  `docs/art-files.md` says so.
- **Release builds.** The painted grunt and its telegraph work in the release export as in the editor.

## Requirements *(mandatory)*

### Functional Requirements

**The painted grunt**

- **FR-001**: Every grunt in the game (wave grunts, the beast's rider, the Warlord's summoned grunts)
  MUST be drawn from the painted grunt pieces, with no silhouette piece or code-drawn rim left.
- **FR-002**: The grunt MUST have these animations: idle, walk, waiting, wind-up, strike, recovery,
  hit-stun, knocked down and getting up, dying, riding, and riding sweep; each MUST be readable. Waiting
  MUST be tense and restless, with the blade ready; idle MUST be calm breathing, shown when no hero is
  left to fight (clarified).
- **FR-003**: No gap or seam MUST show at any joint or at the blade's grip at the widest pose of any
  animation, facing either way.
- **FR-004**: The walk MUST follow the grunt's actual movement so its feet do not visibly skate, and a
  grunt standing still while it waits MUST keep moving slightly.
- **FR-005**: Every animation MUST follow the rules' modes and phase timing, including times changed
  with F5: the strike's widest arc MUST meet the moment the hit can land, getting up MUST finish within
  the existing knockdown time, and dying MUST finish within the existing fade time.
- **FR-006**: The riding grunt MUST sit on the beast with bent legs, follow its bob, and lean into the
  tail sweep in time with the sweep's phases.
- **FR-007**: The white hit flash MUST cover every painted piece, including the blade.

**The telegraph**

- **FR-008**: Every grunt wind-up, on foot and mounted, MUST show a pose that clearly announces the
  blow (the blade drawn back on foot, the lean when mounted) and a warm ember glow on the striking arm
  and blade. The glow MUST rise to full strength in about 0.1 seconds, hold until the strike begins, and
  end there (clarified). It MUST appear only for a wind-up and MUST end at once when it is interrupted.
- **FR-009**: The glow's colour, strength and rise time MUST come from the look section of the tuning
  data and be applied live with F5; a bad value MUST be rejected with its field named and the previous
  look kept.
- **FR-010**: The wind-up's length MUST NOT change; if the playtest finds a hit that could not be seen
  coming, the glow or the pose is changed, not the fight's tuning.

**Play unchanged**

- **FR-011**: Grunt hurtboxes and attack boxes MUST keep their M9a sizes and positions, and the fight's
  tuning and enemy behaviour MUST NOT change.
- **FR-012**: The painted grunt's body, at rest and without its arms and blade, MUST fill at least two
  thirds of its hurtbox's width.
- **FR-013**: The painted grunt, standing at rest in its hunch, MUST be 82 to 85 px tall in the game,
  about a head shorter than the hero, with its feet at the bottom of its hurtbox. The hurtbox keeps its
  100 px height, so about 15 px above the hood stays empty (clarified).
- **FR-014**: Brutes, the Warlord, the beast and the training dummy MUST look and behave exactly as in
  M9a, including their rim-flare telegraphs.

**The art pipeline**

- **FR-015**: The grunt MUST be painted from the brief in `docs/art-bible.md`, one layer per rig piece,
  legs cut at the knee, with the painted hero as the style reference.
- **FR-016**: Nothing MUST be exported before the owner has seen the grunt beside the hero, filled
  solid black, and its body's width and height against its hurtbox, and has approved it.
- **FR-017**: After approval, every piece MUST extend past its joint and be exported at the hero's
  shared scale with a pivot list and a rig map, and a reassembled preview MUST be shown.
- **FR-018**: Images MUST NOT be committed. They are stored in the owner's Google Drive, with links and
  checksums in `docs/art-files.md` and its checksum list, and logged in `docs/assets-log.md`; the
  layered source painting is stored with them.

**Shared parts and quality**

- **FR-019**: The enemy rig, animator and telegraph MUST be shared, so the brute can use them in M9c
  without copying; only the art, the rig map and the clips are specific to the grunt. The M9a placement
  tool MUST place the grunt from its rig map.
- **FR-020**: Visual changes MUST be presentation only; the rules side MAY change only to expose
  read-only values the drawing needs (such as mode, phase progress, speed, facing and the ridden beast),
  and to read and check the look values (FR-009 and a painted enemy's rim width). Such changes MUST NOT
  alter play.
- **FR-021**: The game MUST hold 60 fps at 1280x720 with V-Sync on, on the UHD 630, with ten painted
  grunts animating, two painted heroes, the beast and a spell cast.
- **FR-022**: The Quality Gate MUST pass: formatting, build and lint with no warnings, every test, and
  no script errors or warnings.

### Key Entities

- **Grunt painting**: the layered source painting the owner approves; every piece comes from it.
- **Piece**: one painted image the rig poses: head and hood, torso and cloak, near upper arm, near
  forearm with fist, far arm, near and far thighs, near and far shins, and the blade.
- **Pivot list and rig map**: where each piece's joint is, and how the pieces fit the grunt's rig.
- **Enemy rig and animator**: the shared parts that pose any enemy from what the rules say it is doing.
- **Telegraph glow**: the warm light on a striking limb and weapon during a wind-up; its colour,
  strength and rise time are tuning values in the look section.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 0 silhouette grunts remain anywhere in the game, and all 11 animations in FR-002 are seen
  in play.
- **SC-002**: 0 visible gaps or seams in any animation at its widest pose, facing left and right.
- **SC-003**: A planted foot drifts no more than 2 px against the ground during a steady forward walk.
- **SC-004**: With three or more grunts on screen, the owner names the attacking one before its strike
  lands, every time, across ten wind-ups.
- **SC-005**: In three runs from the stage start, the owner judges 100% of the hits taken from grunts
  to have been visible in advance.
- **SC-006**: The strike's widest arc falls within the time the hit can land in every attack checked,
  both at today's tuning and after the phase times are changed with F5.
- **SC-007**: A changed glow value shows within one frame of F5; every bad value is rejected with its
  field named.
- **SC-008**: Grunt hurtboxes and attack boxes match M9a to within 1 px, and the same scripted fight
  gives the same damage, reach, speeds and timing as M9a.
- **SC-009**: At rest the grunt's body fills at least 35 px of its 52 px hurtbox width, and the grunt
  stands 82 to 85 px tall.
- **SC-010**: The heaviest scene in FR-021 holds 60 fps for one minute on the UHD 630.
- **SC-011**: Brutes, the Warlord and the beast show no visible difference from M9a.
- **SC-012**: The owner's approval is recorded before the first export; 0 images are in git, and every
  image has a Google Drive place, a checksum and an assets-log entry.
- **SC-013**: The Quality Gate passes with 0 warnings.

## Assumptions

- **The brief is the art bible's.** "The grunt (M9b)" was written in the live art bible and copied to
  `docs/art-bible.md` on 2026-12-13. No grunt art exists yet, so no pipeline step is skipped.
- **One blade, in the near hand.** The brief's single blade replaces the two on today's symmetrical
  silhouette. Its attack box does not change.
- **Ten pieces, as in the brief.** The far arm is one piece; it is split at the elbow only if a clip
  needs the bend.
- **The mounted wind-up glows too.** Today the rider's rim flares with the beast's through the sweep,
  so the painted rider's arm and blade glow in its place. The beast's flare stays.
- **No tint and no masks.** Grunts all look alike; player 2's blue stays unique to player 2.
- **Health bars and points are unchanged**, as are spawning, turn-taking and knockback.
- **One milestone, on-foot grunt first (clarified).** The grunt on foot (User Stories 1, 2 and 4),
  summoned grunts included, is finished and playable before the beast rider is started. Only if the
  milestone cannot be finished in about two weeks is the rider split off into a second part
  (constitution Principle II); until then nothing is dropped.
- **The image editor must be reachable** by the coding agent before the painting starts; its connection
  failed at the start of the session in which this spec was written.
- **Target hardware is the Intel UHD 630**, with V-Sync on.
- **Out of scope**: painting or animating the brute, the Warlord or the beast; new enemy behaviour;
  changes to hitboxes or fight tuning; sound.
