# Research: M9c The Brute

Decisions behind [plan.md](plan.md). Facts about the rules and the shared code were read from the source on
2026-12-15. Nothing was left to clarify.

## R1. The art passes and the approval gate

**Decision**: Four tasks, in this order, following "The brute (M9c)" in `docs/art-bible.md`:

1. **Pass 1**: paint the brute in GIMP over MCP, one layer per piece, with the painted hero and grunt open
   beside it. Show the brute beside both at one scale, all three filled solid black, and a rough glowing
   wind-up. Report the height, the body width, the overhang on each side and the club's reach.
2. **Owner approval (manual)**. No later art task and no scene change starts before it.
3. **Pass 2**: export to `godot/art/brute/`, write `pivots.txt` and the rig map, and show a reassembled
   preview with every joint turned 40 degrees both ways.
4. **Record**: upload to Google Drive; update `docs/art-files.md`, its checksum list and
   `docs/assets-log.md`. The layered GIMP file is uploaded too.

Targets, at twice the in-game size as for the others:

| Measure | In the game | In art pixels |
| --- | --- | --- |
| Height, sole to crown | 120 to 130 px | 240 to 260 |
| Head and body width below the shoulder armour, at rest | 48 px or more, inside the 72 px box | 96 to 144 |
| Arms and shoulder armour past the box, at rest | 8 px or less on each side | 16 or less |
| Club tip from the body's centre, at full stretch | about 110 px | about 220 |

Widths are measured on painted pixels, not on image sizes, from the feet line's centre, where the box is.

**Rationale**: The owner's pipeline, which worked twice. The rough wind-up is in the brief because the
telegraph is the brute's most important picture. GIMP was reachable on 2026-12-15; no step is done yet, so
none is skipped.

## R2. Eleven pieces

**Decision**: The merged brief's list: the grunt's ten, with the far arm cut into `arm_upper_far` and
`arm_lower_far`, and `club` where the grunt has `blade`.

**Rationale**: The plan request says "the grunt's piece list", but the brief the owner approved the same day
asks for eleven, because this arm has to bend when the brute pushes itself up. The placing tool takes any
list, so the extra piece costs one line in the rig map and one track in the builder.

**Alternatives considered**: Ten pieces: the far arm would stay a straight pole while the brute heaves
itself up, which is the pose it is most visible in.

## R3. The rig and the old telegraph

**Decision**: `brute.tscn` gets the structure in [contracts/brute-rig.md](contracts/brute-rig.md). Its
`Body` keeps its polygon and `authored_size` and swaps `enemy_body.gd` for `painted_enemy_body.gd`. The
placing tool removes the silhouette's seven polygons and adds the pieces and `Look`; `Clips` and
`EnemyAnimator` are added to the scene by hand, as for the grunt.

**Rationale**: `painted_enemy_body.gd` already answers "no" to the rim flare and drops the flattened
knocked-down shape, so swapping the script is the whole detachment. `enemy_body.gd` then has no scene using
it directly, but the painted body extends it, so it stays. The Warlord and the beast flare through their
own body scripts. A stand-in brute ran this way in M9b with no shared file edited.

The health bar keeps `body_height` 140, the box's height, so it sits where it does today, about 15 px
above the painted head. The raised club may pass behind it, because the bar is drawn after the body.

## R4. The clips

**Decision**: `build_brute_clips.gd` starts as a copy of the grunt's builder. Changed: the joint table, one
more track (the far forearm), the poses and the easing between them. Dropped: `ride` and `ride_sweep`. Every
timed clip is one second long and scrubbed to Rust's progress, so a clip holds only *shares* of a phase, never
times.

