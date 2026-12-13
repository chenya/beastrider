# Feature Specification: M9a The Painted Hero

**Feature Branch**: `feat/m9a-the-painted-hero`

**Created**: 2026-12-11

**Status**: Draft

**Input**: User description: "feat/m9a-the-painted-hero: The hero gets real painted art, cut into
the existing cutout rig, proving the art pipeline on one character before the rest follow." (full
description, pipeline steps, acceptance checks and out-of-scope list as given by the owner in the
`/speckit-specify` request; the recipe is `docs/art-bible.md`)

> **Note on technology and tool names.** A few requirements below name parts of the stack or the
> art tools: the image editor (GIMP 3.2.8, driven by the coding agent), the hand touch-up, the
> file locations for sources and finished pieces, and the split in which visual changes are
> presentation only (scripts, shaders and scenes) and the rules side does not change. These are
> the owner's own pipeline and acceptance checks 10 and 11, and constitution Principles III, IV
> and VI, not choices made by this spec. Every *how* is left to the plan.

## Clarifications

### Session 2026-12-11

- Q: The art bible cuts the far arm as one piece, but the rig's clips bend the far arm at the
  elbow; should the far arm be two pieces or one? → A: Two pieces, a far upper arm and a far
  forearm, both made from darkened copies of the near ones, so every clip keeps its motion. The
  cutting plan gains a ninth piece.
- Q: Should the hero's source image and its prompt be committed to the repository? → A: Only text
  files and the files the game needs go into git: the prompt, the finished pieces, their masks and
  the pivot list are committed; the source image stays out of git (ignored) and is kept by the
  owner on this machine.
- Q (2026-12-11, after the pieces were cut): Should the painted pieces and masks be committed? →
  A: No. Only text files go into git: the pieces and masks are git-ignored like the source image
  and stay on the owner's machine; their `.import` settings and the pivot list are committed. A
  fresh clone has no hero art until the pieces are copied in.
- Q (2026-12-12): Where are the images kept, if not in git? → A: In the owner's Google Drive. Git
  holds the path to them and their checksums, in `docs/art-files.md` and `docs/art-files.sha256`.
- Q: If an art-pass step does not work well enough through the image-editor tools, is it done by
  hand or does the milestone stop? → A: It may become a hand step, but each one is recorded (which
  step, why, roughly how long) and the art bible is updated to match before the milestone is done.
- Q: When the hero faces left, should its painted warm edge mirror with it or always face the sky's
  glow? → A: Mirror plainly; the owner judges facing left by eye in the game, and a correction is
  built only if it looks wrong. At planning, the owner had a fallback built in from the start,
  off by default (FR-006).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The painted hero fights as before (Priority: P1)

The owner starts the stage and sees the hero as a painted barbarian (horned iron helm, fur mantle,
leather harness, great axe) lit warm from the dusk sky instead of a flat silhouette. The hero
idles, walks, attacks, is hit, casts, rides the beast and dies with the same motions, the same
timing and the same reach as before; nothing about the fight changes.

**Why this priority**: This is the milestone. If the painted hero does not fit the rig and play the
same, nothing else here matters, and the rest of the character track cannot follow.

**Independent Test**: Play the stage solo from the start through encounter 3, ride the beast,
cast, take hits and die once; the painted hero appears in every state and the fight plays as it
did at M8.

**Acceptance Scenarios**:

1. **Given** the stage starts, **When** the hero idles, walks, attacks, is hit, casts, rides and
   dies, **Then** every pose shows the painted hero and no flat silhouette piece is left.
2. **Given** any animation, **When** it reaches its widest pose (the axe fully raised or fully
   swung, the longest stride, the deepest hit recoil, the riding lean), **Then** no gap or seam
   shows at the neck, shoulders, elbows, hips or the axe grip.
3. **Given** the hero faces right and then left, **When** the owner compares the two, **Then** both
   look right; the painted light does not look wrong when mirrored.
4. **Given** the hero is hit, **When** the white hit flash plays, **Then** it covers the whole
   painted hero, every piece including the axe.
5. **Given** the F2 boxes are on, **When** the hero stands, attacks and rides, **Then** the hurtbox,
   the attack box and the mounted rider's hurtbox have their M8 sizes and positions, and the
   painting is drawn to fit them.
6. **Given** the M8 tuning file, **When** the same fight is played, **Then** damage, reach, speeds
   and every animation's timing match M8.

---

### User Story 2 - Two heroes told apart at a glance (Priority: P1)

Player 2 joins and gets the same painted hero, with its cloth, fur trim and painted rim light
shifted to a cold blue, while skin, metal and leather stay as painted. In a crowded fight each
player finds their own hero at a glance.

