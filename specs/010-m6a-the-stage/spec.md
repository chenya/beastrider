# Feature Specification: M6a The Stage

**Feature Branch**: `feat/m6a-the-stage`

**Created**: 2026-12-07

**Status**: Draft

**Input**: User description: "m6a-the-stage: Turn the single-screen arena into a short
side-scrolling stage with locked encounter zones, ending in Stage Clear." (full description,
acceptance checks and out-of-scope list as given by the owner in the `/speckit-specify` request)

> **Note on technology names.** A few requirements below name parts of the stack: the camera,
> the locking, the encounter triggers and the stage's progress belong to the rules side (Rust),
> and the scrolling layers, the GO sign and the Stage Clear screen are presentation (GDScript)
> reading from it. These are constraints from the constitution (the Rust/GDScript split,
> Principle VII's player index) and from the owner's acceptance check 11, not choices made by
> this spec. Every *how* (node layout, how layers scroll, the data's exact shape) is left to the
> plan.

## Clarifications

### Session 2026-12-07

- Q: What should the landscape along the stage look like beyond M5a's three landform bands? → A:
  The bands extended across the stage plus a few original landmark silhouettes (4–6 kinds, such
  as dead trees, a broken wall, a standing stone, a ruined gate), reused on the landform and
  ground layers so each screen looks different.
- Q: How should a run's score, kills and time show on Game Over, and should a clock show during
  play? → A: Both end screens show the score, kills, elapsed time and session best; Game Over
  also shows the encounter reached (for example "Encounter 3 of 4") in place of "Wave reached";
  no clock during play.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The march (Priority: P1)

The run starts at the stage's left edge, with the hero at the left of the screen and a dusk
landscape ahead. Walking right, the view follows and the world slides past: the sky stays still,
the far landforms drift slowly, the nearer ones faster, and the ground and the torches standing
at intervals along the way pass at the hero's own pace. The view never goes back, so the left
edge of the screen is a wall the hero cannot cross. The march feels like pushing into hostile
land, not walking around a room.

**Why this priority**: Moving through a world is what turns Ashen Stand's arena into a
Beastrider stage. Without the march there are no encounters to lock.

**Independent Test**: From the start of a run, walk right to the first encounter and back
toward the left; walk up and down the lane on the way; watch the layers and the torches.

**Acceptance Scenarios**:

1. **Given** a new run, **Then** the hero starts at the stage's left edge and the view shows the
   beginning of the stage.
2. **Given** the hero walks right, **When** it nears the view's leading part, **Then** the view
   follows smoothly, with no jumps or jitter, and the hero stays on screen.
3. **Given** the view has moved on, **When** the hero walks left, **Then** the view does not
   follow back, and the hero stops at the left edge of the screen.
4. **Given** the hero walks anywhere along the stage, **Then** it stays within the lane's top and
   bottom limits, as in Ashen Stand.
5. **Given** the view moves, **Then** the sky does not move, each landform layer moves at its own
   speed with nearer layers faster, and the ground and torches move with the hero's world.
6. **Given** a potion was left behind, **When** it scrolls off the screen, **Then** it is gone and
   is not there if the hero could look back.

---

### User Story 2 - Locked encounters (Priority: P1)

At each encounter point along the stage, the view stops and the edges of the screen become walls.
Enemies stream in from both edges, wave after wave from that encounter's list, with the wave
banner, the attack turns, the spacing between enemies, the potion drops and the score working as
they do in Ashen Stand. When the encounter's last enemy falls, a blinking "GO →" sign appears at
the right of the screen and the view is free to follow again; walking on hides the sign.

**Why this priority**: The locked encounter is the stage's fight. It must play exactly like the
fight the owner has already approved, inside a screen that holds everyone in.

**Independent Test**: Walk to each encounter point, fight every wave there, push against both
screen edges with the hero, knock enemies into them, then walk on after the GO sign.

**Acceptance Scenarios**:

1. **Given** the hero reaches an encounter point, **Then** the view stops there and does not move
   again until the encounter is cleared.
2. **Given** an encounter is locked, **Then** neither the hero nor any enemy that has entered the
   screen can leave it, including by walking, by knockback or by the spell's push.
3. **Given** an encounter is locked, **Then** its waves run in the order its data lists them,
   each opened by the wave banner, with enemies entering from both the left and the right edges.
4. **Given** an encounter is running, **Then** the attack turns, spacing, potion drops, score and
   spell behave exactly as in Ashen Stand.
5. **Given** the last enemy of an encounter's last wave falls, **Then** a blinking "GO →" sign
   appears and the view unlocks; **When** the hero walks on and the view follows, **Then** the
   sign hides.
6. **Given** a cleared encounter, **Then** it does not run again in that run.

---

### User Story 3 - Stage Clear, Game Over and the restart (Priority: P1)

After the final encounter, harder than the ones before it, a Stage Clear screen shows the run's
score, kills, elapsed time and session best, with "Press R to play again". Dying anywhere on the
stage shows Game Over with the same values and how far the hero got ("Encounter 3 of 4"). Either way, R starts a fresh run at the stage's left edge in under two
seconds, with the score, kills, magic and time reset and the session best kept.

**Why this priority**: A stage needs an end the player can reach and a quick way back to the
start; it is what makes the stage a run worth replaying.

**Independent Test**: Play the stage to the end; play again and die in an encounter; press R
after each and check the new run's values.

**Acceptance Scenarios**:

1. **Given** the final encounter's last enemy falls, **Then** Stage Clear appears with the run's
   score, kills and elapsed time, and the "Press R to play again" hint.
2. **Given** the hero's health reaches zero anywhere on the stage, **Then** Game Over appears
   with the score, kills, elapsed time, session best and the encounter reached (for example
   "Encounter 3 of 4").
3. **Given** Stage Clear or Game Over is shown, **When** R is pressed, **Then** a new run starts
   at the stage's left edge in under two seconds, with score, kills, magic and time at their
   starting values, every encounter ready again, and the session best kept.
4. **Given** a run ends with a higher score than the session best, by Stage Clear or by Game
   Over, **Then** the session best becomes that score.

---

### User Story 4 - A stage the owner can tune and test quickly (Priority: P2)

The stage's length, the position of each encounter and each encounter's list of waves come from
stage data that the owner edits. Pressing F5 applies changes to encounters not yet reached,
without a restart. A new cheat, F10, jumps the hero and the view to the next encounter point, so
the owner can test the final encounter without walking the whole stage. The debug overlay shows
where the view is and which encounter is current. None of this is in release builds.

**Why this priority**: Balancing a stage means changing positions and waves many times; walking
four screens to test the last encounter each time would make tuning slow.

**Independent Test**: Change an unreached encounter's waves and position, press F5 and walk to
it; set a bad value and press F5; press F10 repeatedly from the start; check the overlay; run a
release build.

**Acceptance Scenarios**:

1. **Given** the owner changes the stage length, an encounter's position or its waves, **When**
   F5 is pressed, **Then** encounters not yet reached use the new values, and the current or
   cleared ones are unaffected.
2. **Given** a bad stage value (such as an encounter outside the stage, encounters out of order,
   or an encounter with no waves), **When** F5 is pressed, **Then** the change is rejected with a
   message naming the field, and the previous values stay, as with every other tuning value.
3. **Given** a run in progress outside a locked encounter, **When** F10 is pressed, **Then** the
   hero and the view move to the next encounter point and that encounter starts.
4. **Given** the debug overlay is shown, **Then** it shows the view's position along the stage and
   the current encounter (its number, and whether it is ahead, locked or cleared).
5. **Given** a release build, **Then** F10 and the overlay's new lines are absent, as F1–F9 are.

---

### User Story 5 - The same fight, still 60 fps, clean (Priority: P2)

The fight itself does not change: the hero's and enemies' boxes and every fight value are as in
M5b. The game holds 60 fps while scrolling with every landform layer and torch, and during the
largest encounter. Ashen Stand's arena still opens and plays from the editor, though the game now
starts on the stage. The Quality Gate passes.

**Why this priority**: Principle V applies to every milestone, and the scrolling layers and the
torches along the stage are the new cost. The approved fight must not drift while the stage is
built around it.

**Independent Test**: With F2 on, compare boxes with M5b; walk the stage and fight the largest
encounter watching the FPS on the target machine; open Ashen Stand's scene in the editor and run
it; run the Quality Gate.

**Acceptance Scenarios**:

1. **Given** F2 is on, **Then** the hero's and enemies' hurtboxes and attack boxes have their M5b
   sizes and positions, and the fight values are unchanged.
2. **Given** the target machine with V-Sync on, **When** the owner walks the whole stage and
   fights the largest encounter with a cast, **Then** the FPS stays at 60, apart from the first
   second and the intended freezes.
3. **Given** the owner runs Ashen Stand's scene from the editor, **Then** it plays as in M5b,
   with endless waves on one screen; the game itself starts on the stage.
4. **Given** the work is finished, **Then** `cargo fmt --check`, `cargo build` and `cargo clippy`
   show no warnings, the editor shows no GDScript errors or warnings, and `git status` is clean
   after committing.

---

### Edge Cases

- **Walking back**: the view never moves left; a hero at the left edge of the screen presses
  against it and does not move, so it breathes rather than walks on the spot (as at a lane limit).
- **The stage's right end**: the view stops at the stage's end; the hero cannot walk past the
  right edge of the screen at any time, locked or not.
- **Reaching an encounter mid-motion**: the view stops exactly at the encounter's screen; it does
  not overshoot and slide back.
- **Enemies entering**: enemies start just beyond an edge of the locked screen and walk in; once
  inside, the edges hold them. An enemy never spawns inside the screen in view of the player.
- **Knockback and the spell's push at a wall**: a fighter pushed into a locked edge stops at it,
  as a fighter pushed into a lane limit does today.
- **Potions during a lock**: potions inside the locked screen stay until picked up or expired, as
  in Ashen Stand; only scrolling a potion off screen removes it early.
- **Potions at the GO sign**: a potion dropped by the last enemy stays while the view is still,
  and goes if the hero walks on without it and it scrolls off.
- **Death during the final encounter**: Game Over, not Stage Clear.
- **Death and the last kill on the same frame**: the hero's death wins: Game Over is shown
  (the run ended as soon as health reached zero).
- **F5 for an encounter already passed or locked**: the change waits; it applies only to
  encounters ahead. An unreached encounter moved to a point the view has already passed locks on
  the next tick, at the view where it stands (the view never moves back).
- **F10 while an encounter is locked or after the last one**: does nothing; F8 still ends the
  current wave, as in M4a.
- **F3 and F7 outside an encounter**: the extra enemy enters from a screen edge as before, but no
  encounter locks; the view stays free while it lives.
- **F6's training dummy**: placed on the current screen as before; it scrolls with the world and
  is removed when it scrolls off.
- **The impact and cast freezes**: the view does not move during them, since nothing does.
- **Restart mid-scroll or mid-encounter**: R gives a fresh stage start with no leftover enemies,
  potions, sign or view position.
- **Depth sorting**: torches along the stage, enemies and the hero sort by their feet, as before.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The game MUST start on the stage, a level of about four to five screens wide with
  three or four encounters; a run starts with the hero at the stage's left edge.
- **FR-002**: The view MUST follow the hero to the right smoothly and MUST NOT move left; the hero
  MUST NOT move past the left or right edge of the screen, nor outside the lane's top and bottom
  limits. The view MUST stop at the stage's right end.
- **FR-003**: The view MUST follow the living members of the players' group, not one hard-coded
  hero, so that a second player can join at M7 without changing the view's rules; with one player
  it follows that player.
- **FR-004**: The sky MUST stay still while the view moves; each landform layer MUST move at its
  own fraction of the view's motion, with nearer layers faster; the ground, the torches and every
  fighter and potion MUST move with the world.
- **FR-005**: Torches MUST stand at intervals along the stage, keeping M5a's look and flicker.
- **FR-005a**: Besides the landform bands, the stage MUST show 4–6 kinds of original landmark
  silhouettes (such as dead trees, a broken wall, a standing stone, a ruined gate), reused along
  the landform and ground layers, so that no two screens of the stage look the same (clarified).
  Landmarks are scenery: they never block or hold anyone.
- **FR-006**: When the view reaches an encounter point, the encounter MUST lock: the view stops,
  and the screen's left and right edges MUST hold the hero and every enemy that has entered it,
  whatever moves them.
- **FR-007**: A locked encounter MUST run its waves from the stage data, in order, with the
  existing wave banner, attack turns, spacing, potion drops, score and spell rules, and with
  enemies entering from both screen edges.
- **FR-008**: When an encounter's last wave is cleared, a blinking "GO →" sign MUST appear and the
  view MUST unlock; the sign MUST hide once the hero walks on and the view follows. A cleared
  encounter MUST NOT run again in the same run.
- **FR-009**: A potion MUST be removed once it has scrolled fully off screen; otherwise potions
  keep their Ashen Stand rules.
- **FR-010**: When the final encounter is cleared, the run MUST end with a Stage Clear screen
  showing the score, the kills, the elapsed time and the session best, and the hint "Press R to
  play again" (clarified).
- **FR-011**: The hero's death anywhere on the stage MUST show Game Over with the score, the
  kills, the elapsed time, the session best and the encounter reached ("Encounter N of M", in
  place of Ashen Stand's "Wave reached"), and its restart hint (clarified). No clock is shown
  during play.
- **FR-012**: R MUST restart at the stage's left edge in under two seconds, from Stage Clear,
  Game Over or mid-run, resetting the score, kills, magic, elapsed time and every encounter, and
  keeping the session best, which either ending updates.
- **FR-013**: The stage length, each encounter's position and each encounter's list of waves
  (how many grunts and brutes in each wave) MUST come from stage data in the project's tuning
  data format, checked on load; F5 MUST apply valid changes to encounters not yet reached, and a
  bad value MUST be rejected with a message naming the field, keeping the previous values (the
  M2a reload rules, all or nothing).
- **FR-014**: F10 MUST move the hero and the view to the next encounter point, which then starts;
  the debug overlay MUST show the view's position along the stage and the current encounter with
  its state (ahead, locked, cleared). Both MUST be absent from release builds.
- **FR-015**: The view, the locking, the encounter triggers and the stage's progress MUST be kept
  on the rules side; the landform layers, the GO sign and the Stage Clear screen MUST be
  presentation reading from it, holding no game state.
- **FR-016**: Hitboxes, hurtboxes and every fight tuning value MUST be unchanged from M5b; the
  hero's animation, M5a's look, M4b's potions, meter and spell, M4a's enemies, turns and score,
  M3's fight and M2's debug tools MUST keep working as before.
- **FR-017**: Ashen Stand's single-screen arena MUST stay playable as its own scene, run from the
  editor, with its endless escalating waves; it is not reachable from the game.
- **FR-018**: The game MUST hold 60 fps at 1280×720 with V-Sync on, on the target machine, while
  scrolling with every landform layer and torch, and during the largest encounter.
- **FR-019**: Every new shape (landforms, landmarks, ground, torches along the stage, the GO sign) MUST be
  original and made in the project; any outside asset MUST be listed in the assets log with its
  source and licence.

### Key Entities

- **Stage**: the level the run crosses: its length and its encounters, in order. One stage in this
  milestone.
- **Encounter**: a point along the stage where the view locks, with its ordered list of waves and
  a state: ahead, locked or cleared. The last one is the final encounter.
- **Wave (in an encounter)**: how many grunts and brutes enter, as in Ashen Stand's wave list.
- **View**: the visible screen's position along the stage; it only moves right, follows the living
  players and stops at a locked encounter and at the stage's end.
- **Landform layer**: a band of the background that moves at its own fraction of the view's
  motion; the sky is a layer that does not move.
- **Run**: as in Ashen Stand, plus the elapsed time and the way it ended (Stage Clear or Game Over).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Over three runs, the owner reaches every encounter by walking and clears the final
  one at least once, and judges the march and the locks to feel like a side-scrolling brawler
  stage.
- **SC-002**: Walking right, the view moves without a visible jump or jitter; trying for 30
  seconds, the hero is never seen past the left or right edge of the screen or outside the lane.
- **SC-003**: Over the whole stage, the sky does not move by a pixel, and each landform layer
  moves a smaller distance than the layer in front of it and than the ground.
- **SC-004**: In every encounter of three full runs, no hero or enemy is ever seen leaving the
  locked screen, including when knocked back or pushed by the spell into its edges.
- **SC-005**: Every encounter's waves match the stage data in count, order and make-up, with
  enemies entering from both edges, the banner shown for each wave and drops and score as in
  Ashen Stand.
- **SC-006**: Each cleared encounter shows the blinking GO sign within one second of its last
  kill, and the sign is gone once the view has moved on.
- **SC-007**: Stage Clear and Game Over show the correct score, kills, elapsed time (to the
  second) and session best, and Game Over the correct encounter reached; from
  Stage Clear, Game Over and mid-run, R starts a fresh run at the stage's left edge in under two
  seconds, 10 times out of 10, with the session best kept.
- **SC-008**: Changing an unreached encounter's position and waves and pressing F5 changes that
  encounter when reached; each bad stage value is rejected with a message naming it.
- **SC-009**: From the start of a run, pressing F10 reaches every encounter in turn, ending at the
  final one; the overlay shows the view's position and the current encounter; release builds have
  neither.
- **SC-010**: With F2 on, the hero's and enemies' boxes match M5b to the pixel; the earlier
  scripted checks for M4a, M4b, M5a and M5b still pass in Ashen Stand's scene.
- **SC-011**: On the target machine with V-Sync on, the FPS stays at 60 while walking the whole
  stage and through the largest encounter with a cast, apart from the first second and the
  intended freezes.
- **SC-012**: `cargo fmt --check`, `cargo build` and `cargo clippy` produce 0 warnings, the
  editor shows 0 GDScript errors or warnings, and `git status` is clean after committing.

## Assumptions

- **M6 is split** like M5: M6a (this milestone) builds the stage and its encounters; M6b adds the
  boss at the stage's end. The project brief's M6 row is updated to record the split when this
  milestone is done.
- **The stage's size**: about four to five screens wide (one screen is 1280 px), with three or four
  encounters; the final encounter sits at the stage's right end, so the view stops there and
  Stage Clear follows it. The exact numbers are the owner's to tune in the stage data.
- **Encounter waves are finite**: each encounter runs its own listed waves and ends; Ashen Stand's
  endless escalation (extra grunts per wave, a brute every few waves) does not apply on the stage.
  The wave timing values (spawn interval, breather, banner time, the on-screen limit) and the
  crowd rules are shared with Ashen Stand and unchanged.
- **The "hard" final encounter** is hard through its wave list in the stage data (more waves,
  more brutes), not through new rules or new enemy types.
- **The view's lead**: the view starts following once the hero passes a little left of the
  screen's centre, the usual brawler rule, so the hero sees what is ahead; the exact point is a
  tuned value (the camera lead).
- **Elapsed time** runs from the start of the run to the final kill or the hero's death,
  including the freezes, and is shown as minutes and seconds on both end screens; it is not shown
  during play (clarified).
- **End screens** (clarified): Stage Clear and Game Over share one layout of score, kills, time
  and session best; Game Over adds the encounter reached. Ashen Stand's scene keeps its own Game
  Over with "Wave reached".
- **Stage data** uses the project's one tuning data format and its F5 reload (FR-013), whether it
  sits in the existing tuning file or beside it; the plan decides.
- **Torches**: their positions along the stage come from the stage data or from the scene; only
  the torches near the view need to be lit at once, so their cost stays like M5a's two.
- **The landforms** (clarified) are M5a's three landform bands, extended to cover the stage, using
  M5a's colours, plus 4–6 kinds of flat, dark landmark silhouettes reused along the way; no
  painted art. Repeating shapes are allowed; the stage is laid out by hand, not generated
  (procedural levels are on the Not-doing list).
- **Enemies are not pre-placed**: every enemy enters with an encounter's waves (or a debug cheat).
- **The players' group** has one member in this milestone; how the view behaves with two players
  far apart is M7's to decide, but nothing in the view's rules may assume one.
- **Debug keys**: F1–F9 keep their meanings; F8 ends the current wave of the locked encounter;
  F3 and F7 add an enemy without locking anything when no encounter is running.
- **Target hardware is the Intel UHD 630**, with the Compatibility renderer and V-Sync on.
- **Milestone size**: the stage, the encounters and the end screen are planned for two or three
  sessions (Principle II); if the plan finds more, it splits again rather than growing.
- **Out of scope** (owner's list): the boss, checkpoints, more than one stage, a title screen or
  mode select, enemies pre-placed in the stage, lane height changes along the stage, jump and
  sound.
- **Golden Axe** is named only for the feel of the march and the locked screens; no level, layout
  or asset from it is copied (Principle VI).
- **Acceptance check mapping**: 1 → US1 sc. 2–4 / FR-002 / SC-002; 2 → US1 sc. 5 / FR-004,
  FR-005 / SC-003; 3 → US2 sc. 1–2 / FR-006 / SC-004; 4 → US2 sc. 3–4 / FR-007 / SC-005; 5 → US2
  sc. 5 / FR-008 / SC-006; 6 → US3 sc. 1, 3 / FR-010, FR-012 / SC-007; 7 → US3 sc. 2–4 / FR-011,
  FR-012 / SC-007; 8 → US4 sc. 1–2 / FR-013 / SC-008; 9 → US4 sc. 3–5 / FR-014 / SC-009; 10 → US5
  sc. 2 / FR-018 / SC-011; 11 → FR-003, FR-015; 12 → US5 sc. 1 / FR-016 / SC-010; 13 → US5 sc. 4 /
  SC-012.
