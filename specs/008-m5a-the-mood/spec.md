# Feature Specification: M5a The Mood

**Feature Branch**: `feat/m5a-the-mood`

**Created**: 2026-12-06

**Status**: Draft

**Input**: User description: "m5a-the-mood: Give Ashen Stand its dark, mythic look, so a screenshot
reads as a grim fantasy battle at dusk without changing how it plays." (full description,
acceptance checks and out-of-scope list as given by the owner in the `/speckit-specify` request)

> **Note on technology names.** A few requirements below name parts of the stack: the look is
> presentation (GDScript and shaders), the rules side (Rust) changes only where a visual needs a
> gameplay value it cannot already read or to load and check the look's tunable values, which live
> in the same tuning data and reload with F5. These are constraints from the constitution (the
> Rust/GDScript split, Principles IV, V and VI) and from the owner's acceptance checks 7, 9 and
> 10, not choices made by this spec. Every *how* (node types, shaders, light types, data layout)
> is left to the plan.

## Clarifications

### Session 2026-12-06

- Q: The rules side (Rust) owns loading and checking the tuning data, but check 10 allows Rust
  changes only where a visual needs a gameplay value. Where do the look values live? → A: In a new
  section of the same tuning data file, loaded and checked by the existing loader on the rules
  side. Check 10 is read as also allowing that loader change; no rule changes.
- Q: Should the hero's rim light differ in colour from the enemies', or should every fighter share
  one warm rim? → A: The hero's rim is a paler, cooler bone colour; every enemy's rim is warm
  ember. Both colours are tuned values.
- Q: Should every enemy keep its health bar visible all the time, or show it only once hurt? → A:
  An enemy's bar appears only once it has taken damage (from a blow or the spell) and stays until
  it dies; untouched enemies are pure silhouettes.
- Q: What happens to the three pillars from M1? → A: They are removed and the two torches replace
  them as the depth-sorting props: each stands just inside the lane's back edge, so a fighter at
  the very back passes behind it and one further forward passes in front.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A battle at dusk (Priority: P1)

The fight now happens at dusk on a scorched plain. Behind the lane, the sky burns from deep
crimson at the horizon to near-black at the top, with a low, swollen sun or glow. Between the sky
and the lane, two or three layers of dark landforms (jagged rocks, a ruined tower, dead trees)
step back in fading tones, the nearer layers darker. The lane is dark earth, faintly lit where it
meets the horizon glow. A soft vignette darkens the edges of the screen.

**Why this priority**: The scene is most of every screenshot. Without it, nothing else in this
milestone can make the game read as a grim fantasy battle.

**Independent Test**: Start a run and take a screenshot before the first enemy arrives, then
another mid-fight. Look at the sky, the landform layers, the lane and the screen edges.

**Acceptance Scenarios**:

1. **Given** a run in progress, **When** the owner looks at the screen, **Then** the sky shades
   from deep crimson at the horizon to near-black at the top, with a glow low in the sky.
2. **Given** the scene, **Then** two or three layers of dark landforms stand between the sky and
   the lane, each nearer layer darker than the one behind it, and none of them is a copy of a
   known painting.
3. **Given** the scene, **Then** the lane reads as dark ground, lighter near its back edge where
   it meets the horizon glow, and the screen edges are darker than the centre.
4. **Given** a hit shakes the screen, **When** the view moves, **Then** no edge of the scene
   shows through: the sky, landforms and lane still fill the whole screen.

---

### User Story 2 - Silhouettes that still read (Priority: P1)

Every fighter is a near-black silhouette with a thin rim of light on the side facing the glow: pale
bone on the hero, warm ember on every enemy, so the hero stands out in any crowd. The hero, grunts
and brutes each have a distinct outline built from simple shapes (for example a horned helm, a
hunched back, a massive frame), so each is known by shape and size alone. An enemy's wind-up is
telegraphed by its rim light flaring, not by a colour change. The hit flash, the impact freeze, the
shake, the knocked-down shape, the hero's fall and the spell flash all still read clearly against
the dark scene. Potions are the brightest things in the lane: small glowing red and blue shapes
whose blink is easy to see.

**Why this priority**: The fight must stay as readable as it was in M4b. A dark look that hides
who is who, or hides a wind-up, would change how the game plays.

