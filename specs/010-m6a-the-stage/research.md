# Research: M6a The Stage

Decisions for the plan, each with what was chosen, why, and what was rejected. Probes ran on the
owner's machine (Godot 4.7.2, Compatibility renderer, Mesa on the UHD 630) with throwaway scripts
in the session scratchpad; nothing from them is committed.

## R1. Every fighter assumes one fixed screen

**Found.** Ten places on the rules side keep things "on screen" with `get_viewport_rect().size.x`,
that is the range `[0, 1280]` in world coordinates: the hero's walk limits and knockback slide
(`hero.rs`), the spell's on-screen test (`hero.rs`, `magic::on_screen`), the dummy's spawn point
(`hero.rs`, `combat::spawn_point`), the enemy's entering test, drift and clamp (`enemy.rs`), the
dummy's slide (`training_dummy.rs`), and the director's spawn edges (`wave_director.rs`).
`combat::clamp_to_area` and `combat::spawn_point` take a `screen_width`.

**Decision.** One small pure type, `ViewSpan { left, right }` in a new `view.rs`, replaces every
`screen_width`: the helpers take a span instead of a width, and one function,
`view::current_span(node)`, reads it from the viewport's current `Camera2D`: `left` is the
camera's `global_position.x` (the camera is anchored top-left and shakes through its `offset`, so
its position is the unshaken view), `right` is `left` plus the viewport width. In Ashen Stand the
camera stands at 0, so the span is `[0, 1280]` and nothing changes there.

**Rationale.** The moving screen is the one new rule every fighter must obey; giving it one name
and one source keeps the change mechanical and testable, and keeps fighters free of any link to
the stage.

**Alternatives.** Fighters asking the `Stage` node for bounds: ties the hero and enemies to a node
Ashen Stand does not have. Moving the world left instead of the camera right: every position in
the game would drift, and the debug markers, potions and spawn rules would all need offsets.

## R2. Enemies are clamped to the view at all times, not only while locked

**Decision.** Every fighter outside its `Entering` mode is kept inside the view span and the lane,
locked or not. The planning notes asked for enemies to be clamped only while locked.

**Rationale.** On the stage, enemies exist only during encounters, except F3 and F7's debug
enemies while travelling (spec edge case). One rule without a branch on the stage's state is
simpler, keeps those debug enemies visible instead of left behind off screen, and is what Ashen
Stand does today. While locked the two rules are the same.

**Alternatives.** Clamping only while locked: an enemy added by F3 while travelling could be left
off screen and hold the wave open forever.

## R3. The camera: a `StageCamera` driven by the `Stage`

**Decision.** `StageCamera` is a Rust class extending `Camera2D` (anchor top-left, Godot's own
smoothing and limits off). It holds no process step of its own: each physics tick the `Stage`
calls `follow(target_x, ceiling_x, delta)`, where the target is the rightmost living member of
the players' group (`team_players`) minus `stage.camera_lead`, and the ceiling is the next
encounter's lock position or the stage's end. The step is a pure function, `camera_step`:

- `x' = x + (target − x) · (1 − e^(−rate·delta))` with `rate = stage.camera_smoothing`;
- never less than `x` (it only moves right);
- never more than the ceiling, and never more than `stage_length − screen width`, never less than 0.

While locked or finished the `Stage` passes a ceiling equal to the current `x`, so the camera
holds. With no living player (the hero has fallen) the target is the current `x`.

**Rationale.** Exponential easing is frame-rate independent and has one tunable value; doing it in
Rust makes "never moves left", "clamps at both ends" and "stops exactly at the lock" plain unit
tests. A ceiling, not a check after the move, is what keeps the camera from overshooting an
encounter (spec edge case). M7 changes only how the target is picked from the group.

**Alternatives.** `Camera2D`'s built-in position smoothing and limits: not testable without the
engine, and it smooths in the renderer, so the view the rules read would differ from the one drawn.
A camera with its own `physics_process`: see R4.

## R4. The screen shake stays a GDScript on the camera node

**Found.** `ShakeCamera` is a `Camera2D` with `world/screen_shake.gd`, which moves only `offset`
in `_process`. In Godot, a script method overrides an extension class's virtual of the same name,
so a Rust `StageCamera` with its own `process` would fight a script that has one.

