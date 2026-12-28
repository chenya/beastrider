# Research: M9e The Beast

Decisions for the plan, each with what was chosen, why, and what else was considered. Facts about today's
code were read from the repository on 2026-12-17.

## What exists today

- `beast.tscn`: a `Beast` (Rust) with a `Body` (`Polygon2D`, the 200 x 150 box, invisible) running
  `beast_body.gd`, which extends `Silhouette`. Under it, `Shape` holds six polygons: `TailPivot/Tail`,
  `LegBack`, `Torso`, `Head`, `Arm`, `LegFront`. The script bobs `Shape` by `beast.bob_amount` (4 px),
  swings the legs by speed, turns the tail through the sweep, and flares the rim in the wind-up under either
  rider.
- The beast exposes `is_idle()`, `rider_player()`, `is_enemy_ridden()`, `facing_x()`, `velocity()`,
  `sweep_phase()`, `sweep_progress()`, `body_size()` and `bob_amount()`. The sweep it reports is the rider's.
- Riders: `Enemy.ridden_beast()` exists; the hero has no such getter. Both are lifted by `mount_lift()`
  (= `beast.saddle_height`, 70) on their `Body`; the hero's hurtbox is lifted by the same value in Rust.
  `painted_enemy_body.gd` also adds the beast's `Body/Shape` bob, so a painted grunt follows it.
- The grunt's and hero's clips key `Shape/Hips` and below, never `Shape` itself.
- `grunt_rider.gd` checks that a riding grunt's `Body` stays within 1 px of "rider feet − saddle height + the
  beast's `Body/Shape` y", and that this bob exceeds 1 px. The other beast checks read only Rust values.
- The hero and grunt checks that read `Body/Shape` duplicate it into test scenes of their own.

## R1. The painting and the two approvals

**Decision**: Pass 1 in GIMP over MCP: the beast unridden, facing right, one layer per piece. It is
previewed beside the hero, grunt, brute and Warlord, then all five filled black, then with the painted hero
and, separately, the painted grunt seated at the seat point. A temporary, uncommitted scene shows it at real
scale on the stage. The report gives the height, the body width against the 200 px box, the seat height
and the tail's reach. Then a **manual stop** for the owner's approval. Pass 2: extend the joints, export to
`godot/art/beast/`, write `pivots.txt` and the rig map with the seat point, and record the images. After
placing the art, the walk under a grunt, the run under a hero and the sweep's wind-up are built first, and
there is a **second manual stop** (FR-021a).

**Rationale**: As M9d, which caught the brute's and the Warlord's problems before the other clips existed.

**Alternatives**: One approval only: rejected in clarification.

## R2. Fourteen pieces, with a tail in three

**Decision**: Head (with jaw and rein), neck, torso (with saddle and girth), near and far forelimb, near and
far thigh, shin and foot, and the tail as base, middle and tip. The brief's first plan had a two-piece tail
and twelve pieces; the brief and the spec's Key Entities are updated to match.

**Rationale**: The owner's plan asks for a three-segment tail so it curves rather than bends once. A
bird-like leg stands on its toes, so the foot is a piece of its own to stay flat while the shin turns.

**Alternatives**: Two tail pieces: one bend reads as a stick with a hinge at full stretch.

## R3. The rig

**Decision**: The shared layout, as the other painted characters have, placed by the M9a tool from
`godot/tools/rigs/beast.json`:

```text
Body (box, scaled to body size and facing)
└── Shape                       # moved only by the bob (R4)
    ├── Bob                     # Marker2D the clips key; drawing never shows it
    └── Hips                    # root pivot, keyed by the clips
        ├── LegFar/ShinFar/FootFar
        ├── Torso               # the body pivot
        │   ├── TailBase/TailMid/TailTip/TailEnd
        │   ├── ForelimbFar
        │   ├── Art
        │   ├── Neck/Head
        │   ├── ForelimbNear
        │   └── %Seat           # Marker2D at the rig map's seat point
        └── LegNear/ShinNear/FootNear
```

`Seat` sits on the torso, so it moves with every bob, lunge and turn into the sweep. `TailEnd` marks the tip
of the tail's painting, for the reach check. Both are plain markers, not pieces. The tool ignores rig-map
keys it does not know, so the seat point is a `seat` entry in the rig map. The `Seat` marker is then placed
in `beast.tscn` from that point at the tool's scale (see [contracts/beast-rig.md](contracts/beast-rig.md)).
The tool itself is not changed.

**Rationale**: The same tool, map format, look and animator as every painted character.

**Alternatives**: Teaching the placement tool about seats: a shared tool change for one marker.

## R4. The bob: a marker scaled by the tuning

**Decision**: Each clip keys `Shape/Bob:position:y` as a share of the bob, from 0 (rest) to −1 (highest).
After the animator poses the beast, `beast_body.gd` sets `Shape.position.y = Bob.position.y ×
beast.bob_amount()`. The rest of the body moves through `Hips` as usual.

**Rationale**: This keeps `beast.bob_amount` meaning what it says, with F5. It keeps the beast's
`Body/Shape` carrying the bob, which `painted_enemy_body.gd` and the unedited `grunt_rider.gd` read. And it
is idempotent: a frozen frame that does not advance the clip does not multiply the bob again.

