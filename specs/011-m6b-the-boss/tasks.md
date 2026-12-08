---

description: "Task list for M6b The Boss"
---

# Tasks: M6b The Boss

**Input**: Design documents from `specs/011-m6b-the-boss/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: Rust unit tests are included, as the planning notes asked ([research.md R13](research.md)):
the `boss` section's checks and the fairness rule, token reservation, `boss_defeated`, the spell
trait, the attack choice, the Charge, armour and the stagger guard, phases, dying and F11. Each is
written before the code it tests and must fail first. The fight's guarantees are verified by
windowed check scripts that read node state, by the M6a and M4a–M5b check scripts rerun, and by
the owner's fairness playtest ([quickstart.md](quickstart.md)).

**Organization**: Tasks are grouped by user story: US1 the arrival, US2 the attacks, US3 armour,
phases and grunts, US4 victory and defeat (all P1), then US5 tuning, cheats, frame rate and the
playtest (P2). The tuning, the reservation, the spell trait and the run's flag are shared, so they
are foundational.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on unfinished tasks)
- **[Story]**: Which user story the task belongs to (US1–US5 from spec.md)
- **(owner)**: Needs the owner: the Godot editor GUI, or a judgement made by playing. The owner may
  hand an editor task to the agent, which builds it with a rerunnable headless builder script, as
  the plan's Complexity Tracking allows.

## Path Conventions

`rust/` (the crate) and `godot/` (the project). Run Rust commands from `rust/`. Values in tests
differ from `godot/data/tuning.json`. Pixel and timing checks need a windowed 1280×720 run on the
UHD 630, not `--headless`. Never give a Rust-class node a GDScript with a virtual the Rust class
also has (`Boss` gets no script; its `Body` child carries `boss_body.gd`). Check scripts are
`SceneTree` scripts: reach autoloads as `root.get_node("Run")`, type variables read from them
explicitly, back up `godot/data/tuning.json` and restore it, hold simulated keys for 2–3 physics
frames, and never run while the library is being rebuilt. M6a's check scripts live in the session
scratchpad (`m6a/`).

## Session plan (about 15 h/week, Principle II)

- **Session 1**: Phases 1–2 (baselines; tuning, reservation, spell trait, run flag), then US1 (the
  boss enters, the bar, the banner, the dimming). Ends playable: F11 brings a boss that stands and
  can be hit.
- **Session 2**: US2 (Cleave, Charge, Summon) and US3 (armour, guard, phases, grunts waiting), then
  US4 (death and Stage Clear).
- **Session 3**: US5 (F11/F12, F5, frame rate), the checks, the owner's fairness playtest and
  retuning.

If a session stalls, shrink the next step: the Summon and the dimming are the parts to defer, never
the Cleave, the Charge or fairness.

---

## Phase 1: Setup

- [X] T001 Record baselines in the session scratchpad (not committed): run M6a's `check_us1.gd`
  to `check_us4.gd` against `godot/stage.tscn` and the M4a–M5b suite (`m6a/run_regression.sh`)
  against `godot/arena.tscn`; all pass. Copy `godot/data/tuning.json` aside.
- [X] T002 [P] Add input actions `debug_skip_to_boss` (F11, physical keycode 4194342) and
  `debug_boss_threshold` (F12, 4194343) to `godot/project.godot`, beside the other `debug_*` actions.

---

## Phase 2: Foundational

**Purpose**: The values, the shared rules and the hooks every story needs. The game still plays as
in M6a at the end of this phase (the last encounter still runs waves).

### Tests first (foundation)

- [X] T003 [P] Write failing tests in `rust/src/tuning.rs` for the `boss` section and the encounter
  kind, quoting [contracts/tuning-data.md](contracts/tuning-data.md): sizes, speeds,
  `entry_speed`, `close_range` "> 0"; `knockback_resistance` "0 to 1"; `points` "whole, ≥ 1";
  `phase_threshold` "> 0 and < 1"; `max_repeat` "whole, ≥ 1"; `summon_count` "whole, ≥ 0"; the
  stun, phase-shift, summon, death and beat times "> 0"; `stagger_guard_time` "≥ 0"; `cleave.*` as
  any fighter's `attack`; the charge's speeds, `align_max_time`, wind-up and stun "> 0", margin, damage and knockback
  "≥ 0" with knockback time > 0 while there is a distance; the fairness rule "`charge.wind_up_time`
  ≥ `lane.depth_tolerance / hero.vertical_speed + charge.reaction_margin`"; each phase's weights
  "≥ 0, not both 0" and pauses "> 0, min ≤ max"; "`phase_two.pause_max` ≤ `phase_one.pause_max`";
  `approach_max_time` "> 0"; the three `look` keys (`#rrggbb`, 0 to 45, 0 to
  1); `stage.encounters[i].kind` `"waves"` (default) or `"boss"`, a boss with no `waves`, at most
  one boss and only last; every message names the field by path.
