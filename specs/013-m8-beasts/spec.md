# Feature Specification: M8 Beasts

**Feature Branch**: `feat/m8-beasts`

**Created**: 2026-12-10

**Status**: Draft

**Input**: User description: "feat/m8-beasts: A rideable beast appears in the stage; knock its
rider off and take it for yourself." (full description, acceptance checks and out-of-scope list
as given by the owner in the `/speckit-specify` request)

> **Note on technology names.** A few requirements below name parts of the stack: mounting,
> riding, the tail sweep and knock-offs belong to the rules side (Rust), reusing the shared attack
> description, attack timing and hit resolution that every fighter already uses; the riding pose,
> the beast's bob and the tail swing are presentation (GDScript) reading from it. The mount
> actions are named per player (`p1_mount`, `p2_mount`). These are constraints from the
> constitution (the Rust/GDScript split, a player index instead of one hard-coded player) and from
> the owner's acceptance check 13, not choices made by this spec. Every *how* is left to the plan.

## Clarifications

### Session 2026-12-10

- Q: Should a hero who is riding the beast keep it into the boss fight with the Ash Warlord? → A:
  Yes. A mounted hero rides into the boss fight; the tail sweep hits the boss under its usual
  armour rules, and the boss's attacks knock the rider off.
- Q: When does a hero count as "beside" the beast for mounting? → A: Within the tuned mount reach
  left-to-right and within a tuned mount depth tolerance of the beast, like attack hit checks.
- Q: Should the tail sweep have one damage and knockback value for both kinds of rider, or
  separate ones? → A: Two sets of damage and knockback, one when a grunt rides (hitting heroes)
  and one when a hero rides (hitting enemies); the timing, reach and depth tolerance are shared.

### Session 2026-12-11

- Q: The owner's riding playtest (T021) found the hero's sweep very slow (1.2 s against the axe's
  0.36 s), bound by the grunt's wind-up floor. Should the hero rider's sweep get its own timing?
  → A: Yes. A hero rider's sweep has its own wind-up, active time and recovery; only the grunt
  rider's sweep keeps the wind-up floor. Reach and depth tolerance stay shared. This replaces the
  shared timing in the answer above.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The beast rides in (Priority: P1)

The heroes reach the stage's third encounter. With one of its waves, a grunt rides in on a beast:
a hunched, two-legged reptilian silhouette with a long, heavy tail, rim-lit like every fighter
and noticeably larger than a brute. The ridden beast closes on the nearest living hero. Its tail
sweep is the attack to watch for: a short wind-up in which its rim light flares, then a wide swing
all around it at its own lane depth. A hero who steps to another depth, or backs out of reach,
is missed. Hitting the rider knocks it off the beast: the rider lands beside it and fights on as a
grunt on foot, and the beast stands idle, bobbing slowly. Nothing hurts the beast.

**Why this priority**: The beast has to arrive, threaten and be freed before anyone can steal it;
it is also the new danger the encounter is built around.

**Independent Test**: Play (or skip with F10) to the third encounter; watch the beast arrive with
its rider; stand in and out of the tail sweep at the same depth, at another depth and out of
reach; hit the rider; then hit the riderless beast with blows and a spell.

**Acceptance Scenarios**:

1. **Given** the stage reaches the third encounter, **When** the wave named in the stage data
   starts, **Then** a beast ridden by a grunt enters with it, larger than a brute and rim-lit like
   the other fighters.
2. **Given** a ridden beast near a hero, **When** it starts its tail sweep, **Then** a visible
   wind-up with a rim flare comes first, for the tuned wind-up time, before the swing can hit.
3. **Given** a tail sweep under way, **When** a hero stands within its reach at its depth (in front
   of it or behind it), **Then** the hero is hit once, with the usual hit effects; **When** the
   hero is at another depth beyond the tolerance or out of reach, **Then** the hero is missed.
4. **Given** a ridden beast, **When** a hero's blow or spell hits the rider, **Then** the rider
   takes the damage and is knocked off, landing beside the beast as a grunt on foot, and the beast
   stands idle, bobbing slowly.
5. **Given** a beast, ridden or not, **When** blows or a spell reach its body, **Then** it takes no
   damage, no knockback and no hit effects.

---

### User Story 2 - Take it for yourself (Priority: P1)

