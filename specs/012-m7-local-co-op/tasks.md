---

description: "Task list for M7 Local Co-op"
---

# Tasks: M7 Local Co-op

**Input**: Design documents from `specs/012-m7-local-co-op/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: Rust unit tests are included, as the planning notes asked ([research.md R14](research.md)):
`PlayerId`, the pad-claim rule, the roster (joins, falls, bests, restart), the join check, the pair
camera, revive, credit, the dropped magic press, wave scaling, target hysteresis and the new tuning
checks. Each is written before the code it tests and must fail first. Two-player behaviour is
verified by windowed check scripts that press both players' actions and send synthetic pad events,
by the M6b, M6a and arena check scripts rerun with one player, and by the owner's keyboard,
gamepad and two-person checks ([quickstart.md](quickstart.md)).

**Organization**: Tasks are grouped by user story: US1 joining and input, US2 the shared screen,
US3 the fight's rules and per-player HUD, US4 falling, reviving and the end screens (all P1), then
US5 tuning, debug, frame rate and the playtest (P2). `PlayerId`, the roster, the new tuning and the
shared-struct changes (`Hit.by`, the spell's caster) are foundational.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on unfinished tasks)
- **[Story]**: Which user story the task belongs to (US1–US5 from spec.md)
- **(owner)**: Needs the owner: the Godot editor GUI, real hardware (keyboard, gamepads), a second
  person, or a judgement made by playing. The owner may hand an editor task to the agent, which
  builds it with a rerunnable headless builder script, as the plan's Complexity Tracking allows.

## Path Conventions

`rust/` (the crate) and `godot/` (the project). Run Rust commands from `rust/`. Values in tests
differ from `godot/data/tuning.json`. Pixel and timing checks need a windowed 1280×720 run on the
UHD 630, not `--headless`. Never give a Rust-class node a GDScript with a virtual the Rust class
also has (`Hero` gets no script; its `Body` child carries `hero_body.gd`). Check scripts are
`SceneTree` scripts: reach autoloads as `root.get_node("Run")`, type variables read from them
explicitly, back up `godot/data/tuning.json` and restore it, hold simulated actions for 2–3 physics
frames, search their logs for `panic` and `SCRIPT ERROR` as well as `FAIL`, and never run while the
library is being rebuilt. M6b's check scripts live in the session scratchpad (`m6b/`).

## Session plan (about 15 h/week, Principle II)

- **Session 1**: Phases 1–2 (baselines, keys, `PlayerId`, roster, tuning, shared structs), then US1
  (keyboard joining, player 2's look, the prompt). Ends playable: two players on one keyboard.
- **Session 2**: US1's gamepads, US2 (camera), US4 (fall, revive, end screens).
- **Session 3**: US3 (targets, scaling, freeze, credit, per-player HUD).
- **Session 4**: US5 (F5, overlay and cheats, frame rate), the checks, the two-person playtest and
  retuning.

If a session stalls, shrink the next step: the gamepads (T021–T024) are the part to move to a
follow-up (with the owner's agreement, research R16), never joining, the camera or the revive.

---

## Phase 1: Setup

- [X] T001 Record baselines in the session scratchpad (not committed): run M6b's
  `check_m6b_fight.gd`, `check_m6b_armour.gd`, `check_m6b_us5.gd`, the adapted M6a stage checks
  (`m6b/run_all.sh`) and the M4a–M5b arena suite; all pass with 0 panics. Copy
  `godot/data/tuning.json` aside.
- [X] T002 Rebind the Input Map in `godot/project.godot` as
  [contracts/coop-nodes.md](contracts/coop-nodes.md) lists, physical keys only: `p1_left/right/up/down`
  A/D/W/S, `p1_attack` J, `p1_magic` K (remove the arrows, Z and X from player 1); add `p2_left`,
  `p2_right`, `p2_up`, `p2_down` (the arrows), `p2_attack` (Numpad 1, `KEY_KP_1`), `p2_magic`
  (Numpad 2, `KEY_KP_2`). Update any check script in the scratchpad that pressed the old keys
  directly (they should press actions).

---

## Phase 2: Foundational

**Purpose**: Player identity, the roster, the new values and the shared-struct changes every story
needs. One-player play is exactly M6b's at the end of this phase.

### Tests first (foundation)

- [X] T003 [P] Write failing tests in a new `rust/src/player.rs`: `PlayerId::try_new` gives `None`
  for 0, 3, −1 and `Some` for 1 and 2; `all()` is `[ONE, TWO]`; `slot()` 0 and 1; `index()` 1 and
  2; `MAX_PLAYERS` is 2.
- [X] T004 [P] Write failing tests in `rust/src/run.rs` for the roster: player 1 joined from the
  start; `join(TWO)` sets `kind` to `TwoPlayer`; `add_kill(p, points)` changes only `p`'s stats and
  the total; `hero_fell` ends the run only when every joined player is down (one player: at once);
  `hero_revived` clears `down`; at the end the total is compared with the best of the run's kind
  only; `restart()` keeps `joined` and the pads, clears `down` and `stats`, and sets `kind` from
  who is joined; a kill after Game Over changes nothing.
- [X] T005 [P] Write failing tests in `rust/src/tuning.rs` for the new values, quoting
  [contracts/tuning-data.md](contracts/tuning-data.md): `coop.extra_grunts_per_wave`,
  `extra_brutes_every_n_waves`, `extra_attack_tokens` "integer, 0 or more";
  `coop.boss_health_multiplier` "number, 1 or more"; `coop.revive_health_share` "more than 0 and
  at most 1"; `crowd.target_switch_margin` "0 or more"; `look.players` "exactly 2 entries" with
  `rim_color` and `weapon_tint` as `#rrggbb`; `look.fallen_hero_alpha` "more than 0 and at most 1";
  a file still holding `look.hero_rim_color` loads; every message names the field by path
  (`look.players[1].rim_color`).

