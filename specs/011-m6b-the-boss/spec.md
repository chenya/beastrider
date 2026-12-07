# Feature Specification: M6b The Boss

**Feature Branch**: `feat/m6b-the-boss`

**Created**: 2026-12-07

**Status**: Draft

**Input**: User description: "feat/m6b-the-boss: A boss guards the end of the stage, a fight that
tests everything the player has learned." (full description, acceptance checks and out-of-scope
list as given by the owner in the `/speckit-specify` request)

> **Note on technology names.** A few requirements below name parts of the stack: the boss's
> decisions, timings and damage belong to the rules side (Rust), as a set of modes with every case
> handled, reusing the rules every fighter already shares; the bottom health bar, the name banner
> and the death fade are presentation (GDScript) reading from it. These are constraints from the
> constitution (the Rust/GDScript split, types over strings) and from the owner's acceptance check
> 12, not choices made by this spec. Every *how* is left to the plan.

## Clarifications

### Session 2026-12-07

- Q: Can the hero keep the boss staggered for ever by hitting it between attacks? → A: No. After a
  stagger the boss ignores further staggers for a tuned time and starts its next attack on
  schedule; hits still do damage.
- Q: When the boss falls while summoned grunts are alive, what happens to them? → A: They fall
  with it, for no points or kills, and Stage Clear follows the boss's death at once.
- Q: How does the boss choose between Cleave and Charge? → A: By distance: after its pause it walks
  towards the hero and Cleaves once the hero is within reach, and prefers the Charge when the hero
  is far away; tuned per-phase weights bias the mix (phase two charges more).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The Ash Warlord arrives (Priority: P1)

The player fights through the stage to its last encounter point. The camera locks, the screen
darkens a little, and the Ash Warlord walks in from the right edge: a silhouette far larger than
a brute, with a tall horned crown and a long-bladed polearm, rim-lit like every fighter. Its name
appears in a banner, and a long health bar with its name settles at the bottom of the screen. No
ordinary waves come: this fight is the boss.

**Why this priority**: The boss is what the stage has been building towards; its arrival must read
at once as a different kind of fight.

**Independent Test**: Jump to the boss with F11, or walk the stage; watch the lock, the darkening,
the entrance, the banner and the health bar.

**Acceptance Scenarios**:

1. **Given** the hero reaches the final encounter point, **Then** the camera locks, the screen
   darkens slightly, and the Ash Warlord walks in from the right edge.
2. **Given** the boss has entered, **Then** a banner shows its name and a long health bar with its
   name appears at the bottom of the screen, showing its full health.
3. **Given** the final encounter is locked, **Then** no ordinary waves run in it.
4. **Given** the boss stands beside a brute or the hero, **Then** it is clearly the largest figure
   on screen, with a horned crown and a polearm, rim-lit on the sky side like every fighter.

---

### User Story 2 - Learning its attacks (Priority: P1)

The boss has three attacks, and each one warns the player first: its rim light flares and it
leans. The Cleave is a long wind-up, then a wide, heavy sweep in front of it at its own depth in
the lane; stepping out of its depth or out of its reach avoids it. The Charge starts with the boss
backing off to a screen edge, lining up with the hero's depth and flaring, then charging straight
across the screen; it cannot turn mid-charge, so changing depth in time is the escape, and at the
far edge it stands stunned for a moment, open to punishment. The Summon, at the start of its
second phase, has it raise the polearm while two grunts enter from the edges. Over a few attempts
the player learns each warning and its answer.

**Why this priority**: A boss is only fair if every attack can be read and answered; this is what
makes defeats feel like the player's mistakes.

**Independent Test**: Fight the boss, watching each attack's warning and trying its answer: step
out of the Cleave's depth or reach; change depth during the Charge's warning; hit the boss at the
end of a Charge.

**Acceptance Scenarios**:

1. **Given** the boss starts a Cleave, **Then** its rim flares and it leans for a long wind-up
   before the sweep, and a hero out of its depth or out of its reach when the sweep lands is not
   hit.
2. **Given** the boss starts a Charge, **Then** it backs off to a screen edge, lines up with the
   hero's depth and flares before charging; a hero who changes depth during that warning is never
   hit, and a hero who stays in the charge's path is hit.