**Independent Test**: Fight a crowded wave of grunts and brutes. Name each fighter by its shape,
watch every wind-up, hit and get hit, cast the spell, and leave a potion on the ground until it
blinks.

**Acceptance Scenarios**:

1. **Given** a crowded wave, **When** the owner glances at any fighter, **Then** the owner can
   tell whether it is the hero, a grunt or a brute by its outline alone.
2. **Given** an enemy starting an attack, **Then** its rim light flares for the whole wind-up,
   clearly enough that the owner sees the attack coming, as in M4b.
3. **Given** a blow lands on any fighter, **Then** the hit flash, the freeze and the shake read
   as clearly as in M4b; **given** a cast, the spell flash floods the screen and the knocked-down
   enemies are visibly flat.
4. **Given** a potion on the ground, **Then** it is the brightest object in the lane, its kind is
   clear from its colour, and its blink is easy to see.
5. **Given** the hero is in a crowd, **Then** the hero is never lost among the enemies.

---

### User Story 3 - Torchlight (Priority: P2)

Two torches or braziers stand near the lane's back edge, in place of the three pillars from M1,
which are gone. Their flames flicker gently, casting warm,
moving light on the ground around them and on fighters who walk near them.

**Why this priority**: Firelight is part of the brief's target feel and gives the dark lane life,
but the scene already reads as dusk without it.

**Independent Test**: Walk the hero toward a torch and away from it; let enemies gather near one.
Watch the light on the ground and on the fighters.

**Acceptance Scenarios**:

1. **Given** the scene, **Then** two torches or braziers stand near the lane's back edge, no
   pillars remain, and the torches' light flickers gently, never strobing.
2. **Given** a fighter walking toward a torch, **When** it comes near, **Then** the fighter and
   the ground around it are lit warmly by the flame; **When** it walks away, the light on it fades.
3. **Given** a fighter at the very back of the lane walking past a torch, **Then** it passes
   behind the torch; **given** one further forward, **Then** it passes in front, as fighters did
   with the pillars.

---

### User Story 4 - One palette for the screen (Priority: P2)

The HUD (health bar, magic meter, score, kills), the wave banners, the Game Over screen, the
enemies' health bars, the hit flash and the spell flash use the same palette as the scene: bone,
ember, blood red and black. An enemy's health bar appears only once it has been hurt, so untouched
enemies stay pure silhouettes. The debug overlay may stay as it is.

**Why this priority**: Bright default-styled text over a dark painted scene breaks the mood, but
the HUD already works, so it comes after the scene and the fighters.

**Independent Test**: Play to Game Over and back with R, looking at every piece of the HUD and
both screens.

**Acceptance Scenarios**:

1. **Given** a run, **Then** the health bar, the magic meter, the score, the kills and the
   enemies' health bars use only the palette's colours and stay easy to read against the scene.
2. **Given** an enemy nobody has hurt, **Then** it shows no health bar; **When** a blow or the
   spell damages it, **Then** its bar appears and stays until it dies.
3. **Given** a wave starts or the hero falls, **Then** the wave banner and the Game Over screen
   use the palette and stay easy to read.
4. **Given** a release build, **Then** the scene, fighters, torches, HUD and screens look the same
   as in a debug build.

---

### User Story 5 - The same fight (Priority: P1)

Only the look changes. With F2 on, every hitbox and hurtbox has the size and position it had in
M4b. With the M4b tuning values, the waves, enemies, potions, spell, score and restart behave
exactly as before.

**Why this priority**: The slice passed its go or no-go playtest as it plays now. Changing the
look must not change that.

**Independent Test**: Turn on F2 and compare the outlines with M4b; play a run with the M4b tuning
values; press R.

**Acceptance Scenarios**:

1. **Given** F2 is on, **Then** every hero, grunt, brute, dummy and potion box has its M4b size
   and position, and each silhouette sits over its box as the placeholder shape did.
2. **Given** the M4b tuning values, **When** the owner plays a run, **Then** the fight plays as it
   did in M4b: the same speeds, damage, waves, drops and spell.
3. **Given** a run, **When** R is pressed, **Then** a fresh run starts in under two seconds, as
   before.

---

### User Story 6 - Tune the look live (Priority: P2)

The owner changes the sky colours, the glow, the vignette strength, the rim light's strength and
colours (the hero's and the enemies'), and the torches' brightness and flicker in the tuning data,
presses F5, and sees each change without restarting.

