---

description: "Task list for M5b The Hero"
---

# Tasks: M5b The Hero

**Input**: Design documents from `specs/009-m5b-the-hero/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: Rust unit tests are included for the Rust changes ([research.md R12](research.md)):
`AttackTimer::progress`, the hit-stun's progress and side, the hero's state mapping, and every
rule of the `animation` section in [contracts/tuning-data.md](contracts/tuning-data.md). They are
written before the code they test. The animation itself is verified by windowed check scripts that
read node state and pixels, by rerunning the M4a, M4b and M5a check scripts unchanged, and by
playing ([quickstart.md](quickstart.md)).

**Organization**: Tasks are grouped by user story, all P1 but US5: US1 a blow with weight, US2 a
hero alive in the lane, US3 hit, cast and fall, US4 the same fight and light, then US5 frame rate
and gate. The rig, the per-piece rims and the animator are shared by every story, so they are
foundational.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on unfinished tasks)
- **[Story]**: Which user story the task belongs to (US1–US5 from spec.md)
- **(owner)**: Needs the owner: the Godot editor GUI, or a judgement made by playing. The owner may
  hand an editor task to the agent, which then builds the scene and its clips with a headless
  Godot script (`PackedScene.pack` and `ResourceSaver.save`) or small text edits, as recorded in
  the plan's Complexity Tracking. The owner can then adjust any pose by eye in the editor's
  Animation panel.

## Path Conventions

`rust/` (the crate) and `godot/` (the project), as before. Run Rust commands from `rust/`. Values
in tests must differ from those in `godot/data/tuning.json`, so the magic-number check in T040
stays meaningful. Pixel, pose and size checks need a windowed 1280×720 run on the UHD 630, not
`--headless` (a headless run reports a 64 px screen and rejects `lane.bottom`). Never put a script
on a Rust-class root node (`Hero`, `Enemy`, `TrainingDummy`, `Potion`): a GDScript `_ready`
replaces the Rust `ready()`; body scripts go on the `Body` child, as now. Check scripts back up
`godot/data/tuning.json` before they run and restore it after. After adding a `class_name`, run
`godot --headless --path godot --import` once so the class cache knows it.

## Session plan (about 15 h/week, Principle II)

- **Session 1**: Phases 1–2 (baselines, the Rust getters and `animation` tuning, then the rig,
  per-piece rims and the animator standing in its rest pose). Ends playable: the M5a fight with a
  rebuilt, posed but still hero.
- **Session 2**: Phases 3–5 (US1 the swing, US2 idle and walk, US3 hit, cast and fall). Ends with
  every move animated.
- **Session 3**: Phases 6–8 (US4 the same fight, US5 frame rate and gate, polish, screenshots and
  the commit).

If a session stalls, shrink the next step, as the constitution's Development Workflow says (for
example, one hit-stun clip for both sides before the second).

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Records of M5a to compare against, before anything changes.

- [X] T001 [P] Before any change, write and run a windowed check script in the scratchpad that records the hero's `hurtbox()` and `attack_box()` in a fixed scenario (standing at its start; swinging facing right; swinging facing left, read in each phase) and the dummy's, a grunt's and a brute's `hurtbox()`, saved as JSON in the scratchpad as the box baseline for T031
- [X] T002 [P] Before any change, write and run a windowed capture script in the scratchpad that spawns a grunt, a brute and the dummy at fixed positions (one grunt winding up) with the hero far away, and saves the frame as a PNG in the scratchpad; then a second capture just after a cast (F9), with one grunt knocked down flat and one brute fading out: the M5a enemy baselines for T031 (FR-014, analysis finding M3)
- [X] T003 [P] Confirm the M4a, M4b and M5a check scripts (`check_m4a.gd`, `check_t0xx.gd` and `fps_t039.gd`) are in the scratchpad; recover any that are missing from earlier session transcripts, unchanged

**Checkpoint**: The baselines exist; nothing in the game has changed yet.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: What every story needs: the read-only hero getters, the `animation` tuning, the rig,
the rim per piece and the animator.

**⚠️ CRITICAL**: No story can start until this phase is complete.

### Rules side

- [X] T004 Write the tests first in `rust/src/fighter.rs` for a pure `AttackTimer::progress() -> f32`: 0 at the start of each phase, half way through a phase gives 0.5, the value just before a phase ends is below 1, a phase of length 0 reads 1, and after `advance` crosses into the next phase the progress restarts from that phase's elapsed time
- [X] T005 Implement `AttackTimer::progress()` in `rust/src/fighter.rs`: elapsed over the current phase's length from the spec, clamped to 0–1, 1 for a zero-length phase, with a `///` doc. Make T004 pass (depends on T004)
- [X] T006 Write the tests first in `rust/src/hero.rs` for the pure helpers behind the new getters: a `Stun` (`timer: Countdown`, `length: f32`, `from_behind: bool`) reports progress `1 − remaining / length` (1 for length 0); `from_behind` is true exactly when the blow's push direction has the same sign as the hero's facing (pushed forwards, so struck from behind); the mapping from each `HeroMode` to `HeroState` (`Free` → `FREE`, `Attacking` → `ATTACKING`, `HitStun` → `HIT_STUN`, `Casting` → `CASTING`, `Dead` → `DEAD`) and from `AttackPhase` to `HeroAttackPhase` is exhaustive
- [X] T007 Implement in `rust/src/hero.rs` per [contracts/hero-animation.md](contracts/hero-animation.md): `HeroState` (`Free = 0, Attacking = 1, HitStun = 2, Casting = 3, Dead = 4`) and `HeroAttackPhase` (`WindUp = 0, Active = 1, Recovery = 2`), each `#[derive(GodotConvert)]` with `#[godot(via = i64)]` and explicit values; `HeroMode::HitStun` holding a `Stun` built in `take_hit` with the tuned `hit_stun_time` and the side of the blow; a `velocity: Vector2` field set by `walk` to the step actually taken after the lane clamp divided by `delta` and reset to zero at the start of every tick that is not frozen (knockback is not walking and is not included); and six `#[func]` getters with `///` docs: `state()`, `attack_phase()` (`WIND_UP` unless attacking), `phase_progress()` ("0 to 1 through the current swing phase, the hit-stun or the cast; 0 when free or dead", the cast through `cast_progress`), `velocity()`, `facing_x()` (−1 or 1), `is_stunned_from_behind()` (false unless in hit-stun). No rule or timing changes. Make T006 pass (depends on T005, T006)
- [X] T008 [P] Write the tests first in `rust/src/tuning.rs` for the `animation` section, one accepted boundary value and one rejected value per rule, each rejection naming `animation.<field>` exactly as in the contract: "`stride_length`: `> 0`"; "`breath_rate`: `> 0`"; "`blend_time`: `>= 0`"; a missing field and a missing `animation` section are rejected naming them; extend the test helper `raw()` with an `animation` section whose values differ from `tuning.json`
- [X] T009 Implement the `animation` section in `rust/src/tuning.rs`: `RawAnimation` read from the `animation` object, a `Copy` `AnimationTuning` with one accessor per field, built only by `validate` through the existing `positive` and `non_negative` rules; `TuningValues::animation()`; the `//!` module doc points at `specs/009-m5b-the-hero/contracts/tuning-data.md` as well. Make T008 pass (depends on T008)
- [X] T010 Add to `rust/src/tuning_store.rs` the `#[func]` getters `stride_length()`, `breath_rate()` and `blend_time()`, each returning `f32`, 0 while there are no values, with a `///` doc naming its field (depends on T009)
- [X] T011 Add the `animation` section with the contract's starting values (`stride_length` 46, `breath_rate` 0.4, `blend_time` 0.08) to `godot/data/tuning.json` (depends on T009)
- [X] T012 Run `cargo fmt --check`, `cargo clippy --all-targets` (0 warnings) and `cargo test` in `rust/`; build, Play and press F5: "Tuning reloaded", the game plays exactly as M5a (depends on T007, T010, T011)

