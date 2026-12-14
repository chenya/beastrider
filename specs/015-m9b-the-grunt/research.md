# Research: M9b The Grunt

Decisions behind [plan.md](plan.md). "Probed" means tried in a throwaway project on the target
machine (Intel UHD 630, Compatibility renderer, Godot 4.7.2) before this plan was written.

## R1. The art passes and the approval gate

**Decision**: Four tasks, in this order, following "The grunt (M9b)" in `docs/art-bible.md`:

1. **Pass 1**: paint the grunt in GIMP over MCP, one layer per piece, with the painted hero open
   beside it. Show three things: the grunt beside the hero, the grunt filled solid black, and its
   body width and height in game pixels against its 52×100 hurtbox.
2. **Owner approval (manual)**. No later art task and no scene change starts before it.
3. **Pass 2**: extend every piece past its joint, export to `godot/art/grunt/`, write `pivots.txt`
   and the rig map, and show a reassembled preview.
4. **Record**: upload to Google Drive, update `docs/art-files.md`, its checksum list and
   `docs/assets-log.md`. The layered GIMP file is uploaded too.

Painted at twice the in-game size, as the hero: `figure_height` 164 to 170, which gives 82 to 85 px
in the game. The body (torso and cloak, without arms and blade) is at least 70 art pixels wide, for
35 px of the 52 px hurtbox.

**Rationale**: The owner's pipeline, and what worked in M9a. Painting on layers means the paint
behind each joint already exists, so pass 2 invents nothing. No step is done yet, so none is skipped.

**Precondition**: GIMP's MCP server was not reachable on 2026-12-13. GIMP has to be open with
Tools > MCP > Start MCP Server before pass 1. Code that needs no art (R5, R6, R8 and the tool changes
in R3) does not wait for it.

**Alternatives considered**: An AI image tool for the painting: allowed by the art bible, but the
owner chose the GIMP recipe for this character. Masks for a later tint: not needed, grunts look alike.

## R2. The shared enemy rig

**Decision**: A painted enemy scene has one fixed structure (see
[contracts/enemy-rig.md](contracts/enemy-rig.md)): the Rust enemy, its `Body` polygon (unchanged, still
the invisible 52×100 box), `Rim`, `Shape/Hips` with `Node2D` pivots holding one `Art` sprite each, and
three shared nodes: `Look`, `Clips` and `EnemyAnimator`. Its body script is a new
`painted_enemy_body.gd` that **extends** `enemy_body.gd`, so the death fade and the saddle lift are
reused and `enemy_body.gd` itself is not touched. It turns the rim flare and the flattened knocked-down
scale off, because the glow and the clips replace them, and flips the body to the enemy's facing.

Draw order is tree order, as the hero's: far leg, near leg, far arm, torso, head, near upper arm, blade, near forearm
with the fist over the grip.

Only `grunt.tscn` changes. `brute.tscn`, the Warlord, the beast and the dummy keep their scenes and
scripts.

**Rationale**: The structure is the hero's, so the same tool, shader and checks work. Extending the old
body script avoids copying two behaviours. Wave grunts, the rider and summoned grunts all come from the
same `grunt.tscn`, so one scene covers FR-001.

**Alternatives considered**: An inherited base scene for enemies: Godot's inherited scenes store
per-node overrides that the placement tool would rewrite badly, and the pivots differ per creature.
Changing `enemy_body.gd` to handle both looks: it is used by the brute and must stay exactly as it is.

## R3. Placement tool: small additions, same hero output

**Decision**: `apply_cutout_art.gd` gains optional rig-map keys, each defaulting to what the hero has
today:

| Key | Default | Grunt |
| --- | --- | --- |
| `animator` | `HeroAnimator` | `Clips` |
| `look_name`, `look_script` | `HeroLook`, `hero_look.gd` | `Look`, `painted_look.gd` |
| `masks` | `true` | `false`: every piece uses one shared material file |
| `clips` | `"scene"` | `"external"`: the tool never changes clips |
| `nodes` | none | plain pivots without art to create first (`Shape/Hips`) |
| `stand_on` | none | the chain of leg pieces whose sole is put at the body's feet line |

`authored_height` already means "the height the figure takes in the rig", so the grunt's map says 84
while its box stays 100: no change is needed for the shorter figure.

**Check**: run the changed tool with the hero's rig map on the silhouette `hero.tscn` from commit
`4fdd0aa` (the last before the painted one). The result must equal today's `hero.tscn`, apart from the
random resource and node ids. Probed: the unchanged tool passes this. Running it on today's scene is not
a valid check, because the hip shift is applied a second time (0.49 px). The grunt's `stand_on` sets an
absolute height instead, so its map can be run again safely.