- [X] T004 [P] Write failing tests in `rust/src/crowd.rs`: while `reserve(id)` holds, `grant` gives
  no token; tokens already held stay held; `release` by another id does nothing; after `release`,
  grants resume.
- [X] T005 [P] Write failing tests in `rust/src/run.rs`: `clear_stage(true)` records
  `boss_defeated`; `clear_stage(false)` does not; `reset` clears it; a clear after Game Over still
  changes nothing.
- [X] T006 [P] Write failing tests in `rust/src/magic.rs` for the spell's outcome per target (pure
  functions behind `SpellTarget`): an enemy is damaged and knocked down as today
  (`enemy_after_spell` unchanged); the boss is damaged and never knocked down in any mode; the dummy
  slides as today; nothing happens to a boss that is entering or dying.

### Implementation (foundation)

- [X] T007 Implement the `boss` section (`RawBoss`, `BossTuning` with its `cleave` `AttackTuning`,
  `ChargeTuning` and two `PhaseTuning`s), the three `look` keys and `EncounterContent::{Waves,
  Boss}` with the `kind` key in `rust/src/tuning.rs`; `TuningValues::boss()`; `stage.rs` and every
  user of `EncounterSpec.waves` read `EncounterContent` (a boss encounter does nothing yet). Add the
  look getters to `rust/src/tuning_store.rs`. T003 passes.
- [X] T008 Add the `boss` section and the `look` keys with the starting values of
  [contracts/tuning-data.md](contracts/tuning-data.md) to `godot/data/tuning.json`; leave the last
  encounter as waves for now. The game loads with no error.
- [X] T009 Implement `AttackTokens::reserve` and `release` in `rust/src/crowd.rs`. T004 passes.
- [X] T010 In `rust/src/wave_director.rs` add `reserve_turns(owner)` and `release_turns(owner)`;
  while reserved, `run_crowd` grants nothing and calls `Enemy::revoke_turn()` on holders not yet
  attacking. Add `revoke_turn()` to `rust/src/enemy.rs` (an `Approaching` enemy with a turn goes to
  `Retreating`; an `Attacking` one is untouched).
- [X] T011 Add the `SpellTarget` trait and its node helper to `rust/src/magic.rs`; implement it for
  `Enemy` (`rust/src/enemy.rs`) and `TrainingDummy` (`rust/src/training_dummy.rs`) with their
  current behaviour; make the spell's loop in `rust/src/hero.rs` go through the helper with no
  per-class branch. T006's enemy and dummy cases pass.
- [X] T012 Implement `boss_defeated` in `RunRecord`, `clear_stage(boss_defeated)` and the fifth
  `stage_cleared` argument in `rust/src/run.rs` (the `Stage` passes `false` for now); update
  `godot/ui/end_screen.gd` to accept it. T005 passes.