3. **Given** a Charge reaches the far edge, **Then** the boss stands stunned there for a moment,
   and hits on it land with their full effect.
4. **Given** the boss Summons, **Then** it raises the polearm and two grunts enter from the screen
   edges.
5. **Given** any of the three attacks, **Then** its warning is distinct from the other two (by
   what the boss does: winding up in place, backing off to an edge, raising the polearm), so the
   player can tell which is coming.

---

### User Story 3 - A fight that holds its ground (Priority: P1)

The player's blows always count, but they do not stop the boss mid-attack: a hit during an attack
does damage, flashes and shakes as usual, and the attack carries on. Between attacks, a hit
staggers the boss briefly. The spell damages it but cannot knock it down. At half health the boss
enters its second phase once: its rim burns brighter, it attacks more often, it summons two
grunts, and it charges more. While the boss is mid-attack, the summoned grunts hang back and wait
their turn, so the player is not hit from all sides at once.

**Why this priority**: A boss that can be stun-locked is not a boss, and one that piles on with
its minions is not fair; this balance is the heart of the fight.

**Independent Test**: Hit the boss during each attack and between attacks; cast the spell at it;
bring it to half health (F12 for a quick start) and watch the phase change; watch the summoned
grunts while the boss attacks.

**Acceptance Scenarios**:

1. **Given** the boss is mid-attack, **When** the hero hits it, **Then** it takes damage with the
   usual flash, impact freeze and shake, and its attack continues unchanged.
2. **Given** the boss is between attacks, **When** the hero hits it, **Then** it takes damage and
   is staggered for a brief, tuned time; **When** the hero keeps hitting it, **Then** further hits
   do damage but no longer stagger it for a tuned time, and it starts its next attack on schedule.
3. **Given** the hero casts the spell, **Then** the boss takes the spell's damage and is not
   knocked down.
4. **Given** the boss's health falls to half or below, **Then** it enters phase two exactly once:
   brighter rim, shorter pauses between attacks, one Summon of two grunts, and, with the hero far
   away, Charges chosen more often than in phase one.
5. **Given** summoned grunts are on screen, **When** the boss is mid-attack, **Then** no grunt
   attacks; they wait, and attack again only once the boss's attack is over.

---

### User Story 4 - Victory or defeat (Priority: P1)

When the boss's health reaches zero it flashes, sinks and fades, the action freezes for a beat,
and Stage Clear shows the score, kills, time and "Ash Warlord defeated". If the hero falls, Game
Over shows as before, and R restarts the stage from its start.

**Why this priority**: The win has to feel earned and final; the loss has to send the player back
to try again, as every run has since M3.

**Independent Test**: Defeat the boss (F12 and F9 to speed it up); then fall to it once; press R
after each.

**Acceptance Scenarios**:

1. **Given** the boss's health reaches zero, **Then** it flashes, sinks and fades, the action
   freezes for a beat, and Stage Clear shows score, kills, time, the session best and "Ash Warlord
   defeated".
2. **Given** the hero falls during the boss fight, **Then** Game Over shows as before, naming the
   final encounter as the one reached.
3. **Given** either end screen, **When** R is pressed, **Then** the stage restarts from its start
   in under two seconds, with the boss ready again at full health.

---

### User Story 5 - Tunable, testable, fair, and still 60 fps (Priority: P2)

The owner tunes the boss from the tuning data (its health, each attack's damage, wind-ups, charge
speed, stun windows, how often it attacks in each phase, the phase threshold and the summon
count) and F5 applies changes live. F11 jumps to the boss; F12 brings it to just above its phase
threshold. Then the owner plays the boss until it falls, and judges whether the fight was fair.
The game holds 60 fps through phase two with summoned grunts and a spell.

**Why this priority**: The boss will need several tuning passes to be fair, and the owner's
playtest is what decides it is done.

**Independent Test**: Change boss values and press F5; use F11 and F12; play the boss from F11 up
to six times; run phase two with two grunts and a cast on the target machine; run the Quality
Gate.

**Acceptance Scenarios**:

1. **Given** the owner changes any boss value and presses F5, **Then** the boss uses the new value
   from its next decision on; a bad value is rejected with a message naming the field, keeping the
   previous values.