### The rig, rims and animator

- [X] T013 [P] Rewrite `godot/world/silhouette.gd` per [research R4](research.md): at ready, copy every `Polygon2D` under `Shape` at any depth (not only direct children) into `Rim` as a flat list, colour the pieces `SHAPE_COLOR` and the copies white; each `_process`, first call a new virtual `_pose(delta)` (empty by default, `##` documented), then scale `Body` as before (`body_size / authored_size * _extra_scale()`), then set each copy's `global_transform` to its piece's `global_transform` translated by the rim offset in world space (`rim_width`, or `windup_rim_width` while flared, toward the glow from the body's centre, as in M5a); rim colour, flare and the shaded or unshaded `Rim` material as in M5a. Update the class `##` doc. Enemies and the dummy keep working unchanged (their pieces are direct children of `Shape`)
- [X] T014 [P] Create `godot/world/hero_animator.gd`: `class_name HeroAnimator extends AnimationPlayer`, `##` documented, with the enums `HeroState { FREE = 0, ATTACKING = 1, HIT_STUN = 2, CASTING = 3, DEAD = 4 }` and `HeroAttackPhase { WIND_UP = 0, ACTIVE = 1, RECOVERY = 2 }`, the nine clip names as constants, and `pose(hero: Hero, delta: float)` implementing the table in [data-model.md](data-model.md): choose the clip from `state()`, `attack_phase()` and `is_stunned_from_behind()`; when the clip changes, `play` it with `Tuning.blend_time()` only from `walk` to `idle`, else with no blend (starting to walk cuts, so the stride begins at once, analysis finding M1); scrubbed clips only `seek(phase_progress() * length, true)` and are never advanced; `idle` advances by `delta * breath_rate * length`, `walk` by `delta * velocity().length() / stride_length * length / 2` (two steps per loop), `death` by `delta` until its end; advance nothing while `HitStop.is_frozen()`, and nothing for a loop whose rate getter is 0 (no tuning yet). It writes nothing to the hero, holds no state but the AnimationPlayer's own playback, and while a clip it names is missing it falls back to `idle`, then to doing nothing, so the game stays playable while clips are added
- [X] T015 (owner) Build the hero's rig in `godot/main.tscn` per [data-model.md](data-model.md) and [research R2](research.md): keep `Body` (its polygon `(-24,-96)…(24,0)`, `self_modulate` alpha 0, `hero_body.gd`) and its children `Rim` (emptied: copies are built at ready) then `Shape` (the flash material); under `Shape`, the `Hips` pivot hierarchy with original near-black pieces: `LegBack`, `LegFront`, `Torso` (`TorsoPiece` with pauldrons, `Cape`, `Head` with `Helm`, `HornBack`, `HornFront`, `ArmBack` → `ForearmBack`, `ArmFront` → `ForearmFront` → `Axe`, a long haft with a broad crescent-edged head held in both hands); each pivot at its joint; `use_parent_material` on every node under `Shape`; `show_behind_parent` on `LegBack`, `Cape` and `ArmBack`; in the rest pose the torso, head and legs together cover the 48 × 96 box. Add `HeroAnimator` (an `AnimationPlayer` with `hero_animator.gd`, root node `..`, callback mode process manual) as `Body`'s last child, with an animation library holding a 1-second `idle` clip that only holds the rest pose (depends on T013, T014)
- [X] T016 Update `godot/world/hero_body.gd`: `_pose(delta)` calls `$HeroAnimator.pose(_hero, delta)`; `_extra_scale()` returns `Vector2(_hero.facing_x(), 1.0)`; keep the invulnerability blink and the bone `_rim_color()`; keep the death tween for now (T027 replaces it); update the `##` doc (depends on T007, T013, T014)
- [X] T017 Run `godot --headless --path godot --import`, then a windowed check script in the scratchpad: the hero shows its rest pose with every piece near-black; every rim copy's global position equals its piece's plus `rim_width` toward the glow (to 0.5 px), facing right and facing left; one flash turns every piece bone (read pixels on the torso, a forearm and the axe head); turning flips the body on the same frame; no GDScript errors. Then Play: the M5a fight with the rebuilt, still hero (depends on T012, T015, T016)

**Checkpoint**: The hero is the rebuilt cutout in its rest pose, rimmed per piece, flashing whole,
facing both ways; play is unchanged.

---

## Phase 3: User Story 1 – A blow with weight (Priority: P1) 🎯 MVP

**Goal**: The swing draws back for the whole wind-up, sweeps through while the blow can land with
its widest arc a quarter of the way through, follows through and recovers, and stretches with the
tuned times.

**Independent Test**: Swing at the dummy (F6) with F2 on; double and halve the attack times with
F5 and swing again (quickstart 4–5).

- [X] T018 [US1] (owner) Author the `wind_up`, `strike` and `recovery` clips in the hero's animation library in `godot/main.tscn`, each on a 1-second timeline (a key's time is the fraction of its phase): `wind_up` from the rest pose to the axe drawn back with a lean; `strike` from that pose, sweeping forward with the widest arc at 0.25 and on through to a follow-through at 1.0; `recovery` from the follow-through back to the rest pose. Each clip's end pose equals the next one's start pose; `recovery` ends exactly in the rest pose `idle` starts with. At 0.25 of `strike` the axe head lies inside the attack box (from 24 to 94 px out on the facing side, from the feet up to 60 px) ([research R7, R8](research.md)) (depends on T017)
- [X] T019 [US1] Write and run a windowed check script in the scratchpad: during 10 swings at the dummy, every frame the animator's current clip matches `attack_phase()` and its position equals `phase_progress()` (to one frame); the frame the dummy flashes is within 2 frames of `strike` reaching 0.25 at the M4b times, and within 3 frames with the three times doubled and halved through F5; at 0.25 the axe head's global outline lies inside `attack_box()`, facing right and facing left; a queued swing (attack pressed in recovery) shows no jump between `recovery`'s end and `wind_up`'s start (depends on T018)
- [X] T020 [US1] (owner) Play quickstart scenarios 4 and 5: the swing reads with weight, the widest arc meets the hit, and it stretches and shrinks with F5 (depends on T019)