| Clip | Lasts (tuned) | What it shows |
| --- | --- | --- |
| `walk` | by speed | Short, heavy steps with a dip on each, body leaning in, club low. The foot is planted for about 0.6 of the cycle |
| `waiting` | loop | Feet planted, a slow sway of the whole bulk; a small weight shift when drifting |
| `idle` | loop | Upright and slack, deep slow breaths, club head resting low |
| `wind_up` | 0.7 s | The club hauled up and far back over the near shoulder, trunk leaning away; clearly raised by half-way, then a slow last draw that hangs |
| `strike` | 0.12 s | Overhead and down in front; widest arc a quarter of the way through |
| `recovery` | 0.6 s | The club stays down for about the first half, then is dragged back as the body settles |
| `hit_stun` | 0.1 s | The shudder (R5) |
| `knocked_down`, `knocked_again` | 1.2 s | A stiff fall with one small bounce, lying still, then a heave up on both arms |
| `dying`, `dying_lying` | 0.5 s | Buckles at the knees and topples; or sags where it lies |

- **The wind-up is clearly raised by half-way** because a blow's white flash hides the glow for 0.08 s, and
  armour lets the wind-up run on through it. The pose has to warn by itself then.
- **Walk speed**: the planted foot must move back at the tuned 100 px/s. That is travel ÷ (planted share ×
  cycle): for example 26 px ÷ (0.6 × 0.43 s). The builder prints the number and the config holds it. The
  cycle is near one and a half times the grunt's 0.3 s, so the steps are short but slow.
- The retreat is the same clip played backwards, by the shared animator.
- `dying` starts in a low crouch and `dying_lying` on the ground, as M9b's animator expects.

**Rationale**: The recipe and tool proved themselves on the grunt. Poses name where the feet stand and the
legs are solved from that, so planted feet hold still.

**The stride**: the first version of the spec said "a longer, dipping stride"; the plan request says
short-stepped. The request is later and fits the brief's short legs, so FR-004 now says short, heavy steps.

## R5. The shudder has 0.1 seconds

**Found**: an enemy's stun is `hit_stun_time × (1 − knockback_resistance)`. For the brute that is
0.4 × 0.25 = **0.1 s**, six steps, against the grunt's 0.3 s. Before it starts, the hit freeze holds the first
pose for 0.06 s.

**Decision**: the clip's **first** pose is the jolt at its strongest: trunk and head knocked back a few
degrees, shoulders up, feet planted. It swings once to the other side and settles into the waiting pose. The
freeze shows the jolt long enough to see it, and the six steps after it are the shudder.

**Rationale**: A clip that starts at rest and builds up, like the grunt's stagger, would be over before its
widest pose was seen. Feet stay planted because the push is also a quarter of the usual one, about 15 px.

**Alternatives considered**: A longer stun: a rule change, which the spec forbids. Letting the shudder run
on into the next state: the shared animator would need a memory, which it must not have.

A blow during an attack causes no stun at all, so it shows only the flash.

## R6. Config, glow, and what would be a shared change

**Decision**: `brute_visual.tres` with the values in [the data model](data-model.md). Glow colour, strength
and ramp stay the shared look values.

- **The ramp is a share of the wind-up**: 0.22 of 0.7 s is 0.15 s to full strength, against 0.10 s for the
  grunt. It then holds for 0.55 s, longer than the grunt's whole wind-up.
- **If the glow is too weak in a crowd**, use these in order: the pose, then darker paint on the near arm and
  club (before approval this is free), then the shared strength. That last one changes the
  grunt too, so it needs the owner's explicit yes, a look at both and a row in Complexity Tracking.
- **A glow strength for the brute alone is not just config.** `EnemyVisualConfig` has no such field, and
  `EnemyAnimator` would have to read it: two edits to shared code. It is the last resort, recorded in
  Complexity Tracking, with a default that leaves the grunt identical and all grunt checks run again.

**Rationale**: The request puts such a value "in the config, not the shared code", but the config's fields
are themselves shared code. The order above avoids the question unless the playtest raises it.

## R7. What stays true of the rest

- Every brute comes from `brute.tscn`: the stage and Ashen Stand both load it, co-op's extras and F7 go
  through the same director. Changing one scene covers FR-001.