2. **Given** a run in progress, **When** F11 is pressed, **Then** the hero and the camera move to
   the boss encounter and it starts.
3. **Given** the boss fight is on, **When** F12 is pressed, **Then** the boss's health becomes just
   above its phase threshold, so the next hit starts phase two.
4. **Given** a release build, **Then** F11 and F12 do nothing, as F1–F10 do.
5. **Given** the owner plays the boss, **Then** they beat it within three to six attempts and judge
   every defeat to have been their own mistake; if not, the boss is retuned before the milestone
   ends.
6. **Given** phase two with two summoned grunts and a spell cast, on the target machine with V-Sync
   on, **Then** the FPS stays at 60, apart from the first second and the intended freezes.

---

### Edge Cases

- **Hits during the entrance**: the boss cannot be hit until it has fully entered the locked
  screen, as entering enemies cannot be hit today.
- **The Charge and the screen edges**: the boss backs off to the edge on its own side of the hero
  (the farther it can run), charges to the opposite edge and stops there; it never leaves the
  locked screen. A Charge passes through grunts without stopping.
- **The hero at the boss's depth but behind it** during a Cleave: not hit; the sweep is in front of
  the boss only.
- **Being hit by the Charge**: the hero takes the Charge's damage and is knocked back away from
  the boss's path, with the usual hit-stun and invulnerability; the Charge does not hit the same
  hero twice.
- **Phase two during an attack**: a hit that crosses the threshold mid-attack does not interrupt
  that attack; the phase change (and its Summon) begins when the attack ends.
- **A hit that would cross the threshold and kill at once**: the boss dies; no phase change or
  Summon plays.
- **Summoned grunts when the boss falls** (clarified): they fall with it, with no points or kills,
  so Stage Clear follows the boss's death at once.
- **The spell during an attack**: damages it; the attack continues.
- **Impact and cast freezes**: the boss's timings pause like everyone else's.
- **Death of the hero and the boss on the same frame**: the hero's fall wins; Game Over shows, as
  in M6a.
- **F12 outside the boss fight, or after phase two began**: does nothing.
- **F11 while an encounter is locked or after the boss**: does nothing, like F10.
- **F10 and F11 when the boss encounter is next**: both move to it.
- **The restart**: R gives a fresh stage with the boss at full health in phase one.
- **Ashen Stand**: the arena has no boss and plays as before.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The stage's final encounter MUST be the boss fight: when it locks, no ordinary waves
  run, the screen darkens slightly, and the Ash Warlord enters from the right screen edge.
- **FR-002**: The Ash Warlord MUST be an original silhouette clearly larger than a brute, with a
  tall horned crown and a long-bladed polearm, rim-lit and flashing on hits like every fighter,
  and moving as one shape (no cutout animation).
- **FR-003**: On its entrance, a banner MUST show "Ash Warlord", and a long health bar labelled
  "Ash Warlord" MUST appear at the bottom of the screen and show its health at all times until it
  falls.
