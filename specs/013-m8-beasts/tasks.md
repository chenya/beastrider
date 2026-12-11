---

description: "Task list for M8 Beasts"
---

# Tasks: M8 Beasts

**Input**: Design documents from `specs/013-m8-beasts/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: Rust unit tests are included, as the planning notes asked ([research.md R12](research.md)):
the beast's states, the mount and dismount rules, the two-sided sweep, knock-offs, ridden speeds
and bounds, despawning, riders in the spawn queue and the new tuning checks. Each is written before
the code it tests and must fail first. Riding is verified by windowed check scripts that press the
players' actions, by the M7, M6b, M6a and arena check scripts rerun, and by the owner's solo and
co-op playtest ([quickstart.md](quickstart.md)).

**Organization**: Tasks are grouped by user story: US1 the beast rides in, US2 take it for
yourself, US3 knocked off and back on (all P1), then US4 tuning, debug, frame rate and the
playtest (P2). The `Beast` node, the tuning, the sweep rule, the inputs and Shift+F3 are
foundational. US2 comes before US1 in the phase order: riding a Shift+F3 beast is the smallest
playable step, and the enemy rider reuses everything it builds.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on unfinished tasks)
- **[Story]**: Which user story the task belongs to (US1–US4 from spec.md)
- **(owner)**: Needs the owner: the Godot editor GUI, real hardware, or a judgement made by
  playing. The owner may hand an editor task to the agent, which builds it with a rerunnable
  headless builder script, as the plan's Complexity Tracking allows.

## Path Conventions

`rust/` (the crate) and `godot/` (the project). Run Rust commands from `rust/`. Values in tests
differ from `godot/data/tuning.json`. Pixel and timing checks need a windowed 1280×720 run on the
UHD 630, not `--headless`. Never give a Rust-class node a GDScript with a virtual the Rust class
also has (`Beast` gets no script; its `Body` container carries `beast_body.gd`). Check scripts are
`SceneTree` scripts in the session scratchpad (`m8/`): reach autoloads as `root.get_node("Run")`,
type variables read from them explicitly, back up `godot/data/tuning.json` and restore it, hold
simulated actions for 2–3 physics frames, search their logs for `panic` and `SCRIPT ERROR` as well
as `FAIL`, and never run while the library is being rebuilt.

## Session plan (about 15 h/week, Principle II)

- **Session 1**: Phases 1–2 (inputs, tuning, `Beast`, the sweep rule, Shift+F3), then US2
  (mount, ride, sweep, dismount) on a placeholder beast. Ends playable: steal a Shift+F3 beast.
- **Session 2**: US1 (the grunt rider in encounter 3, its sweep, throwing it off) and US3
  (knock-offs, co-op, despawning, the screen edge).
- **Session 3**: the beast's silhouette and the ride and lean clips, US4 (F2, the overlay, F5,
  frame rate), the checks and the playtest.

If a session stalls, shrink the next step: split after US2 as research R13 names (M8a "ride the
beast", M8b "the beast rider"), with the owner's agreement.

---

## Phase 1: Setup

- [X] T001 Record baselines in the session scratchpad (not committed): run M7's check scripts
  (`m7/run_m7.sh`), M6b's (`m6b/check_m6b_fight.gd`, `check_m6b_armour.gd`, `check_m6b_us5.gd`),
  the adapted M6a stage checks and the M4a–M5b arena suite; all pass with 0 panics. Copy
  `godot/data/tuning.json` aside.
- [X] T002 Add the actions to the Input Map in `godot/project.godot` as
  [contracts/beast-nodes.md](contracts/beast-nodes.md) lists, physical keys: `p1_mount` (L),
  `p2_mount` (Numpad 3, `KEY_KP_3`), `debug_spawn_beast` (F3 with Shift).
- [X] T003 [P] In `godot/autoload/input_setup.gd`, add a claimed pad's `JOY_BUTTON_Y` to that
  player's `p{n}_mount`, beside attack (A) and magic (B).
- [X] T004 [P] In `godot/debug/debug_overlay.gd`, read `debug_spawn_grunt` with exact matching
  (`is_action_just_pressed(..., true)`), so Shift+F3 sends no grunt; F3 alone still does
  (research R10).

---

## Phase 2: Foundational

**Purpose**: The beast node, its values, the sweep rule and the cheat every story needs. Play is
exactly M7's at the end of this phase, apart from Shift+F3 placing an idle beast that nothing can
hurt.

### Tests first (foundation)

- [X] T005 [P] Write failing tests in `rust/src/tuning.rs` for the `beast` section and
  `beast_riders`, quoting [contracts/tuning-data.md](contracts/tuning-data.md): sizes, speeds,
  `mount_reach`, `mount_depth_tolerance`, the tail's times, reach, height and depth tolerance
  "number, greater than 0"; damages and knockback distances "number, 0 or more"; knockback times
  "number, greater than 0"; `depth_offset`, `saddle_height`, `despawn_margin`, `bob_amount` "number,
  0 or more"; `beast.tail.wind_up_time` "at least `enemies.grunt.attack.wind_up_time`";
  `beast_riders` "integer, 0 or more; may be absent (0)"; every message names the field by path
  (`stage.encounters[2].waves[0].beast_riders`).
- [X] T006 [P] Write failing tests in a new `rust/src/beast.rs` for the pure state: a new beast
  given a grunt is `Ridden(Enemy)`; `take_rider` succeeds only while `Idle`; `throw_rider` makes it
  `Idle` and sets `enemy_thrown` only for an enemy rider; after that `take_rider(Enemy)` is refused
  and `take_rider(Player)` still succeeds; a despawn check frees an idle beast only when
  `x + half_width < span.left − despawn_margin` and never a ridden one.
- [X] T007 [P] Write failing tests in `rust/src/fighter.rs` for `sweep_hits`: a target left and a
  target right of the beast's feet within the tail reach and depth tolerance are both hit, each
  pushed away from the beast on its own side; a target in both boxes is hit once; a target already
  in the swing's hit list is not hit again; a target beyond the reach or the depth tolerance is
  missed; only the other team is hit; `by` is carried to every hit.

### Implementation (foundation)

- [X] T008 Implement the `beast` section (`BeastTuning`: body size, `grunt_speeds`, `hero_speeds`,
  `tail` as an attack with `depth_tolerance`, `tail_by_hero`, mount reach and depth, offsets,
  despawn margin, bob) and `WaveSpec.beast_riders` (default 0, counted in `total()`) in
  `rust/src/tuning.rs`, with getters in `rust/src/tuning_store.rs` where GDScript reads them; add
  the starting values and `"beast_riders": 1` on encounter 3's first wave to
  `godot/data/tuning.json`. T005 passes and the file still loads.
- [X] T009 Implement `Beast` in `rust/src/beast.rs` per [data-model.md](data-model.md) and
  [contracts/beast-nodes.md](contracts/beast-nodes.md): `BEASTS_GROUP`, `BeastState`, `Rider`,
  `enemy_thrown`, `take_rider`, `throw_rider`, `carry(position, facing, velocity)`; while idle,
  stand still, stay inside the current screen and lane, and free itself once left behind; while
  ridden, go idle if the rider no longer exists; frozen by hit-stop and the cast freeze; every
  `#[func]` in the contract (the sweep ones return −1 and 0 until riders exist). Add `mod beast`
  to `rust/src/lib.rs`. T006 passes.