### Implementation (foundation)

- [X] T006 Implement `PlayerId`, `MAX_PLAYERS` in `rust/src/player.rs`; add `mod player` to
  `rust/src/lib.rs`. T003 passes.
- [X] T007 Implement the roster in `RunRecord` (`rust/src/run.rs`) per
  [data-model.md](data-model.md): `joined`, `down`, `stats`, `kind`, `best` by kind; `join`,
  `hero_fell`, `hero_revived`, `add_kill(player, points)`, `joined_count`, `total`; `RunTracker`
  `#[func]`s `is_joined`, `joined_count`, `is_down`, `player_score`, `player_kills`, `run_kind`,
  and the `player_joined` signal; `score()`, `kills()`, `best()` keep their names as totals and the
  kind's best. Keep `end_run()` for now (the hero still calls it). T004 passes.
- [X] T008 Implement the new values in `rust/src/tuning.rs` (`CoopTuning`, `look.players` as a
  fixed `[PlayerLook; MAX_PLAYERS]`, `fallen_hero_alpha`, `crowd.target_switch_margin`; player 1's
  rim now from `look.players[0]`), with getters in `rust/src/tuning_store.rs`
  (`player_rim_color(index)`, `player_weapon_tint(index)`, `fallen_hero_alpha()`); make
  `hero_rim_color()` return player 1's rim so `hero_body.gd` keeps working. T005 passes.
- [X] T009 Add the `coop` section, `crowd.target_switch_margin`, `look.players` and
  `look.fallen_hero_alpha` with the starting values of
  [contracts/tuning-data.md](contracts/tuning-data.md) to `godot/data/tuning.json`; remove
  `look.hero_rim_color`. The game loads with no error.