- [X] T013 Foundation check: fmt, clippy 0 warnings, `cargo test`; rerun the T001 baselines (stage
  and arena); all pass as before.

**Checkpoint**: M6a plays exactly as before; the boss's values load and the shared hooks exist.

---

## Phase 3: User Story 1 - The Ash Warlord arrives (Priority: P1) 🎯 MVP

**Goal**: The last encounter brings the boss: it walks in, its banner and bar appear, the screen
dims; it can be hit.

**Independent Test**: Quickstart 1–2.

### Tests first (US1)

- [X] T014 [P] [US1] Write failing tests in `rust/src/boss.rs`: a new boss is `Entering`, cannot be
  hit and has an empty hurtbox; it walks left at `entry_speed` and becomes `Deciding` once fully
  inside the view span by its half width; its hurtbox is `hurtbox_width` × `hurtbox_height` at its
  feet; it targets the nearest living player.
- [X] T015 [P] [US1] Write failing tests in `rust/src/stage.rs`: locking a boss encounter asks for
  the boss (a new `StageEvent::BossLocked(index)`) and never for waves; waves encounters behave as in
  M6a.

### Implementation (US1)

- [X] T016 [US1] Create `rust/src/boss.rs` with `Boss` (`#[class(base = Node2D)]`), `BossMode`
  (all thirteen variants, unfinished ones holding the boss in place for now), `BossPhase`,
  `BossStatus` (exported as `i64`), entering, the view and lane clamp, `take_hit` (damage and
  `was_hit` only for now), the getters of [contracts/boss-nodes.md](contracts/boss-nodes.md),
  `set_director`; register it in `rust/src/lib.rs`. Add `FighterRef::Boss` in `rust/src/fighters.rs`
  so the hero's blows reach it. T014 passes.
- [X] T017 [US1] In `rust/src/stage.rs`: `#[export] boss_scene`; on `BossLocked`, instance it just
  beyond the right edge at the lane's middle depth, give it the director, add it to `World` before
  the hero; `#[func] boss()` returns it while alive. T015 passes.
- [X] T018 [US1] (owner) Build `godot/world/boss.tscn` with a builder script: a `Boss` root with a
  `Body` (invisible box), `Rim` and `Shape` holding an original silhouette larger than the brute: a
  tall horned crown, a cloak, a long-bladed polearm; flash material as the other fighters.
- [X] T019 [P] [US1] Create `godot/world/boss_body.gd` (extends `silhouette.gd`, like
  `enemy_body.gd`): the boss's rim colour and size from its `body_size()`; flare, lean and fade
  come in later stories.