**Why this priority**: Finding the mood takes many small adjustments; editing numbers and pressing
F5 is how every earlier milestone was tuned.

**Independent Test**: With the game running, change each look value and press F5; then try a bad
value.

**Acceptance Scenarios**:

1. **Given** the game running, **When** the owner changes a look value and presses F5, **Then**
   "Tuning reloaded" shows and the change is visible on the next frame.
2. **Given** a bad look value (for example a colour with a missing channel or a negative
   strength), **When** the owner presses F5, **Then** the reload is rejected with a message naming
   the field, and the previous values stay in use.

---

### User Story 7 - Still 60 fps, original and clean (Priority: P2)

The owner gets ten enemies on screen near the torches, casts the spell and fights for a minute on
the target machine with V-Sync on. Then the owner checks the assets log, runs the Quality Gate and
commits.

**Why this priority**: Principle V applies to every milestone, and this is the first one that adds
lights and full-screen effects; Principle VI requires the assets log once art is no longer
placeholder.

**Independent Test**: With F3 and F7, bring ten enemies into play, cast with F9 and fight for 60
seconds by the clock (F4 to stay alive), watching the FPS. Then read the assets log, run the
Quality Gate and `git status`.

**Acceptance Scenarios**:

1. **Given** ten enemies on screen and both torches lit, **When** the owner fights for one minute
   and casts the spell, **Then** the FPS stays at 60, apart from the first second and the intended
   freezes.
2. **Given** the finished milestone, **Then** the assets log lists every outside asset with its
   source and licence, or states that none was used.
3. **Given** the work is finished, **Then** `cargo fmt --check`, `cargo build` and `cargo clippy`
   show no warnings, the editor shows no GDScript errors or warnings, and `git status` is clean
   after committing.

---

### Edge Cases

- **The screen shake**: the whole play area moves; the scene must reach far enough beyond every
  screen edge that the shake never shows an empty edge (US1 sc. 4).
- **Fighters entering from the edges**: they walk in from beyond the screen as before; the
  landforms do not hide them, since the landforms stand behind the lane.
- **Ornaments beyond the box**: a horn, helm crest or weapon may stick out a little beyond a
  fighter's hurtbox, but the body itself covers the box, so a blow that visibly misses the body
  never lands and one that visibly hits it always does.
- **The knocked-down shape and the hero's fall**: the flattened enemy and the fallen hero keep
  their M4b timing and stay recognisable as silhouettes.
- **A wind-up near a torch**: the rim-light flare stays clearly visible even where torchlight
  already warms the fighter.
- **Hit-stun invulnerability blink**: the hero's blink after a hit stays visible against the dark
  scene.
- **The spell flash**: it floods the whole screen, scene and vignette included, then fades back.
- **The pillars from M1** (clarified): they are removed; the torches take over as the props
  fighters walk in front of and behind. The torches do not block movement, as the pillars did not.
- **The training dummy (F6)**: it gets a simple silhouette of its own, keeping its M4b size.
- **The debug overlay and F2 outlines**: they stay readable over the dark scene; their own style
  may stay as it is.
- **Look values reloaded during a freeze or at Game Over**: they apply at once, like any other
  reload.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The scene MUST show a sky that shades from deep crimson at the horizon to
  near-black at the top, with a low glow (a swollen sun or a bright patch on the horizon).
- **FR-002**: The scene MUST show two or three layers of dark landforms between the sky and the
  lane, built from simple shapes, each nearer layer darker than the one behind it. They MUST NOT
  move on their own (no parallax) and MUST NOT recreate a specific painting.
- **FR-003**: The lane MUST read as dark earth, lit slightly where it meets the horizon glow, and
  its walkable area MUST be exactly the M4b lane.
- **FR-004**: A soft vignette MUST darken the screen edges. The scene MUST fill the whole screen
  at every moment of the screen shake.
- **FR-005**: The hero, grunts, brutes and the training dummy MUST each be a near-black silhouette
  with a thin rim of light on the side facing the glow, each kind with a distinct outline built from
  simple shapes. The hero's rim MUST be a paler, cooler bone colour and every enemy's a warm ember
  colour (the dummy's as an enemy's), so the hero is told apart by colour as well as shape. Each
  silhouette's body MUST cover its M4b hurtbox; ornaments MAY reach beyond it by at most about a
  fifth of the box's width.