**Rationale**: The owner asked for the M9a tool. It currently hard-codes the hero's animator and look,
and refuses a piece without a mask.

**Alternatives considered**: A second tool for enemies: duplicates the joint placing. Empty mask files
for the grunt: ten images that carry nothing, to be stored and checked for ever.

## R4. Clips in their own library file

**Decision**: The grunt's clips live in `godot/world/grunt_clips.tres`, an `AnimationLibrary` the
scene's `Clips` player loads. There are thirteen clips for the eleven animations in FR-002: two have a
second version (R5). As in M5b, a builder script makes the first version and the owner adjusts by eye
in the editor. The builder is not committed; the library file is the source of truth afterwards.
Every clip keys every pivot it can move, so no pose leaks from one clip to the next.

The strike's widest arc sits a quarter of the way through its clip, inside the active phase, as for the
hero (M5b R7). A hit lands on the first active step that reaches, so the blade is already sweeping
through its reach at that point.

**Rationale**: FR-019 says art, rig map and clips are the only grunt-specific parts. A separate file
makes that literally true and lets the owner edit clips without touching the scene.

## R5. The shared animator

**Decision**: `EnemyAnimator` is a `Node` configured by an `EnemyVisualConfig` resource. It is called
once per physics step, after the enemy's own step, and works out the clip and its position from the
enemy alone. Full rules are in [contracts/enemy-animator.md](contracts/enemy-animator.md). The points
that needed a decision:

- **It holds no state.** Where a rule depends on what came before, it looks at what the
  `AnimationPlayer` is already showing.
- **Progress, not time.** Wind-up, strike, recovery, hit-stun, knocked down and dying are set to the
  position Rust reports. Changed phase times need nothing from the animator.
- **Walking.** The walk plays at forward speed ÷ `walk_reference_speed`, and **backwards** when the
  grunt moves away from where it faces, which every retreat does, because grunts always face the hero.
  Probed: a manual player steps backwards correctly with a negative advance.
- **Shuffling.** Below `walk_min_speed` along the lane (drifting at 40 px/s, or moving in depth only)
  the waiting shuffle plays, sped up with the movement, never a full forward stride.
- **No lockstep.** Looping clips start at an offset taken from the enemy's instance id, so ten waiting
  grunts don't sway together.
- **Idle.** When `Run.is_playing()` is false, living enemies stop stepping in Rust and keep their last
  mode, so a grunt caught in a wind-up would glow for ever. The animator then shows idle with the glow
  off. A knocked-down grunt stays where it is and a dying one finishes.
- **Knocked down again.** A second spell can hit a grunt that is already down. The fall must not replay
  from standing, so when progress jumps back by more than 5% of the clip (a margin against rounding) the
  animator switches to `knocked_again`, which starts lying. A grunt already past the config's `rise_from`
  is nearly up, so it plays `knocked_down` from its start instead of snapping flat.
- **Dying.** It cuts instantly, as the owner asked. `dying` starts in a low crouch, below every standing
  pose, and `dying_lying` is used when the grunt was knocked down and not past `rise_from`, so nothing pops
  upright or snaps flat (spec, Edge Cases). The first step is therefore a cut to a matching pose, not a smooth blend from the exact one.
- **Frozen play.** During the hit freeze and the cast freeze nothing advances and the glow holds.

**Rationale**: It is the M5b approach, which has held up for the hero. The config resource is what lets
the brute bring only data.

**Alternatives considered**: `AnimationTree` with a state machine: a second state machine beside Rust's,
which Principle III forbids. Blending into death: it contradicts the owner's "cut instantly", and needs a
remembered pose.

## R6. What Rust must expose

**Decision**: Five read-only methods on `Enemy`, no rule change
([contracts/enemy-state.md](contracts/enemy-state.md)): `state()`, `phase_progress()`, `velocity()`,
`facing_x()` and `ridden_beast()`. To report progress, `Countdown` also remembers its starting length
and gains `progress()`.

- `velocity()` is the enemy's own walk after the lane clamp. Knockback slides and the crowd's
  separation push are left out, so being pushed never looks like walking.
- The attack phase is part of `state()` (wind-up, active, recovery are separate modes), so no separate
  phase method is needed.
- `ridden_beast()` exists because the painted rider must follow the beast's bob. The bob is drawn by
  `beast_body.gd` and never reaches Rust, so the rider's body reads the beast's `Shape` height. The beast
  itself is untouched.