**Decision.** `StageCamera` has no virtual methods; the `Stage` drives it (R3). `screen_shake.gd`
(which `extends Camera2D`) is attached to the `StageCamera` node in the stage, which Godot allows
because `StageCamera` inherits `Camera2D`. The camera's `position` belongs to the rules, its
`offset` to the shake, so the two never write the same property. Ashen Stand keeps its plain
`Camera2D`.

**To verify in implementation** (first task that adds the node): the script attaches and shakes,
and `follow` still moves the camera. Fallback: move the shake into a child `Node` that writes the
parent camera's `offset`.

## R5. Parallax: `Parallax2D` inside the landforms' canvas layer

**Found.** M5a's landforms sit on their own `CanvasLayer` (`layer = -1`,
`follow_viewport_enabled = true`) and the `Ambient` `CanvasModulate` is on the default canvas
(layer 0). A `CanvasModulate` tints only its own canvas, so the landforms have never been darkened
by it; their tones come straight from the `look` colours. The ground, the world and the torches'
light are on layer 0.

**Probe.** A `Parallax2D` with `scroll_scale = (0.5, 1)`, as a child of a `CanvasLayer` with
`layer = -1` and `follow_viewport_enabled = true`, with a top-left camera moved to `x = 1000`:
`screen_offset = (1000, 0)`, `position = (500, 0)`, on-screen origin `(-500, 0)`, the same as an
identical `Parallax2D` on the main canvas. It follows the camera correctly inside the layer.

**Decision.** Keep the `Landforms` canvas layer and put three `Parallax2D` nodes in it, far,
middle and near, with `scroll_scale.x` of 0.25, 0.5 and 0.75 (tuned by eye), each holding its
band. Since the layer is unchanged, the landforms keep their exact M5a tones, which was the risk
the planning notes raised. `Parallax2D` is Godot 4's recommended parallax node: it replaced
`ParallaxBackground` and `ParallaxLayer` (deprecated since 4.3, kept only for compatibility).
The sky stays on its fixed `CanvasLayer` (`layer = -2`) and never moves.

**Bands and landmarks.** Each band is redrawn as an outline that tiles every 2560 px (two
screens, so the repeat is not obvious) and repeats with the node's `repeat_size` and
`repeat_times`, so any `stage_length` set with F5 is covered. Landmarks (clarification: 4–6
kinds of original silhouettes, reused) must not repeat with the band, so each depth gets a second,
non-repeating `Parallax2D` with the same `scroll_scale` holding that depth's landmarks, placed by
hand at `screen_x × scroll_scale` so each lands on the screen meant for it. Landmarks at ground
depth (a dead tree, a standing stone at the lane's back edge) go on the main canvas behind the
world, in a plain `Node2D`, so the ambient darkens them and the torches light them like the ground.
M5a's middle-band tower and near-band dead trees become landmarks.

**Alternatives.** Landforms moved onto the main canvas: the ambient would darken them and change
the approved look. One stage-long polygon per band, no repeat: it breaks as soon as F5 lengthens
the stage. `ParallaxBackground`: deprecated.

## R6. Ground in screen-wide pieces; torches are scenery

**Probe.** The Compatibility renderer's limits read on this machine:
`rendering/limits/opengl/max_renderable_lights = 32` and `max_lights_per_object = 8` (the latter
is for 3D). Godot's 2D renderer also caps the lights that affect one drawn item (16 in the
canvas renderer), and lights whose rectangle is off screen are culled before drawing.

**Decision.** The ground is built by `ground.gd` as one `Polygon2D` per screen width across the
stage, plus the existing margin, rebuilt from `stage.stage_length` on F5; in Ashen Stand it stays
one screen (an exported flag). Torches are placed by hand in `stage.tscn` along the lane's back
edge, one every 600–800 px, as decoration (not data: they change nothing in play). At most about
three torches are on screen at once, and each ground piece is reached by at most three or four
lights, far below either limit.

**Alternatives.** One stage-long ground polygon: every torch on the stage would count against its
per-item limit. Torch positions in the tuning file: they are art, not tuning, and the stage's
layout lives in the scene.

## R7. The wave director gets a finite mode

**Found.** `WaveDirector` starts wave 1 by itself and escalates for ever (`composition` adds
`extra_grunts_per_wave` and a brute every `brute_every_waves` waves past the list).