- **FR-004**: The boss MUST have three attacks, each warned by its rim light flaring and a lean,
  and each distinct in what it does while warning:
  - **Cleave**: a long wind-up in place, then a wide, heavy sweep in front of it that hits only a
    hero within its reach and at its depth (within the lane's depth tolerance) when the sweep
    lands.
  - **Charge**: backing off to a screen edge, lining up with the hero's depth, a flare, then a run
    straight across the screen at a tuned speed, unable to turn; it hits a hero in its path at its
    depth, and ends with the boss stunned at the far edge for a tuned time.
  - **Summon**: raising the polearm while the summoned grunts (two by default) enter from the
    screen edges.
- **FR-005**: Each attack's warning MUST last long enough to react to: for the Charge, at least the
  time the hero needs to walk out of the charge's depth band at its tuned vertical speed, plus a
  tuned reaction margin.
- **FR-006**: Hits on the boss during an attack MUST do damage and play the hit effects but MUST
  NOT stun, knock back or interrupt it; hits between attacks MUST stagger it for a tuned time.
  After a stagger, the boss MUST ignore further staggers for a tuned guard time and start its next
  attack on schedule, so it can never be stun-locked; hits during the guard still do damage and
  play the hit effects (clarified). The spell MUST damage it and MUST NOT knock it down.
- **FR-006a**: After each pause the boss MUST choose its attack by distance (clarified): within a
  tuned close range it walks in and Cleaves; beyond it, it Charges or walks in to Cleave by tuned
  per-phase weights, so the player can learn "close means Cleave, far may mean Charge". The Summon
  is never part of this choice.
- **FR-007**: At or below a tuned health threshold (half by default) the boss MUST enter phase two
  exactly once: a brighter rim, shorter tuned pauses between attacks, one Summon, and Charges
  chosen more often than in phase one (per-phase tuned weights).
- **FR-008**: While the boss is mid-attack, summoned grunts MUST NOT start an attack; they wait as
  grunts already do when they hold no turn.
- **FR-009**: At zero health the boss MUST flash, sink and fade, the action MUST freeze for a beat,
  any remaining summoned grunts MUST fall with it (no points, no kills; clarified), and Stage Clear
  MUST follow at once, showing score, kills,
  time, the session best and "Ash Warlord defeated". Defeating it adds its tuned points to the
  score and counts as a kill.
- **FR-010**: The hero's death in the boss fight MUST show Game Over as before; R MUST restart the
  stage from its start in under two seconds, with the boss ready again at full health.
- **FR-011**: The boss's health, each attack's damage and knockback, wind-up and warning times,
  charge speed, stun windows (after a Charge and between attacks), the stagger guard time, pauses between attacks and
  attack weights per phase, the close range, phase threshold, summon count and points MUST come from the tuning
  data, checked on load, and applied live by F5 (the M2a reload rules, all or nothing); a bad value
  MUST be rejected with a message naming the field.
- **FR-012**: F11 MUST move the hero and the camera to the boss encounter, which then starts; F12
  MUST set the boss's health to just above its phase threshold during phase one. Both MUST be absent
  from release builds.
- **FR-013**: The boss's decisions (what it does next, its timings, phase and hits) MUST be kept on
  the rules side, as a set of modes with every case handled, reusing the health, attack timing,
  attack, knockback and hit rules every fighter shares; the bottom health bar, the banner, the
  darkening and the death fade MUST be presentation reading from it, holding no game state.
- **FR-014**: The game MUST hold 60 fps at 1280×720 with V-Sync on, on the target machine, during
  phase two with two summoned grunts and a spell cast.
- **FR-015**: Everything else MUST keep working as in M6a: the stage, the other encounters, the
  hero, grunts and brutes, potions, magic, the debug tools, and Ashen Stand.
- **FR-016**: The boss's look and name MUST be original; nothing from Golden Axe or any other game.
  Any outside asset MUST be listed in the assets log with its source and licence.

### Key Entities

- **Boss (the Ash Warlord)**: a single large enemy with health, a phase (one or two), and a current
  mode: entering, between attacks (with its pause), warning and performing an attack, stunned
  (after a Charge or a hit between attacks), or dying.
- **Boss attack**: one of Cleave, Charge and Summon, each with a warning time, its own action and
  damage, and (for Cleave and Charge) a choice weight per phase.
- **Boss tuning**: the boss's values in the tuning data (health, damage, times, speed, weights,
  threshold, summon count, points).
- **Boss encounter**: the stage's final encounter, which brings the boss instead of waves.
- **Summoned grunt**: an ordinary grunt brought by the Summon, waiting while the boss attacks.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Over 10 boss encounters, the boss enters with its banner and health bar every time,
  and no ordinary wave ever runs in that encounter.
- **SC-002**: Over 20 Cleaves and 20 Charges, a hero who steps out of the Cleave's depth or reach,
  or changes depth during the Charge's warning, is hit 0 times; a hero who stays in place is hit
  every time.
- **SC-003**: Every Charge's warning lasts at least the time the hero needs to leave the charge's
  depth band plus the tuned reaction margin; every Charge ends with a stun during which hits land.
- **SC-004**: Over 30 hits during attacks, 0 interrupt or move the boss; over 10 first hits between
  attacks, each staggers it; with the hero attacking non-stop between attacks, the boss still
  starts an attack within its tuned pause plus one stagger and the guard time, every time; the
  spell never knocks it down.