- Only grunts ride and only grunts are summoned, so the missing `ride` roles are never asked for. If they
  were, the animator would fall back to idle.
- The spell floors brutes like grunts, through armour too, so all four down and death clips are needed.

## R8. Verification

**Decision**:

- **Baseline first.** `godot/` and `rust/` are identical to `origin/main` now; the local `main` is older. Before `brute.tscn` changes, run
  `fight_trace.gd`, `arena_boxes.gd` and `other_looks.gd` and keep their output for comparison.
- **Every existing check runs unedited**, and passes. `other_looks.gd` judges nothing itself: its brute
  pictures will differ, which is the point, and the rest must match, apart from the differences M9b found
  between two runs of the same build (torch flicker, camera shake, drop colours).
- **Brute checks** sit beside the grunt's and extend `grunt_check.gd` through a small `brute_check.gd`, which
  adds a brute to fight and the club's glow path:

| New check | Proves |
| --- | --- |
| `brute_clips.gd` | Pictures of each clip at its widest pose, both ways; no gaps (SC-002) |
| `brute_motion.gd` | Planted foot drifts 2 px or less; backs off backwards; shuffles when drifting (SC-003) |
| `brute_states.gd` | Every state shows its clip in step with the rules, before and after F5; widest reach while the blow can land; armour keeps the swing's timing under blows; knocked down again and killed while down (SC-001, SC-006, SC-007) |
| `brute_flash.gd` | All eleven pieces flash; the glow hides under the flash and is back on the first frame after it (SC-007) |
| `brute_glow.gd` | Three pieces glow; full by the tuned share; gone at the strike, a knockdown, a death and the run's end |
| `brute_crowd.gd` | A mixed wave for the recording and pictures (SC-004) |
| `brute_fps.gd` | The heaviest scene for one minute (SC-010) |

  There is no brute version of `grunt_rider.gd`. Reloading and rejecting look values is proved once, by
  `grunt_glow.gd`.
- **Sizes** (SC-009) are measured on the painted pixels of the assembled rig by `brute_clips.gd`.
- **The recording** uses Godot's `--write-movie`, which shows the look and not the speed.
- **Frame rate** is measured in a visible window with V-Sync on: six grunts, four brutes, two heroes, the
  beast and a cast every five seconds.
- Checks run windowed; only the frame-rate check runs without `--fixed-fps 60 --disable-vsync`.

## R9. Risks

| Risk | What is done about it |
| --- | --- |
| Slab shoulders and long arms past the 8 px limit | Reported in pass 1, before anything is exported |
| The near arm's elbow or shoulder opens with the club far back | Joints painted past the cut; the 40 degree preview; pictures of the widest pose |
| The shoulders hide the raised near arm in black | The rough wind-up is shown in pass 1 too |
| The brute covers grunts in a crowd | Only the attacker glows; the ten wind-ups of SC-004 are judged in mixed waves |

## R10. Results while building

### Before the change (T001, T002), 2026-12-15

`git diff --stat origin/main -- rust godot` was empty. The output of `fight_trace.gd`, `arena_boxes.gd` and
`other_looks.gd`, and the pictures of `hero_clips.gd` and `grunt_clips.gd`, are kept outside the repository.

| Check | Passed | Failed |
| --- | --- | --- |
| `beast_boxes.gd` | 20 | 0 |
| `beast_rides_in.gd` | 13 | 0 |
| `beast_stolen.gd` | 21 | 0 |
| `beast_thrown_off.gd` | 23 | 0 |
| `boss_fight.gd` | 26 | 0 |
| `grunt_flash.gd` | 7 | 0 |
| `grunt_glow.gd` | 17 | 0 |
| `grunt_motion.gd` | 11 | 0 |
| `grunt_rider.gd` | 7 | 0 |
| `grunt_states.gd` | 25 | 0 |
| `hero_rig.gd` | 3 | 0 |
| `hero_trace.gd` | ran without errors (a trace, judges nothing) | |
| `arena_fps.gd` | slowest second 58 frames, twice (reports, judges nothing) | |
| `grunt_fps.gd` | 2 runs of 4: slowest second 58, 59, 57, 59 frames; 59 needed | 2 runs of 4 |