- [X] T010 Shared structs: add `by: Option<PlayerId>` to `Hit<T>` in `rust/src/fighter.rs` (enemy
  and boss blows `None`); change `SpellTarget::take_spell(damage, from_x)` to
  `take_spell(damage, from_x, caster: PlayerId)` in `rust/src/magic.rs` and its three
  implementations (`enemy.rs`, `boss.rs`, `training_dummy.rs`) and callers in `hero.rs`; the hero
  checks `player_index` into a `PlayerId` in `ready()` (error on a bad index) and fills `by` and
  `caster`. Behaviour unchanged.
- [X] T011 Credit: `Enemy` and `Boss` keep `last_hit_by: Option<PlayerId>` (set by each hit's `by`
  and by the spell's caster); their deaths call `Run.add_kill(player, points)` with it (no credited
  player: no points, no kill). Add tests in `rust/src/run.rs` or `enemy.rs` for crediting by the
  last hitter and by the caster.
- [X] T012 Foundation check: fmt, clippy 0 warnings, `cargo test`; rerun the T001 baselines; all
  pass as before with player 1 on WASD, J, K.

**Checkpoint**: M6b plays exactly as before (minus player 1's dropped extra keys); the roster and
the values exist.

---

## Phase 3: User Story 1 - A friend joins (Priority: P1) 🎯 MVP

**Goal**: Player 2 joins with their attack button, looks different, and both play on one keyboard;
gamepads are claimed by the first press.

**Independent Test**: Quickstart 1–4.

### Tests first (US1)

- [X] T013 [P] [US1] Write failing tests in `rust/src/stage.rs` for the pure join check
  `can_join(run_playing, frozen, p2_joined) -> JoinCheck`: `Never` when player 2 is joined or the
  run is not playing (Game Over, Stage Clear); `Wait` during an impact or cast freeze; `Now`
  otherwise. And for the join position: the current screen's left edge plus the hero's half width,
  at `(lane_top + lane_bottom) / 2`.
- [X] T014 [P] [US1] Write failing tests in `rust/src/player.rs` for `PadClaims::press(device,
  press, p2_joined)` per the table in [data-model.md](data-model.md): no claims → `Attack` before
  the join is `JoinWith(TWO)`, `Other` is `Claimed(ONE)`; a claimed pad is `Owned` whatever is
  pressed; after the join a free pad goes to player 1 if they have none, else player 2, else
  `Ignored`; a player never holds two pads; a re-pressed device id after a disconnect is still
  `Owned` by its player.

### Implementation (US1): keyboard joining

- [X] T015 [US1] Implement `can_join` and joining in `rust/src/stage.rs`: an exported `hero_scene:
  PackedScene`; each tick while player 2 is not joined, `p2_attack` just pressed (or a pad join
  request from `Run.take_join_request()`) makes a request that waits through freezes and is dropped
  when the run ends; on `Now`, instantiate the hero, set `player_index = 2` before `add_child`,
  place it at the join position, add it to `World` right after player 1's hero, and call
  `Run.join(TWO)`. On `ready()`, spawn every joined player without a hero beside player 1 (after a
  restart). Add `Stage.hero(index) -> Option<Gd<Hero>>`. T013 passes.
- [X] T016 [US1] (owner, or the agent by builder script) Set `Stage.hero_scene` to
  `res://world/hero.tscn` in `godot/stage.tscn`.
- [X] T017 [P] [US1] Player 2's look in `godot/world/hero_body.gd`: the rim from
  `Tuning.player_rim_color(hero.player_index())`, the axe's rim pieces (under
  `Shape/Hips/Torso/ArmFront/ForearmFront/Axe`) tinted by `Tuning.player_weapon_tint(index)`, both
  read every frame; add the `player_index()` `#[func]` to `rust/src/hero.rs`.
- [X] T018 [P] [US1] `godot/ui/join_prompt.gd` (new): a label visible on the stage while
  `not Run.is_joined(2)`, text "P2: press Numpad 1 or a gamepad's A to join", hidden on
  `Run.player_joined`.