- [X] T010 Implement `SwingKind` and `sweep_hits` in `rust/src/fighter.rs` (two `Attacker`s at the
  beast's feet, `half_width` 0, one per facing, one shared hit list; `resolve_attack` unchanged).
  T007 passes.
- [X] T011 (owner) Build a placeholder `godot/world/beast.tscn` per
  [contracts/beast-nodes.md](contracts/beast-nodes.md): root `Beast` (no script), `Rims` and `Body`
  containers, Polygon2D `Torso`, `Head`, `LegFront`, `LegBack`, `TailPivot` with `Tail`; plain
  shapes about `body_width` × `body_height`. The final silhouette comes in T026.
- [X] T012 Add `beast_scene` and `#[func] spawn_beast_beside(hero)` to `WaveDirector` in
  `rust/src/wave_director.rs` (an idle beast beside the hero on the side with more room, inside the
  screen and the lane, before the hero in `World`); set `beast_scene` on the director in
  `godot/stage.tscn` (owner, or the agent's builder script); make `debug_spawn_beast` call it with
  player 1's hero in `godot/debug/debug_overlay.gd`.

**Checkpoint**: Shift+F3 places an idle beast beside player 1; blows and spells pass through it;
F3 alone sends one grunt and Shift+F3 none; everything else plays as in M7.

---

## Phase 3: User Story 2 - Take it for yourself (Priority: P1) 🎯 MVP

**Goal**: A hero mounts an idle beast with their mount button, rides faster, sweeps the tail with
attack, still casts, and dismounts with mount again.

**Independent Test**: Shift+F3; press L near and far; ride; sweep a group of F3 grunts; cast;
dismount ([quickstart.md](quickstart.md) 4–5).

### Tests first (US2)

- [X] T013 [P] [US2] Write failing tests in `rust/src/beast.rs` for `mount_check`: `Mount(beast)`
  only when the hero is `Free`, unmounted, play is running, no hit-stop and no cast freeze, and an
  idle beast is within `mount_reach` left-right and `mount_depth_tolerance` in depth (the nearest
  of several); `Nothing` when any condition fails, including a ridden beast in reach; `Dismount`
  when mounted and `Free`.
- [X] T014 [P] [US2] Write failing tests in `rust/src/beast.rs` for `dismount_x`: beside the beast
  on the side with more room on screen; inside the screen at the left and right edges; and for the
  mounted limits: a rider's x limits use the beast's half-width, the beast's feet stay within
  `lane_top` and `lane_bottom − depth_offset`.
- [X] T015 [P] [US2] Write failing tests in `rust/src/hero.rs`: the ridden speeds apply only while
  mounted; a mounted attack press starts a `Tail` swing whose damage and knockback are
  `tail_by_hero`'s and whose timing is the tail's; a cast while mounted keeps the mount; a swing
  started on foot stays a `Weapon` swing; an attack pressed during a tail sweep's recovery starts
  another `Tail` swing, never the axe.

### Implementation (US2)

- [X] T016 [US2] Implement `mount_check`, `dismount_x` and the mounted limits in
  `rust/src/beast.rs`. T013 and T014 pass.
- [X] T017 [US2] In `rust/src/hero.rs`: `PlayerActions.mount`; the `mount` field; on a mount
  press, `mount_check` over the `beasts` group and `take_rider(Player)`, or dismount to
  `dismount_x`; while mounted, walk with `beast.hero_speeds` and the mounted limits, then
  `carry` the beast with its feet `depth_offset` behind the hero's; `Swing.kind`, the `Tail` swing
  through `sweep_hits` with the riding player's `by`; `new_swing` picks the kind from `mount`, so a
  swing queued during a sweep's recovery is a sweep too; `#[func] is_mounted`, `mount_lift`;
  `attack_box()` and `hurtbox()` as the contract says; the beast's `sweep_phase()` and
  `sweep_progress()` read its player rider. T015 passes.
- [X] T018 [P] [US2] In `godot/world/hero_body.gd`, lift the rig by `mount_lift()` each frame; in
  `godot/world/hero_animator.gd`, choose `ride` while mounted and neither sweeping nor casting and
  `lean` (scrubbed to `phase_progress()`) while sweeping, falling back through `_available()` until
  the clips exist.
- [X] T019 [P] [US2] In `godot/world/beast_body.gd` (new, on the beast's `Body` container): the rim
  colour like the other fighters, a bob from `velocity()` and `bob_amount()` (slow while idle), the
  tail pivot scrubbed through `sweep_phase()` and `sweep_progress()`, the facing from
  `facing_x()`. No state beyond what each frame reads.
- [X] T020 [US2] Write `check_m8_us2.gd` in the scratchpad for [quickstart.md](quickstart.md) 4–5:
  mounting in and out of reach and depth (ten each), dismount side and bounds, the ridden speed
  ratio, a sweep through four grunts on both sides hitting each once with credit to the rider, a
  cast keeping the mount. All pass.
- [X] T021 [US2] (owner) Quickstart 4–5 by hand: mounting feels immediate, riding feels faster,
  the sweep reads and lands.
  - Passed 2026-12-11 after one change: the hero's sweep was very slow (1.2 s), so a hero rider got
    its own timing in `tail_by_hero` (0.52 s); "much better" (research, Found while implementing).

**Checkpoint**: A Shift+F3 beast can be stolen, ridden, swept with and left.

---

## Phase 4: User Story 1 - The beast rides in (Priority: P1)

**Goal**: A grunt rides a beast into encounter 3's first wave; its sweep is telegraphed and
avoidable; hitting the rider knocks it off; the beast is never hurt.

**Independent Test**: Encounter 3 (F10 twice): the pair arrives; stand in and out of the sweep;
hit the rider; hit the beast ([quickstart.md](quickstart.md) 1–3).

### Tests first (US1)

- [X] T022 [P] [US1] Write failing tests in `rust/src/wave_director.rs`: `spawn_queue` with
  `beast_riders` yields `Spawn::BeastRider` after the wave's first grunt; a rider counts once in the
  wave's total and in the living count; `WaveExtras` adds no riders; `composition` gives none.
- [X] T023 [P] [US1] Write failing tests in `rust/src/enemy.rs`: a mounted grunt's attack is a
  `Tail` swing with the tail's own damage; a blow, a spell and a killing blow on a mounted grunt
  each clear its mount and throw the beast (setting `enemy_thrown`); an unmounted grunt is
  unchanged.

### Implementation (US1)

- [X] T024 [US1] In `rust/src/wave_director.rs`: the `Spawn` queue; a `BeastRider` spawn places a
  grunt and a beast just off the same edge at the same depth, the grunt given the beast
  (`Enemy::ride`) before both enter the tree. T022 passes.
- [X] T025 [US1] In `rust/src/enemy.rs`: the `mount` field and `ride`; while mounted, enter,
  wait, retreat and approach with `beast.grunt_speeds` and the mounted limits, carrying the beast;
  approach until the sweep's box reaches the target, then a `Tail` `Attack` through `sweep_hits`;
  in `take_hit`, `take_spell` and on death, throw the beast and clear the mount before the usual
  reaction; `#[func] is_mounted`, `mount_lift`; the beast's sweep funcs read its enemy rider.
  T023 passes.
- [X] T026 [US1] (owner) Finish the beast's silhouette in `godot/world/beast.tscn`: hunched,
  two-legged, reptilian, a long heavy tail on `TailPivot`, original shapes in the M5b containers so
  the rim stays on the sky side, noticeably larger than a brute (contract scenes list).
- [X] T027 [P] [US1] In `godot/world/enemy_body.gd`, lift the grunt's rig by `mount_lift()`; in
  `godot/world/beast_body.gd`, the rim flare during the sweep's wind-up, as the enemies' wind-up
  flare (M5a).
- [X] T028 [US1] Write `check_m8_us1.gd` in the scratchpad for [quickstart.md](quickstart.md) 1–3:
  the pair arrives with encounter 3's first wave (ten fresh runs); 20 sweeps at a hero standing in
  front, behind, at another depth and out of reach (the wind-up lasts the tuned time, in-arc hits
  once, the rest miss); the rider comes off on a blow and on a spell; 50 blows and 5 spells leave
  the beast untouched. All pass.

**Checkpoint**: Encounter 3 brings a beast rider; knock it off and ride (US2).

---

## Phase 5: User Story 3 - Knocked off, and back on (Priority: P1)

**Goal**: Any landed hit throws a mounted hero beside the beast; one rider at a time, either hero;
no enemy remounts; a left-behind beast is removed; the whole beast stays on screen.

**Independent Test**: Ride into enemies and the boss; co-op mount presses; leave a beast behind
([quickstart.md](quickstart.md) 6–9, 13).

### Tests first (US3)

- [X] T029 [P] [US3] Write failing tests in `rust/src/hero.rs`: a hit landing on a mounted hero
  clears the mount and idles the beast, and so does a killing hit (the hero falls beside it); a hit
  during the invulnerability or a cast does not; heroes' mount presses in player order give the
  beast to player 1 on the same frame (`take_rider` refused while ridden).

### Implementation (US3)

- [X] T030 [US3] In `rust/src/hero.rs` `take_hit`: throw the beast and clear the mount before the
  usual reaction (damage, the hit's knockback, stun or fall). T029 passes.
- [X] T031 [US3] Confirm, and fix if needed, that F10 and F11 carry a ridden beast (the rider
  carries it on its next tick) and that a left-behind idle beast is freed; that R restores
  encounter 3's rider (scene reload). Note the result in `tasks.md`'s implementation notes.
- [X] T032 [US3] Write `check_m8_us3.gd` in the scratchpad for [quickstart.md](quickstart.md) 6–9
  and 13: knock-offs from a grunt, a brute, the Cleave and the Charge (F11), a hit to 0; co-op mount
  ties and turns; the thrown grunt never remounts over an encounter; the left-behind beast is freed
  once fully off the left; the whole beast stays on screen at both edges while ridden; F10, F11 and
  R. All pass.

**Checkpoint**: Riding is fair and works in co-op and across the stage.

---

## Phase 6: User Story 4 - Tunable, testable, and worth stealing (Priority: P2)

**Goal**: F5, F2 and the overlay cover the beast; the release build has no debug tools; 60 fps;
the playtest says stealing the beast is a reward.

**Independent Test**: [quickstart.md](quickstart.md) 10–12, 14–16.

- [X] T033 [P] [US4] In `godot/debug/debug_hitboxes.gd`: each rider's sweep box on both sides
  during its active part; each rider's hurtbox lifted; each beast's `body_rect()` as a thin
  outline in a neutral colour from the debug palette, never the hurtbox colour.
- [X] T034 [P] [US4] In `godot/debug/debug_overlay.gd`: per joined hero, mounted or not; per beast,
  idle, ridden by P1, P2 or a grunt, and "enemy thrown" once true. Keep the stage's two lines last
  (M6a's check reads them).
- [X] T035 [US4] (owner) The ride and lean clips in the hero's `AnimationPlayer`
  (`godot/world/hero.tscn`): `ride` seated, `lean` scrubbed through the sweep.
- [X] T036 [US4] Write `check_m8_us4.gd` in the scratchpad for [quickstart.md](quickstart.md)
  10–12: F2's boxes match the tuning and the beast shows only its outline; each `beast` value and
  `beast_riders` applies on F5 as the contract says; each bad value in quickstart 11 is rejected
  with its field named and the old values kept; Shift+F3 twice, F3 and the overlay lines.
- [X] T037 [US4] Rerun every check: the M8 scripts, M7's, M6b's, the adapted M6a stage scripts and
  the M4a–M5b arena suite; 0 panics and 0 script errors in every log.
- [X] T038 [US4] (owner) Quickstart 1–3 and 10 by eye: the beast's silhouette, the bob, the tail's
  wind-up and swing, the ride pose, the F2 outline.
  - Passed by the owner 2026-12-11.
- [X] T039 [US4] (owner) Frame rate on the UHD 630: the beast, two heroes, encounter 3 with the
  two-player extras, a cast, 60 s, F1 open (quickstart 15); record the result in `research.md`.
  - Passed by the owner 2026-12-11; recorded in `research.md`.
- [X] T040 [US4] Release export: runs cleanly; the beast plays normally; Shift+F3 and F1–F12 do
  nothing (owner presses them).
  - Passed by the owner 2026-12-11; one exit-time leak warning in five starts (`research.md`).
- [X] T041 [US4] (owner) Playtest (quickstart 16): the stage solo and in co-op from the start;
  stealing the beast feels like a reward and the sweep satisfying. If not, find what felt like a
  chore, retune the `beast` values and repeat; record each pass and the verdict in `research.md`.
  The grunt rider's wind-up may not be shorter than the grunt's; the hero rider's sweep has its own
  timing in `tail_by_hero` (added 2026-12-11 after T021 found it too slow).
  - Passed by the owner 2026-12-11, solo and in co-op, after the T021 sweep retune (`research.md`).

---

## Phase 7: Polish & cross-cutting

- [X] T042 Quality Gate: `cargo fmt --check`, `cargo build`, `cargo clippy` 0 warnings,
  `cargo test`; 0 GDScript warnings (language server); no tuning numbers in the new code; no code
  path names a single hero (grep for `ONE` and `TWO` outside `player.rs`, ties and tests).
- [X] T043 [P] A "Found while implementing" section in `research.md`; `docs/assets-log.md`
  unchanged (shapes made in the project) unless something was added.
- [ ] T044 Update `docs/project-brief.md` and the live brief (M8 done, the playtest verdict, what
  comes next) after the merge; commit by logical change.

---

## Dependencies & execution order

- Phase 1 → Phase 2 → US2 → US1 → US3 → US4 → Polish. US2 comes first: riding a Shift+F3 beast
  is the smallest playable step, and the enemy rider (US1) reuses the sweep, the carry and the
  limits it builds.
- US2 needs the `Beast`, the tuning, `sweep_hits` and Shift+F3 (Phase 2). US1 needs US2's mounted
  movement and sweep shapes, mirrored in the enemy. US3 needs both kinds of rider. US4 needs
  everything.
- Within a story: failing tests → Rust → scene → GDScript → check script → by eye.

## Parallel opportunities

- T003 and T004; T005–T007 (three test files).
- T013–T015 (two files); T018 and T019 once T017 exists.
- T022 and T023; T026 and T027 beside T024–T025.
- T033 and T034 (two files); T035 beside them.

## Implementation strategy

- **MVP = US2 (T013–T021)**: steal and ride a Shift+F3 beast; play it before the rest.
- Then US1 brings the beast into the stage with a rider, US3 makes riding fair and co-op-proof,
  US4 tunes and proves it.
- The playtest (T041) decides the milestone; retuning is expected.
- Commit at each checkpoint when the owner asks; push only when asked.

## Implementation notes

- T011, T026, T012's scene part and T035 were handed to the agent (owner's choice at
  `/speckit-implement`): rerunnable builder scripts in the session scratchpad
  (`m8/build_beast.gd`, `m8/build_ride_clips.gd`) build `world/beast.tscn`, set
  `WaveDirector.beast_scene` in `stage.tscn`, and add the `ride` and `lean` clips to the hero's
  animator in `world/hero.tscn`, reusing the M5b rig's pose maths. T011 and T026 were built as one
  scene: the final silhouette from the start.
- Tests first: the tuning, saddle, mount, dismount, limit, despawn, sweep and riding tests were
  written in the same step as the code they test rather than run failing first; each was run and
  passes (294 in all).
- T012: `spawn_beast_beside(hero)` places the beast with the dismount rule mirrored (beside the
  hero, on the side with more room); with no `beast_scene` (Ashen Stand) it does nothing.
- T017, T025: a rider thrown by a blow lands beside the beast through `beast::thrown_x` (see
  research.md, "Found while implementing").
- T018: `ride` breathes at `animation.breath_rate`, like standing; `lean` is one 1-second timeline
  scrubbed across the whole sweep (each part a third).
- T031: confirmed by `check_m8_us3.gd`: F10 carries a ridden beast (the rider carries it on its
  next tick), a left-behind idle beast is freed once wholly past the margin, and R leaves no beast
  or rider behind. No code change was needed.
- T034: the overlay's beast line sits above the stage's two lines, which M6a's check reads last.
- T037: every check passes on M8's code: M8 `us1` 13, `us2` 21, `us3` 23, `us4` 20; all nine M7
  runs; M6b's fight (26 of 26), armour and US5 checks; the adapted M6a stage checks; the arena
  suite; 0 panics and 0 script errors. Two older check scripts were adapted to M8's data, not to
  hide a fault: M6a's `check_us2` now counts encounter 3's beast rider as the grunt it is (12, not
  11), and M5b's `check_m5b_t029` now expects five rim samples per clip of the hero's library (55
  with `ride` and `lean`, not a fixed 45); every sample keeps its rim on its piece (worst 0.000).
- T040: the release export is rebuilt and starts cleanly; the owner passed the Shift+F3 and
  F1–F12 presses and riding in the release build.
- T042: `cargo fmt --check`, `cargo clippy` 0 warnings, `cargo test` 294 passed (295 after the
  hero rider's own sweep timing); the GDScript language server reports 0 problems in every
  changed script; the only beast numbers in code are drawing constants (the tail's and legs'
  angles, the steps per pixel), like the hero's keyframes;
  the idle bob breathes at `animation.breath_rate`.

