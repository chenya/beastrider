# Feature Specification: M5b The Hero

**Feature Branch**: `feat/m5b-the-hero`

**Created**: 2026-12-06

**Status**: Draft

**Input**: User description: "m5b-the-hero: The hero becomes a cutout-animated silhouette whose
every move reads clearly, without changing how the game plays." (full description, acceptance
checks and out-of-scope list as given by the owner in the `/speckit-specify` request)

> **Note on technology names.** A few requirements below name parts of the stack: animation is
> presentation (built in the Godot editor, driven by GDScript), and the rules side (Rust) keeps
> every gameplay timing and changes only to expose a value the animation needs to read, or to
> load and check the three tuned animation values (clarified). These are
> constraints from the constitution (the Rust/GDScript split, Principle VI's cutout animation) and
> from the owner's acceptance checks 8, 9 and 10, not choices made by this spec. Every *how*
> (node layout, bones or plain pieces, how poses are blended) is left to the plan.

## Clarifications

### Session 2026-12-06

- Q: M5a's hero has no arms or weapon; how should it be rebuilt for animation? → A: From
  separate pieces: head with horned helm, torso with pauldrons, two arms, two legs and a weapon,
  with the cape kept as a piece that follows the torso.
- Q: What weapon should the hero carry? → A: A two-handed great axe: a long haft with a broad,
  crescent-edged head.
- Q: Should any animation values be tunable with F5, or all fixed in presentation code? → A: A
  small `animation` section of the tuning data: stride length (how far the hero travels per
  step) and breathing rate, checked on load and applied with F5; everything else stays fixed.
- Q: (raised while planning) The planning notes asked for a tuned walk reference speed and blend
  time in the look section; which set does the plan use? → A: Both merged into the `animation`
  section: stride length (in place of a reference speed, to the same effect), breathing rate and
  the blend time between standing and walking (narrowed while analysing to walking → standing
  only); the other animation timings stay fixed.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A blow with weight (Priority: P1)

When the player presses attack, the hero leans in and draws the weapon back for the whole
wind-up, swings it through while the blow can land, then follows through and recovers. The swing
is widest at the moment hits land, so what the player sees and what the game counts agree. If the
owner retunes the wind-up, active or recovery times and presses F5, the swing stretches or
shrinks to fit, and still peaks when hits land.

**Why this priority**: Weighty blows are the heart of Beastrider's feel, and the attack is the
move the player makes most. A swing out of step with its hits would make the game feel wrong.

**Independent Test**: Swing at the training dummy (F6) many times, watching the pose through each
phase. Then double and halve the hero's attack times in the tuning data, press F5, and swing again.

**Acceptance Scenarios**:

1. **Given** the hero is free, **When** attack is pressed, **Then** the hero draws the weapon back
   for the whole wind-up, swings through during the active phase, and follows through and returns
   to rest during recovery.
2. **Given** a swing at the dummy, **When** the blow lands, **Then** the weapon is at or within
   a few frames of its widest arc on the frame the dummy flashes.
3. **Given** the owner changes the hero's wind-up, active and recovery times and presses F5,
   **When** the hero swings, **Then** each part of the swing lasts exactly its new phase time and
   the widest arc still falls in the active phase.
4. **Given** a swing in progress, **Then** the weapon's sweep passes through the area the F2
   attack box marks, so a blow never visibly lands somewhere the box is not.

---

### User Story 2 - A hero who is alive in the lane (Priority: P1)

Standing still, the hero breathes slowly, its shoulders rising and falling. Walking, its legs
stride and its arms swing, at a pace that follows how fast it actually moves, so its feet never
appear to slide over the ground, whether it walks along the lane, up and down it (more slowly), or
diagonally. It faces left or right as before, and the facing is now visible from the pose: the
weapon is held on the side it faces.

**Why this priority**: The hero is on screen every second of a run. A hero gliding as a rigid
shape is what this milestone exists to fix.

**Independent Test**: Stand still for ten seconds; walk left, right, up, down and diagonally,
including short taps and long walks; turn back and forth.

**Acceptance Scenarios**:

1. **Given** the hero is standing still, **Then** it breathes slowly and visibly, and never stays
   perfectly frozen.
2. **Given** the hero walks in any direction, **Then** its legs stride and its arms swing, and a
   foot on the ground does not visibly slide along it.
3. **Given** the hero walks up or down the lane (slower than along it), **Then** its steps
   slow to match its speed, so the stride never looks hurried or dragged.
4. **Given** the hero stops, **Then** it settles back into the breathing pose without a snap;
   **given** it starts walking, **Then** the stride begins at once, since movement starts and
   stops instantly as in M1.
5. **Given** the hero turns, **Then** the whole body faces the new direction on the same frame,
   as it turns in play.

---

### User Story 3 - Hit, cast and fall (Priority: P1)

When an enemy's blow lands, the hero recoils and staggers for the whole hit-stun. When the player
casts, the hero raises the weapon overhead and holds it there until the spell's impact. At zero
health the hero falls and stays down until Game Over. A cast or a hit in the middle of a swing
cuts straight into the cast pose or the stagger: the animation follows the game and never holds
anything back.

**Why this priority**: Being hit and casting are the moments a fight turns. If the body does not
show them, or shows them late, the player loses track of what is happening.

**Independent Test**: Let grunts and brutes hit the hero, cast with a full meter (F9), cast in
the middle of a swing, get hit in the middle of a swing, and let the hero die.

**Acceptance Scenarios**:

1. **Given** a blow lands on the hero, **Then** the hero recoils away from the blow and staggers
   for exactly the hit-stun, and is free to move again the moment it ends.
2. **Given** the player casts, **Then** the hero raises the weapon overhead and holds it there
   while everything else is frozen, until the spell's impact, then returns to rest.
3. **Given** the hero is mid-swing, **When** the player casts, **Then** the cast pose begins on
   that frame; **When** instead a blow lands, **Then** the stagger begins on that frame.
4. **Given** the hero's health reaches zero, **Then** the hero falls to the ground and stays
   down, without breathing, until Game Over and the restart.
5. **Given** the hero is hit, **Then** its invulnerability blink stays as visible as in M4b.

---

### User Story 4 - The same fight, the same light (Priority: P1)

Only the hero's look changes. With F2 on, the hero's hurtbox and attack box have their M4b sizes
and positions in every pose. With the M4b tuning values, the fight plays exactly as before. The
rim of light sits on the side of every piece facing the glow, in every pose and both facings, and
the hit flash covers the whole hero.

**Why this priority**: The slice passed its go or no-go playtest as it plays now, and M5a's look
was approved. Animating the hero must not change either.

**Independent Test**: Turn on F2 and watch the boxes through every move; play a run with the M4b
tuning values; let the hero be hit while facing each way and in each pose.

**Acceptance Scenarios**:

1. **Given** F2 is on, **When** the hero idles, walks, swings, staggers, casts and falls,
   **Then** its hurtbox and attack box keep their M4b sizes and positions throughout.
2. **Given** the M4b tuning values, **When** the owner plays a run, **Then** the fight plays as
   in M4b: the same speeds, timings, damage, waves, drops and spell.
3. **Given** any pose and either facing, **Then** every visible piece of the hero shows its rim on
   the side toward the glow, and no rim appears on the far side.
4. **Given** a blow lands on the hero in any pose, **Then** the hit flash covers every piece of
   the hero, weapon included.

---

### User Story 5 - Still 60 fps, original and clean (Priority: P2)

The owner gets ten enemies on screen, casts the spell and fights for a minute on the target
machine with V-Sync on. Then the owner checks the assets log, runs the Quality Gate and commits.

**Why this priority**: Principle V applies to every milestone, and Principle VI requires the
assets log; this milestone adds animation every frame but no new effects.

**Independent Test**: With F3 and F7, bring ten enemies into play, cast with F9 and fight for 60
seconds by the clock (F4 to stay alive), watching the FPS. Then read the assets log, run the
Quality Gate and `git status`.

**Acceptance Scenarios**:

1. **Given** ten enemies on screen and both torches lit, **When** the owner fights for one minute
   and casts the spell, **Then** the FPS stays at 60, apart from the first second and the intended
   freezes.
2. **Given** the finished milestone, **Then** the assets log lists every outside asset with its
   source and licence, or still states that none was used.
3. **Given** the work is finished, **Then** `cargo fmt --check`, `cargo build` and `cargo clippy`
   show no warnings, the editor shows no GDScript errors or warnings, and `git status` is clean
   after committing.

---

### Edge Cases

- **The impact freeze (hit stop)**: while play is frozen after a blow, the hero's pose holds
  still with everything else, and resumes from the same point when play resumes.
- **The cast freeze**: everything else is frozen, but the hero's raise-and-hold plays, since the
  cast is the hero's own move.
- **Turning**: the hero cannot turn during a swing, stagger or cast (as in M4b), so the pose never
  flips mid-move; turning while walking flips the body and the stride carries on.
- **Very short or very long tuned phases**: a wind-up, active or recovery time near the smallest
  value the tuning allows still shows its part of the swing (perhaps briefly), and a long one
  holds or slows the pose rather than looping it.
- **Pushed by a blow**: the hero's knockback slide during hit-stun shows the stagger, not a walk.
  A slide that outlasts the stun (a brute's, by about 3 frames) shows the rest pose the stagger
  ends in, so there is no visible jump (accepted while analysing).
- **Pressing into the lane edge**: a hero held against a lane limit does not move, so it does not
  walk on the spot; it breathes.
- **A blow during the fall or after Game Over**: nothing changes the fallen pose; it stays down.
- **The restart (R)**: the new run's hero starts in the breathing pose, with no leftover pose
  from the last run.
- **Pieces beyond the box**: the weapon, horns and swinging limbs may reach beyond the hurtbox, as
  M5a's ornaments did; the torso, head and legs together still cover it at rest, so a blow that
  visibly misses the body never lands.
- **Depth sorting**: the hero still sorts against torches and enemies by its feet, whatever pose
  its pieces are in.
- **Grunts, brutes and the dummy**: unchanged; they stay the M5a static silhouettes.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The hero MUST be drawn as a cutout: separate original silhouette pieces that move
  against each other (clarified): a head with the horned helm, a torso with the pauldrons, two
  arms, two legs, a weapon (a two-handed great axe with a long haft and a broad, crescent-edged
  head, clarified), and the cape, which follows the torso. It
  MUST keep M5a's look: near-black pieces, the pale bone rim and a distinct outline, so it is
  still told apart from grunts and brutes at a glance.
- **FR-002**: The hero MUST have a distinct, readable pose or motion for each of: idle
  (breathing), walk, wind-up, strike, recovery, hit-stun, cast and death.
- **FR-003**: Each pose or motion MUST follow the hero's state on the rules side, starting on the
  same frame as the state it shows. Moving from one to another MUST NOT show a broken pose (pieces
  apart, a limb flipping through the body) or a jarring jump; any smoothing MUST be short enough
  that the new move is visibly under way on its first frame.
- **FR-004**: The walk MUST play at a pace set by the hero's actual speed in every direction
  divided by the tuned stride length (how far the hero travels per step), so a foot on the ground
  does not visibly slide over it at the tuned speeds, including the slower walk up and down the
  lane. Standing still, or held against a lane limit, MUST show the idle
  breathing, not a walk.
- **FR-005**: The attack MUST map wind-up, strike and recovery onto the hero's actual wind-up,
  active and recovery phases, with each part lasting exactly its tuned time, so changing those
  times and pressing F5 stretches or shrinks the swing. The weapon's widest arc MUST fall within
  the active phase, and the weapon's sweep MUST pass through the area of the attack box.
- **FR-006**: A cast MUST show the hero raising the weapon overhead and holding it until the
  spell's impact; a blow MUST show the hero recoiling away from it and staggering for the whole
  hit-stun; at zero health the hero MUST fall and stay down until the restart. A cast or a blow
  during a swing MUST cut straight into the cast or the stagger.
- **FR-007**: The animation MUST never decide or delay when a move, phase or state starts or ends;
  all gameplay timing stays on the rules side, and the animation only follows it.
- **FR-008**: The hero MUST face left or right as it does in play, with its facing visible in the
  pose, and MUST NOT turn in the middle of a swing, stagger or cast.
- **FR-009**: Every piece MUST show its rim of light on the side toward the glow, in every pose
  and both facings. The hit flash MUST cover every piece, weapon included, and the invulnerability
  blink MUST stay as visible as in M4b.
- **FR-010**: During the impact freeze the hero's pose MUST hold; during the cast freeze the
  cast pose MUST play.
- **FR-011**: Play MUST be unchanged: the hero's hurtbox and attack box MUST keep their M4b sizes
  and positions in every pose, the M4b tuning values MUST produce the same fight, and R MUST still
  restart in under two seconds, with the new hero in its idle pose.
- **FR-012**: The animation MUST be built in the Godot editor and driven by presentation code.
  The rules side MAY change only to expose a value the animation needs to read (such as the
  hero's facing, attack phase and its progress, hit-stun, or movement) and MUST NOT change any
  rule or timing, except to load and check the animation values (FR-017).
- **FR-013**: The hero's pieces MUST be original shapes made in the project. Any outside asset
  MUST be listed with its source and licence in the assets log.
- **FR-014**: Grunts, brutes and the training dummy MUST stay as they are in M5a.
- **FR-015**: The hero MUST look and move the same in debug and release builds; the debug overlay,
  F1–F9 and F2's outlines MUST keep working.
- **FR-016**: M5a's look, M4b's potions, meter and spell, M4a's waves, brute, turns and score,
  M3's fight and M2's debug tools MUST keep working as before.

- **FR-017**: The stride length, the breathing rate and the blend time when the hero stops walking MUST be read from a small animation section of the tuning data (clarified), checked like
  the existing values, and applied live by F5 with the M2a reload rules (all or nothing): a bad
  value (missing, a stride length or breathing rate of zero or less, or a negative blend time)
  MUST be rejected with a message naming the field, keeping the previous values. All other
  animation timings (the fall, the recoil) stay fixed in presentation code, and moves into a
  swing, stagger, cast or fall are never smoothed (FR-003).

### Key Entities

- **Hero body**: the hero's cutout: a head with the horned helm, a torso with the pauldrons, two
  arms, two legs, a great axe and the cape, each a near-black piece with its own rim, posed together.
- **Hero move**: one of idle, walk, wind-up, strike, recovery, hit-stun, cast and death; each is
  shown by a pose or motion and follows the hero's state on the rules side.
- **Animation tuning**: the stride length, the breathing rate and the blend time when the hero
  stops walking (FR-017), in their own section of the tuning data.
- **Phase progress**: how far the hero is through its current timed state (a swing phase, the
  hit-stun, the cast), read from the rules side to pose the body.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Watching the hero idle, walk, swing, get hit, cast and fall, the owner names each
  move from the pose alone, 8 out of 8, and sees no broken or snapping pose over a full run.
- **SC-002**: Walking left, right and on the four diagonals at the tuned speeds, a planted foot
  moves no more than 2 px along the lane relative to the ground (its horizontal position, since
  walking up or down the lane moves the whole hero up the screen). Walking straight up or down,
  the walk plays at speed ÷ stride length steps per second, and the owner judges by eye that it
  never looks hurried or dragged.
- **SC-003**: Over 20 swings at the dummy, the dummy flashes while the weapon is within a few
  frames of its widest arc every time; after doubling and after halving the attack times with
  F5, the same holds and each part of the swing lasts its new time.
- **SC-004**: Over 10 casts and 10 hits taken mid-swing, the cast pose or the stagger starts on
  the same frame as the cast or the hit, every time.
- **SC-005**: In screenshots of every move in both facings, every piece's rim is on the side
  toward the glow, and the hit flash covers every piece.
- **SC-006**: With F2 on, the hero's hurtbox and attack box match their M4b sizes and positions
  to the pixel in every move; a run with the M4b tuning values plays as before; the earlier
  scripted checks for M4a, M4b and M5a still pass; R restarts in under two seconds, 10 times out
  of 10.
- **SC-007**: With ten enemies on screen, both torches lit and a cast, the FPS stays at 60 for 60
  seconds on the target machine, apart from the first second and the intended freezes.
- **SC-008**: The assets log lists every outside asset with its source and licence (or still
  says none was used).
- **SC-009**: `cargo fmt --check`, `cargo build` and `cargo clippy` produce 0 warnings, the editor
  shows 0 GDScript errors or warnings, and `git status` is clean after committing.
- **SC-010**: Changing the stride length, the breathing rate or the blend time and pressing F5
  changes the walk, the breathing or the change between them on the next frame; each bad value is rejected with a message naming it.

## Assumptions

- **The hero's silhouette is rebuilt** (clarified). M5a's hero is a cape, one leg piece,
  pauldrons and a horned helm, with no arms or weapon. It is rebuilt from a head with the horned
  helm, a torso with the pauldrons, two arms, two legs and a weapon, keeping the cape as a piece
  that follows the torso, and M5a's near-black body and bone rim, so it still reads as the same
  hero.
- **The weapon** (clarified) is an original two-handed great axe, a long haft with a broad,
  crescent-edged head, held in both hands and sized to the attack box's reach; the exact outline
  is left to the plan and the owner's eye. Like the M5a ornaments, it may reach
  beyond the hurtbox; it never changes a box.
- **The hit flash** has been bone-coloured since M5a; "the white hit flash" in the owner's check 5
  means that flash.
- **The widest arc "coincides" with hits landing** when it falls within the active phase, the
  only time a blow can land; with a few frames' allowance at 60 fps for very short tuned phases.
- **Values the rules side does not yet expose** (the hero's facing, attack phase and progress
  through it, hit-stun, movement) may be added as read-only values, as check 9 allows. No rule or
  timing changes.
- **Animation values** (clarified): the stride length, the breathing rate and the blend time
  when the hero stops walking are tuned (starting to walk always cuts, so the stride begins at
  once), in a small section of the tuning data loaded and
  checked by the rules side's existing loader, as M5a's look values were; this is the one loader
  change besides any read-only value. The other animation timings (the fall, the recoil) are
  presentation constants, as M4b's flash and blink timings were. The walk pace is the hero's speed
  divided by the stride length, so the tuned speeds still set how fast it moves.
- **Death and Game Over**: the hero falls with the same timing as M4b's tip-over (or close to it)
  and lies still; Game Over appears when it does in M4b.
- **Target hardware is the Intel UHD 630**, with the Compatibility renderer and V-Sync on.
- **Out of scope** (owner's list): animating grunts and brutes, potion or spell visual changes
  beyond the cast pose, new moves, jump, sound and painted art.
- **Golden Axe** is named only for the feel of weighty, readable blows; no character, pose or
  asset from it is copied (Principle VI).
- **Acceptance check mapping**: 1 → US1–US3 / FR-002, FR-003 / SC-001; 2 → US2 sc. 2–3 / FR-004 /
  SC-002; 3 → US1 / FR-005 / SC-003; 4 → US3 sc. 3 / FR-006, FR-007 / SC-004; 5 → US4 sc. 3–4 /
  FR-009 / SC-005; 6 → US4 sc. 1–2 / FR-011 / SC-006; 7 → US5 sc. 1 / SC-007; 8 → FR-007; 9 →
  FR-012, FR-017 / SC-010; 10 → FR-013 / SC-008; 11 → US5 sc. 3 / SC-009.