- [X] T019 [US1] (owner, or the agent by builder script) In `godot/stage.tscn`, add player 2's HUD
  panel at the top right, mirroring player 1's (health bar, magic meter, score, kills), hidden until
  player 2 joins, and the join prompt in its place; player 1's pieces keep their place. On
  `Run.player_joined`, the prompt hides and the panel shows; its health bar and magic meter take
  player 2's hero from `stage.hero(2)` (T020); its score and kills labels are wired in US3.
- [X] T020 [US1] Per-player bar and meter: `@export var player_index: int` in
  `godot/ui/health_bar.gd` and `godot/ui/magic_meter.gd`; with a `stage` set they take their hero
  from `stage.hero(player_index)` (else their exported hero, for Ashen Stand); set
  `player_index` 1 and 2 on the stage's bars and meters and 1 on the arena's (owner, or the agent
  by builder script).

### Implementation (US1): gamepads

- [X] T021 [US1] Implement `PadClaims`, `PadPress`, `PadOutcome` in `rust/src/player.rs`. T014
  passes.
- [X] T022 [US1] In `rust/src/run.rs`, give `RunTracker` an `input(event)` callback: a joypad
  button press (A as `Attack`, any other button or D-pad direction as `Other`) becomes a
  `PadPress` for its device (stick motion never claims a pad); apply the rule; on `Claimed` or
  `JoinWith` emit `pad_claimed(index, device)`, and on `JoinWith` record the join request; add
  `pad_device(index)` and `take_join_request()`; claims survive `restart()`.
- [X] T023 [US1] `godot/autoload/input_setup.gd` (new), registered as the `InputSetup` autoload in
  `godot/project.godot` after `Run`: on `Run.pad_claimed(index, device)` and once on ready (for
  every `Run.pad_device(i) >= 0`), add to `p<index>_left/right/up/down` the left stick axes and
  D-pad buttons, to `p<index>_attack` `JOY_BUTTON_A` and to `p<index>_magic` `JOY_BUTTON_B`, each
  event with `device` set to that pad only; never add the same event twice.
- [X] T024 [US1] Check script `check_m7_us1.gd` (scratchpad): join by `p2_attack` at the start,
  while travelling and while locked (first press each time, at the left edge, full health); no
  join on Game Over or Stage Clear; a join pressed during a cast waits until it ends; for every
  combination of a diagonal plus attack or magic held by both players at once, each hero moves and
  acts on its own actions only; synthetic pad events (`Input.parse_input_event` with device 0 and
  1): A on a free pad joins player 2 with it, a D-pad press or another button first gives it to
  player 1, a stick move alone claims nothing, each pad moves only its own hero.
- [X] T025 [US1] (owner) Quickstart 1–4 by hand: the prompt; joining; the look apart in a
  mid-fight screenshot; the keyboard rollover check on the real keyboard (record any combination it
  cannot report in `research.md`); one and two real gamepads, unplugged and re-plugged; player 2's panel shows their health and magic on
  joining.

**Checkpoint**: two players on one keyboard (or pads); one-player play unchanged.

---

## Phase 4: User Story 2 - One screen for two (Priority: P1)

**Goal**: The camera keeps both living heroes on screen and scrolls only as the pair moves.

**Independent Test**: Quickstart 5.

- [X] T026 [P] [US2] Write failing tests in `rust/src/stage.rs`: `camera_target` aims at the
  midpoint of the leftmost and rightmost living hero minus `lead` (one hero: as M6a); fallen heroes
  are left out (the caller passes living ones; test the filter helper); `pair_hold(xs, half_width)`
  is the leftmost x minus `half_width`; with the hold as ceiling, `camera_step` never moves left and
  never passes the hold.
- [X] T027 [US2] Implement the pair rule in `Stage::step` (`rust/src/stage.rs`): target from the
  midpoint, ceiling `min(encounter ceiling, pair_hold)`; the hero's walk clamp is unchanged. T026
  passes.
- [X] T028 [US2] F10 and F11 in `rust/src/stage.rs` move every joined hero (living and fallen) to
  the target, spaced so neither overlaps the screen edge; extend the skip tests.