**Alternatives**: Keying `Shape:position` directly in the clips leaves `bob_amount` unread, so it would need
a note in the tuning file and would no longer follow F5. Keeping today's code-driven bob would not stay in
step with the painted footfalls.

## R5. `BeastAnimSource`

**Decision**: The second new source for the M9d adapter, mapping the beast's state to roles:

| The beast | Role | Kind |
| --- | --- | --- |
| No rider | `idle` (breathing, a snort, a shift of weight) | loop, breath rate |
| Ridden, sweep wind-up / active / recovery | `wind_up` / `strike` / `recovery` | scrubbed to `sweep_progress()` |
| Ridden by a grunt, moving along the lane | `walk` | loop, speed along the lane ÷ `walk_reference_speed` |
| Ridden by a hero, moving along the lane | `run` | loop, speed along the lane ÷ `run_reference_speed` |
| Ridden, moving only up or down the lane | `march` | loop, speed ÷ `walk_reference_speed` |
| Ridden, still | `stand` | loop, breath rate |

"Moving" means faster than 1 px/s, as today. Changed on 2026-12-25 (clarified): the walk and run follow
the speed along the lane, and below `walk_min_speed` (20 px/s) along it a moving beast steps in place, so
no planted foot slides. The speed is measured from the beast's position each physics step, capped by
`velocity()` each way, so a beast held at the edge of the view stands and a jump onto the saddle is no
burst of speed; through a freeze the last speed is kept. This is the only source that keeps a value. Which rider it is comes from `is_enemy_ridden()`; the sweep's phase and
progress come from the beast's existing getters, which report the rider's sweep with its own timing. No
Rust getter is needed for this.

`stand` is a seventh clip, which the owner's plan asks for: under a rider the beast stands calmly, without
the riderless idle's snort. The spec's FR-002 and SC-001 are updated to list it.

**Rationale**: The rider owns the sweep's timing (M8), and the beast already reports it. Choosing the gait
by rider, not by speed, matches the clarification: a hero's beast runs even when it is slowed by a turn.

**Alternatives**: Choosing walk or run by speed: a hero moving slowly would walk, and the hero's beast would
switch gait mid-stride.

## R6. The glow: grunt riders only

**Decision**: `telegraph_progress()` returns `sweep_progress()` only while `sweep_phase()` is the wind-up,
`is_enemy_ridden()` is true and `Run.is_playing()` is true; otherwise `NO_TELEGRAPH`. The glow pieces are
`TailBase`, `TailMid` and `TailTip`, so the shared animator adds its glow sprites to their paintings. The
grunt rider's own glow is its own animator's and does not change. Both read the same rules, so they start
and end together.

**Rationale**: As the owner asked. Throwing the rider clears the sweep, so the glow ends that frame.

## R7. Riders on the painted saddle

**Decision**: A small shared helper, `godot/world/rider_seat.gd` (`class_name RiderSeat`, static), places a
rider's `Shape` so that its `Hips` lands on the beast's `%Seat`:

`Shape.position = Body.global_transform.affine_inverse() * seat.global_position − Hips.position`

While on foot it sets `Shape.position` to zero. `hero_body.gd` and `painted_enemy_body.gd` call it each
frame after their own placement, in `_process`, with a higher `process_priority` than the beast's body. That
way the beast's turn and bob for the frame are already in place. `Hero.ridden_beast()` is added in Rust,
mirroring `Enemy.ridden_beast()`.

The rider's `Body` keeps its M9d rule (lifted by the saddle height, and the grunt also following the
`Body/Shape` bob). Rust's positions, hurtboxes and the tuned saddle height are not touched (FR-015).

**Rationale**: `Shape` is not keyed by any rider clip, so moving it moves only the picture. Locking the hips
to the seat each frame keeps them seated through every pose, both facings and any lunge, without matching
clip timings by hand. The hero now follows the beast's bob too, which it did not in M8.

**Alternatives**: Offsetting `Body`: breaks `grunt_rider.gd`'s 1 px rule, which must pass unedited. A
constant saddle offset in tuning: does not follow the torso's turn into the sweep, and is a tuning change.

## R8. The rider's legs

**Decision**: The rider's far thigh (the hero's `LegBack`, the grunt's `LegFar`; the shin goes with it) gets
a `visible` key in **every** clip of that rider. It is false in `ride` and `ride_sweep` and true elsewhere. The near
leg is posed astride the flank in those two clips.

- For the grunt, `build_grunt_clips.gd` writes the new track and pose, and is run again. Every other clip's
  keys stay as they were apart from the added `visible` track, which is checked by comparing the clip files.
- For the hero, whose clips live in `hero.tscn` and whose rig map cannot be run again, a small tool,
  `godot/tools/hero_ride_legs.gd`, adds the track and the ride poses. It replaces what it added before, so it
  is safe to run again when the near leg's pose is adjusted.

**Rationale**: An animation does not reset a property it does not key, so a leg hidden only in `ride` could
stay hidden after the rider is thrown. Keying every clip makes the state certain.