- **FR-006**: An enemy's wind-up MUST be shown by its rim light flaring for the whole wind-up,
  clearly brighter than the resting rim, instead of the M4b colour change.
- **FR-007**: The hit flash, the impact freeze, the screen shake, the hero's invulnerability
  blink, the knocked-down shape, the hero's fall and the spell flash MUST keep their M4b timing and
  stay clearly visible against the dark scene.
- **FR-008**: Potions MUST be the brightest filled shapes in the lane: no fighter body, ground or
  landform may be brighter than a potion, beside a torch included. Effects (hit flash, spell flash),
  the torch flames and rim outlines are excluded. Potions are red for health and blue for magic,
  with their blink clearly visible.
- **FR-009**: Two torches or braziers MUST replace the three M1 pillars, which MUST be removed.
  Each torch MUST stand just inside the lane's back edge, so a fighter at the very back passes
  behind it and one further forward passes in front, and MUST NOT block movement. Their flames
  MUST flicker gently and cast warm light on the ground and on fighters within reach, which fades
  with distance.
- **FR-010**: The HUD (health bar, magic meter, score, kills), the enemies' health bars, the wave
  banners, the Game Over screen, the hit flash and the spell flash MUST use the palette of bone,
  ember, blood red and black, and stay easy to read. The HUD MUST stay still during the shake, as
  before. An enemy's health bar MUST stay hidden until the enemy first takes damage (from a blow or
  the spell), then stay shown until it dies.
- **FR-011**: Play MUST be unchanged: every hitbox, hurtbox and pickup box MUST keep its M4b size
  and position, the M4b tuning values MUST produce the same fight, and R MUST still restart in
  under two seconds.
- **FR-012**: The sky colours, the glow, the vignette strength, the rim light's strength, the hero's
  rim colour and the enemies' rim colour, and the torches' brightness and flicker MUST be read from
  the tuning data, checked like the existing values, and F5 MUST apply them live with the M2a reload
  rules (all or nothing). A bad value MUST be rejected with a message naming the field, keeping the
  previous values (clarified): the look values form their own section of the same tuning data file
  and are loaded and checked by the rules side's existing loader, so one F5 accepts or rejects
  gameplay and look values together.
- **FR-013**: Every new visual MUST be made from shapes, gradients, lights and shaders in the
  project. Any outside asset (a texture, a font) MUST be listed with its source and licence in an
  assets log in the repository; if none is used, the log MUST say so.
- **FR-014**: The look MUST be presentation (GDScript and shaders), reading rules-side state and
  reacting to its signals. The rules side MUST change only where a visual needs a gameplay value
  it cannot already read, or to load and check the look values (FR-012), and MUST NOT change any
  rule.
- **FR-015**: The look MUST be the same in debug and release builds. The debug overlay, F1–F9 and
  F2's outlines MUST keep working and stay readable.
- **FR-016**: M4b's potions, meter and spell, M4a's waves, brute, turns and score, M3's fight and
  M2's debug tools MUST keep working as before.

### Key Entities

- **Scene**: the sky with its glow, two or three landform layers, the lane and the vignette. Fixed
  in place; nothing in it takes part in play.
- **Silhouette**: how each fighter kind is drawn: a distinct dark outline over its unchanged
  hurtbox, with a rim light (bone on the hero, ember on enemies) that flares during an enemy's
  wind-up.
- **Torch**: a light source just inside the lane's back edge, with a flickering flame and a reach;
  fighters sort by depth against it.
- **Palette**: bone, ember, blood red and black, shared by the HUD, the screens and the flashes.
- **Look tuning**: the new values in FR-012.
- **Assets log**: a file in the repository listing every outside asset with its source and
  licence.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The owner takes three screenshots mid-fight and judges that each reads as a dark
  fantasy battle at dusk, with a burning sky, layered dark landforms, firelit ground, silhouetted
  fighters and a vignette. Without that judgement the milestone is not done.
- **SC-002**: In a wave of at least eight enemies, the owner names the kind of 10 fighters chosen
  at random, by outline alone, and gets all 10 right.
- **SC-003**: Over 20 enemy attacks, the owner sees every wind-up coming, and every hit flash,
  shake and spell flash reads as clearly as in M4b.
