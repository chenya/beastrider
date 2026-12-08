# Feature Specification: M7 Local Co-op

**Feature Branch**: `feat/m7-local-co-op`

**Created**: 2026-12-08

**Status**: Draft

**Input**: User description: "feat/m7-local-co-op: A second player joins on the same machine, and
the stage plays as a two-hero fight." (full description, acceptance checks and out-of-scope list
as given by the owner in the `/speckit-specify` request)

> **Note on technology names.** A few requirements below name parts of the stack: joining, each
> player's input, the camera rule, the revive, enemy scaling and the freeze rule belong to the
> rules side (Rust); the HUD, the rim colours and the join prompt are presentation (GDScript)
> reading from it. Player 2 is player index 2 everywhere. These are constraints from the
> constitution (the Rust/GDScript split, a player index instead of one hard-coded player) and from
> the owner's acceptance check 13, not choices made by this spec. Every *how* is left to the plan.

## Clarifications

### Session 2026-12-08

- Q: When a gamepad is plugged in, how does the game decide which player it belongs to? → A: A
  free gamepad belongs to the first player to press a button on it: player 1's movement or attack
  claims it for player 1, and attack on a free gamepad joins player 2 with it (or claims it for
  player 2 if already joined). A claimed gamepad stays with that player until the game closes.
- Q: With two players, how do encounters get harder? → A: More enemies, not tougher ones: tuned
  extra grunts and brutes per wave, a larger attacker limit, and a boss health multiplier; enemy
  stats are unchanged.