**Rationale**: The current methods answer single yes/no questions; none gives progress, speed or
facing. The hero has the same four.

**Alternatives considered**: Timing the clips in GDScript from the tuning values: two clocks that drift
apart during freezes and after F5.

## R7. The telegraph glow

**Decision**: As the owner described. Each glowing piece (near upper arm, near forearm, blade) gets a
child sprite with the same texture, drawn with one shared additive, unshaded material,
`telegraph_glow.tres`. They are created when the scene is ready, after the rim copies are collected, so
nothing mistakes them for pieces, and hidden whenever the glow is zero.

Strength at wind-up progress `p` is `min(p ÷ ramp, 1)`: zero at the start, full at `ramp` of the way
through, held, and gone on the first active step. `ramp` is a share of the wind-up and at most 1, so any
wind-up reaches full strength. The starting value 0.22 gives 0.10 s of the 0.45 s wind-up on foot and
0.12 s of the 0.55 s sweep. While the white flash is showing, the glow is hidden.

**Probed**: the overlay is clearly visible on both a dark forearm and a dark blade under the dusk light.
At strength 1 or below the darkest parts of a blade barely change, so strength may go above 1; about 1.5
is the starting value.

**One correction to the brief**: sharing the material does not make the overlays batch. Pieces with
different textures are one draw each, whatever their material. It costs little: three overlays on every
one of ten figures took 0.147 ms of GPU time against 0.134 ms without them. The shared material is still right,
because it is simpler and the glow changes in one place.

**Alternatives considered**: A glow uniform in the piece shader: also works, and avoids the extra
sprites, but cannot be brighter than the painting without changing the shader for the hero too.

## R8. Look values and where they live

**Decision**: Four values in the `look` section ([contracts/tuning-data.md](contracts/tuning-data.md)):
`telegraph_glow_color`, `telegraph_glow_strength`, `telegraph_glow_ramp` and `enemy_world_rim`.

- **They need a small change in Rust's tuning code**, because every tuning value is read and checked
  there. This goes slightly past "the only Rust change is missing getters". It follows M9a, where the
  hero's look values were added the same way, and F5 cannot work without it. No rule reads them.
- **`_color`, not `_colour`.** Every existing key (`glow_color`, `windup_rim_color`, `tint_color`) uses
  the American spelling, so the new one does too.
- `enemy_world_rim` is the matching value for M9a's answer on mirrored light: plain mirroring, rim off
  (0). It applies only to painted enemies.

## R9. Hit flash

**Decision**: The per-instance route M9a proved. The part of `HeroLook` that collects pieces and sets
the flash moves to a base script, `painted_look.gd`; `hero_look.gd` extends it with the player tint.
The grunt uses the base as it is, with one material file shared by every grunt.

**Rationale**: The owner allowed either route and M9a found this one works on canvas items. A material
per grunt would work too, but needs a copy per spawned enemy.

## R10. Performance

**Decision**: Measure before optimising: ten grunts, two heroes, the beast and a cast for one minute on
the UHD 630. Pack the pieces into one atlas only if that falls below 60 fps, and record it in the plan's
Complexity Tracking.

**Probed** with ten figures of ten pieces: 100 draws, 0.10 to 0.14 ms GPU and 0.26 to 0.36 ms CPU,
whichever material was used. With glow overlays on every figure: 130 draws, 0.147 ms and 0.39 ms. A
frame has 16.7 ms, so the atlas is very unlikely to be needed.

## R11. Verification

**Decision**:

- **Check scripts are committed**, in `godot/tools/checks/`. The release export already leaves `tools/`
  out. Until now they lived in a temporary folder, and a reboot has cleared the M9a versions. Most
  can be recovered from the session logs.
- **M9a baseline**: a separate checkout of `main` runs the same script for the box, fight and
  brute/Warlord/beast comparisons.
- **Recording**: no screen recorder is installed. Godot's own `--write-movie` writes an AVI of a
  scripted crowded wave. It is rendered at a fixed frame rate, so it shows the look, not the speed.
- **Frame rate** is measured in a normal visible window, never in movie mode.
- Screenshots and the recording stay in this folder's `screenshots/`, which git ignores.

**Alternatives considered**: Installing a recorder: a new tool for one clip.

## Found while implementing

- **T001: every listed script was recovered**, in `godot/tools/checks/`. Two new ones compare with M9a:
  `fight_trace.gd` (positions, states, boxes and damage, step by step) and `other_looks.gd` (pictures of
  the brute, the dummy, the beast and the Warlord). `boss_fight.gd`'s third phase now judges each blow on
  the frame it lands; it used to fail at random.