- **SC-004**: In 10 screenshots with potions on the ground, some of them beside a torch, no fighter
  body, ground or landform in the lane is brighter than a potion (effects, flames and rim outlines
  excluded), and every potion's blink is visible.
- **SC-005**: A fighter standing by a torch is visibly warmer than the same fighter far from it,
  and the flicker never strobes.
- **SC-006**: With F2 on, every box matches its M4b size and position to the pixel, and a run with
  the M4b tuning values plays as before; the earlier scripted checks for M4a and M4b still pass.
  R restarts in under two seconds, every time out of 10.
- **SC-007**: Each look value, changed and applied with F5, is visible on the next frame; each bad
  value is rejected with a message naming it.
- **SC-008**: With ten enemies on screen, both torches lit and a cast, the FPS stays at 60 for 60
  seconds on the target machine, apart from the first second and the intended freezes.
- **SC-009**: The assets log exists and lists every outside asset with its source and licence (or
  says none was used).
- **SC-010**: `cargo fmt --check`, `cargo build` and `cargo clippy` produce 0 warnings, the editor
  shows 0 GDScript errors or warnings, and `git status` is clean after committing.

## Assumptions

- **The brief splits M5.** The brief's M5 row ("Red sky, lighting, vignette, first cutout-animated
  hero"; "Mood reads in a screenshot; still 60 fps on the UHD 630") becomes M5a The mood (this
  spec) and M5b, which animates the hero. Like the M2 and M4 splits, the brief and the live brief
  are updated to show the split before code is written (working agreement 1).
- **"Placeholder art until the loop is fun"** (Principle VI) no longer holds back art: the slice
  passed its go decision. The new visuals are original, made in the project from shapes, gradients,
  lights and shaders, with no character animation (M5b).
- **Target hardware is the Intel UHD 630**, with the Compatibility renderer and V-Sync on, as in
  every milestone since M0.
- **"The side facing the sky"** means the side toward the glow, which sits low in the sky behind
  the lane, so the rim reads as back-lighting from the horizon.
- **The glow's position is fixed** for the whole run; dusk does not change over time.
- **Check 10 and the tuning loader** (clarified): adding the look section to the rules side's
  tuning loader is the one rules-side change besides any gameplay value a visual needs; it adds
  values and checks but changes no rule.
- **Torch positions are composition, not tuning**: two fixed spots just inside the lane's back edge,
  chosen in the plan. Only their brightness and flicker are tuned (check 7).
- **Values beyond check 7** (from the owner's planning input): the landform tones, the ambient
  dusk colour and the potion glow are tuned too. The landform and silhouette outlines, the torch
  positions and reach, and the HUD palette's exact colours stay named constants or one shared
  resource in the presentation code, as the M4b flash and blink timings were.
- **The pillars go** (clarified): the torches replace them as depth-sorting props, so M1's sorting
  check is now seen against the torches.
- **The hit flash** stays a bright flash; "restyled to the palette" means its colour moves toward
  bone rather than pure white, as long as it reads as clearly as before.
- **Enemy health bars stay**, restyled to the palette, shown only once the enemy is hurt
  (clarified).
- **The debug overlay** keeps its current style; it is a tool, not part of the mood.
- **Out of scope** (owner's list): animating any character (M5b), a scrolling stage, parallax
  movement, weather or particles beyond the torches, sound, new gameplay and jump.
- **The Project Brief** ([docs/project-brief.md](../../docs/project-brief.md)) and the constitution
  (Principles V and VI) describe the mood as palette, silhouette, a simple vignette and a few
  lights that each earn their place; this spec stays within that.
- **Acceptance check mapping**: 1 → US1 / FR-001–FR-004 / SC-001; 2 → US2 sc. 1, 5 / FR-005 /
  SC-002; 3 → US2 sc. 2–3 / FR-006, FR-007 / SC-003; 4 → US2 sc. 4 / FR-008 / SC-004; 5 → US3 /
  FR-009 / SC-005; 6 → US5 / FR-011 / SC-006; 7 → US6 / FR-012 / SC-007; 8 → US7 sc. 1 / SC-008;
  9 → US7 sc. 2 / FR-013 / SC-009; 10 → FR-014; 11 → US7 sc. 3 / SC-010.