- Q: In a two-player run, what score does the session best compare against? → A: Two bests,
  one for one-player runs and one for two-player runs, each compared against the run's total
  score (both players' scores added).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A friend joins (Priority: P1)

Player 1 starts the stage alone, as before. The right side of the HUD invites player 2 to join.
At any moment of play, player 2 presses their attack button, and a second hero drops in at the
left edge of the screen: the same silhouette as player 1's hero, but with a cold blue rim light
and a differently tinted weapon, so the two are told apart at a glance. From then on both play
at once on one keyboard: player 1 with WASD, J to attack and K for magic; player 2 with the arrow
keys, Numpad 1 to attack and Numpad 2 for magic. Either player can use a gamepad instead, and no
input ever moves both heroes.

**Why this priority**: Without a second hero there is no co-op; everything else in this milestone
builds on two heroes being on screen and controlled separately.

**Independent Test**: Start the stage, press Numpad 1 at the start, mid-travel and mid-encounter;
then play with both players pressing several keys at once, and with a gamepad for each.

**Acceptance Scenarios**:

1. **Given** a stage with player 1 alone, **Then** the HUD's right side shows a prompt telling
   player 2 how to join.
2. **Given** player 2 has not joined, **When** player 2 presses their attack button (keyboard or
   their gamepad) during play, **Then** a second hero enters at the left screen edge at the lane's
   middle depth, with full health, and the prompt is replaced by player 2's HUD.
3. **Given** both heroes on screen, **Then** player 2's hero has a cold blue rim and a differently
   tinted weapon, and the two can be told apart in a mid-fight screenshot.
4. **Given** both players hold several keys at once (moving diagonally while attacking or casting),
   **Then** each hero does exactly what their own player pressed, with no key stuck or missed.
5. **Given** a gamepad assigned to a player, **When** that player uses it, **Then** only their hero
   responds, and their keyboard keys still work too.
6. **Given** one free gamepad and player 2 not joined, **When** attack is pressed on it, **Then**
   player 2 joins and the gamepad is theirs; **When** instead player 1 presses a button on it
   first, **Then** it is player 1's.
7. **Given** player 2 has joined, **When** player 2 presses the attack button again, **Then** the
   hero attacks; nobody joins twice, and no third hero ever appears.

---

### User Story 2 - One screen for two (Priority: P1)

The camera keeps both heroes on screen at all times. It advances as the pair moves right; a hero
who runs ahead stops at the right edge of the screen until the partner catches up, and neither
hero can leave the screen on either side. Locked encounters hold both heroes inside the locked
screen, as they hold one today.

**Why this priority**: A shared screen that loses a player, or lets one drag the other off, breaks
co-op at once.

**Independent Test**: With two players, let one hero walk right while the other stands still;
then both walk right; then trigger an encounter lock with the heroes apart.

**Acceptance Scenarios**:

1. **Given** two heroes, **When** one walks right and the other stands at the left edge, **Then**
   the camera does not advance past the point where the left hero would leave the screen, and the
   walking hero stops at the right edge.
2. **Given** both heroes walk right, **Then** the camera advances as it does with one hero.
3. **Given** two heroes, **Then** neither can ever leave the visible screen, on either side.
4. **Given** an encounter locks, **Then** both heroes stay inside the locked screen until it is
   cleared.

---

### User Story 3 - Two heroes, one fight (Priority: P1)

Each hero has their own health, magic, score and kills, shown in their own corner of the HUD:
player 1's on the left, player 2's on the right. Whoever walks over a potion gets it. Heroes never
hurt each other. Enemies go for the nearest living hero, the Ash Warlord too: its Cleave and its
Charge aim at the nearest living hero. With two players, encounters field more enemies, by amounts
set in the tuning data. Either hero's spell freezes both heroes and all enemies, as one cast does
today; a cast started while a freeze is running does nothing.

**Why this priority**: These rules decide whether co-op feels like two heroes fighting together or
two games sharing a screen.

**Independent Test**: With two players, swing through the partner; let each pick up potions; let
enemies choose between the heroes; compare an encounter with one and two players; cast with each
player, then cast with both at once.

**Acceptance Scenarios**:

1. **Given** two heroes, **Then** the HUD shows player 1's health, magic and score on the left and
   player 2's on the right, each changing only with their own hero.
2. **Given** a hero's attack or spell overlaps the other hero, **Then** the other hero takes no
   damage, no knockback and no hit effects.
3. **Given** a potion on the ground, **When** a hero walks over it, **Then** that hero gets it,
   and the other hero's health and magic do not change.
4. **Given** enemies and two living heroes, **Then** each enemy goes for the hero nearest to it;
   the Ash Warlord lines its Charge up with, and Cleaves at, the nearest living hero.
5. **Given** two players, **Then** each wave that starts fields the tuned extra grunts and
   brutes, more enemies attack at once, and a boss that appears has its tuned extra health, on
   top of the one-player content.
6. **Given** either hero casts, **Then** both heroes and all enemies freeze for the cast, as one
   hero's cast freezes everything today; **When** the other hero tries to cast during that freeze,
   **Then** nothing happens and their magic is not spent.
7. **Given** a hero defeats an enemy (with a blow or the spell), **Then** the enemy's points and
   the kill go to that hero.

---

### User Story 4 - Falling and getting back up (Priority: P1)

When one hero falls, the other fights on. The fallen hero lies faded where they fell; enemies
ignore them, and they cannot be hit or pick anything up. When the current encounter is cleared,
the fallen hero gets back up with a tuned share of their health. Only when both heroes are down
does Game Over appear. Game Over and Stage Clear show each player's score and kills, and R
restarts the stage from its start with both players still joined.

**Why this priority**: A partner's fall must not end the run, or one player's mistake punishes
both; the revive is what makes two-player runs fair.

**Independent Test**: With two players, let one hero fall during an encounter and clear it with
the other; then let both fall; then clear the stage with two players; press R after each end
screen.

**Acceptance Scenarios**:

1. **Given** two heroes, **When** one falls, **Then** they lie faded where they fell, enemies stop
   going for them, and the other hero keeps playing; no Game Over appears.
2. **Given** a fallen hero, **When** the current encounter is cleared, **Then** the fallen hero
   gets back up where they lie with the tuned share of their maximum health, and play goes on.
3. **Given** both heroes are down, **Then** Game Over appears, showing each player's score and
   kills and the encounter reached.
4. **Given** the stage is cleared with two players, **Then** Stage Clear shows each player's score
   and kills, the total, the time, the two-player session best, and "Ash Warlord defeated" if
   the boss fell.
5. **Given** either end screen after a two-player run, **When** R is pressed, **Then** the stage
   restarts from its start in under two seconds with both heroes joined, at full health.

---

### User Story 5 - Tunable, testable, and a good night with a friend (Priority: P2)

The owner tunes the co-op values (the extra grunts and brutes per wave with two players, the
larger attacker limit, the boss's health multiplier, the revive share and player 2's look) from
the tuning data, and F5 applies them.
The debug overlay shows both heroes' values; F4 and F9 refill both heroes. Then two people play the
stage together from the start, and both want another run. The game holds 60 fps with two animated
heroes, the largest encounter and a spell.

**Why this priority**: Co-op balance needs tuning passes like the boss did, and a two-person
playtest is what decides the milestone is done.

**Independent Test**: Change co-op values and press F5; open the overlay with two heroes; use F4
and F9; play the stage with a second person; measure the frame rate in the largest encounter with
two heroes and a cast.

**Acceptance Scenarios**:

1. **Given** the owner changes a co-op value and presses F5, **Then** it applies from the next
   wave (the extra enemies), at once (the attacker limit, the revive share, the look) or at the
   next boss (its health); a bad value is rejected with a message naming the field, keeping the
   previous values.
2. **Given** two heroes and the overlay open, **Then** it shows each hero's position and values,
   labelled by player.
3. **Given** two heroes, **When** F4 or F9 is pressed, **Then** both heroes' health or magic fills.
4. **Given** a release build, **Then** the overlay and every debug key are absent, as before;
   joining and co-op play work normally.
5. **Given** two people play the stage together from the start, **Then** both say they want
   another run; if not, the part that felt unfair or confusing is found and retuned before the
   milestone ends.
6. **Given** two animated heroes, the largest encounter and a spell cast, on the target machine
   with V-Sync on, **Then** the FPS stays at 60, apart from the first second and the intended
   freezes.

---

### Edge Cases

- **Joining at awkward moments**: during a cast freeze or an impact freeze, the join happens when
  the freeze ends; on the Game Over or Stage Clear screen, player 2's attack button does nothing
  (R restarts as before); during a locked encounter, player 2 enters at the left edge of the locked
  screen.
- **Joining mid-encounter**: the wave already running is not enlarged; the two-player extra grunts
  and brutes start from the next wave, the extra attacker turns at once, and the boss's extra
  health only if player 2 joined before it appeared.
- **Player 1 down and player 2 not joined**: Game Over, as before; player 2 cannot join to rescue
  the run.
- **Both fall on the same frame**: Game Over.
- **A hero falls during the boss fight**: if the partner defeats the boss, Stage Clear follows as
  usual, listing both players; no revive is needed.
- **A fallen hero and the camera**: heroes fall only in locked encounters (enemies appear only
  there), so the camera is locked while a hero lies down, and the revive comes before travel
  resumes.
- **Heroes overlapping**: the two heroes can pass through and stand over each other; depth sorting
  keeps them readable.
- **Both heroes at the same distance from an enemy**: the enemy keeps its current target until the
  other hero is clearly nearer, so it does not twitch between them.
- **The Charge with two heroes**: it lines up with the nearest living hero's depth and hits every
  hero in its path, each once.
- **The summoned grunts and the boss's turns** work with two heroes as with one: grunts wait while
  the boss attacks.
- **The spell's freeze and the other hero**: the other hero freezes too, exactly as enemies do,
  and their inputs during the freeze are ignored.
- **A potion under both heroes on the same frame**: player 1 gets it (lower player index first),
  so the result is always the same.
- **F10 and F11 with two heroes**: both heroes move with the camera to the next or the boss
  encounter.
- **Ashen Stand**: stays a one-player arena and plays as before.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Player 2 MUST be able to join at any moment of play by pressing their attack button
  (keyboard or their gamepad); the second hero MUST enter at the left screen edge, at the lane's
  middle depth, with full health and the same starting magic as player 1 at the start of a run.
  At most two heroes ever exist.
- **FR-002**: Player 2's hero MUST use the same silhouette, moves and values as player 1's, with a
  cold blue rim light and a differently tinted weapon set in the look data, so the two can be told
  apart at a glance.
- **FR-003**: Player 1 MUST control their hero with WASD, J to attack and K for magic; player 2
  with the arrow keys, Numpad 1 to attack and Numpad 2 for magic. No key or gamepad input MUST ever
  control both heroes. Player 1's former extra keys (the arrow keys, Z and X) move to player 2 or
  are dropped, so no key is shared.
- **FR-004**: Each player MUST be able to use a gamepad as well as their keys, with movement on the
  left stick and the D-pad, and attack and magic on two face buttons. A free gamepad MUST belong to
  the first player to press a button on it (clarified): while player 2 has not joined, any button
  on a free gamepad claims it for player 1 except attack, which joins player 2 with it; once player
  2 has joined, a free gamepad goes to whichever player presses it first. Buttons and the D-pad
  claim a pad; stick motion alone never does, so a drifting stick cannot take one. Each player
  holds at most one gamepad, and a claimed gamepad stays with its player until the game closes.
- **FR-005**: With both players pressing several keys at once, each hero MUST act on its own
  player's inputs only, with no key stuck or missed by the game.
- **FR-006**: The camera MUST keep both living heroes on screen at all times: it advances only as
  far as the leftmost hero allows, a hero who reaches the right screen edge stops there, and
  neither hero can leave the screen on either side. Encounter locks MUST hold both heroes inside
  the locked screen.
- **FR-007**: Each hero MUST have their own health, magic, score and kill count; the HUD MUST show
  player 1's on the left and player 2's on the right (or player 2's join prompt until they join).
- **FR-008**: Potions MUST go to the hero who walks over them; on the same frame, the lower player
  index wins.
- **FR-009**: Heroes MUST NOT damage, knock back or play hit effects on each other, by blow or
  spell.
- **FR-010**: Enemies, the Ash Warlord included, MUST go for the nearest living hero; the Charge
  MUST line up with that hero's depth and hit every hero in its path, each once; the Cleave MUST
  hit every hero in its sweep.
- **FR-011**: With two players, the fight MUST be harder by more enemies, not tougher ones
  (clarified): each wave that starts MUST add a tuned number of extra grunts and brutes, the
  number of enemies allowed to attack at once MUST grow by a tuned amount, and the boss's health
  MUST be multiplied by a tuned factor; every enemy's other values stay unchanged. With one player,
  encounters MUST be exactly as in M6b.
- **FR-012**: Either hero's spell MUST freeze both heroes and all enemies as one cast does today;
  a cast attempted during a running freeze MUST do nothing and spend no magic.
- **FR-013**: Points and kills MUST go to the hero whose blow or spell defeated the enemy.
- **FR-014**: A fallen hero MUST lie faded where they fell, be ignored by enemies, take no hits and
  collect nothing; when the current encounter is cleared, they MUST get back up with a tuned share
  of their maximum health. Game Over MUST appear only when every joined hero is down.
- **FR-015**: Game Over and Stage Clear MUST show each joined player's score and kills, the run's
  total score, and the session best for that kind of run: one-player and two-player runs keep
  separate bests, each compared against the run's total (clarified), along with the rest of what
  they show today; R MUST restart the stage from its start in under two seconds with the same
  players joined, all at full health.
- **FR-016**: The co-op values (extra grunts and brutes per wave with two players, the larger
  attacker limit, the boss's health multiplier, the revive share, player 2's rim and weapon
  colours) MUST come from the tuning data, checked on load and applied by F5 (the M2a reload
  rules, all or nothing); a bad value MUST be rejected with a message naming the field.
- **FR-017**: The debug overlay MUST show both heroes' values, labelled by player; F4 and F9 MUST
  refill both heroes; F10 and F11 MUST move both heroes; all debug tools MUST stay absent from
  release builds.
- **FR-018**: Joining, each player's inputs, the camera rule, the revive, enemy scaling and the
  freeze rule MUST be kept on the rules side; the HUD, the rim colours and the join prompt MUST be
  presentation reading from it, holding no game state. Player 2 MUST be player index 2
  throughout, and no code path MUST single out "the second hero" by name.
- **FR-019**: The game MUST hold 60 fps at 1280×720 with V-Sync on, on the target machine, with two
  animated heroes, the largest encounter and a spell cast.
- **FR-020**: With one player, everything MUST work as in M6b: the stage, the boss, potions, magic,
  the debug tools, and Ashen Stand.

### Key Entities

- **Player**: one of two seats (index 1 or 2), each with its own inputs (keys and an optional
  gamepad), a joined state, a score and a kill count.
- **Hero**: a player's fighter, with health, magic, a living or fallen state, and its player's
  look (rim and weapon colours).
- **Team camera**: the stage camera, now following the pair of living heroes under the both-on-
  screen rule.
- **Co-op tuning**: the extra grunts and brutes per wave with two players, the larger attacker
  limit, the boss's health multiplier, the revive share, and player 2's look.
- **Revive**: a fallen hero getting back up when the current encounter is cleared, with the tuned
  share of health.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Player 2 joins on the first press of their attack button 10 times out of 10 (at the
  start, while travelling and in a locked encounter), always at the left edge; a mid-fight
  screenshot lets an onlooker say which hero is which within 2 seconds.
- **SC-002**: Over a scripted session of both players pressing every combination of a diagonal
  move plus attack or magic at once, each hero responds to 100% of its own player's presses and to
  0 of the other's; with a gamepad per player, the same holds.
- **SC-003**: Over 5 minutes of two-player play, neither hero is ever off screen, and the camera
  never advances while the leftmost hero stands still at the left edge.
- **SC-004**: Over 50 blows and 5 spells that overlap the partner, the partner takes 0 damage;
  over 10 potion pickups, the potion's effect goes to the collecting hero every time.
- **SC-005**: In 20 sampled moments with two living heroes, every enemy that is approaching or
  attacking targets the hero nearest to it (with the anti-twitch margin); the Ash Warlord's
  Charges line up with the nearest living hero every time.
- **SC-006**: With two players, every wave that starts fields its tuned extra enemies; with one
  player, every encounter matches M6b's content exactly.
- **SC-007**: A cast attempted during another cast's freeze spends no magic and changes nothing,
  10 times out of 10.
- **SC-008**: A fallen hero gets back up with the tuned share of health at the end of the
  encounter, 10 times out of 10; Game Over appears only when both are down; R restarts with both
  players joined in under two seconds, 10 times out of 10.
- **SC-009**: Game Over and Stage Clear show each player's score and kills, and the totals match
  the points and kills each hero earned.
- **SC-010**: Changing each co-op value and pressing F5 applies it as described; each bad value is
  rejected with a message naming it; the overlay, F4 and F9 cover both heroes; none of the debug
  tools exist in a release build.
- **SC-011**: Two people play the stage together from the start, and both say they want another
  run.
- **SC-012**: On the target machine with V-Sync on, the FPS stays at 60 with two animated heroes,
  the largest encounter and a cast, apart from the first second and the intended freezes.
- **SC-013**: The earlier scripted checks for M6b, M6a and the arena still pass with one player;
  `cargo fmt --check`, `cargo build` and `cargo clippy` produce 0 warnings, the editor shows 0
  GDScript errors or warnings, and `git status` is clean after committing.

## Assumptions

- **Join only during play on the stage**: not on end screens; Ashen Stand stays one-player.
  Leaving mid-run is out of scope, so once joined, player 2 stays joined until the game is closed,
  across restarts.
- **Gamepads** (clarified) are claimed by the first player to press a button on them, not by
  connection order, so a single gamepad can go to either player (FR-004). A gamepad unplugged and
  plugged back in returns to the same player; a player whose gamepad is unplugged keeps their keys.
- **Player 1's keys change**: the arrow keys, Z and X were extra keys for player 1 until now; the
  arrows go to player 2 and Z and X are dropped, so no input is shared (FR-003).
- **Keyboard hardware**: some keyboards cannot report certain key combinations at all (rollover);
  the game must not lose any key it is told about, and the scripted check uses the listed keys on
  the owner's keyboard.
- **Revive timing**: heroes can fall only in locked encounters, so "the current encounter" is
  always the locked one; a hero fallen in the boss fight is not revived (clearing the boss ends the
  stage). The revived hero keeps their magic, gets the tuned share of health (half by default) and
  the usual short invulnerability after getting up.
- **Enemy scaling** (clarified): with two players, each wave in an encounter gets a tuned number
  of extra grunts and brutes, and the boss a tuned health multiplier; the attacker limit grows by
  a tuned amount so the extra enemies take part. Enemies are never made tougher individually.
  Whether two players are present is decided when each wave starts (extra enemies), each moment
  (extra attacker turns) and when the boss appears (its health).
- **Session best** (clarified): two bests are kept for the session, one for one-player runs and
  one for two-player runs, each compared against the run's total score (both players' scores
  added). A run counts as two-player if player 2 joined at any point in it; the end screens show
  each player's score, the total, and the best for that kind of run.
- **Time** is shared: one stage time for the run.
- **The freeze**: the caster's own cast plays as today; the other hero is frozen like the enemies.
- **Look**: player 2's rim and weapon colours live in the look data with player 1's; the HUD's
  player 2 side mirrors player 1's.
- **Target hardware is the Intel UHD 630**, with the Compatibility renderer and V-Sync on.
- **Milestone size**: one more hero, input per player, a camera rule, a revive, scaling and a
  HUD side; planned for two or three sessions (Principle II). If the plan finds more, it splits.
- **Out of scope** (owner's list): online play, more than two players, split screen, character
  select or a different hero for player 2, different moves per hero, leaving a game mid-run, jump,
  sound.
- **Golden Axe** is named only for the feel of two friends on one screen; nothing is taken from it
  (Principle VI).
- **Acceptance check mapping**: 1 → US1 sc. 1–3 / FR-001, FR-002 / SC-001; 2 → US1 sc. 4–5 /
  FR-003–FR-005 / SC-002; 3 → US2 / FR-006 / SC-003; 4 → US3 sc. 1, 3 / FR-007, FR-008 / SC-004;
  5 → US3 sc. 2, 4 / FR-009, FR-010 / SC-004, SC-005; 6 → US3 sc. 5 / FR-011 / SC-006; 7 → US3
  sc. 6 / FR-012 / SC-007; 8 → US4 sc. 1–3, 5 / FR-014, FR-015 / SC-008; 9 → US4 sc. 3–4 / FR-015
  / SC-009; 10 → US5 sc. 2–4 / FR-017 / SC-010; 11 → US5 sc. 5 / SC-011; 12 → US5 sc. 6 / FR-019
  / SC-012; 13 → FR-018; 14 → SC-013.