The two frame-rate checks ran while other programs kept the machine busy (load average above 5), which is the
likely cause but not a proven one. Compare the brute's frame rate (T030, T031) with a grunt run made in the same
minutes, with other programs closed.

### The painting, pass 1 (T003, T004), 2026-12-15

Painted pixels, in game pixels, `x` from the feet line's centre:

| Measure | Painted | Target |
| --- | --- | --- |
| Height, without the club | 124.5 | 120 to 130 |
| Head and torso below the shoulder armour | 59.5 wide, `x` −29.6 to 29.9 | at least 48, inside −36 to 36 |
| Torso from the armour's edge up | `x` −40.3 to 28.7 | inside −44 to 44 |
| Arms | `x` −25.7 to 36.2 | inside −44 to 44 |
| Height of the armour's lower edge | 67.4 | reported |
| Club's reach, arm straight ahead | 96.7 upright, 110 with the torso leaning about 15° forward | about 110 |

The head is drawn behind the torso, so the armour's rolled edge covers its chin and neck.

**Approved by the owner on 2026-12-15 (T005)**, before any piece was exported, with no corrections. The strike
leans the torso about 15° forward so the club reaches 110.

### The export, pass 2 (T006, T007), 2026-12-15

Eleven pieces at the hero's and the grunt's scale, figure height 249 art pixels, reassembled from `pivots.txt`
to the approved picture. With each joint turned 40° both ways no gap opens. Keep the head's turns within about
15° in the clips: leaning back it sinks behind the armour, and nodding further shows the war paint's end behind
the ear.

**The owner approved the joints on 2026-12-15 (T008).**

**The painted brute in the game (T011 to T023, 2026-12-15).** No shared file changed.

- Clips: eleven, walk at 100 px/s, no foot out of reach. The lowest painted point is 3.5 px below the
  ground, in the fall and the deaths, and under 1 px in the other clips. The heel lifts in a step and the
  foot turns about its toe, so `brute_motion.gd` follows heel and toe separately.
- `brute_clips`: 124.2 px tall; head and body 58.5 px wide (-29.2 to 29.3); armour and arms -40.2 to 35.8.
  No gap in any picture, facing either way.
- `brute_motion` 11 of 11 (a planted foot drifts 0.06 px at most; one blow slides a waiting brute 12 px),
  `brute_states` 30 of 30, `brute_flash` 8 of 8. The grunt's states, flash, glow and motion checks still
  pass in full.
- `fight_trace`: all 4185 TRACE and SUMMARY lines equal the baseline's. `arena_boxes`: the same boxes; the
  brute's attack box is recorded facing left or right depending on the side it enters from, which is random
  (-111 to -36, or 36 to 111).

### The repaint (2026-12-15)

Shown the brute in the game, the owner asked for a change: "I dont like the huge upper back." The torso, the head
and the near shoulder pad were repainted; the other arm, the forearms, the legs and the club keep their design
and joints. **The owner approved the repaint on 2026-12-15, before its export.** It replaces the measurements above.

| Measure | First painting | Repaint | Target |
| --- | --- | --- | --- |
| Height | 124.5 | 120.3 | 120 to 130 |
| Head and torso below the armour's edge | 59.5 wide | 56.9 wide, `x` -29.7 to 27.2 | at least 48, inside -36 to 36 |
| Torso from the armour's edge up | `x` -40.3 to 28.7 | `x` -30.9 to 26.7 | inside -44 to 44 |

- Figure height 241 art pixels. Only the head's joint moved, to (10.0, -52.8) from the torso's.
- Clips: the lying poses lean further back and drop the head, since no hump props the body up. The lowest
  painted point is 3.3 px below the ground, in `dying`.