**Why this priority**: Co-op is already in the game (M7). A painted hero that made the two players
identical would break it, so this ships with the hero, not after it.

**Independent Test**: Join player 2, stand the two heroes side by side and then in the largest
encounter; each is recognisable at a glance, and changing the tint in the tuning data and pressing
F5 changes player 2's hero at once.

**Acceptance Scenarios**:

1. **Given** player 2 has joined, **When** both heroes stand side by side, **Then** player 2's cloth,
   fur trim and painted rim light are blue, and its skin, metal and leather match player 1's.
2. **Given** player 2's hero is mounted, hit, casting or fallen, **When** it is drawn, **Then** the
   blue stays on the same areas in every pose.
3. **Given** the tint colour or strength is changed in the look section of the tuning data,
   **When** F5 is pressed, **Then** player 2's hero shows the new tint at once; a bad value is
   rejected with the field named and the previous look kept.
4. **Given** player 1 plays alone, **When** the hero is drawn, **Then** it shows the painting's own
   colours with no tint.

---

### User Story 3 - The art pipeline, proven on one character (Priority: P1)

The owner generates the hero image beforehand with a free AI image tool, saves the keeper and its
prompt, and hands it over. The coding agent, working in the image editor, removes the background
and proposes where every piece is cut, as a labelled preview. The owner approves or corrects the
cut lines. Only then does the agent cut each piece with extra paint past its joint, separate the
axe from the fist, make the far limbs from darkened copies of the near ones, export every piece at
one shared scale with its pivot list, make the tint masks, and show the pieces reassembled. The
owner touches up joint seams by hand where needed. Every source and piece is logged.

**Why this priority**: The milestone exists to prove this recipe before the grunt, brute, Warlord
and beast follow it. A painted hero made by a step that cannot be repeated would not prove it.

**Independent Test**: Follow the recipe from the saved keeper to pieces in the game, with the
owner's approval recorded between the two passes; the assets log lists the keeper, its prompt and
every piece with tool, date and terms.

**Acceptance Scenarios**:

1. **Given** the owner's keeper and prompt are saved, **When** the first pass finishes, **Then** the
   owner sees one preview with every cut line drawn and labelled, and nothing has been exported.
2. **Given** the owner approves or corrects the cut lines, **When** the second pass finishes,
   **Then** every piece the rig needs exists as a transparent image at one shared scale, with a
   pivot for each and a tint mask for each, and a reassembled preview in the original pose shows
   no gaps.
3. **Given** the finished pieces, **When** the repository is inspected, **Then** sources sit outside
   the game project, only finished pieces, masks and the pivot list sit with the game, and the
   assets log has a row for the keeper and the pieces with tool, date, prompt and the tool's terms.

---

### User Story 4 - Still readable, still fast (Priority: P2)

In the largest encounter, with two painted heroes, a spell cast and the beast on screen, the game
still holds 60 fps on the UHD 630, and the painted hero still stands out against the dusk stage and
still reads as the hero when filled solid black.

**Why this priority**: Constitution Principles V and VI. It is checked once the art is in, by
playing on the target machine.

**Independent Test**: Play encounter 3 in co-op on the UHD 630 with the F1 overlay open and a
spell cast; check the frame rate, then a screenshot and a filled-black copy of the hero.

**Acceptance Scenarios**:

1. **Given** two painted heroes, the largest encounter and a spell cast, **When** played for a
   minute on the UHD 630 with V-Sync on, **Then** the game holds 60 fps.
2. **Given** a mid-fight screenshot, **When** the owner looks at it for a moment, **Then** each
   painted hero stands out from the stage behind it.
3. **Given** the hero's pieces filled solid black, **When** the owner looks at the outline, **Then**
   the horned helm, the axe and the stance are recognisable.

---

### Edge Cases

- **The keeper fails a check.** A keeper that fails any of the art bible's "Pick the keeper" checks
  is not cut; the owner generates or fixes another first.
- **An agent step falls short.** A background left with a fringe, a smeared overlap, or any other
  step the agent cannot do well enough becomes a hand step: done by the owner, recorded, and written
  into the art bible, so the next character knows it.
- **A cut line is rejected.** The owner's corrections replace the proposed lines, and the first
  pass's preview is redone until the owner approves; nothing is exported before that.
- **A seam shows only in one pose.** The widest pose of every animation is checked, not just the
  idle; a seam in any of them is fixed (more overlap or a touch-up) before the milestone is done.
- **The axe crosses the body in a pose.** The fist is drawn over the axe, so the join stays hidden
  wherever the axe turns.