- **T002: the checks run at a fixed step without V-Sync** (`--fixed-fps 60 --disable-vsync`). A hidden
  window is slowed down otherwise, and the grunt and brute traces come out the same every time. Frame rate
  is still measured in a normal visible window.
- **T014**: from commit `4fdd0aa`'s `hero.tscn` the changed tool produces today's scene, with no differing
  line apart from ids. Each new error names its cause and saves nothing.
- **Phase 2 against M9a**: the fight trace and the hero's clips are identical, and the brute, the dummy and
  the beast look the same. Torch flames flicker at random, so pictures are compared without them.
- **An older quirk of the Warlord, not changed here**: while it backs off before a Charge, it picks the
  screen edge again every step. A hero who keeps close behind it near the middle of the screen can keep
  changing that edge, and the Charge doesn't start until they move away. Rules are out of scope for M9b.
- **T017: the owner approved the painting on 2026-12-13**, with no corrections: 83.6 px tall and a torso
  36.1 px wide (69% of the hurtbox) at in-game scale. Nothing had been exported before that.
- **T023: run twice, the placing tool changes nothing.** A headless save also writes two empty flash
  values into the flash material; they are removed by hand.
- **Walk**: a planted foot moves 148.1 px/s in the clip, against a tuned 150 px/s.
- **A blow shows one step late at most.** The hero steps after the grunt, so a stagger that the hero's step
  starts is drawn on the next one, as with every other fighter.

## Results (2026-12-13)

| Check | Result |
| --- | --- |
| Clips, both ways (SC-001, SC-002) | 13 clips and 8 riding pictures, no gap seen |
| `grunt_motion` (SC-003) | 11 of 11; the planted foot drifts 0.04 px at most |
| `grunt_states` (SC-006) | 25 of 25; the widest reach falls in the active part in 16 of 16 swings, at today's times and at changed ones |
| `grunt_flash` | 7 of 7 |
| `grunt_glow` (SC-007) | 17 of 17 |
| `grunt_rider` | 7 of 7; 0.00 px from the saddle through the 4 px bob |
| Fight against M9a (SC-008) | 4,176 traced steps and 9 summed-up facts, the rider's included: 0 differences; arena boxes identical |
| Others against M9a (SC-011) | the same but for torch flicker, camera shake and drop colour; two M9a runs differ in the same way |
| M9a's own checks | beast 20, 21, 13 and 23, Warlord 26, hero rig 3: all pass |
| Brute stand-in (FR-019) | animates from its own clips and glows on its own piece, with no shared file edited |
| `grunt_fps` (SC-010) | 59 to 61 frames in every second for one minute, slowest frame 38.9 ms; about 350 a second without V-Sync. No atlas needed |
| Crowd recording | 6 wind-ups in 12 s, in `screenshots/crowd.avi` (not in git) |
| Quality Gate (SC-013) | formatting, build, clippy, 302 tests and the GDScript language server: clean |

### The owner's checks (2026-12-14)

All six pass, with no changes asked for: the joints (T020), the animations (T032, SC-001 and SC-002), naming
the attacker and three full runs (T037, SC-004 and SC-005), the rider and the summoned grunts (T042), the
frame rate in a visible window on the UHD 630 (T046, SC-010) and the release build (T049).

### Final walk-through (T050, 2026-12-14)

Every section of the quickstart has a result above, and SC-001 to SC-013 are met. The two that the tables
do not show:

- **SC-009**: the torso is 36.1 px wide (at least 35) and the grunt 83.6 px tall (82 to 85).
- **SC-012**: the approval was recorded before the first export (T017). M9b added no image to git, and
  `sha256sum -c docs/art-files.sha256` passes; each image has its Google Drive place and assets-log entry.

Against the Principles:

| Principle | Finding |
| --- | --- |
| I. Fun first | The owner played three full runs and the release build |
| II. One milestone | Only the grunt changed; the brute, the Warlord and the beast wait for theirs |
| III. Architecture | The shared animator and look exist because hero, grunt and the coming brute need the same behaviour |
| IV. Data-driven | The glow and the rim are look values in `tuning.json`, live on F5 |
| V. Weak hardware | 60 fps in the heaviest scene on the UHD 630, Compatibility renderer |
| VI. Original art | Painted for the project, cutout animation, logged in the assets log |
| VII. Co-op | Nothing names a single player; checked with two heroes |
| VIII. Debuggable | F2 boxes and F5 reload work with the painted grunt; the check scripts are kept |

No departure to record.