- Rerun on the new art: `brute_clips` 3 of 3 (120.2 tall, head and body 56.0 wide, armour and arms -30.7 to 35.8;
  no gap in any picture), `brute_motion` 11 of 11, `brute_states` 30 of 30, `brute_flash` 8 of 8, and
  `fight_trace` and `arena_boxes` equal to the baseline.
- The head no longer sinks behind the armour, so the 15 degree limit on its turns does not apply.

**The owner approved the animations in the game on 2026-12-15 (T024).**

### The attack warning (T025, T026), 2026-12-15

- `brute_glow` 11 of 11: the three pieces swell, hold and go out as the grunt's do, at today's tuning and with a
  1.2 s wind-up reloaded; off at once when knocked down, killed or when the hero falls; held through both freezes;
  each brute shows its own.
- `brute_crowd` 3 of 3: two brutes and four grunts around one hero for 60 s, with 6 wind-ups by brutes and 16 by
  grunts. Brutes wind up at 8.32, 17.23, 25.97, 34.68, 42.33 and 50.02 s of `screenshots/crowd.avi`.
- At the screen's edge a brute wound up 36 px from either side (`screenshots/edge_left.png`, `edge_right.png`).
  The body, the far arm and the glowing shoulder are on screen; the forearm and the club are outside it. Whether
  that is enough is the owner's call in T027. For these two pictures the check raises `stage.camera_lead`, so that
  the camera holds still as it does in a locked encounter, and puts the tuning file back.

**The owner accepted the attack warning on 2026-12-15 (T027)**, asked about the recording, the three runs and the
screen edges: "yes, I saw every brute hit coming". The pose, the paint and the shared glow values stay as they are.

### Everything else (T028 to T030), 2026-12-15

- Changed files: against `origin/main`, `rust` is untouched and `godot` has only the brute's own files. No shared
  script, material, tool or existing check is among them.
- Every existing check, unedited, passes as in T002: `beast_boxes` 20, `beast_rides_in` 13, `beast_stolen` 21,
  `beast_thrown_off` 23, `boss_fight` 26, `grunt_crowd` 1, `grunt_flash` 7, `grunt_glow` 17, `grunt_motion` 11,
  `grunt_rider` 7, `grunt_states` 25, `hero_rig` 3, none failed. `fight_trace`, `hero_trace` and `arena_boxes` equal
  the baseline, and so does every `hero_clips` and `grunt_clips` picture.
- `other_looks`: the beast and the dummy match (at most 24 pixels differ, by the torches). The Warlord's pauses are
  random, so not every run catches each pose in the same place. Over four runs, the pictures taken in the same place
  match the baseline: entering, idle and the attack exactly, stunned within 19 pixels. The phase shift, the
  summoning and the death never lined up, and were compared by eye: the same figure, sometimes facing the other way.
- Frame rate, runs alternated on the UHD 630 with V-Sync on, other services still running (load 1.5 to 2.9).
  Slowest second of each run; 59 needed:

| Check | Run 1 | Run 2 | Run 3 | Run 4 | Run 5 |
| --- | --- | --- | --- | --- | --- |
| `brute_fps.gd` (six grunts, four brutes) | 58 | 49 | 60 | 59 | 59 |
| `grunt_fps.gd` (ten grunts) | 58 | 59 | 59 | 59 | 59 |

  The 49 is one frame of 240 ms, in the same second as the system log shows a USB hub being disconnected
  (15:56:08), which is the likely cause. `arena_fps.gd`: slowest second 58, as in the baseline. The brutes cost no
  measurable frame rate beside grunts. The owner's own run is T031.

### Polish (T032, T033), 2026-12-16

- "How the brute was made" is in `docs/art-bible.md`, and in the live art bible with the owner's yes.
- Quality Gate: `cargo fmt --check`, `cargo build` and `cargo clippy --all-targets -- -D warnings` without a warning,
  302 Rust tests pass, and none of the 68 GDScript files has an error or a warning in the language server.

