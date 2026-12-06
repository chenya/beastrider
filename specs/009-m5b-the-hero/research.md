# Research: M5b The Hero

Decisions for the plan, each with its reason and the alternatives turned down. Probes were run on
the target machine (Intel UHD 630, Mesa, Compatibility renderer, Godot 4.7.2) on 2026-12-06; the
probe scripts are throwaway and not part of the project.

## R1 Stack: built-in nodes only

**Decision**: An `AnimationPlayer` and plain `Node2D` pivots holding M5a-style `Polygon2D`
pieces. No `Skeleton2D`, `Bone2D`, `AnimationTree`, addon or crate.

**Rationale**: Every piece is rigid and only turns and moves at its joint, so bone weights and
mesh deformation add setup with no visible gain (owner's planning input). An `AnimationTree`
state machine would duplicate the hero's state, which the rules side already owns (FR-007); a
small script reading that state is enough (R6).

**Alternatives considered**: `Skeleton2D` with `Bone2D` (deformation not needed, harder to author
by hand); `AnimationTree` (a second state machine to keep in step with Rust); a tween per move
(no editor timeline to pose in, against Principle VI).

## R2 The rig: pieces, pivots and draw order

**Decision**: A pivot hierarchy, each pivot a `Node2D` placed at its joint with its piece under
it, drawn at the joint's origin:

```text
Hips (at the hip joint, about 40 px above the feet)
├── LegBack     show_behind_parent   (thigh to foot, one piece)
├── LegFront                         (thigh to foot, one piece)
└── Torso       (at the waist)
    ├── Cape         show_behind_parent
    ├── ArmBack      show_behind_parent  (upper arm, at the shoulder)
    │   └── ForearmBack                  (at the elbow; its hand holds the haft)
    ├── TorsoPiece   (chest and pauldrons)
    ├── Head         (at the neck): Helm, HornBack, HornFront
    └── ArmFront     (upper arm, at the shoulder)
        └── ForearmFront                 (at the elbow)
            └── Axe  (at the front hand: haft and crescent head)
```

Arms get an elbow (two pieces each): M5a had no arms, so they are new pieces either way, and the
elbow lets both hands stay on the axe's haft through the swing (owner's input: upper and lower
arm "if the pieces allow it"). Legs stay one piece each: a rigid leg swinging at the hip is
enough for a stride at 96 px tall.

The back limbs and the cape draw behind their parent with `show_behind_parent`, not `z_index`,
which would fight the world's Y-sort (owner's input). **Probe**: a child polygon with
`show_behind_parent` overlapping its parent polygon showed the parent's colour; without it, the
child's. Confirmed.