- **SC-005**: Phase two begins exactly once per fight, at the threshold, with exactly one Summon of
  the tuned number of grunts; in phase two the pause between attacks is shorter and Charges make up
  a larger share of attacks started with the hero far away than in phase one (measured over 20
  attacks each); with the hero within close range the boss Cleaves every time.
- **SC-006**: While the boss is mid-attack, summoned grunts start 0 attacks.
- **SC-007**: Each boss defeat leads to Stage Clear showing "Ash Warlord defeated" with correct
  score, kills and time; each hero death to Game Over; R restarts in under two seconds, 10 times
  out of 10, with the boss back at full health.
- **SC-008**: Changing each boss value and pressing F5 changes the boss's behaviour from its next
  decision; each bad value is rejected with a message naming it.
- **SC-009**: F11 reaches the boss from a fresh run; F12 puts it one hit from phase two; neither
  works in a release build.
- **SC-010**: The owner beats the boss within three to six attempts from F11 and judges every
  defeat to have been their own mistake.
- **SC-011**: On the target machine with V-Sync on, the FPS stays at 60 through phase two with two
  summoned grunts and a cast, apart from the first second and the intended freezes.
- **SC-012**: The earlier scripted checks for M6a and the arena still pass; `cargo fmt --check`,
  `cargo build` and `cargo clippy` produce 0 warnings, the editor shows 0 GDScript errors or
  warnings, and `git status` is clean after committing.

## Assumptions

- **The boss replaces the final encounter's waves**: the stage data marks its last encounter as
  the boss encounter; its position stays where M6a put it, at the stage's right end. The other
  three encounters are unchanged.
- **Attack choice** (clarified): after each pause the boss chooses by distance (FR-006a): close,
  it Cleaves; far, it Charges or walks in to Cleave by tuned per-phase weights, phase two favouring
  the Charge. The Summon happens only once, at the start of phase two, and is not part of the
  choice.
- **The lean** is the whole silhouette tilting during a warning, as M5a's knocked-down enemies
  flatten; it is not cutout animation (out of scope).
- **The darkening** is a slight, tuned strengthening of the vignette (the screen's dark edges)
  while the boss is alive, lifted when it falls; it is presentation and keeps M5a's look otherwise.
- **The Charge's edge**: the boss backs off to the edge on its own side, away from the hero, so it
  runs the longest way across the screen.
- **The boss's size, colours and rim** follow M5a's enemy silhouettes, larger; its hurtbox is a
  tuned size like every fighter's.
- **Knockback between attacks**: a hit between attacks staggers the boss (a tuned stun) with
  little or no knockback, as its tuned resistance decides; it never leaves the locked screen.
- **The final encounter is reached the same ways as before** (walking or F10); F11 jumps to it
  from anywhere before it.
- **Summoned grunts** are ordinary grunts with their usual values, drops and points, entering from
  both edges as wave enemies do; they share the attack turns with each other as usual and also wait
  while the boss attacks.
- **Points for the boss** are a tuned value, added once on its defeat.
- **Target hardware is the Intel UHD 630**, with the Compatibility renderer and V-Sync on.
- **Milestone size**: one boss with three attacks, a bar, a banner and two cheats; planned for two
  or three sessions (Principle II). If the plan finds more, it splits again.
- **Out of scope** (owner's list): animating the boss, more bosses, the boss using magic, jump,
  sound, a second stage.
- **Golden Axe** is named only for the feel of a stage-ending boss; the Ash Warlord's look, name
  and attacks are original (Principle VI).
- **Acceptance check mapping**: 1 → US1 / FR-001, FR-003 / SC-001; 2 → US2 / FR-004, FR-005 /
  SC-002; 3 → US2 sc. 2–3 / FR-004, FR-005 / SC-002, SC-003; 4 → US3 sc. 1–3 / FR-006 / SC-004;
  5 → US3 sc. 4 / FR-007 / SC-005; 6 → US3 sc. 5 / FR-008 / SC-006; 7 → US4 / FR-009, FR-010 /
  SC-007; 8 → US5 sc. 1 / FR-011 / SC-008; 9 → US5 sc. 2–4 / FR-012 / SC-009; 10 → US5 sc. 5 /
  SC-010; 11 → US5 sc. 6 / FR-014 / SC-011; 12 → FR-013; 13 → SC-012.