**Checkpoint**: The hero swings like a fighter; everything else still holds the rest pose.

---

## Phase 4: User Story 2 – A hero who is alive in the lane (Priority: P1)

**Goal**: Slow breathing when still; a stride whose pace follows the actual speed with no foot
sliding; facing shown by the pose.

**Independent Test**: Stand, walk in every direction, press into the lane edges, turn
(quickstart 1–3); change the animation values with F5 (quickstart 12).

- [X] T021 [US2] (owner) Author in `godot/main.tscn`: `idle`, replacing the placeholder, one slow breath on a 1-second loop (shoulders and head rise and fall, the axe rests), starting and ending in the rest pose; `walk`, two steps on a 1-second loop, legs swinging at the hips (about ±35°) and arms countering, each planted foot moving backwards in a straight line at a steady pace. Measure the distance a planted foot travels backwards in one step and set `animation.stride_length` in `godot/data/tuning.json` to it ([research R10](research.md)) (depends on T017)
- [X] T022 [US2] Write and run a windowed check script in the scratchpad: standing, the clip is `idle` and advances at `breath_rate` loops per second; walking in all eight directions, the clip is `walk` and advances at `|velocity()| / stride_length / 2` loops per second; walking left, right and diagonally, a planted foot's x moves with the hero's own x travel to within 2 px while it is planted (SC-002; walking straight up or down is judged by eye); held against each lane edge with the key down, the clip is `idle`; a change from `walk` to `idle` blends over `blend_time`, and nothing else blends; on the first moving frame the pose already differs from `idle`; turning flips the body on the same frame (depends on T021)
- [X] T023 [US2] Write and run a windowed check script in the scratchpad for the live animation values (SC-010): change `stride_length`, `breath_rate` and `blend_time` and press F5, each takes effect on the next frame; 0, a negative value and a missing field for each are rejected with a message naming `animation.<field>`, and the previous values stay (depends on T021)
- [X] T024 [US2] (owner) Play quickstart scenarios 1–3 and 12, fine-tuning `animation.stride_length` until no foot slides (depends on T022, T023)