### The frame rate (T031), 2026-12-16

Run by the agent at the owner's request, on the UHD 630 at 1280x720 with V-Sync on, on a 59.88 Hz screen, with a
browser and an editor still open.

- `brute_fps.gd` passes: 59 to 61 frames in every one of the 60 seconds, 12 casts, all ten enemies, two heroes and
  the beast throughout. The slowest single frame took 35.7 ms. The window was kept in front with `--always-on-top`.
- A run just before it does not count: 1 to 2 frames a second for its first 28 seconds, as for a hidden window, then
  59 to 61, then about 145 for the last 8 seconds, so V-Sync was not holding it to the screen. The cause of either
  was not looked into.

### The release build (T034), 2026-12-16

Exported with the "Linux" preset: 209 files, none from `tools/`, with all the brute's art, clips and config. The
game starts, plays and closes without an error. **The owner passed it on 2026-12-16**: "yes, the brute looks right".

It warns at exit that one object leaked. The object is a `Timer`, and the only one the project makes is the debug
overlay's message timer: a release build removes the overlay before the timer is added to it, so nothing frees it.
One small object, once, at exit; the player sees nothing. The overlay is the same file as on `origin/main`, so it
is older than M9c, and it is left for a separate fix.

### The final review (T035), 2026-12-16

| Criterion | Result | Evidence |
| --- | --- | --- |
| SC-001 | Pass | `brute_states` 30 of 30: every state shows its clip, in the stage, Ashen Stand, co-op and F7 |
| SC-002 | Pass | `brute_clips` 3 of 3; no gap in any picture; joints approved (T008) |
| SC-003 | Pass | `brute_motion` 11 of 11, drift far below 2 px |
| SC-004 | Pass, on the owner's word | Asked about the ten wind-ups, the owner said they saw every brute hit coming; no count was written down |
| SC-005 | Pass | The owner's three runs (T027) |
| SC-006, SC-007 | Pass | `brute_states`, `brute_flash` 8 of 8, `brute_glow` 11 of 11 |
| SC-008 | Pass | `fight_trace` and `arena_boxes` equal the baseline |
| SC-009 | Pass | 120.2 px tall, head and body 56.0 px wide, arms within the limit |
| SC-010 | Pass, with little to spare on a busy machine | T031's run, and the runs below |
| SC-011 | Pass | `hero_clips`, `grunt_clips` and `other_looks`; the Warlord's phase shift, summoning and death by eye only |
| SC-012 | Pass | Approved before export; this branch adds no image; all 47 checksums match |
| SC-013 | Pass | No shared file changed; every existing check passed unedited (T029) |
| SC-014 | Pass | Run again today: format, build and clippy clean, 302 tests, 68 scripts without a warning |

**Frame rate again.** Runs made in turn with a video-call program and other services busy (load about 3 to 4.5).
The slowest second of each, 59 needed: with brutes 57, 57, 59, 59; with grunts only 58, 59, 57. Both dip, so the
brutes are not the cause; the busy machine is the likely one, not a proven one. The slowest single frame was
119.2 ms, in a run that passed.

**Principles.** I: the owner played it and passed it. II: only the brute, nothing from the Later list; the
constitution's "M0 to M8" is older than the M9 track in the brief and needs its own amendment. III: no new pattern or
system. IV: no tuning value in code; the glow and the fight read the shared data. V: as SC-010, on the UHD 630.
VI: original, cutout, logged in the assets log. VII: no assumption of a single player. VIII: the debug tools are
untouched and gone from the release build.

**Code Style.** 29 lines in the brute's scripts were 100 characters or longer, where the rule is under 100. They are
wrapped, mostly comments, with no change to what the scripts do, and the checks above ran after that. M9b's scripts
have such lines too and were left alone.

**The owner accepted M9c on 2026-12-16 (T036).**