**Decision.** An exported `WaveMode` enum, `Endless` (the default, so Ashen Stand's scene is
unchanged) or `Finite`. In `Finite` the director is idle until the `Stage` calls
`run_waves(list)`; it then runs exactly that list in order with the existing banner, spawn
interval, breather between waves, on-screen limit and crowd rules, no escalation, and after the
last wave is cleared it emits `waves_finished` and goes idle (no breather after the last wave).
`WaveProgress` gains a constructor from a list; `composition` is not used in this mode. F3 and F7
outside an encounter add the enemy as a one-off (no wave, no banner, no lock). F8 inside an
encounter skips to the next wave, or finishes the encounter after its last. Spawns use the view
span's edges (R1).

**Reentrancy.** `run_waves` never emits a signal itself (the first banner is reported on the next
tick, as now), so the `Stage` can call it while bound. `waves_finished` is emitted from the
director's own step or from F8, never while the `Stage` is bound.

## R8. The stage section lives in the tuning file; F5 merges by "reached"

**Decision.** A new `stage` section in `godot/data/tuning.json`, read and checked by the existing
loader with the M2a all-or-nothing reload (contract: [tuning-data.md](contracts/tuning-data.md)).
The `Stage` keeps its own plan, copied at the start of the run. `TuningStore` gains a
`revision()` counter, raised on every successful load; each tick the `Stage` compares it with the
revision it last used and, if newer, merges: encounters already reached (locked or cleared) keep
their old data, every later one takes the new file's entry at the same index; the stage length,
lead, smoothing and margins take the new values at once. An encounter moved to a point the camera
has already passed locks on the next tick. If the new list is shorter than the number reached,
nothing is left ahead, and the stage finishes once the current encounter is cleared (or at once,
while travelling).

**Rationale.** Polling a revision avoids handling `tuning_reloaded` in Rust while `Tuning` is still
bound by its own emit. Index-based merging matches what the owner edits: "the third encounter".

**Validation needs the screen width.** `tuning::validate` takes the screen size instead of only
its height (`stage_length` ≥ screen width, each `x` ≤ `stage_length − screen width`).

**Alternatives.** A separate `stage.json`: a second loader and a second reload path for one
section; the constitution asks for one tuning format, and the existing file already holds the wave
list this replaces on the stage.

## R9. The run: `StageClear`, the elapsed time and the end signals

**Decision.** `RunState` gains `StageClear`. `RunRecord` gains `elapsed` (seconds, as `f64`),
advanced in `RunTracker::process` only while `Playing` (so it includes the impact and cast
freezes, which the spec counts, and stops at Game Over or Stage Clear), and reset by `restart`.
`is_playing()` is false in `StageClear`, so enemies, waves and the hero's attack and cast stop, as
at Game Over; the hero may still walk inside the final screen. `best` is updated by either ending.
`game_over` gains the elapsed time as a fifth argument (Ashen Stand's Game Over ignores it), and a
new `stage_cleared(kills, score, time, best)` is emitted once by `clear_stage()`, which the
`Stage` calls when it finishes. Handlers keep the existing rule: use the arguments, call nothing on
`Run` during the emit.

**Death and the last kill on the same frame.** Within a frame the hero steps before the
director, so a death on the same frame as the last kill ends the run first; the `Stage` also
checks `is_playing()` before `clear_stage()`, so the outcome does not depend on tree order.

**Game Over on the stage** shows "Encounter N of M" from the `Stage`'s getters, which are free to
call then: the run ends from the hero's step, when the `Stage` is not bound.

## R10. One hero, two scenes: `world/hero.tscn`

**Found.** The hero (the Rust `Hero`, its `Body` box, its 13-piece rig and the `HeroAnimator` with
nine clips, about 1,500 lines of the scene file) lives inline in `main.tscn`.

**Decision.** Extract it as `godot/world/hero.tscn` (what the editor's "Save Branch as Scene"
does), instanced in both scenes under the same name, so every `NodePath` to `World/Hero` still
holds. `main.tscn` is renamed `arena.tscn` (Ashen Stand) and `stage.tscn` becomes the main scene.
The HUD, overlay and look nodes are copied into `stage.tscn` (about 300 lines): two scenes do not
yet justify a shared HUD scene (Principle III), and the stage's end screen differs.

**Alternatives.** Copying the hero's rig into the stage: two copies of nine clips that would drift
apart the first time the owner polishes the hero, which the owner plans to do.

## R11. F10 and the GO sign

**Decision.** A new input action `debug_next_encounter` on F10, handled by the debug overlay
(absent from release builds, like F1–F9), calls `Stage.skip_to_next_encounter()`: only while
travelling, it frees every enemy with no points or kills (as F8 does), sets the camera to the next
encounter's lock position and moves every living player to `lock x + camera_lead` (kept in the
lane and the view), so the encounter locks on the next tick. While locked or finished it does
nothing.