- **Facing left.** Mirroring moves the painted warm light to the left side, away from the sky's
  glow. That is accepted by default (clarified); if the owner finds it looks wrong, the ready
  fallback (a warm edge toward the glow, off by default) is turned on with F5 and its value kept
  in the tuning data.
- **Riding.** The painted rider sits on the beast, which is still a silhouette; the rider is lifted
  to the saddle as at M8.
- **Fallen hero in co-op.** A fallen player 2 keeps its blue on the faded hero.
- **Enemies.** Grunts, brutes, the Ash Warlord and the beast stay silhouettes with their code rim
  light; only the hero changes.
- **Release builds.** The painted hero and the player 2 tint work in the release export exactly as
  in the editor.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The hero MUST be drawn from painted pieces cut from one owner-supplied source image,
  in place of the silhouette pieces, in every animation (idle, walk, attack, hit-stun, cast, ride,
  lean and death), solo and in co-op, mounted and on foot.
- **FR-002**: The painted pieces MUST be posed by the existing rig and its existing clips; no new
  animation or move is added, and every animation's timing MUST still follow the rules side.
- **FR-003**: Every piece MUST extend past its joint far enough that no gap or seam shows at the
  neck, shoulders, elbows, hips or axe grip at the widest pose of any animation.
- **FR-004**: The axe MUST be a separate piece held by the fist, with the fist drawn over it, so the
  grip shows no join in any pose.
- **FR-005**: The far arm and the far leg MUST be made from darkened, slightly cooler copies of the
  near ones, so they read as further from the light; the far arm MUST be two pieces, a far upper
  arm and a far forearm, so every clip keeps its far-elbow bend (clarified).
- **FR-006**: The hero MUST be mirrored plainly when facing left, painted light included
  (clarified). The owner judges facing left by eye in the game. A world-space warm edge MUST be
  available as a fallback, off by default and switched on from the tuning data with F5; if facing
  left looks wrong, it is turned on before the milestone is done, and new code is written only if
  the fallback is not enough.
- **FR-007**: The painted hero's warm painted edge MUST replace the code-drawn rim light on the
  hero; enemies MUST keep their code rim light unchanged.
- **FR-008**: Player 2's hero MUST show the same painting with its cloth, fur trim and painted rim
  light areas shifted toward a blue tint, marked by a mask per piece; skin, metal and leather MUST
  stay as painted. Player 1's hero MUST show no tint.
- **FR-009**: The tint's colour and strength MUST come from the look section of the tuning data,
  per player, and F5 MUST apply them live; a bad value MUST be rejected with its field named and
  the previous look kept (all or nothing, as every tuning section).
- **FR-010**: The white hit flash MUST cover every painted piece, including the axe.
- **FR-011**: The hero's hurtbox, attack box and mounted rider's hurtbox MUST keep their M8 sizes
  and positions; the painting MUST be scaled to fit them, never the other way round. The M8
  tuning file MUST still produce the same fight.
- **FR-012**: The first art pass MUST stop after removing the background and showing a labelled
  preview of every proposed cut line; nothing MUST be exported before the owner approves or
  corrects the cut lines.
- **FR-013**: The second pass MUST produce, for every piece the rig needs: a transparent image at
  one shared scale (the whole hero at twice its in-game height), its pivot in the pivot list, and
  its tint mask; and a reassembled preview in the original pose.
- **FR-014**: Source images and prompts MUST stay outside the game project; only the finished
  pieces, their masks and the pivot list MUST be inside it. No image is committed (git ignores the
  source image and the pieces and masks, clarified twice): the prompt, the pieces' import settings
  and the pivot list are committed. The images are kept in the owner's Google Drive, and the path
  to them and their checksums MUST be committed (`docs/art-files.md`). The release export is built
  on a machine that has the images.
- **FR-015**: The assets log MUST have a row for the keeper and its pieces with the tool and its
  model version, the date, a pointer to the prompt, the tool's terms for generated images (checked
  on the day, with a link) and the edits made.
- **FR-015a**: Any art-pass step beyond the planned seam touch-up that the agent cannot do well
  enough MAY be done by hand by the owner; each such step MUST be recorded (which step, why, roughly
  how long), and the art bible MUST be updated to match before the milestone is done (clarified).
- **FR-016**: Visual changes MUST be presentation only (scripts, shaders and scenes); the rules side
  MUST NOT change unless a value the art needs is not yet exposed, and any such change MUST NOT
  alter play.
- **FR-017**: The game MUST hold 60 fps at 1280x720 with V-Sync on, on the UHD 630, with two
  painted heroes, the largest encounter and a spell cast.
- **FR-018**: The painted hero MUST read clearly against the dusk stage at a glance and MUST still
  be recognisable as a solid black outline.