**Alternatives**: Hiding the leg from the body scripts while mounted: it works, but the owner's plan puts it
in the clips, where the pose that needs it lives. Drawing the rider behind the beast: the near leg and the
lean would be hidden.

## R9. The tail's motion

**Decision**: The clips turn the three segments with a small delay from base to tip: a sway with the stride
in `walk`, `run`, `stand` and `idle`, and in the sweep a draw back and up, a whip round, and a settle. As
in M8, the whip takes the tail through a full turn, so it passes both sides of the beast. There is no
physics. The builder writes the delay as a phase lag, so it holds at any tuned sweep time.

**Rationale**: Three segments with lag read as a curve; scrubbed keys keep the sweep exactly on the rules'
timing.

## R10. A rider thrown mid-sweep

**Decision**: The animator cuts to `idle`, as it cuts into every reaction; the core is not changed. The
throw always comes from a blow or the spell, so it lands under the impact freeze or the cast freeze, and the
cut shows after it. The spec's edge case is updated from "a short blend" to this.

**Rationale**: A blend out of a scrubbed clip would change the shared core, and with it every enemy's
recovery, which must stay as in M9d.

**Alternatives**: Blending from scrubbed clips into loops in the core: a shared change visible on every
grunt, brute and the Warlord.

## R11. No flash

**Decision**: The beast cannot be hurt, so nothing flashes it and it gets no flash material. It still uses
`PaintedLook` for the shared painting setup and mirrored light. The spec's FR-023 and its assumption are
updated.

## R12. The clip builder

**Decision**: `godot/tools/build_beast_clips.gd` follows `build_grunt_clips.gd`'s structure: poses as
tables, gaits from cycle, stance, travel and lift, planted feet solved for each leg, written to
`godot/world/beast_clips.tres`. The leg solver handles three segments: thigh and shin reach the ankle, and
the foot turns to stay flat while planted. The walk's and run's reference speeds follow from their gaits
and go into `beast_visual.tres`, aiming near 170 and 380 px/s. No fight timing lives in a clip.

## R13. Checks

**Decision**: The new checks live in `godot/tools/checks/`, beside the M8 beast checks, which keep their
names:

- `beast_check.gd`, the shared base.
- `beast_clips.gd`: sizes, gaps at the widest poses, and the tail's reach against the sweep's edge.
- `beast_motion.gd`: planted-foot drift in the walk and the run.
- `beast_states.gd`: the roles follow the rules and the sweep's timing under both riders, including after
  F5.
- `beast_glow.gd`: grunt only, the end of the glow, and the rider's own glow beside it.
- `beast_seat.gd`: hips within 4 px of the seat in every beast and rider clip, both facings, for the hero,
  player 2's hero and a grunt.
- `beast_record.gd`: pictures and recordings.
- `beast_fps.gd`: the FR-024 scene.

Every existing check runs first, unedited.

## R14. The baseline

**Decision**: Before anything changes, save `fight_trace`, `hero_trace`, `arena_boxes` and `beast_boxes`
output. Also save `other_looks` pictures and F2 screenshots of a riding hero's and grunt's hurtbox and of
the tail's attack box, for the comparison at the end.

No open questions remain.

## Implementation notes

### Baseline (T001–T004), 2026-12-17

- `git diff --stat origin/main -- rust godot` was empty before any change.
- Saved in `screenshots/baseline/` (git-ignored): the output of `fight_trace`, `hero_trace`, `arena_boxes`,
  `beast_boxes` (20 pass), `grunt_clips`, `hero_clips`, `grunt_rider` (7 pass, with pictures) and
  `other_looks` (pictures); copies of `grunt_clips.tres` and `hero.tscn`.
- `fight_trace.gd` run twice: all 4,189 lines identical, so the whole trace can be compared.
- T002's script (`screenshots/baseline/rider_boxes.gd`), relative to the beast's feet, the same facing
  either way:
  - riding grunt's hurtbox (−26, −168, 52 × 100); riding hero's (−24, −164, 48 × 96);
  - the tail sweep's attack box (−150, −90, 300 × 90) under either rider.
- **The sweep reaches 150 px from the beast's centre, not 250.** Each half of the sweep starts at the
  beast's feet with no body width (`Sweep::halves`, `half_width: 0.0`), so the box is centre ± `tail.reach`.
  The brief, FR-008, SC-006, the data model, `beast-rig.md` and tasks T013 and T030 assumed half the body box
  plus the reach (250). Raised with the owner before painting; on 2026-12-17 the owner chose to keep
  the rules and paint the tail to 135–160 px. Brief, spec, data model, rig contract, quickstart and tasks
  were corrected.
- Every other check passed unedited, with M9d's counts: `beast_rides_in` 13, `beast_stolen` 21,
  `beast_thrown_off` 23, `boss_fight` 26, `hero_rig` 3, `grunt_states` 25, `grunt_motion` 11, `grunt_glow`
  17, `grunt_flash` 7, `grunt_crowd` 1, `brute_states` 30, `brute_motion` 11, `brute_glow` 11, `brute_flash`
  8, `brute_crowd` 1, `brute_clips` 3, `warlord_motion` 13, `warlord_flash` 8, `warlord_glow` 13,
  `warlord_seams` 14, `warlord_clips` 3.