The GO sign is a HUD label driven by `Stage.is_go_shown()`: true while travelling after a cleared
encounter, until the camera has moved `stage.go_sign_distance` past that encounter's lock
position. The blink is presentation (a constant rate in the script).

## R12. Tests

`cargo test` covers, with pure functions and no engine: `camera_step` (never left, clamps at 0 and
at `stage_length − width`, stops exactly at the ceiling, eases); the stage rule (locks when the
camera reaches an encounter and holds, cleared returns to travelling, the last to finished, F10's
target position, the GO distance); the merge (reached encounters untouched, later ones replaced,
shorter lists); `ViewSpan` clamping for fighters (outside `Entering` kept inside, `Entering`
exempt); the director's finite progress (exact list, no escalation, `finished` after the last
wave, F8 finishing an encounter); skip awards no points; `RunRecord` time (advances only while
playing, resets on restart, `StageClear` ends the run once and sets the best); the `stage` section
checks. The rest is checked by playing and by windowed check scripts, as in M5a and M5b.

## R13. Milestone size

About three sessions: (1) the rules side (R1, R3, R7–R9, the stage rule and their tests), with
Ashen Stand still playing as before; (2) the stage scene (R5, R6, R10: hero extraction, bands,
landmarks, ground, torches); (3) presentation and checks (GO sign, end screen, overlay lines, F10,
performance, the earlier scripted checks). If the landmarks run long, they are the part to trim to
fewer kinds; the march, the locks and Stage Clear are not.

## Found while implementing

- **Rims after scrolling.** `silhouette.gd` aimed each rim at the glow's *screen* position from
  the fighter's *world* position. With the camera at 0 the two coincide; once the stage scrolls
  they do not, and rims would have turned away from the glow. The glow is now placed in the world
  at the camera's unshaken view (`_view_origin()`), which changes nothing in Ashen Stand. The
  debug lane bars had the same one-screen assumption and now start at the view's left edge.
- **The training dummy and the view.** The dummy clamped itself onto the screen every tick, so the
  camera would have dragged it along instead of leaving it behind (spec edge case). It now clamps
  to the lane every tick but to the screen only while a blow slides it; a standing dummy scrolls
  off and is removed by the same left-behind rule as potions.
- **The ceiling never falls behind the camera.** Besides `camera_step`'s guard (analysis C1), the
  stage rule's ceiling is `max(…, camera x)`, so an encounter a reload moved behind the camera
  locks where the camera stands.
- **The hero's extraction.** Re-packing the arena after removing the inline hero turned six
  exported links to it (HUD, spell flash, debug) into nulls; the builder now records every link to
  the hero and points it at the new instance. With that, the hero's boxes over 91 frames of
  scripted play match M5b exactly, in the arena and on the stage (empty attack boxes, whose
  position is meaningless, aside).
- **Repeating `Parallax2D` and measurement.** A repeating band wraps its position every
  `repeat_size` (2560 px), so the bands cannot be used to measure how far a layer moved; the check
  measures the non-repeating landmark layers, which share the bands' scroll scales: over the whole
  stage the camera moved 4480 px, the near layer 3360, the middle 2240 and the far 1120.
- **The `StageCamera` and the shake.** As planned (R4), `StageCamera` has only a constructor;
  `screen_shake.gd` attached to it shakes as before and the stage moves it, with no conflict.
- **Finite waves.** A new `WaveState::Done` (finite mode, no list running) holds F3/F7's one-off
  enemies; the last wave's clear reports `Finished` instead of `Cleared`, and the director emits
  `wave_cleared` then `waves_finished` for it.
- **The same-frame death (analysis G2).** The `Stage` calls `clear_stage()` only while the run is
  still playing, and `RunRecord` keeps whichever ending came first (unit-tested both ways). The
  scripted same-frame case in T033 was not built: nothing exposes a way to set a fighter's health
  to 1, and adding one for a test would add a rule-side debug hook the milestone does not need.
- **One slow run.** One early run of the US3 check measured 213 s of wall time for 40 s of game
  time; every later run, and a frame-rate probe during an encounter, kept game time within 0.1 s of
  the wall clock at 60 fps. Godot slows game time when frames cannot keep up, so that run was most
  likely disturbed by something else on the machine; the frame-rate check by playing (T042) is the
  one that counts.