**Checkpoint**: The hero breathes, walks and swings.

---

## Phase 5: User Story 3 – Hit, cast and fall (Priority: P1)

**Goal**: The stagger for the whole hit-stun (away from the blow), the cast held overhead until the
impact, the fall that stays down; casts and hits mid-swing cut straight in.

**Independent Test**: Be hit from both sides, cast free, mid-swing and staggered, be hit
mid-swing, die and restart (quickstart 7–10).

- [X] T025 [US3] (owner) Author in `godot/main.tscn`: on 1-second timelines ending in the rest pose, `hit_stun` (recoil backwards, away from the facing side, then stagger back to rest), `hit_stun_behind` (lurch forwards, then back to rest) and `cast` (raise the axe overhead with both hands by about 0.3, hold it there to 1.0); and `death`, not on a 1-second timeline (about 0.3 s: the hips turn so the hero falls onto its back, then holds; not looped) (depends on T017)
- [X] T026 [US3] Remove the death tween from `godot/world/hero_body.gd` (the `death` clip replaces it): on `died` it only stops the blink; update the `##` doc (depends on T025)
- [X] T027 [US3] Write and run a windowed check script in the scratchpad: a blow from the front shows `hit_stun`, from behind `hit_stun_behind`, each scrubbed to `phase_progress()` and ending as the stun ends; a cast free, mid-swing (10 times) and staggered shows `cast` on the very frame `state()` becomes `CASTING`, playing through the cast freeze; a hit mid-swing (10 times) shows the stun clip on its first frame; while `HitStop` is frozen the pose does not change; a brute's blow: the last frames of its slide after the stun ends show the rest pose, with no jump (analysis finding M4); at zero health `death` plays once and holds through Game Over, and a blow then changes nothing; after R the new hero shows `idle` (depends on T025, T026)
- [X] T028 [US3] (owner) Play quickstart scenarios 7–10 (depends on T027)