A hero walks up beside the idle beast and presses the mount button: L for player 1, Numpad 3 for
player 2, or a face button on their gamepad. The hero climbs on and sits in a riding pose. Mounted,
the hero moves faster than on foot, and the attack button makes the beast sweep its tail instead
of swinging the axe; the tail sweep hits every enemy in its arc, each once per sweep, with the
usual hit effects, and the kills count for the rider. The magic button still casts the spell.
Pressing mount again climbs down beside the beast. A hero not beside a beast who presses mount
gets nothing.

**Why this priority**: Stealing and riding the beast is the milestone, and the game's name.

**Independent Test**: Free the beast (or spawn one with Shift+F3); press mount near it and far
from it; ride around; sweep a group of enemies; cast while mounted; dismount.

**Acceptance Scenarios**:

1. **Given** an idle beast within the mount reach and depth tolerance of a hero, **When** that hero
   presses mount, **Then** the hero is on the beast in a riding pose, and moves at the tuned mounted
   speed.
2. **Given** a hero beyond the mount reach or depth tolerance of every idle beast, **When** the hero
   presses mount, **Then** nothing happens.
3. **Given** a mounted hero, **When** the hero presses attack, **Then** the beast performs the tail
   sweep (wind-up, swing, recovery) and the axe is not swung; every enemy within its arc is hit
   once per sweep with the usual hit effects, and the points and kills go to the rider.
4. **Given** a mounted hero with enough magic, **When** the hero presses magic, **Then** the spell
   casts exactly as on foot.
5. **Given** a mounted hero, **When** the hero presses mount, **Then** the hero lands on foot
   beside the beast, which stands idle and can be mounted again.

---

### User Story 3 - Knocked off, and back on (Priority: P1)

Riding is strong, but not safe. Any hit that lands on a mounted hero knocks them off: they take
the damage, land beside the beast, and can climb straight back on. The beast is never hurt and
stays mountable. In co-op, either hero can ride, but only one at a time. Once its first enemy
rider is knocked off, enemies never climb back on. A riderless beast that the heroes leave
behind as the stage moves on is gone once it scrolls off screen.

**Why this priority**: Knock-offs keep riding fair, and the rules about who can ride decide what
co-op with one beast feels like.

**Independent Test**: Ride into enemies and take a hit; climb back on; in co-op, have both heroes
press mount by the same beast; leave a riderless beast behind and travel on.

**Acceptance Scenarios**:

1. **Given** a mounted hero, **When** an enemy's attack or the boss's attack lands on the hero,
   **Then** the hero takes its damage, is knocked off to land beside the beast, and the beast is
   left idle and mountable.
2. **Given** a mounted hero whose health a hit brings to zero, **Then** the hero is knocked off and
   falls as on foot; the beast is left idle.
3. **Given** a beast with a hero on it, **When** the other hero presses mount beside it, **Then**
   nothing happens; **When** the rider dismounts or is knocked off, **Then** either hero can mount.
4. **Given** both heroes beside one idle beast, **When** both press mount on the same frame,
   **Then** player 1 mounts (lower player index first) and player 2's press does nothing.
5. **Given** a riderless beast and a knocked-off enemy rider, **Then** no enemy ever mounts it
   again.
6. **Given** a riderless beast left behind, **When** the camera moves on until the beast is fully
   off the left of the screen, **Then** it is removed and never returns in that run.

---

### User Story 4 - Tunable, testable, and worth stealing (Priority: P2)

The owner tunes the beast from the data: its size, its walk speed with its grunt rider and with a
hero riding, the tail sweep's wind-up, active time, recovery, reach, depth tolerance, and its damage
and knockback for each kind of rider, the mount reach and depth tolerance, and which encounter and
wave bring the beast. F5 applies them. F2 shows the boxes while mounted: the mounted hero's hurtbox
is the rider's own, and the beast's body has none. A new cheat, Shift+F3, spawns a riderless beast
beside player 1; every existing debug key keeps working as before. Then the owner plays the stage
solo and in co-op, and stealing the beast feels like a reward, not a chore, and the tail sweep is
satisfying to use. The game holds 60 fps with the beast, two heroes, the largest encounter and a
spell.

**Why this priority**: The beast will need tuning passes like the boss and co-op did, and the
playtest is what decides the milestone is done.

**Independent Test**: Change beast values and press F5; turn on F2 with a ridden beast and a
mounted hero; press Shift+F3; play the stage solo and in co-op; measure the frame rate.

**Acceptance Scenarios**:

1. **Given** the owner changes a beast value and presses F5, **Then** it applies as the tuning
   data's reload rules say: speeds, offsets, the bob and the drawn size at once, the sweep's
   values from the next sweep, the mount reach at the next press, and `beast_riders` from the next
   wave; a bad value is rejected with a message naming the field, keeping the previous values.
2. **Given** F2 is on, **Then** a ridden beast shows its tail sweep's hitbox while the sweep is
   active and the rider's hurtbox, a mounted hero shows the hero's own hurtbox and the sweep's
   hitbox, and a beast's body shows only a neutral outline, never a hurtbox; every box matches the
  tuning data.
3. **Given** a debug build, **When** Shift+F3 is pressed, **Then** a riderless beast appears beside
   player 1, inside the screen and the lane; F1 to F12 keep their current actions, F3 included.
4. **Given** a release build, **Then** Shift+F3 and every other debug tool are absent, and the
   beast plays normally.
5. **Given** the owner plays the stage solo and in co-op, **Then** stealing the beast feels like a
   reward and the tail sweep is satisfying; if not, what felt like a chore is found and retuned
   before the milestone ends.
6. **Given** the beast, two animated heroes, the largest encounter and a spell cast, on the target
   machine with V-Sync on, **Then** the FPS stays at 60, apart from the first second and the
   intended freezes.

---

### Edge Cases

- **The rider is defeated by the blow that knocks it off**: it falls as any grunt does, and the
  beast is left idle.
- **The spell**: a cast that reaches the rider knocks it off like a blow (and may defeat it); the
  beast is untouched. The spell's freeze freezes the beast, ridden or not, like every fighter.
- **Mounting at awkward moments**: mount presses during a cast freeze or an impact freeze, while
  the hero is staggered, attacking, casting or fallen, or on the Game Over and Stage Clear screens
  do nothing; a press beside a beast in the middle of its own tail sweep or knock-off does
  nothing.
- **Dismounting at the screen edge or the lane edge**: the hero lands on the side of the beast
  that keeps them inside the screen and the lane.
- **Invulnerable after a hit**: a hit that does not land (during the post-hit invulnerability)
  does not knock the hero off.
- **The mounted hero and the camera**: the mounted hero is held inside the screen like any hero,
  with the beast's body kept on screen as well; the camera follows the hero as before.
- **Riding into the next encounter or the boss** (clarified): a mounted hero keeps the beast as the
  stage moves on, into later encounters and the boss fight; the tail sweep hits the boss like any
  blow, under the boss's usual armour rules, and the boss's attacks knock the rider off.
- **The ridden beast and attack turns**: the beast with its enemy rider takes turns to attack like
  any enemy, and the grunt rider does not swing its own weapon while mounted.
- **The encounter clear**: the enemy rider counts as one of the wave's enemies; the beast itself
  never holds an encounter open.
- **Revive**: a fallen hero gets back up on foot, beside where they fell.
- **R restart**: the stage restarts with the beast back in its encounter, ridden by a grunt.
- **F10 and F11**: skipping with a mounted hero carries the beast along; a riderless beast left
  behind is removed as it scrolls off; skipping to the third encounter brings the beast as usual.
- **Shift+F3 more than once**: each press adds another riderless beast; each takes one rider.
- **Friendly fire**: a hero's tail sweep never hurts the other hero; an enemy-ridden tail sweep
  never hurts other enemies.
- **Ashen Stand**: has no beast, and plays as before.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: One beast MUST enter the stage ridden by a grunt, with the encounter and wave named
  in the stage data (the third encounter by default). The beast MUST be a hunched two-legged
  reptilian silhouette with a long, heavy tail, rim-lit like every fighter and larger than a
  brute.
- **FR-002**: A ridden beast MUST close on the nearest living hero at its tuned walk speed and
  attack with the tail sweep, taking attack turns like any enemy; its grunt rider MUST NOT attack
  separately.
- **FR-003**: The tail sweep MUST have a wind-up with a rim flare, an active swing and a recovery,
  each of tuned length; during the swing it MUST hit, once per sweep, every target of the other
  side within its tuned reach in front of and behind the beast and within its tuned depth
  tolerance, with the usual hit effects. Its damage and knockback MUST come from one of two tuned
  sets (clarified): one when a grunt rides it, one when a hero rides it; so MUST its wind-up,
  active time and recovery (clarified 2026-12-11); its reach and depth tolerance MUST be the same
  for both.