- [X] T029 [US2] Check script `check_m7_us2.gd`: player 1 walks right for 10 s while player 2
  stands: player 2 never leaves the screen and player 1 stops at the right edge; both walk right:
  the camera scrolls; an encounter locks with both inside; over 5 minutes of scripted wandering
  neither hero is ever off screen.

**Checkpoint**: the pair travels the stage together.

---

## Phase 5: User Story 4 - Falling and getting back up (Priority: P1)

**Goal**: One hero down is not Game Over; the encounter's clear revives them; the end screens list
both players; R keeps both joined.

**Independent Test**: Quickstart 10–12.

- [X] T030 [P] [US4] Write failing tests in `rust/src/hero.rs` for `revive(share)` (pure helper):
  health `max(1, share × max)`, magic kept, mode `Free`, invulnerability running; nothing for a
  living hero.
- [X] T031 [US4] In `rust/src/hero.rs`: on `Killed`, call `Run.hero_fell(player)` instead of
  `end_run()`; implement `revive(share)` with the `revived` signal and the clamp onto the screen;
  remove `RunRecord::end_run` if nothing else calls it. T030 passes.
- [X] T032 [US4] In `rust/src/stage.rs`, on each encounter clear (not the boss's), revive every
  joined `Dead` hero with `coop.revive_health_share` and call `Run.hero_revived(player)`; test that a
  boss-encounter clear revives nobody.
- [X] T033 [P] [US4] `godot/world/hero_body.gd`: once fallen, fade to `Tuning.fallen_hero_alpha()`;
  on `revived`, back to full and blinking as usual. `godot/world/hero_animator.gd`: play the fall
  clip backwards on `revived`, then idle.
- [X] T034 [P] [US4] End screens: `godot/ui/end_screen.gd` and `godot/ui/game_over.gd` show a line
  per joined player ("P1  Score 1200  Kills 14"), the total and the best for the run's kind
  ("Best (2 players): …"); one-player runs read as before plus the P1 line.
- [X] T035 [US4] Check script `check_m7_us4.gd`: player 2 falls in an encounter, enemies ignore
  them, player 1 clears it, player 2 gets up with half health and a blink (10 times); both down
  gives Game Over with both lines; Stage Clear with two players lists both and the two-player best;
  R restarts under 2 s with both joined at full health, 10 times; a one-player run afterwards keeps
  its own best.
- [X] T036 [US4] Quickstart 10–12 by eye (owner).

**Checkpoint**: the full two-player run, from join to either end screen and back.

---

## Phase 6: User Story 3 - Two heroes, one fight (Priority: P1)

**Goal**: Own HUD per player, potions to whoever touches them, no friendly fire, steady targets,
more enemies for two, the freeze rule, and credit.

**Independent Test**: Quickstart 6–9.

### Tests first (US3)

- [X] T037 [P] [US3] Write failing tests for `pick_target(current, candidates, margin)` (new pure
  function in `rust/src/fighter.rs`): the nearest living candidate; the current target kept unless
  another is nearer by more than `margin`; a fallen current target replaced; no candidates gives
  `None`.
- [X] T038 [P] [US3] Write failing tests in `rust/src/wave_director.rs` for
  `scaled_wave(spec, wave_index, players, coop)`: one player returns `spec`; two add
  `extra_grunts_per_wave` grunts and, with `extra_brutes_every_n_waves = n > 0`, one brute on wave
  indices `n − 1, 2n − 1, …`; `n = 0` never adds a brute; token capacity
  `max_attack_tokens + extra_attack_tokens` only with two players.
- [X] T039 [P] [US3] Write failing tests in `rust/src/hero.rs` for the magic press: a press during
  a cast freeze is dropped (no cast afterwards, no magic spent); a press during an impact freeze is
  kept (M4b).

### Implementation (US3)

- [X] T040 [US3] Implement `pick_target`; `Enemy` keeps `target: Option<InstanceId>` and uses it
  each tick (`rust/src/enemy.rs`); `Boss` re-picks on entering `Deciding` and `ChargeAlign`, or when
  its held target falls (`rust/src/boss.rs`); the Charge aligns with the held target. T037 passes.
- [X] T041 [US3] Implement `scaled_wave` and the token capacity in `rust/src/wave_director.rs`,
  reading `Run.joined_count()` when each wave starts. T038 passes.
- [X] T042 [US3] Boss toughness: `Boss::set_health_scale(scale)` (`rust/src/boss.rs`) multiplies its
  tuned max health; `Stage::spawn_boss` sets `coop.boss_health_multiplier` with two joined, else 1.
  Test that one player gives M6b's health.
- [X] T043 [US3] Drop a magic press made during a cast freeze in `rust/src/hero.rs` (keep it
  through an impact freeze). T039 passes.
- [X] T044 [US3] `godot/ui/spell_flash.gd`: follow every joined hero instead of the exported
  one: connect `spell_impact` for each hero (player 1 at ready, player 2 on `Run.player_joined`
  through `stage.hero(2)`) and fade in by the casting hero's `cast_progress()`; keep the exported
  hero for Ashen Stand.
- [X] T045 [US3] Potions: confirm by test or check that each hero collects in its own step in tree
  order, so on the same frame player 1 (added first) takes it; a potion that would do nothing for one
  hero stays for the other (M4b). No code change expected; fix if the check fails.
- [X] T046 [P] [US3] Per-player labels: `@export var player_index: int` in
  `godot/ui/score_label.gd` and `godot/ui/kills_label.gd`; they read
  `Run.player_score(player_index)` and `Run.player_kills(player_index)` (the bar and meter came in
  T020).
- [X] T047 [US3] (owner, or the agent by builder script) Set `player_index` on the score and kills
  labels in `godot/stage.tscn` (1 on the left, 2 on the right) and in `godot/arena.tscn` (1).
- [X] T048 [US3] Check script `check_m7_us3.gd`: 50 blows and 5 casts overlapping the partner do
  nothing to them; enemies at equal distance keep their target (no switch over 120 ticks); each
  enemy approaching or attacking targets the nearer hero in 20 sampled moments; the boss's Charge
  lines up with the nearer living hero; wave counts with one and two players match `scaled_wave`;
  a second cast (same frame and mid-freeze) spends nothing; each player's score and kills match the
  kills they made (blows and spells); potions go to whoever touches them; player 2's cast flashes the screen as player 1's does.
- [X] T049 [US3] Quickstart 6–9 by eye (owner): the two panels, potions, targets, the freeze.

**Checkpoint**: a fair two-hero fight with its own numbers per player.

---

## Phase 7: User Story 5 - Tunable, testable, and a good night with a friend (Priority: P2)

**Goal**: F5 on the co-op values, the overlay and cheats for both, the frame rate, and the
two-person verdict.

**Independent Test**: Quickstart 13–16.

- [X] T050 [US5] `godot/debug/debug_overlay.gd`: a line per joined hero (player, position, health,
  magic); F4 and F9 refill every joined hero (through `stage.hero(i)` on the stage, the exported
  hero in Ashen Stand); F2's hitboxes (`godot/debug/debug_hitboxes.gd`) and the origin markers
  (`godot/debug/debug_markers.gd`) draw every joined hero the same way; debug builds only.
- [X] T051 [US5] Check script `check_m7_us5.gd`: each `coop` value and the new `look` values
  changed and F5 applied as [contracts/tuning-data.md](contracts/tuning-data.md) says; the bad
  values of quickstart 13 rejected with their fields named and the previous values kept.
- [X] T052 [US5] Rerun every check: the M7 scripts, the M6b scripts and adapted M6a stage scripts
  with one player, the M4a–M5b arena suite; 0 panics and 0 script errors in every log.
- [X] T053 [US5] (owner) Frame rate on the UHD 630: two heroes in encounter 3 with the extras, a
  cast, 60 s, F1 open (quickstart 14); record the result in `research.md`.
- [X] T054 [US5] Release export: runs cleanly; joining works; F1–F12 do nothing (owner presses
  them).
- [X] T055 [US5] (owner) Two-person playtest (quickstart 16): play the stage together from the
  start; both want another run. If not, find what felt unfair or confusing, retune the `coop` (or
  other) values and repeat; record each pass and the verdict in `research.md`.

---

## Phase 8: Polish & cross-cutting

- [X] T056 Quality Gate: `cargo fmt --check`, `cargo build`, `cargo clippy` 0 warnings,
  `cargo test`; 0 GDScript warnings (language server); no tuning numbers in the new code; no code
  path names "the second hero" (grep for `TWO` outside `player.rs`, the join and tests).
- [X] T057 [P] A "Found while implementing" section in `research.md`; `docs/assets-log.md`
  unchanged (no new assets) unless something was added.
- [X] T058 Update `docs/project-brief.md` and the live brief (M7 done, the two-person verdict, M8
  next) after the merge; commit by logical change.

---

## Dependencies & execution order

- Phase 1 → Phase 2 → US1 → US2 → US4 → US3 → US5 → Polish, which is also the phase order: US4
  comes before US3 because the revive and end screens are simpler and make two-player runs testable
  end to end.
- US1 needs the roster (join) and `PlayerId`. US2 needs two heroes (US1). US4 needs `hero_fell`
  (Phase 2) and two heroes. US3 needs two heroes, the credit of Phase 2 and US1's panel (its bar and meter already wired).
  US5 needs everything.
- Within a story: failing tests → Rust → scene → GDScript → check script → by eye.

## Parallel opportunities

- T003–T005: three test files.
- T013 and T014; T017 and T018 once T015 exists.
- T033 and T034 beside T031–T032.
- T037–T039 (three files); T046 beside T040–T045.

## Implementation strategy

- **MVP = US1 (keyboard part, T013–T020)**: two players on one keyboard; play it before the rest.
- Then US2 keeps them on one screen, US4 makes a fall survivable, US3 makes the fight fair and
  counts each player's work, US5 tunes and proves it.
- The two-person playtest (T055) decides the milestone; retuning is expected.
- Commit at each checkpoint when the owner asks; push only when asked.

## Implementation notes

- T016, T019, T020 (stage parts) and T047 were handed to the agent (owner's choice at
  `/speckit-implement`): `stage.tscn` is changed by a rerunnable builder script
  (`build_stage_coop.gd` in the session scratchpad), which sets `Stage.hero_scene` and adds
  player 2's panel (`P2HealthBar`, `P2MagicMeter`, `P2KillsLabel`, `P2ScoreLabel`) and the
  `JoinPrompt` at the top right, under the FPS label. The HUD scripts' `player_index` defaults to
  1, so Ashen Stand's scene needed no change.
- T020: the bar and meter keep their exported `hero` (player 1, Ashen Stand) and fall back to
  `stage.hero(player_index)` when it is empty; player 2's labels hide themselves until the join.
- T022: the pad rule reads only button presses (D-pad included); stick motion never claims a pad.
- T028: moving every joined hero is node code; it is covered by the US2 and US4 check scripts
  rather than a unit test. T032's "the boss's clear revives nobody" is the same: the clear passes
  `finished`, and the revive runs only when it is false.
- T034: `game_over.gd` is unchanged; it serves only one-player Ashen Stand. The stage's end screen
  reads the per-player numbers one deferred call after `game_over` or `stage_cleared`, since `Run`
  is bound while it emits.
- T045: confirmed by `check_m7_potions.gd`; no code change.
- T050: the overlay's player lines sit above the stage's two lines, which M6a's check reads last.
- T054: the release export is rebuilt and starts cleanly; the owner passed the join and the
  F1–F12 presses.