**Checkpoint**: Every move is animated.

---

## Phase 6: User Story 4 – The same fight, the same light (Priority: P1)

**Goal**: Boxes and play exactly as before in every move; the rim on the glow side of every piece
in every pose and facing; the flash over the whole hero; enemies unchanged.

**Independent Test**: F2 through every move; a run with the M4b tuning values; screenshots in both
facings; compare enemies with M5a (quickstart 6, 11, 14).

- [X] T029 [US4] Write and run a windowed check script in the scratchpad: in each of the nine clips (sampled at 0, 0.25, 0.5, 0.75 and 1) and both facings, every rim copy sits `rim_width` toward the glow from its piece (to 0.5 px), and a flash turns every piece bone (FR-009) (depends on T018, T021, T025)
- [X] T030 [US4] Diff the gameplay sections of `godot/data/tuning.json` against `main` (`git diff main -- godot/data/tuning.json` shows only the new `animation` section); confirm no change to `rust/src/combat.rs`, `rust/src/movement.rs`, `rust/src/enemy.rs` or any timing in `rust/src/fighter.rs` beyond `progress()` (FR-011, check 8)
- [X] T031 [US4] Rerun T001's scenario and compare: every box equals the baseline to the pixel, in every phase and both facings; rerun both of T002's captures and compare: the enemy pixels equal the M5a baselines; rerun the M4a, M4b and M5a check scripts unchanged: all pass (SC-006, FR-014) (depends on T029, T030)
- [X] T032 [US4] (owner) Play quickstart scenarios 6, 11 and 14, including R ten times (under 2 s each) (depends on T031)