- `warlord_states` gave 19 of 20 once: "struck in the Summon … (0.95 s of 1.00)", on the edge of its 0.05 s
  tolerance, with no code changed. Run again: 20 of 20 (0.98 s). An M9d check that is occasionally flaky; a
  later single failure there is not new.

### Rider seating (T005–T011), 2026-12-17

- `Hero.ridden_beast()` added; `cargo fmt --check`, `clippy -D warnings` and 307 tests pass.
- `RiderSeat` (`godot/world/rider_seat.gd`) and its calls in `hero_body.gd` and `painted_enemy_body.gd`; both
  bodies take `process_priority = RiderSeat.AFTER_BEAST` (1). The silhouette beast has no `%Seat`, so
  riders' `Shape` stays at zero until the painted beast exists.
- Far leg: `build_grunt_clips.gd` keys `Shape/Hips/LegFar:visible` in all 13 clips (false in `ride`,
  `ride_sweep`); `hero_ride_legs.gd` keys `Shape/Hips/LegBack:visible` in all 11 hero clips (false in `ride`
  and `lean`, the hero's sweep clip). Both files differ from T003's copies by added lines only. Saving
  `hero.tscn` renamed one sub-resource id (`ShaderMaterial_0kg0w`); the old id was put back.
- The hidden leg's rim copy is not hidden (the silhouette copies transforms, not visibility). It shows only
  if `hero_world_rim` or `enemy_world_rim` is turned above its default of 0; left as it is.
- T011: all 30 checks from T001 and T004 pass with the same counts (`warlord_states` 20 of 20).
  `fight_trace`, `hero_trace`, `beast_boxes`, `grunt_clips` and `hero_clips` equal the baseline;
  `arena_boxes` differs only in the brute's attack box being mirrored, which depends on its facing when
  sampled, as in M9d. The language server reports no diagnostics in 85 scripts.

### The painting, pass 1 (T012–T015), 2026-12-17

- Painted by a GIMP batch script on the M9d painting kit, at the others' scale (1 game px = 14 canvas px),
  saved as `art/source/beast_layers.xcf` (ignored by git). Fourteen layers: the piece list has fourteen
  pieces (neck included), not the thirteen the brief and data model count.
- Measured on painted pixels, in game px from the feet: height 132.3 (130–145); body without the tail
  −64.5 to 99.4, 163.9 wide (≥ 133, inside −100..100); seat 71.2 (66–74); tail tip 150.1 behind the centre at
  rest (135–160).
- The first hide colour turned tan under the stage's warm light, close to the hero's skin, and was darkened
  and greyed before the owner saw it.
- T015 loaded the painting into the stage from the scratchpad at run time instead of a `_wip` scene in
  `godot/world/`, so nothing was added to the project to delete afterwards. The hero and the grunt sat in
  their `ride` clips with their hips on the seat point to the pixel, both facings, far legs hidden.
- **Approved by the owner on 2026-12-17** (T016), with no corrections, at the sizes above. The piece count was
  corrected to fourteen in the brief, plan, data model, rig contract and tasks.

### Pass 2 (T017–T018), 2026-12-17

- Fourteen pieces exported to `godot/art/beast/` at the others' scale (146/1024 of the canvas), with the
  same texture filters as the Warlord. `figure_height` 265.3 (in-game 132.65, the rig map's
  `authored_height`); seat (343.0, 161.3) in figure pixels.
- Bones: the torso from above the middle of the feet (0, 56) to the neck's root; each shin's end straight
  below its knee at the ankle's height, so the placing tool's straight leg ends at the ankle (T022 raises
  the hips by the ankle's height); each foot's end at its longest toe's tip. Every rest direction in
  `godot/tools/rigs/beast.json` equals its painted bone.
- Turning each joint 40° both ways first opened a notch on the outside of each tail bend. Each tail piece now
  starts at its pivot with a round end the size of its width, which goes under the piece before it; the rest
  pose is unchanged.
- T019: the owner accepted the reassembled pieces and the joints turned 40° both ways.
- T020: imported lossless with no mipmaps; Godot first wrote `detect_3d/compress_to=1`, set to 0 as in the
  Warlord's files. Git sees only the fourteen `.import` files, `pivots.txt` and the rig map.
- T021: the fourteen pieces are in the Drive folder `Beastrider art/beast`, and `beast_layers.xcf.xz` (the
  layered file, 5.3 MB, compressed to 2.2 MB like the Warlord's) in `source`. `docs/art-files.md`,
  `docs/art-files.sha256` (15 lines added, none changed) and `docs/assets-log.md` are updated.

### First moves (T022–T027), 2026-12-17

- T022: the placing tool replaced the silhouette (no `Polygon2D` left under `Shape`) and added `Look`.
  `Shape/Bob`, `%Seat` (under the torso at (−1, −14.5), 70.5 px above the feet), `TailEnd` (−28, 8 under
  `TailTip`), `Clips` and `EnemyAnimator` were added. The tool's `_stand` puts the ankle, not the sole, on the
  ground (`stand_on` stops at the shin), so `Shape/Hips` is **raised**, not lowered, by the ankle's height:
  hips 47 px above the feet as placed, 56 after (ankle 9 above the sole). Task T022 said "lower"; raising is
  what puts the sole on the bottom of the box. A tool script cannot instance `EnemyAnimator` (its script uses
  the `HitStop` autoload), so that node was added to the scene's text by hand.
- T023–T025: `beast_visual.tres`, `beast_anim_source.gd` and the new `beast_body.gd`; the language server
  reports no diagnostics in them or in the builder.
- T026: `godot/tools/build_beast_clips.gd` reads every pivot from `world/beast.tscn` through
  `PackedScene.get_state()` (so it never runs the scene's scripts), and `beast.bob_amount` (4) from the
  tuning file: a planted ankle is set lower by the bob's share, so its sole stays on the ground while the
  body raises the drawing. If F5 changes `bob_amount`, planted feet drift by the difference until the clips
  are rebuilt. Walk: cycle 0.7 s, 60 % planted, 71.4 px back → 170.0 px/s; run: 0.5 s, 40 %, 76 px →
  380.0 px/s, the speeds already in `beast_visual.tres`. No ankle is out of reach. `beast_idle` and
  `beast_stand` are still placeholders (the rest pose); `beast_tail_wind_up` draws the tail back and up
  (base 0.72, middle 0.32, tip 0.22 rad, the base first), the feet planted, the body crouched 5 px.
  Strike and recovery fall back to idle until after T028.
- T027: the grunt's seat already holds its near thigh forward and down the flank (−0.75) with the shin
  hanging (0.85), the foot below the saddle; `build_grunt_clips.gd` is unchanged. The hero's `ride` held its
  thigh almost level (−1.2, shin 1.3, a chair's seat) and `lean` held a straight leg (−0.66, 0); in front of
  the painted flank both read badly and the leg jumped between them. `hero_ride_legs.gd` now replaces both
  clips' near thigh and shin keys with one key each at the grunt's angles. `hero.tscn` differs from before
  T027 in those four tracks only (the renamed material id was put back).

### The beast repainted (T012–T029 again), 2026-12-19

- **Why**: at T028 the owner said the beast looked awful and its hit weird, then that it "look like a camel"
  and its tail unnatural. The upright neck (painted up to the 130 px height target), the shoulder hump and the
  saddle's raised ends made the camel; three straight tail pieces made the stiff tail. The first
  `beast_tail_sweep` slapped the tail up and down behind the beast, against T029, which asks for a tail that
  passes both sides.
- **Painting**: level back, big low head with long toothed jaws, short thick neck, flat saddle, bird-like
  legs on a raised ankle (18 px), dark bands. The height target is now 100 to 115 px. Measured: height 107.5,
  x −157.1 to 100.0, seat 70.5. The owner, shown it beside the old one and on the stage with both riders,
  called it promising, and after playing it "much better".
- **Tail**: painted whole and cut into five pieces (`TailUpper` and `TailLower` are new), each round at both
  joints. Bent 20° at every joint, up and down, no gap shows. Sixteen pieces in all.
- **Scene**: `beast.tscn` has its joints written from `pivots.txt` rather than by running the placing tool
  again; `tools/rigs/beast.json` holds the same rig.
- **Sweep**: a spin. The wind-up coils the tail for its first three quarters, then the beast turns right
  round (`Shape:scale` x, stepped, never narrower than 0.3 so it is never edge-on); the tail is arriving when the
  blow can first land; recovery turns it back. Turning during the strike instead showed a hero hit while the
  tail was still behind the beast. The tip reaches 152 to 160 px from the centre in the strike.
- **Riders**: `RiderSeat` also turns the rider's `Shape` with the beast's.
- **Gaits**: walk 0.56 s, 60 % planted, 57.1 px back; run 0.5 s, 38 %, 72.2 px; 170.0 and 380.0 px/s as before.
  `beast_idle` and `beast_stand` are real clips now. Running the builder twice gives the same file.
- **Checks on the repainted beast**: all 30 were run. `fight_trace`, `hero_trace` and `beast_boxes` equal the
  baseline, and 28 checks had no failure. Two failed once: `warlord_motion` ("slid 0 px by a blow") and `grunt_states` ("the
  Warlord's fight: its 0 grunts"). Run ten times each, in turn with a copy without the beast's changes,
  `warlord_motion` failed 3 of 10 with them and 4 of 10 without, so it is an M9d check that depends on the
  Warlord's random choices. `grunt_states` failed in neither; over all runs with the changes it failed once
  and logged one script error of its own (a freed grunt) in 15. Not reproduced, so the cause is not proven;
  no beast is in that fight.
- **Drive**: on 2026-12-20 the sixteen pieces and the new `beast_layers.xcf.xz` replaced the first painting
  in the Drive folders; `docs/art-files.md` links the new file.

### Stepping in place (T030–T031), 2026-12-25

- **Why**: `beast_motion` showed a planted foot sliding 58.7 px a step while the beast moved only up or down
  the lane, against the spec's "without skating". The owner chose stepping in place.
- **Clip**: `beast_march`, 0.56 s, each foot 60 % planted and lifted 8 px, coming down where it rose
  (0.01 px apart). Eight clips in all.
- **Tail**: the LASH pose's last two tail turns are now −0.2 and −0.32, so the tip reaches 159.93 px, inside
  the 160 px limit (it was 160.02).
- **Results**: `beast_clips` 10 of 10 pass: height 106.5, width without the tail 154.5, seat 69.7, every
  planted sole within 0.15 px of the ground, no gap cells. `beast_motion` 10 of 10: under a grunt 0.02 px,
  under the hero 0.05 px each way, up or down the lane 0.01 px at 1.294 of the walk's rate, on a slant
  (268.7 and 155.6 px/s) 0.08 px, and at the view's edge it stands. In the full run below the edge ride
  failed once, a grunt knocking the hero off on the way; the stage's grunts are now kept behind the beast
  for that ride, and it passed 5 of 5.
- **After a run ends** the beast showed its sweep clip held where the rider stopped. The grunt on it already
  sits in its ride pose then, so the beast now leaves an unfinished sweep undrawn once the run is over and
  stands or walks (FR-007).

### The beast's states and every check (T032–T033), 2026-12-25

- `beast_states` 18 of 18, twice more since: every step fits its state under a grunt (576 steps, 5 sweeps)
  and under the hero (380 steps: stands, runs, steps in place, sweeps; nothing glows), again after both
  riders' sweep times and both speeds are changed and reloaded; a thrown rider cuts to idle; the hit and
  cast freezes hold the beast walking and winding up; with the hero fallen no sweep starts. The animation
  is drawn one step after the rider moves, so a state the rider's step has just changed is checked from
  the next step, as `grunt_check` does.
- Every check from T004, unedited: `fight_trace`, `hero_trace`, `arena_boxes` and `beast_boxes` equal the
  baseline. All others passed with the baseline's counts, except `warlord_states` 19 of 20 with "struck in
  the Summon … (0.95 s of 1.00)", the same occasional failure the baseline recorded with no code changed.
- The language server reports no warnings on the changed scripts.

### Potions by the screen's edge (T034 playtest), 2026-12-27

- **Found in play**: the owner could not collect a potion lying by the screen's edge while riding. The ride
  limits (research R8, since M8) keep the rider's feet half the beast's 200 px body from the edge, and a
  potion counted only when it touched the rider's own 48 px hurtbox, so a potion within about 60 px of the
  edge was out of reach until the hero got off. Not new in M9e.
- **Decision (owner)**: riding over a potion collects it. `potion::reach_box` joins the rider's hurtbox and
  the beast's body box, and `Hero::collect_potions` uses it while mounted; the depth rule is unchanged.
  FR-016a records the change.
- **Results**: a new Rust test (308 pass, clippy clean). A case added to `beast_thrown_off.gd` drops a
  health potion 24 px from the left edge, 76 px from the rider held there: without the change it fails 4 of
  4 (the hero stays at 1 health); with it, it passes 10 of 10. In one of those 10 runs the check's boss
  case counted 1 throw of 3; it passed the other 9 and 4 of 4 without the change. The case refills the
  hero's health every step, so potions play no part in it; the boss's timing does.
- **Nothing else changed**: `fight_trace`, `hero_trace`, `arena_boxes` and `beast_boxes` equal the baseline,
  and the rider boxes are the same (two lines in another order). `beast_rides_in` 13, `beast_stolen` 21,
  `grunt_rider` 7, `boss_fight` 26, `beast_states` 18 and `beast_motion` 10 all pass, with the baseline's
  counts where it has them. The language server reports no warnings on `beast_thrown_off.gd`.

### Riders on the saddle (T035–T036), 2026-12-27

- `beast_seat` 16 of 16, three runs. The riders' hips are measured against `%Seat` after each frame is drawn,
  when the bodies have been placed:
  - a grunt for 30 s, the hero crossing over every 8 s: `beast_walk`, `beast_stand` and the three sweep
    parts under `ride` and `ride_sweep`, both ways;
  - player 1's and player 2's hero standing, running both ways, stepping in place, on a slant and sweeping
    both ways: `beast_stand`, `beast_run`, `beast_march` and the three sweep parts under `ride` and `lean`.
  - The worst gap is 0.00 px for all three riders (limit 4 px): `RiderSeat` puts the hips on the seat after
    the beast and the rider are posed for the frame, so nothing is left to drift.
  - Player 2's hero carries its tint on every painted piece while it rides. A thrown grunt and a thrown hero
    of each player are drawn with `Shape` at zero on the frame after the throw.
- With `-- out=<folder>` it saves 34 pictures, one per rider, beast clip and facing (the sweep's parts
  halfway through), for T037. Looked at: every rider sits on the saddle with the near leg over the flank,
  none floats or sinks, only the grunt's wind-up glows, and player 2's blue shows.
- T036: the T002 rider boxes match the baseline exactly (two lines printed in another order), facing each
  way; `grunt_rider` passes 7 of 7, unedited. Both were run after the potion change, and no game code has
  changed since.


### The tail's glow and the recording (T037–T039), 2026-12-27

- **T037 (owner)**: the seat pictures and a ride looked right: the riders sit on the saddle and the hero
  leans into each sweep.
- **Found by `beast_glow`**: the beast's body was posed before the rider's own step, and the rider is what
  starts and ends the sweep. So the tail lit one step after the grunt's arm and blade, and stayed lit on the
  first step the sweep could hit (FR-009). The beast's body now poses after every fighter's step
  (`process_physics_priority` 1 in `beast_body.gd`); presentation only, nothing is written back.
- **`beast_glow`** 7 of 7, run twice:
  - under a grunt, four sweeps: the tail's five glows show only in the wind-up and are full on the first
    step at or past the tuned 0.22 of it (0.24 at 60 steps a second), then held; none is wrong on any step;
  - each glow is gone on the step the sweep begins, and the grunt's arm and blade glow match the tail's on
    every step;
  - a grunt thrown by a cast in its wind-up takes the glow with it on that step;
  - under the hero, 18 sweeps and no lit step; once the hero has fallen, nothing glows.
- **`beast_states`**: drawn a step sooner, the beast now runs on the first step `_hero_rides` watches, before
  the check has an earlier place to measure its speed from; the check now judges a step only once it has
  one. 18 of 18 after that.
- **Rerun after the change**: `beast_clips` 10, `beast_motion` 10, `beast_seat` 16, `beast_thrown_off` 24,
  `beast_rides_in` 13, `beast_stolen` 21, `grunt_rider` 7 and `beast_boxes` 20 pass; `fight_trace`,
  `hero_trace` and `beast_boxes` equal the baseline. `arena_boxes` shows the brute's swing facing the other
  way in some runs, with and without the change (2 of 3 with it): the brute comes in from a random edge,
  and the box is the same, mirrored.
- **`beast_record`** (`-- out=`), run at 30 fps under `--write-movie`: 23 pictures, one per rider, clip and
  facing at the widest it was drawn, and a 25 s recording converted to mp4 with `gst-launch-1.0`
  (`screenshots/record/beast_sweeps.mp4`, not in git). The grunt's wind-ups light the tail ember both ways;
  the hero's do not. A riderless beast only ever stands idle in play; its other clips alone, larger, come
  from `beast_clips -- out=`.
- The language server reports no warnings on the four changed scripts.

### Seeing the sweeps coming (T040), 2026-12-27

- **T040 (owner)**: played the beast's encounter: "looks right". Every grunt sweep was seen coming by its
  ember glow along the tail and the grunt's arm, the hero's own sweeps did not glow, and the tail never
  seemed to hit beyond its painted reach (SC-005).

### Stealing the beast (T041), 2026-12-28

- **T041 (owner)**: played the stage, stealing and riding the beast: "looks right". Nothing was retuned, so
  T033, T036 and T043 did not need to run again (SC-012).

### Files changed and the frame rate (T042, T044), 2026-12-27

- **T042**: `git diff --stat origin/main -- rust godot` lists 52 files. Every one is in the plan's
  "Source Code" tree (with the `.import` and `.uid` files Godot adds beside them), apart from
  `rust/src/potion.rs` and the new case in `godot/tools/checks/beast_thrown_off.gd`. Both belong to the
  owner's potion rule, which has its own row in Complexity Tracking (FR-016a, FR-025). No file in the plan's
  "Not edited" list changed. The beast's later physics priority (T038) is in `beast_body.gd`, which is the
  beast's own file, so it needs no row.
- **T044**: `beast_fps.gd` covers the FR-024 scene for one minute with the F1 overlay open:
  - a grunt rides the beast in, a cast throws it off, and the hero climbs on and sweeps every 40 frames,
    climbing back on whenever it is knocked off;
  - player 2 joins and casts every five seconds, and ten more grunts fill the stage.
- **First runs**: the window was covered by other windows, and the compositor slowed it to 1 or 2 frames a
  second. `grunt_fps.gd`, unchanged since M9b, gave the same 1 or 2, so it was not the game.
- **Run with `--always-on-top`** on this machine's UHD 630 with V-Sync on: 139 to 146 frames in every
  second, the slowest frame 20.8 ms. The monitor refreshes at 144 Hz, so V-Sync caps the game at 144, not
  60. The hero rode the whole minute (216 sweeps, never knocked off), with 12 casts and never fewer than ten
  grunts. The language server reports no warnings. T045 is the owner's run.
- **T043**, every M9d check unedited, after all of M9e's changes: all 35 pass, with no script errors.
  - `warlord_states` passed 20 of 20; the M9d baseline had its known chance failure, at 19.
  - `fight_trace`, `hero_trace`, `beast_boxes`, `grunt_clips`, `grunt_rider`, `beast_stolen` and every
    flash, glow and clip log equal the baseline.
  - `hero_clips` differs only in the `ride` shot's drawn size (8108 to 8415 px), as intended: the far leg
    is hidden and the near leg is astride (FR-012).
  - The other differences come from chance in the fight, seen before M9e too:
    - `arena_boxes`: the brute's swing faces the other way, from the random spawn edge;
    - `boss_fight` and `grunt_states`: the Warlord's random pauses change how many attacks and steps
      there are;
    - `brute_crowd`, `brute_motion`, `grunt_motion` and `warlord_motion`: crowd timing and the count of
      planted steps;
    - `beast_rides_in`: the beast's lane depth.
- **`other_looks`, against T001**:
  - the beast's five pictures differ, as intended;
  - the Warlord's cutouts change size with its random pauses;
  - the brute's pictures show the same poses, apart from torch flicker, the camera shake on the
    knock-down and a waiting brute's random place in its idle loop;
  - the dummy's are equal within 106 px of flicker.

### Polish (T046, T047), 2026-12-28

- **T046**: "How the beast was made (M9e)" is in `docs/art-bible.md`. No copy of the art bible was found in
  Google Drive; the live art bible is kept in step only with the owner's yes.
- **T047, the Quality Gate**: `cargo fmt --check`, `cargo build` and `cargo clippy --all-targets -- -D warnings`
  without a warning, and 308 Rust tests pass. The language server reports no error or warning in any of the
  95 GDScript files.
- **Lines over 100 characters**: 39, in 19 files, and every one is already on `main`. M9e adds none. Most are
  in M9b to M9d checks, which must stay unedited here (FR-025), so they are left for a later clean-up.

## The final review (T049, 2026-12-28)

| Criterion | Result | Evidence |
| --- | --- | --- |
| SC-001 | Pass | No silhouette part under `Shape`; the only polygon is the invisible body box. `beast_states` sees all 8 clips in play |
| SC-002 | Pass | `beast_clips`: no gap cells at any clip's widest pose, both facings; tail joints bent 20° both ways |
| SC-003 | Pass | `beast_motion`: 0.02 px under a grunt, 0.05 px under the hero, 0.08 px on a slant, 0.01 px stepping in place |
| SC-004 | Pass | `beast_seat`: hips 0.00 px from the seat in every pose, both facings, hero, player 2 and grunt; owner passed T037 |
| SC-005 | Pass, by the owner's verdict | T040 "looks right"; `beast_glow`: 18 hero sweeps, no glow |
| SC-006 | Pass | Tail tip 159.93 px in the strike (135–160) |
| SC-007 | Pass | `beast_states` 18 of 18, under both riders, before and after an F5 change |
| SC-008 | Pass | `beast_boxes`, `fight_trace` and `hero_trace` equal the baseline |
| SC-009 | Pass | Height 106.5, width without the tail 154.5, seat 69.7 |
| SC-010 | Pass | T045, run at the owner's request on a 60 Hz screen: 59 to 62 fps every second, V-Sync on |
| SC-011 | Pass | `other_looks` against T001: only the beast and its riders differ, apart from flicker, shake and random idles |
| SC-012 | Pass, by the owner's verdict | T041 "looks right" after stealing and riding the beast |
| SC-013 | Pass | Painting approved before export (T016, again on 2026-12-19), first moves before other clips; no beast image in git; 16 pieces in Drive with checksums and an assets-log entry |
| SC-014 | Pass | Only the owner's potion rule in Complexity Tracking; one animator, with a beast source; every M9d check passes unedited |
| SC-015 | Pass | `fmt`, `clippy`, 308 tests and the language server clean; M9e adds no line over 100 characters |

**Principles I to VIII**: the fight plays as before, with the one potion rule the owner chose (I); one
milestone, on its own branch (II); rules in Rust and drawing in GDScript, the beast's source added
without copying the animator (III); the gaits read their speeds and the bob from the tuning file (IV);
the frame rate holds 60 fps on the UHD 630 (V); original art, painted by the
agent and stored in Drive (VI); either hero rides, and player 2's blue shows on the beast (VII); F1, F2
and F5 work with the painted beast, and the release export is the owner's T048 (VIII).

### The frame rate (T045), 2026-12-28

Run by the agent at the owner's request, on the UHD 630 at 1280x720 with V-Sync on, in a window kept on top
(`beast_fps.gd`, `--always-on-top`, no fixed frame rate). The game ran at the screen's 60 Hz this time, not
the 144 of T044.

- Every second 59 to 62 frames; the slowest second 59, which the check allows. The slowest single frame
  took 45.9 ms.
- The hero rode the whole minute (90 sweeps, never knocked off), with 12 casts and never fewer than ten
  grunts. All checks pass.

### The release build and the end of M9e (T048, T050), 2026-12-28

- **Release build**: `cargo build --release`, then exported with the "Linux" preset. The package holds no
  file from `tools/`, and all sixteen beast pieces, its clips, config, glow and both beast scripts. It
  starts, plays and closes without an error; the only line at exit is the leaked debug-overlay timer noted
  in M9c. **The owner played it and passed it**: "looks right".
- **T050**: M9e and the character design track are marked done in `docs/project-brief.md`. The live copies
  of the brief and the art bible were not found in Google Drive and are left to the owner.