**Alternatives considered**: one piece per arm (both hands cannot stay on a two-handed haft
through a swing); `z_index` per piece (interacts with Y-sort and the world's layers).

## R3 Keep `Body`, `Rim` and `Shape`

**Decision**: The hero keeps M5a's node names. `Body` stays the invisible `Polygon2D` with the
M4b box (the hero's Rust `ready()` reads its width for the screen clamp and the swing's start, a
rule that must not change). Under it, in this order: `Rim` (the rim copies, drawn first) and
`Shape` (the animated rig, drawn second, holding the flash `ShaderMaterial`). These are the
owner's "Rims" and "Body" containers; the M5a names are kept so `HitFlash` and `Silhouette` keep
working unchanged in shape.

Every pivot and piece under `Shape` sets `use_parent_material`. **Probe**: a near-black polygon
two `Node2D` pivots below a `Node2D` holding the flash material with `flash_amount` 1, every level
with `use_parent_material`, drew bone (0.94, 0.90, 0.82); the same polygon under a pivot without
it drew black. So one flash covers the whole rig (FR-009), and every pivot needs the flag.

**Alternatives considered**: renaming the containers `Rims` and `Body` (clashes with the `Body`
node Rust reads); a material per piece (a dozen flashes to drive instead of one).

## R4 A rim for every moving piece

**Decision**: `Silhouette` changes from one offset copy of the whole figure to one copy per piece.
At ready it copies every `Polygon2D` under `Shape`, at any depth, into `Rim` as a flat list. Each
frame, after the pose is applied (R6), it sets each copy's global transform to its piece's global
transform moved by the rim offset in world space: `rim_width` pixels from the body's centre toward
the glow, as in M5a. Facing flips `Body`'s `scale.x` through `_extra_scale()`; the offset is
added afterwards in world space, so it never flips (owner's input). The rim colour, the flare and
the shaded or unshaded material stay on the `Rim` container, as in M5a.

Enemies and the dummy run the same code. Their pieces never move, so each copy lands exactly where
M5a's whole-figure offset put it; this is checked by comparing pixels with an M5a capture
(quickstart 11).

**Rationale**: One rim rule for every fighter (Principle III: four bodies need the same rim); a
hero-only rim script would be a second copy of the same idea.

**Alternatives considered**: a rim copy animated by its own tracks (twice the keys, and they drift
apart); a rim offset per piece in the tuning data (the owner's "if a single offset reads poorly";
deferred: one `rim_width` is used, and quickstart 6 judges thin pieces such as the haft. If they
read poorly, a per-piece factor is a constant in the scene, not tuning).

## R5 What the rules side exposes

**Decision**: Read-only getters on `Hero` (check 9 allows them; no rule or timing changes):

| Getter | Returns |
| --- | --- |
| `state()` | `HeroState`: `FREE`, `ATTACKING`, `HIT_STUN`, `CASTING`, `DEAD` |
| `attack_phase()` | `HeroAttackPhase`: `WIND_UP`, `ACTIVE`, `RECOVERY` (`WIND_UP` when not attacking) |
| `phase_progress()` | 0 to 1 through the current swing phase, the hit-stun or the cast; 0 otherwise |
| `velocity()` | the hero's own movement in the last step, in px/s; zero when it did not walk |
| `facing_x()` | −1 facing left, 1 facing right |
| `is_stunned_from_behind()` | whether the blow that started the hit-stun came from behind |

The two enums are `#[derive(GodotConvert)]` with `#[godot(via = i64)]` and explicit values, so
GDScript sees integers and mirrors them in a typed `enum` (types over strings).

To give these, three internal changes: `AttackTimer` gains a pure `progress()` (elapsed over the
phase's length, 1 for a zero-length phase), with tests; `HeroMode::HitStun` holds a small `Stun`
with its length and the side of the blow, as `Cast` already holds its length; the hero records the
velocity of its walk step (after the lane clamp, so pressing into a limit gives zero; knockback is
not walking and is not included). `cast_progress()` stays as M4b's spell flash uses it.

**Alternatives considered**: the animator measuring speed from position changes (GDScript would
keep the last position, state the constitution keeps in Rust, and knockback would read as
walking); one combined "move" enum (the owner asked for mode and phase, matching the Rust types);
the animator remembering the last `was_hit` direction (presentation memory where the rules side
already knows the answer).

## R6 Driving the animation: scrub the timed moves, play the loops

**Decision**: `HeroAnimator` (`class_name HeroAnimator extends AnimationPlayer`) with
`callback_mode_process` set to **manual**, so nothing moves the animation except the hero's body
script, which, each `_process` frame, calls `HeroAnimator.pose(hero, delta)` and then runs the
rim sync (R4). This fixes the order: pose first, rims second, every frame.

| Hero state | Clip | How it moves |
| --- | --- | --- |
| `FREE`, not moving | `idle` | advanced at `breath_rate` breaths per second |
| `FREE`, moving | `walk` | advanced at `|velocity| / stride_length` steps per second |
| `ATTACKING` | `wind_up`, `strike`, `recovery` | scrubbed: seek to `phase_progress` × length |
| `HIT_STUN` | `hit_stun` or `hit_stun_behind` | scrubbed |
| `CASTING` | `cast` | scrubbed |
| `DEAD` | `death` | played once from the start, then held |

**Probe** (headless, manual mode): `seek(0.5, true)` set the pose to 0.5 at once; `advance(0.25)`
moved it on by 0.25; `speed_scale` 2 doubled an `advance`; `pause()` did **not** stop a manual
`advance`, so scrubbed clips are never advanced at all, only sought; a `play()` with a custom
blend of 0.2 s finished blending within 0.3 s of advances, and its first advanced frame still
showed the old clip; `play()` with no blend then `seek()` showed the new pose at once.

A change from `walk` to `idle` blends over `animation.blend_time` (analysis finding M1: the
probe's blend still showed the old clip on its first frame, so starting to walk cuts, and the
stride begins at once); changes into `walk`, any scrubbed clip or
`death` cut at once (blend 0), on the frame the state changes, so animation never delays a
gameplay change (FR-003, FR-006). While `HitStop` is frozen nothing is advanced (the hero's
progress is frozen too, so scrubbed clips hold by themselves) (FR-010). During the cast freeze the
casting hero's progress advances, so the cast pose plays.

The animator reads in `_process`, after the physics step that changed the state, rather than in
`_physics_process` as the owner's notes put it: drawing happens per process frame, and reading
there always shows the newest state. At 60 fps with V-Sync, the two run once each per frame.

**Alternatives considered**: playing timed clips at a speed computed from the tuned times (drifts
by a frame at phase changes, and a reload mid-swing would not match); `AnimationTree` (R1).

## R7 Where the widest arc sits

**Decision**: At a quarter of the `strike` clip (owner's choice while planning). The hero's tuned
swing is 0.08 s wind-up, 0.1 s active and 0.18 s recovery (about 5, 6 and 11 frames at 60 fps),
and a blow lands on the first active frame when an enemy is already in reach. At a quarter, the
widest arc is 1 or 2 frames after that (3 with the times doubled), inside SC-003's "a few
frames". The axe then sweeps on through the rest of the active phase and the follow-through.

Clip ends meet: the end of `wind_up` is the start of `strike`, the end of `strike` the start of
`recovery`, and `recovery`, `cast`, `hit_stun` and `hit_stun_behind` end in the rest pose that
starts `idle`, `walk` and `wind_up`. A queued swing (wind-up straight after recovery) therefore
has no seam.

**Alternatives considered**: the strike's midpoint (owner's first notes; 3 frames after the hit
now, 6 doubled); its start (the strike would be all follow-through).

## R8 The axe meets the attack box

**Decision**: The attack box is unchanged: from the hero's edge (24 px from the feet origin) to
94 px out on the facing side, and from the feet up 60 px. The axe is sized so that at the widest
arc its head lies inside that box (about 40 to 94 px out, 20 to 60 px up), and the sweep passes
through it during the active phase (FR-005). A check script reads the axe head's global outline
at the widest-arc frame and compares it with the box the F2 overlay draws (quickstart 4).

## R9 Facing, falling and the blink

**Decision**: Facing is `Body.scale.x = facing_x()` through `Silhouette._extra_scale()`. The rules
side does not turn the hero during a swing, stagger or cast, so a pose never flips mid-move
(FR-008). Death is the `death` clip (about 0.3 s, as M4b's tip-over): the hips turn so the hero
lies on its back, then hold; the M4b rotation tween on `Body` is removed. The invulnerability
blink stays on `Body` as in M4b, so it covers rims and pieces alike.

## R10 The animation tuning section

**Decision**: A new `animation` section in `tuning.json`, parsed and checked by the Rust loader
like M5a's `look` (owner's clarification B and the merge chosen while planning):

- `stride_length` (px per step, > 0): the walk advances one step per `stride_length` pixels the
  hero moves. A foot stays planted only when this equals the distance the walk clip's planted
  foot travels backwards in one step, so the starting value is measured from the authored clip,
  and the owner fine-tunes it by eye (quickstart 2). The legs are about 40 px long; swinging
  about ±35° gives a step of about 46 px.
- `breath_rate` (breaths per second, > 0): one `idle` loop is one breath.
- `blend_time` (seconds, ≥ 0): the smoothing from `walk` to `idle` only; starting to walk cuts.

The owner's `walk_reference_speed` is replaced by `stride_length`: both set how fast the walk
plays for a given speed, but a stride is the value that can be judged against the feet.

## R11 Performance

**Decision**: No special measures. The hero adds about thirteen polygons and thirteen rim copies,
one manual `AnimationPlayer` and one transform write per rim copy per frame. Enemies keep their
handful of pieces each (now synced per piece: about 60 transform writes per frame with ten
enemies). Measured on the UHD 630 with ten enemies, both torches and a cast (quickstart 13).

## R12 Testing

**Decision**:

- `cargo test`: `AttackTimer::progress` at each phase and for zero-length phases; the hit-stun's
  progress and side; the hero's state, phase and progress mapping where it is pure; the
  `animation` section's parsing and rejections.
- Windowed check scripts, as in M5a: the clip shown for each state and the scrub position against
  `phase_progress`; the widest arc's frame against the first active frame at the M4b times,
  doubled and halved; the axe head against the attack box; each rim copy's offset toward the
  glow in both facings; the flash reaching every piece; the hurtbox and attack box against the M4b
  baseline; enemy pixels against an M5a capture; the FPS run.
- The owner's judgement by playing (quickstart), with one screenshot per move saved to
  `specs/009-m5b-the-hero/poses/`.

## R13 Who poses the hero

**Decision**: As in M5a, the agent may build the rig and author a first pass of every clip as
an ordinary scene with its `Animation` resources, which the owner then adjusts by eye in the
editor's Animation panel, if the owner hands those tasks over at the start of
`/speckit-implement`. Recorded in the plan's Complexity Tracking, since the constitution says
scenes and animation are built in the editor.

## Found while implementing

Recorded at T039, from building and checking on the UHD 630.

- **The pose follows the physics step, not the drawn frame (R6 revised).** With the animator in
  `_process`, a drawn frame does not always hold exactly one physics step, so the walk advanced
  4–48% off the hero's movement on some frames and a planted foot slid up to 4 px. The hero is now
  posed in the body's `_physics_process`, right after the Rust hero's own step (parents step
  first), as the owner's planning notes had it; the rims still follow the pieces in `_process`.
  The planted foot then slides at most 0.3 px in every direction.
- **The stride follows the larger of the along-the-lane and up-or-down speeds (R6, R10
  revised).** Driving it by the full speed made a planted foot slide about 7 px per step on a
  diagonal, which covers only 212 of its 247 px/s along the lane. `max(|vx|, |vy|)` is exact
  along the lane and on every diagonal (the tuned diagonal is faster across than up) and still
  follows the speed walking straight up or down.
- **`stride_length` is 48, measured from the clip**: the walk swings each leg ±35° from the hip
  over a 42 px leg, so a planted foot travels 2 × 42 × sin 35° ≈ 48.2 px per step. The
  provisional 46 was replaced at T021.
- **`show_behind_parent` was not needed (R2).** Every piece is the same near-black and every rim
  draws behind every piece, so the order of the pieces among themselves never shows; the back
  leg, cape and back arm simply come first in the tree. The pieces that are pivots too (legs,
  arms, forearms) are `Polygon2D`s placed at their joint; the hips, torso, head and axe are
  `Node2D` pivots.
- **The cast ends with a slam.** It holds the axe overhead until 0.88 of the cast, then brings it
  down to the rest pose at the impact, so it ends in the pose `idle` starts with (no jump when
  the hero is free again). The data model's "axe overhead, held" describes the cast up to the
  slam.
- **The back hand on the haft** is placed by the clip builder: each key's back arm is solved so
  its hand reaches a point on the haft (two segments, elbow down); where it cannot reach (the
  rest pose), the arm points straight at it. All black against the torso, the gap does not show.
- **Rim copies are built, not duplicated**: a new `Polygon2D` with the piece's outline and
  offset, so a piece that has child pieces (an upper arm with its forearm) is not copied twice.
- **The body still covers its box at rest**: the torso's 3° lean pulled its back edge 1.8 px
  inside the hurtbox, so the back pauldron was widened by 2 px.
- **Enemies are compared by rule, not pixels**: spawns are random and the torch flicker moves
  with time, so the M5a capture is a picture to compare by eye; the exact check is that every
  enemy and dummy rim copy sits where M5a's rule put it, on every frame of a 40 s fight (standing,
  winding up, knocked down, dying): 0.000 px off.
- **Two M5a check scripts tested M5a's internals** (the rim as one offset container, the hero's
  pieces as direct children of `Shape`); the same guarantees are restated for the new structure in
  a check script, and M5a's flare-brightness check passes once the hero's axe is kept out of the
  sampled area.
- **Frame rate**: 58–61 fps every second after the first with ten enemies, both torches, F2, the
  panel and a cast, as in M5a; the occasional 25–48 ms frame predates M5b.