**Checkpoint**: Play and the M5a look are proven unchanged.

---

## Phase 7: User Story 5 – Still 60 fps, original and clean (Priority: P2)

**Goal**: 60 fps with ten enemies, both torches and a cast; the assets log still true; the gate
passes.

**Independent Test**: Quickstart 13 and 17.

- [X] T033 [US5] Run the scratchpad's `fps_t039.gd` (ten enemies near the torches, F2 on, the panel open, a cast, 60 s) windowed on the UHD 630: every second after the first at 58–62 fps apart from the intended freezes; compare with the M5a figures (SC-007)
- [X] T034 [US5] Confirm `docs/assets-log.md` still states that no outside asset is used and that M5b's hero pieces and axe were made in the project; add "and M5b" to its one row if it names only M5a (SC-008)
- [X] T035 [US5] (owner) Play quickstart scenario 13 on the target machine (depends on T033)

**Checkpoint**: The frame rate holds; the log is true.

---

## Phase 8: Polish & Cross-Cutting Concerns

- [X] T036 [P] Save one screenshot per move (idle, walk mid-stride, wind-up at its end, strike at 0.25, recovery, hit-stun, cast held, death held) from a windowed capture script into `specs/009-m5b-the-hero/poses/` as PNGs named after the clip (quickstart 16)
- [X] T037 [P] Run the GDScript language server check on every changed or new `.gd` file (0 errors, 0 warnings), with a deliberate error first as a negative control
- [X] T038 [P] Export a release build and run it for a minute: the hero looks and moves as in the debug build; no debug overlay (quickstart 15, FR-015)
- [X] T039 [P] Record in `specs/009-m5b-the-hero/research.md` (a "Found while implementing" section) and in `tasks.md` ("Notes from implementation") anything learned while building; review the plan's Complexity Tracking row and record which editor tasks the owner handed over
- [X] T040 Final gate: `cargo fmt --check`, `cargo build`, `cargo clippy --all-targets` (0 warnings) and `cargo test` in `rust/`; grep the new Rust and GDScript for tuning-like literals (speeds, timings, rates) that should come from `tuning.json` (only clip key times, pose angles and the fall's length are allowed, as authored animation)
- [X] T041 After a build, a Play and the export, run `git status`: `rust/target/`, `godot/.godot/` and `godot/export/` absent; `godot/world/hero_animator.gd` and its `.uid`, the `poses/` screenshots, and the changed `main.tscn`, `silhouette.gd`, `hero_body.gd`, `tuning.json` and Rust files present to be committed
- [X] T042 (owner) Run the full quickstart.md, scenarios 1–16, in one sitting on the target machine, and name every move from the `poses/` screenshots (SC-001)
- [X] T043 Commit the M5b implementation on branch `feat/m5b-the-hero` in small logical commits that each pass the gate on their own staged tree (for example: the Rust getters and `animation` tuning; the per-piece rims and the rig; the clips and the animator; docs and the screenshots), staging by explicit path and reviewing `git diff --staged` before each, as the owner's git rules require. Ask the owner before committing; then `git status` must be clean (quickstart 17) (depends on T036–T042)
- [ ] T044 After the merge, update the status line in `docs/project-brief.md` and the live brief (M5b done, M6 The stage next) on the next branch, as was done after M5a

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies. T001 and T002 must run before any change.
- **Foundational (Phase 2)**: Blocks every story. The Rust half (T004–T012) and the Godot scripts
  (T013, T014) can run side by side; the rig (T015) needs both scripts; T017 ends the phase
  playing as M5a with a still, rebuilt hero.
- **US1 (Phase 3)**: Needs Phase 2. The MVP: the swing.
- **US2 (Phase 4)**: Needs Phase 2; independent of US1 (different clips).
- **US3 (Phase 5)**: Needs Phase 2; independent of US1 and US2. T026 needs T025.
- **US4 (Phase 6)**: Needs US1, US2 and US3 (every clip exists to check).
- **US5 (Phase 7)**: Needs all clips (T033 measures the finished hero).
- **Polish (Phase 8)**: Needs all stories. T043 after T036–T042; T044 after the merge.

### Within Each Phase

- Tests before the code they test (T004 → T005; T006 → T007; T008 → T009).
- Scripts before the scene that uses them (T013, T014 → T015).
- Clips, then windowed checks, then the owner's play checks, last in each story.

### Parallel Opportunities

- **Setup**: T001, T002 and T003 together.
- **Foundational**: T008 beside T004–T007 (different files); T013 and T014 together, beside the
  Rust tasks.
- **US1, US2 and US3** can proceed in parallel after Phase 2 (different clips), though all three
  edit `main.tscn`, so their clip-authoring tasks (T018, T021, T025) are done one at a time.
- **Polish**: T036–T039 in parallel.

---

## Parallel Example: Foundational

```bash
# The Rust half and the two Godot scripts, together (different files):
Task: "Write the AttackTimer::progress tests in rust/src/fighter.rs"
Task: "Write the animation section tests in rust/src/tuning.rs"
Task: "Rewrite godot/world/silhouette.gd for a rim copy per piece"
Task: "Create godot/world/hero_animator.gd"
```

## Parallel Example: User Story 3

```bash
# After T025's clips exist:
Task: "Remove the death tween from godot/world/hero_body.gd"
# then the check script (T027), then the owner's play (T028)
```

---

## Implementation Strategy

### MVP first (US1)

1. Phase 1: the baselines.
2. Phase 2: getters, tuning, rig, rims and animator; the hero stands rebuilt in its rest pose.
3. Phase 3: the swing. **Stop and validate**: swing at the dummy with F2 and F5. That alone gives
   blows their weight.

### Incremental delivery

1. US1 the swing → playable, the core of the milestone.
2. US2 idle and walk → the hero no longer glides.
3. US3 hit, cast and fall → every move readable.
4. US4 proves nothing else changed; US5 proves the frame rate and the gate.
5. Polish: screenshots, release check, notes, commits.

Each step leaves the game playable: a move whose clip is missing falls back to `idle` (T014).

## Notes from implementation

- **Handed over** (owner's answer at the start of `/speckit-implement`): the rig (T015) and the
  clips (T018, T021, T025) were built by one rerunnable headless builder script in the scratchpad
  (`build_m5b_rig.gd`): it writes each pose as limb angles, solves the back arm onto the haft, and
  saves the rig and nine clips into `main.tscn`. Every key is an ordinary key in the editor's
  Animation panel. The owner chose "run to the end": the play checks (T020, T024, T028, T032,
  T035) are gathered into T042.
- **T022**: posing moved to the physics step and the stride to `max(|vx|, |vy|)`, after the
  check found a drifting walk and sliding diagonals; both are in research.md, "Found while
  implementing". `animation.stride_length` was measured at 48.
- **T019, T023**: a check script cannot press F5 (the debug overlay reads the key event); it calls
  `Tuning.reload()`, which is what F5 calls. The first T019 runs had not reloaded at all, so their
  doubled and halved results were rerun.
- **Check-script timing**: `physics_frame` is emitted before the physics step, so a key pressed
  for one awaited physics frame is released before the hero reads it; keys are held for two or
  three.
- **T031**: the hero's boxes match the M5a record on all 91 frames (swings both ways, stun, cast);
  every other box matches, the brute's attack box only mirrored by which way it faced, as in
  M5a's own record. All M4a, M4b and M5a scripts pass, two M5a checks restated for the new
  structure.

## Notes

- [P] tasks touch different files and have no unfinished dependencies.
- (owner) tasks need the editor or a judgement by playing; the agent may build scenes and clips
  when the owner hands them over (plan, Complexity Tracking).
- Commit only when the owner asks; never on `main`.