- **FR-004**: Any hit that lands on an enemy rider MUST deal its damage and knock the rider off to
  land beside the beast as a grunt on foot; the beast MUST then stand idle, bobbing slowly. A
  riderless beast MUST stay where it was left and never move on its own. No enemy MUST ever mount
  a beast.
- **FR-005**: A beast MUST NOT take damage, knockback or hit effects from anything, and MUST have
  no hurtbox.
- **FR-006**: A hero MUST mount an idle beast by pressing their mount button (L for player 1,
  Numpad 3 for player 2, a face button on their gamepad) while within the tuned mount reach
  left-to-right and within the tuned mount depth tolerance of it (clarified); a mount press with
  no idle beast in reach MUST do nothing. The mount actions MUST be named per player
  (`p1_mount`, `p2_mount`), and no key or button MUST be shared between the players.
- **FR-007**: A mounted hero MUST move at the tuned mounted speed, MUST attack with the tail sweep
  instead of the axe, and MUST still cast the spell by the usual rules. A mounted hero MUST keep
  the beast as the stage moves on, into the boss fight (clarified), where the tail sweep hits the
  boss under its usual armour rules. Kills and points from a hero's tail sweep MUST go to that
  hero's player.
- **FR-008**: Pressing mount while mounted MUST dismount the hero to land on foot beside the beast,
  inside the screen and the lane, leaving the beast idle and mountable.
- **FR-009**: Any hit that lands on a mounted hero MUST deal its damage and knock the hero off to
  land beside the beast, leaving the beast idle and mountable; a hit that brings the hero to zero
  health MUST also leave them fallen as on foot.
- **FR-010**: A beast MUST carry at most one rider; either hero MUST be able to ride it; when both
  heroes press mount for one idle beast on the same frame, the lower player index MUST mount.
- **FR-011**: A riderless beast that is fully off the left of the screen MUST be removed for the
  rest of the run.