- [X] T020 [P] [US1] Create `godot/ui/boss_bar.gd` (a long bar at the bottom, "Ash Warlord", shared
  Theme, the boss's health), `godot/ui/boss_banner.gd` ("Ash Warlord" while the boss is entering)
  and `godot/ui/boss_mood.gd` (vignette strength plus `look.boss_dim` while a living boss exists,
  read every frame); none holds state.
- [X] T021 [P] [US1] Include `Boss` in `godot/world/screen_shake.gd` (connect `was_hit`) and
  `godot/debug/debug_hitboxes.gd` (hurtbox; attack box while active).
- [X] T022 [US1] (owner) Update the stage builder and `godot/stage.tscn`: `Stage.boss_scene`,
  `BossBar` and `BossBanner` in `Hud`, a `BossMood` node; set the last encounter in
  `godot/data/tuning.json` to `{ "x": 4480, "kind": "boss" }`.
- [X] T023 [US1] Check script `check_m6b_us1.gd` (scratchpad): F10 to the last encounter; no wave
  banner and no grunt; the boss enters from the right and stops inside the screen; the bar shows
  full health, the banner shows during the entrance, the vignette is stronger by `boss_dim`; hits
  land after the entrance, not during it. Then quickstart 1–2 by eye (owner).

**Checkpoint**: A boss that arrives and can be hit (MVP).

---

## Phase 4: User Story 2 - Learning its attacks (Priority: P1)

**Goal**: Cleave, Charge and Summon, each warned and each avoidable.

**Independent Test**: Quickstart 3–5.

### Tests first (US2)

- [X] T024 [P] [US2] Write failing tests in `rust/src/boss.rs` for the choice rule (R3) with fixed
  rolls: within `close_range` always Approach; beyond it Charge if the roll is under the phase's
  charge share; after `max_repeat` same choices the other is forced; the roll's weights per phase; an approach
  that runs out of `approach_max_time` makes a new far-range choice.
- [X] T025 [P] [US2] Write failing tests in `rust/src/boss.rs`: `Approaching` starts the Cleave only
  with the target within `cleave.reach` and the depth tolerance; the Cleave's attack box is in front
  only; a target out of depth or reach when it lands is not hit.
- [X] T026 [P] [US2] Write failing tests in `rust/src/boss.rs` for the Charge (R4): back-off goes to
  the edge farther from the target; alignment moves to the target's depth and ends after `charge.align_max_time` even if the
  target keeps moving in depth; depth and direction are
  locked from the wind-up on; the run stops exactly at the far edge by half width; a target in the
  path is hit once per charge; a target that left the depth band during the wind-up is never hit;
  the charge ends in `ChargeStunned` for `charge.stun_time`.

### Implementation (US2)

- [X] T027 [US2] Implement `Deciding` (pause from the phase's range with Run's generator), the choice
  rule and `Approaching` (with its time limit) in `rust/src/boss.rs`. T024 passes.
- [X] T028 [US2] Implement the Cleave with the shared `AttackTimer` and `resolve_attack`, hit stop on
  a landed blow. T025 passes.
- [X] T029 [US2] Implement `ChargeBackOff`, `ChargeAlign`, `ChargeWindUp`, `Charging` (body box as
  attack box, one hit per target, knockback along the run) and `ChargeStunned`. T026 passes.
- [X] T030 [US2] Implement `Summon` (sends `boss.summon_count` grunts through the director's
  one-off spawns, alternating the left and right edges) for use by phase two; `telegraph()` (0 to 1 through the Cleave's
  wind-up, the Charge's wind-up and the phase shift).
- [X] T031 [US2] In `godot/world/boss_body.gd`: rim flare by `telegraph()`, and a lean of the
  `Shape` toward the facing by `telegraph() × look.boss_lean_degrees`.
- [X] T032 [US2] Check script `check_m6b_us2.gd`: with the hero kept alive, 20 Cleaves (half stepped
  out of, half stood in) and 20 Charges (half sidestepped during the wind-up, half not): avoided
  ones hit 0 times, others every time; every Charge's wind-up meets the fairness rule; each Charge
  stops at the edge and is followed by `ChargeStunned` during which a hit lands with knockback. Then
  quickstart 3–5 by eye (owner).

---

## Phase 5: User Story 3 - A fight that holds its ground (Priority: P1)

**Goal**: Armour, the stagger guard, the spell, phase two and grunts that wait.

**Independent Test**: Quickstart 6–8.

### Tests first (US3)

- [X] T033 [P] [US3] Write failing tests in `rust/src/boss.rs`: `is_armoured` is true exactly in
  `Cleave`, `ChargeBackOff`, `ChargeAlign`, `ChargeWindUp`, `Charging`, `Summon`, `PhaseShift`; a hit while armoured damages but
  never stuns or moves; a hit in `Deciding`, `Approaching` or `ChargeStunned`
  staggers (`stun_time`), then the guard runs `stagger_guard_time` during which hits
  only damage; after a stagger `Deciding` resumes with the pause it had left.
- [X] T034 [P] [US3] Write failing tests in `rust/src/boss.rs` for phases (R7): crossing the
  threshold in phase One while not armoured starts `PhaseShift` at once; while armoured, when the
  attack ends; it happens once; a hit that kills skips it; `PhaseShift` is followed by one `Summon`,
  then `Deciding` with phase Two's values.

### Implementation (US3)

- [X] T035 [US3] Implement armour, staggers and the guard in `Boss::take_hit`, and `SpellTarget for
  Boss` (damage only, never knocked down; nothing while `Entering` or `Dying`). T033 passes, and T006's boss case.
- [X] T036 [US3] Implement the phase switch, `PhaseShift` and the Summon after it. T034 passes.
- [X] T037 [US3] Reserve the attack tokens through the director on entering an armoured mode and
  release them on leaving it (and on dying).
- [X] T038 [P] [US3] In `godot/world/boss_body.gd`: phase two's brighter rim
  (`look.boss_phase_two_rim_color`).
- [X] T039 [US3] Check script `check_m6b_us3.gd`: 30 hits during attacks never change the boss's
  mode or position; non-stop hits between attacks stagger once, then the boss attacks within its
  pause plus `stun_time` plus `stagger_guard_time`; the spell damages without a knockdown; F12-like
  setup (health just above the threshold) then a hit: phase two once, one Summon of
  `summon_count`; while the boss is armoured, no grunt enters `Attacking`. Then quickstart 6–8 by eye
  (owner).

---

## Phase 6: User Story 4 - Victory or defeat (Priority: P1)

**Goal**: The boss's death ends the stage in Stage Clear naming it; a fall restarts as before.

**Independent Test**: Quickstart 9–10.

### Tests first (US4)

- [X] T040 [P] [US4] Write failing tests in `rust/src/boss.rs` and `rust/src/stage.rs`: at zero health
  from any mode the boss enters `Dying` once, counts its points and one kill once, cannot be hit,
  and `dying_progress` runs 0 to 1 over `death_time`; the stage, on the boss's defeat, finishes with
  `boss_defeated = true`.

### Implementation (US4)

- [X] T041 [US4] Implement `Dying` and `boss_defeated` in `rust/src/boss.rs`; in `rust/src/stage.rs`,
  on `boss_defeated` free every `Enemy` (no points), freeze for `boss.beat_time` (HitStop), and when
  the boss is freed go to `Finished` and call `Run.clear_stage(true)` (only while playing). T040
  passes.
- [X] T042 [P] [US4] `godot/world/boss_body.gd`: sink and fade by `dying_progress()`;
  `godot/ui/end_screen.gd`: the "Ash Warlord defeated" line when `boss_defeated` is true (a label
  added to `EndScreen` in `godot/stage.tscn`).
- [X] T043 [US4] Adapt M6a's stage check scripts (`m6a/check_us1.gd`–`check_us4.gd`) to a last
  encounter that is the boss (clear it by defeating the boss, not with F8), and write
  `check_m6b_us4.gd`: defeat the boss: grunts gone, a freeze of `beat_time`, Stage Clear with "Ash
  Warlord defeated" and correct values; let the hero fall: Game Over "Encounter 4 of 4"; R restarts
  in under 2 s with the boss back at full health in phase one. Then quickstart 9–10 by eye (owner).

---

## Phase 7: User Story 5 - Tunable, testable, fair, and still 60 fps (Priority: P2)

**Goal**: F11 and F12, F5 on the boss's values, the frame rate and the owner's fairness verdict.

**Independent Test**: Quickstart 11–15.

- [X] T044 [P] [US5] Write failing tests in `rust/src/stage.rs` for `skip_to_boss` (F11): while
  travelling it marks every encounter before the boss as reached and targets the boss encounter;
  nothing while locked or after it; in `rust/src/boss.rs` for `set_health_near_threshold` (F12):
  one point above the threshold in phase One; nothing in phase Two or while dying.
- [X] T045 [US5] Implement `Stage.skip_to_boss()` and `Boss.set_health_near_threshold()`; handle F11
  and F12 in `godot/debug/debug_overlay.gd` (debug builds only). T044 passes.
- [X] T046 [US5] Check script `check_m6b_us5.gd`: F11 from a fresh run reaches the boss; F12 then
  one hit starts phase two; each boss value changed and F5 applied from the next decision; each bad
  value of quickstart 11 rejected with its field named.
- [X] T047 [US5] Rerun every check: M6a's adapted stage scripts, the M4a–M5b suite on the arena, the
  M6b scripts; boxes of the hero and enemies unchanged from M6a.
- [X] T048 [US5] (owner) Frame rate on the UHD 630: phase two with two grunts and a cast, 60 s, F1
  open (quickstart 12); record the result in `research.md`.
- [X] T049 [US5] Release export: runs cleanly; F11 and F12 do nothing (owner presses them).
- [X] T050 [US5] (owner) Fairness playtest (quickstart 15): from F11, fight the boss up to six times;
  beaten within three to six and every defeat the player's mistake. If not, retune the `boss`
  values together and repeat; record each pass and the verdict in `research.md`.

---

## Phase 8: Polish & cross-cutting

- [X] T051 Quality Gate: `cargo fmt --check`, `cargo build`, `cargo clippy` 0 warnings,
  `cargo test`; 0 GDScript warnings (language server); no tuning numbers in the new code.
- [X] T052 [P] `docs/assets-log.md` (the boss's shapes are made in the project) and a "Found while
  implementing" section in `research.md`.
- [ ] T053 Update `docs/project-brief.md` and the live brief (M6b done, the owner's verdict, M7 next)
  after the merge; commit by logical change.

---

## Dependencies & execution order

- Phase 1 → Phase 2 → US1 → US2 → US3 → US4 → US5 → Polish.
- US1 needs the tuning, `FighterRef::Boss` and the stage's boss lock. US2 needs US1's boss. US3
  needs US2's attack modes (armour is defined by them) and Phase 2's reservation. US4 needs US3's
  phases (a kill skips them). US5 needs the whole fight.
- Within a story: failing tests → Rust → scene → GDScript → check script → by eye.

## Parallel opportunities

- T002 beside T001.
- T003–T006: four test files.
- T014 and T015; T019, T020, T021 (different scripts) once T016 exists.
- T024–T026 (same file, independent tests, written together).
- T033 and T034; T038 beside T036–T037.
- T042 beside T041 once `Dying` exists.

## Implementation strategy

- **MVP = US1**: a boss that arrives with its bar and banner and can be hit; play it before the
  attacks.
- Then US2 makes it a fight, US3 makes it fair, US4 ends it, US5 tunes and proves it.
- The owner's fairness playtest (T050) decides the milestone; retuning is expected.
- Commit at each checkpoint when the owner asks; push only when asked.

## Implementation notes

- T018 and T022 were handed to the agent (owner's choice at `/speckit-implement`): `boss.tscn` is
  written as scene text, the stage's boss nodes by a rerunnable builder script.
- T006: the trait itself has no test of its own; the enemy's and dummy's spell behaviour keeps its
  existing tests, and the boss's (damage only, nothing while entering or dying) is tested through
  its hit rules in `boss.rs` and by the fight check.
- T011: the node helper (`cast_spell_on`) sits in `hero.rs`, keeping `magic.rs` engine-free.
- T030: the Summon uses a new `WaveDirector::spawn_from(kind, edge)`, alternating edges.
- T039: SC-004's 30 blows during attacks are measured by a dedicated run with a tougher boss
  (`check_m6b_armour.gd`); the fight check asserts none staggers within its own phase.
- Found by the fight check and fixed: grunts could start a swing in the frame the boss began an
  attack, because unswung turns were taken back at the director's later step; they are now taken
  back the moment the boss reserves the tokens (0 swings in four later runs).
- T048 and T049: the agent measured 59–61 fps in phase two with two grunts and two casts, and the
  release export runs cleanly; the owner's play check and the F11/F12 presses remain.