- **FR-019**: The Quality Gate MUST pass: formatting, build and lint with no warnings, every test,
  and no script errors or warnings.

### Key Entities

- **Keeper**: the one owner-generated source image of the hero that passes every "Pick the keeper"
  check, with its prompt beside it; every piece is cut from it. The image is kept by the owner,
  outside git; the prompt is committed.
- **Cut plan**: the proposed cut line for each piece, shown in a labelled preview; approved or
  corrected by the owner before export.
- **Piece**: one transparent painted image the rig poses (head and helm, torso with mantle and belt,
  near upper arm, near forearm and fist, far upper arm, far forearm, near leg, far leg, axe), with
  extra paint past its joint.
- **Pivot list**: each piece's joint position in pixels from its own top-left corner, so the rig
  places it exactly.
- **Tint mask**: per piece, the areas (cloth, fur trim, painted rim light) that take player 2's tint.
- **Player tint**: per player, a colour and a strength in the look section of the tuning data.
- **Assets log row**: the record of where the keeper and pieces came from and on what terms.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In every animation, at its widest pose, 0 visible gaps or seams at the 7 joints
  (neck, both shoulders, both elbows, both hips) and the axe grip, facing left and facing right.
- **SC-002**: 0 silhouette pieces of the hero remain in any animation, solo or co-op, mounted or on
  foot.
- **SC-003**: The hurtbox, attack box and mounted rider's hurtbox shown with F2 match their M8 sizes
  and positions to within 1 pixel.
- **SC-004**: Over the same scripted fight on the M8 tuning file, damage dealt, reach, movement
  speeds and every animation's timing match M8 exactly.
- **SC-005**: In a mid-fight screenshot with both heroes in the largest encounter, the owner names
  which hero is player 1 and which is player 2 within about one second.
- **SC-006**: Changing player 2's tint in the tuning data and pressing F5 shows the new tint within
  one frame; a bad value is rejected with its field named, 100% of the time.
- **SC-007**: Every hit on the hero flashes every one of its pieces, including the axe, white.
- **SC-008**: The game holds 60 fps for one minute on the UHD 630 with two painted heroes, the
  largest encounter and a spell cast.
- **SC-009**: The owner approved the cut lines before any piece was exported, and the keeper passed
  every one of the art bible's 7 "Pick the keeper" checks.
- **SC-010**: The assets log lists the keeper and every piece; 0 source images sit inside the game
  project, 0 images are in git, and a clone has the pivot list, every piece's import settings,
  and the Google Drive path and checksum of every image.
- **SC-011**: The Quality Gate passes with 0 warnings.
- **SC-012**: Every art-pass step done by hand beyond the seam touch-up is recorded with its reason
  and rough time, and the art bible describes the recipe as it was actually done.

## Assumptions

- **The keeper comes first.** The owner generates the image and saves it, with its prompt, before
  the art passes begin; the plan and the code can be prepared before it exists, but the art tasks
  wait for it.
- **The source image's only copy is the owner's.** Git does not hold it (clarified), so its backup
  is the owner's; the assets log and the committed prompt still record where it came from.
- **The recipe is the art bible.** `docs/art-bible.md` (style guide, hero brief, prompt, keeper
  checks, cutting plan, agent prompt) is followed as written unless this spec says otherwise.
- **The image editor is driven by the coding agent** through the owner's working GIMP 3.2.8 MCP
  server; the owner does the hand touch-up of seams.
- **The mantle rides with the torso.** The rig's separate cape piece is replaced by the mantle
  painted on the torso piece, as in the cutting plan; the cape is not animated today, so no motion
  is lost.
- **Nine pieces, not eight.** The far arm is two pieces (clarified); the art bible's cutting plan
  (nine rows), far-limbs step, agent prompt and assets-log example were updated to match on
  2026-12-11, in `docs/art-bible.md` and the live doc.
- **Two hero horns become one helm.** The silhouette's helm and two horns become one painted head
  piece; they never moved apart.
- **Player 2's blue.** The tint replaces M7's code-drawn blue rim for the hero; the HUD and other
  player-coloured cues from M7 are unchanged.
- **Enemies wait.** The enemy telegraph glow and every enemy's painted art belong to later
  milestones (M9b onward); the beast stays a silhouette and keeps its code rim.
- **Scale.** The hero's on-screen size stays as it is today, set by the hurtbox; the art is
  exported at twice that height and drawn at half.
- **Target hardware is the Intel UHD 630**, with the Compatibility renderer and V-Sync on.
- **Out of scope**: painted art for any other character, the enemy telegraph glow (M9b), new
  animations or moves, changes to hitboxes or tuning beyond the players' tint values and the
  optional world rim width, Blender, sound.