- **FR-012**: While mounted, the hero's hurtbox MUST be the rider's own; the tail sweep's hitbox
  MUST match its tuned reach and depth tolerance; F2 MUST show these boxes, and the beast's body
  only as a neutral outline in its own colour, clearly not a hurtbox (owner's answer at planning).
- **FR-013**: The beast values (size, walk speed ridden by its grunt, walk speed ridden by a hero,
  tail sweep wind-up, active time, recovery, reach, depth tolerance, damage and knockback with a
  grunt riding and with a hero riding, mount reach, mount depth tolerance) MUST come from the
  tuning data and the beast's encounter and wave from the stage data, all checked on load and
  applied by F5 (the M2a reload rules, all or nothing); a bad value MUST be rejected with a message
  naming the field.
- **FR-014**: In debug builds, Shift+F3 MUST spawn a riderless beast beside player 1, inside the
  screen and the lane; every existing debug key (F1 to F12) MUST keep its current action; all
  debug tools MUST stay absent from release builds.
- **FR-015**: Mounting, riding, the tail sweep and knock-offs MUST be kept on the rules side,
  reusing the shared attack description, attack timing and hit resolution; the riding pose, the
  beast's bob and the tail swing MUST be presentation reading from it, holding no game state.
- **FR-016**: The game MUST hold 60 fps at 1280×720 with V-Sync on, on the target machine, with the
  beast, two animated heroes, the largest encounter and a spell cast.
- **FR-017**: Everything else MUST work as in M7: one and two players, the stage, the boss, potions,
  magic, the revive, the debug tools and Ashen Stand.

### Key Entities

- **Beast**: one original rideable creature, with a position, a size, a facing, a rider (none, an
  enemy, or a hero by player index), whether an enemy has been knocked off it, and its tail sweep
  timing.
- **Tail sweep**: the beast's attack, described like every other attack: wind-up, active time,
  recovery, reach in front and behind, depth tolerance (shared), and timing, damage and knockback
  (one set with a grunt riding, one with a hero riding).
- **Rider**: the fighter on a beast: the grunt it arrives with, or a hero; the rider keeps their own
  health and hurtbox.
- **Beast tuning**: the beast's size, its walk speed ridden by its grunt and ridden by a hero, the
  tail sweep's values, and the mount reach and depth tolerance; with the stage data's encounter and
  wave that bring the beast.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In 10 runs to the third encounter, the beast arrives with its rider in the named wave
  every time.
- **SC-002**: Over 20 tail sweeps aimed at a hero, every sweep shows its wind-up for the tuned time
  before it can hit; every sweep that a hero leaves by depth or distance before the swing misses,
  and every sweep stood in hits once.
- **SC-003**: Hitting the rider knocks it off in 10 of 10 tries; across 50 blows and 5 spells, the
  beast takes no damage.
- **SC-004**: A mount press within reach of an idle beast mounts in 10 of 10 tries; outside reach,
  it does nothing in 10 of 10; a second press dismounts in 10 of 10.
- **SC-005**: A mounted hero covers the same distance faster than on foot, by the tuned ratio; a
  tail sweep through a group of 4 enemies hits each of them exactly once.
- **SC-006**: Every hit that lands on a mounted hero, in 10 of 10, deals its damage and knocks the
  hero off beside a beast that can be mounted again at once.
- **SC-007**: In co-op, at no moment do two riders share one beast; each hero can ride in turn.
- **SC-008**: After its rider is knocked off, no enemy remounts the beast over a full encounter;
  a riderless beast left behind is removed once it is off screen.
- **SC-009**: With F2 on, every hitbox and hurtbox of the beast, its rider and a mounted hero
  matches the tuning data; the beast's body shows only its neutral outline, no hurtbox.
- **SC-010**: Changing each beast value and pressing F5 changes the beast's behaviour with no
  restart; each bad value is rejected with its field named.
- **SC-011**: Shift+F3 spawns a riderless beast beside player 1 in debug builds and does nothing in
  release builds; F1 to F12 act as before.
- **SC-012**: Playing the stage solo and in co-op, the owner reports that stealing the beast felt
  like a reward and the tail sweep was satisfying.
- **SC-013**: The FPS stays at 60 for 60 s with the beast, two heroes, the largest encounter and a
  spell, on the target machine with V-Sync on.
- **SC-014**: The Quality Gate passes: formatting check, build and lint with no warnings, and no
  script errors or warnings.

## Assumptions

- **Walk speeds** (owner's answer to the specify question): a riderless beast stands still where
  it was left and never moves on its own. The two walk speeds in check 9 are the beast ridden by
  its grunt and the beast ridden by a hero (the mounted speed).
- **Gamepad mount button**: a pad's attack is the bottom face button and its magic the right one
  (M7), so the mount is the top face button.
- **"F12 is unchanged"** in the owner's check 10 is read as: every existing debug key, F1 to F12,
  keeps its current action (F3 still sends a grunt); Shift+F3 is the only new key.
- **Which wave**: the beast and its rider arrive as an extra enemy with the first wave of the third
  encounter by default, set in the stage data; the two-player extras (M7) are unchanged and do not
  add beasts.
- **Mounting is immediate**: climbing on and off is a pose change with no tuned delay; the hero
  keeps the usual post-hit invulnerability after a knock-off.
- **The tail sweep values** (clarified): the reach and depth tolerance are one set for both
  kinds of rider; the timing, damage and knockback are two sets, one per kind of rider. The beast's size
  sets its drawn size, not a hurtbox (it has none).
- **Score**: knocking a rider off scores nothing; defeating the rider scores as a grunt.
- **Target hardware is the Intel UHD 630**, with the Compatibility renderer and V-Sync on.
- **Milestone size**: one creature, mount and dismount, one new attack, knock-offs, a cheat and a
  look; planned for two or three sessions (Principle II). If the plan finds more, it splits.
- **Out of scope** (owner's list): more than one kind of beast, beasts with fire or ranged
  attacks, enemies remounting, the boss riding a beast, damaging or killing beasts, jump, sound.
- **Golden Axe** is named only for the feel of stealing a mount; the beast, its look and its
  attack are original (Principle VI).
- **Acceptance check mapping**: 1 → US1 sc. 1–3 / FR-001–FR-003 / SC-001, SC-002; 2 → US1 sc.
  4–5 / FR-004, FR-005 / SC-003; 3 → US2 sc. 1, 2, 5 / FR-006, FR-008 / SC-004; 4 → US2 sc. 3–4 /
  FR-007 / SC-005; 5 → US3 sc. 1–2 / FR-009 / SC-006; 6 → US3 sc. 3–4 / FR-010 / SC-007; 7 → US3
  sc. 5–6 / FR-004, FR-011 / SC-008; 8 → US4 sc. 2 / FR-012 / SC-009; 9 → US4 sc. 1 / FR-013 /
  SC-010; 10 → US4 sc. 3–4 / FR-014 / SC-011; 11 → US4 sc. 5 / SC-012; 12 → US4 sc. 6 / FR-016 /
  SC-013; 13 → FR-015; 14 → SC-014.
