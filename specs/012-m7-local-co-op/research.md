# Research: M7 Local Co-op

Decisions for the plan, each with its reason and the alternatives weighed. The planning notes'
three conflicts with the clarified spec (gamepads, session best, enemy health) were put to the
owner at planning time; all three follow the spec.

## R1. Player identity

- **Decision**: a `PlayerId` newtype in a new `player.rs`, holding 1 or 2, built only by
  `PlayerId::try_new(index: i64) -> Option<PlayerId>`; constants `PlayerId::ONE`, `PlayerId::TWO`
  and `MAX_PLAYERS = 2`; `PlayerId::all()` yields both in order; `slot()` gives 0 or 1 for arrays.
  The hero keeps its exported `player_index` (an `i32` set in the scene or before spawning) and
  checks it into a `PlayerId` in `ready()`; a bad index is an error, as a missing action is today.
- **Rationale**: per-player arrays (`[T; MAX_PLAYERS]`) indexed by `slot()` make "the other
  player" a loop, never a name; the checked constructor keeps 0 and 3 out (planning-note test).
- **Alternatives**: a plain `i32` everywhere (no check, easy to mix with other numbers); an enum
  `Player { One, Two }` (works, but scales worse to the index-built action names).

## R2. The roster in `Run`

- **Decision**: `RunRecord` gains a `Roster`:
  - `joined: [bool; MAX_PLAYERS]` (player 1 always joined), `down: [bool; MAX_PLAYERS]`;
  - `stats: [PlayerStats { score, kills }; MAX_PLAYERS]`;
  - `kind: RunKind { OnePlayer, TwoPlayer }`, set to `TwoPlayer` the moment player 2 joins and kept
    for the rest of the run;
  - `best: [i64; 2]` by `RunKind` (clarified): at a run's end the total (sum of the stats' scores)
    is compared with that kind's best.

  `add_kill(player, points)`, `hero_fell(player) -> bool` (true when every joined player is now
  down, which ends the run as `end_run` does today), `hero_revived(player)`, `join(player)`,
  `joined_count()`. `restart()` keeps `joined`, clears `down` and `stats`, and sets `kind` from
  `joined_count()` (both joined: a two-player run from the start). Pad claims (R4) also live here.
  The `game_over` and `stage_cleared` signals keep their arguments (totals, the kind's best);
  per-player values are read through `#[func]` getters `player_score(i)`, `player_kills(i)`,
  `is_joined(i)`, `run_kind()`.
- **Rationale**: `Run` is the autoload that outlives the restart's scene reload (M3); joins and
  pads must survive it, stats must not. Ending the run on "all joined down" covers Ashen Stand and
  one-player stages with no special case.
- **Alternatives**: a separate `Roster` autoload (a third place to keep in step on restart); the
  stage owning the roster (lost on reload); one combined best (rejected by the clarification).

## R3. Keyboard bindings

- **Decision**: in the Input Map (`project.godot`): `p1_left/right/up/down` = A/D/W/S,
  `p1_attack` = J, `p1_magic` = K; `p2_*` = the arrow keys, `p2_attack` = Numpad 1 (`KEY_KP_1`),
  `p2_magic` = Numpad 2 (`KEY_KP_2`), all as physical keys. The arrows, Z and X are removed from
  player 1. Action names stay built from the index in `PlayerActions::try_new`, unchanged.
- **Rationale**: the keys never change at run time; the editor shows them; the hero already checks
  each action exists. Physical keycodes mean the numpad keys are the same keys with Num Lock on or
  off (to be confirmed by the owner's rollover check, quickstart 3).
- **Alternatives**: binding keys from a script at startup (the planning notes): hides them from the
  editor and duplicates the Input Map (Complexity Tracking).
- **Rollover**: the game reads every key event Godot delivers; a combination the keyboard itself
  cannot report is a hardware limit, recorded by the owner's check, not a game fault.

## R4. Gamepads: claimed by the first press

- **Decision**: a pure rule in `player.rs`:
  `PadClaims::press(device, press: PadPress, p2_joined: bool) -> PadOutcome`, where `PadPress` is
  `Attack` or `Other` and `PadOutcome` is `Owned(PlayerId)` (already claimed: no change),
  `Claimed(PlayerId)` or `JoinWith(PlayerId::TWO)`. Before player 2 joins, `Attack` on a free pad
  is `JoinWith(TWO)` and anything else `Claimed(ONE)`; after, a free pad goes to the player without
  one (player 1 first if neither has one); a player who already holds a pad never takes a second
  (the press is ignored). Claims are kept by device id until the game closes, so a re-plugged pad
  returns to its player.
  - `RunTracker` (Rust, the autoload) receives pad button presses (D-pad included) in its
    `input()` callback (stick motion does not claim, so a drifting stick on a resting pad never
    takes it), applies the rule, and emits `pad_claimed(player, device)`;
    `JoinWith` also records a join request for the stage (R5).
  - `autoload/input_setup.gd` (GDScript glue) answers `pad_claimed` by adding, for that device
    only, the left stick and D-pad to `p<n>_left/right/up/down`, `JOY_BUTTON_A` to `p<n>_attack`
    and `JOY_BUTTON_B` to `p<n>_magic`. Keys stay bound for both players.
  - On start (and after the restart), `InputSetup` re-adds the bindings for every claim `Run`
    still holds.
- **Rationale**: the clarified rule; the decision (who owns which pad, who joins) is gameplay, so
  it is Rust; editing the Input Map is glue. Device-specific events keep one player's pad from
  moving the other's hero.
- **Alternatives**: connection order (rejected by the clarification); the Rust node editing the
  Input Map itself (possible, but the split puts glue in GDScript).

## R5. Joining

- **Decision**: the `Stage` (Rust) checks each physics tick, while player 2 is not joined, for
  `p2_attack` just pressed or a pad join request from `Run`. A request waits (is kept) while a
  HitStop or cast freeze runs, and is dropped on Game Over or Stage Clear (`Run` not playing). To
  join, the stage instantiates its exported `hero_scene` with `player_index = 2` set before
  `add_child`, places it at the left edge of the current screen (clamped by the hero's half width)
  at the lane's middle depth, adds it to `World` right after player 1's hero, and calls
  `Run.join(TWO)`. On `ready()`, the stage also spawns every joined player that has no hero in the
  scene (after a restart), beside player 1. Ashen Stand has no stage, so nobody joins there.
- **Rationale**: the stage owns the screen and the lane; placing player 2 after player 1 in the
  tree means player 1 steps first every tick, which settles same-frame ties (R11) by the lower
  index with no extra rule. The join's press does not also swing (the hero does not exist yet).
- **Alternatives**: spawning from `Run` (it knows nothing of the screen); joining in Ashen Stand
  too (out of scope: the spec keeps it one-player).

## R6. The camera for two

- **Decision**: two pure changes in `stage.rs`, applied to the living heroes' x positions:
  - `camera_target(players_x, lead, current)` aims at the midpoint of the leftmost and rightmost
    living hero minus `lead` (one hero: as today, since the midpoint is the hero);
  - `pair_hold(players_x, half_width)` is the leftmost living hero's x minus `half_width`, the
    farthest the camera's left edge may go without pushing that hero off screen; it joins the
    encounter ceiling as `min(ceiling, hold)` in `camera_step`, whose upper bound already never
    falls below the current x (never left).

  Heroes are already clamped to the screen by their walk (M6a), so a hero who runs ahead stops at
  the right edge. Fallen heroes are left out of both.
- **Rationale**: the midpoint keeps both in view as they spread; the hold guarantees the leftmost
  hero is never scrolled off even when the midpoint is far ahead. The existing never-left rule and
  the hero's own clamp do the rest.
- **Alternatives**: the rightmost hero (today) with a hold (drags the view toward the runner); a
  zooming camera (out of scope, and changes the fixed 1280×720 view).
- **Fallen heroes and the camera**: heroes fall only where enemies are, which is in locked
  encounters (and the boss), so the camera is locked while a hero lies down. A hero felled while
  travelling (only with debug spawns) is revived at the next clear, clamped back onto the screen.

## R7. Falling, getting back up, and the end of the run

- **Decision**:
  - `Hero::take_hit` on `Killed`: the hero enters `Dead` as today and calls
    `Run.hero_fell(player)` instead of `end_run()`; `Run` ends the run (Game Over) when every
    joined player is down.
  - A `Dead` hero is already ignored by enemies (`alive` false), takes no hits and collects nothing.
    The body fades to the tuned `look.fallen_hero_alpha` once the fall clip ends.
  - `Stage` revives, on every encounter clear (`waves_finished` while locked), every joined hero
    that is `Dead`: `Hero::revive(share)` sets health to `share × max` (at least 1), clears the
    mode to `Free`, keeps magic, starts the usual invulnerability, clamps the hero onto the screen,
    emits `revived`, and calls `Run.hero_revived(player)`. The boss encounter has no revive (its
    clear ends the stage).
  - The hero animator plays the fall clip backwards on `revived` (getting up), no new clip.
- **Rationale**: the spec's rule; Ashen Stand and one-player stages end exactly as before, because
  "every joined hero down" is the one hero down.
- **Alternatives**: reviving after a timer (not the spec); the partner reviving by touch (out of
  scope).

## R8. Targets with two heroes

- **Decision**: a pure `pick_target(current, candidates, margin) -> Option<Id>` shared by `Enemy`
  and `Boss`: the nearest living candidate, except that the current target (if still living) is
  kept unless another is nearer by more than `margin` pixels (`crowd.target_switch_margin`).
  Enemies keep `target: Option<InstanceId>` and use it every tick. The boss re-picks only when it
  enters `Deciding` and `ChargeAlign` (the planning notes), or if its held target falls; the Charge
  aligns with that target's depth.
- **Rationale**: the spec's anti-twitch edge case and SC-005; the boss's held target keeps a
  warning honest (it never re-aims mid-wind-up at the other hero).
- **Alternatives**: nearest every tick (today; twitches between equidistant heroes); fixed target
  per enemy (ignores a nearer hero for good).

## R9. Two players, more enemies

- **Decision**: a `coop` section (clarified: more enemies, not tougher ones):
  `extra_grunts_per_wave`, `extra_brutes_every_n_waves` (0: never; n: one extra brute on every nth
  wave of an encounter), `extra_attack_tokens`, `boss_health_multiplier` (≥ 1), plus
  `revive_health_share` (R7). No enemy health or damage multiplier.
  - `WaveDirector` reads `Run.joined_count()` when a wave starts and adds the extras to that wave's
    `WaveSpec` (pure `scaled_wave(spec, wave_index, players, coop)`); a join mid-wave changes the
    next wave, not the current one.
  - The token capacity is `max_attack_tokens + extra_attack_tokens` while two players are joined.
  - `Stage::spawn_boss` sets the boss's health scale (`boss_health_multiplier` with two joined,
    else 1) once, at spawn; the boss multiplies its tuned max health by it.
- **Rationale**: each lever is one number; one-player play is untouched (extras multiplied by
  zero).
- **Alternatives**: an enemy health multiplier (the planning notes; rejected by the
  clarification); scaling the whole encounter list in the data (two lists to keep in step).

## R10. The spell's freeze with two heroes

- **Decision**: since M4b, a cast freeze already stops every hero except the caster. The change:
  a magic press made while a cast freeze runs is dropped, not kept (the press is still kept through
  an impact freeze, as M4b decided). Both pressing on the same frame: player 1 steps first (R5) and
  starts the freeze; player 2's press is then dropped.
- **Rationale**: FR-012 and SC-007: a cast during a freeze does nothing and spends no magic; today
  the kept press would cast the instant the freeze ends.
- **Alternatives**: queueing the second cast (the spec says it does nothing).

## R11. Credit, potions and friendly fire

- **Decision**:
  - `Hit<T>` gains `by: Option<PlayerId>` (a hero's blow: its player; an enemy's: `None`).
  - `SpellTarget::take_spell(damage, from_x, caster: PlayerId)`.
  - `Enemy` and `Boss` keep `last_hit_by`; their death credits that player with `Run.add_kill`
    (points and kill); with no credited player (none today), the kill counts for nobody.
  - Potions: each hero collects in its own step, in tree order (R5), so on a tie the lower index
    takes it; a potion that would do nothing for one hero stays for the other (M4b's rule).
  - Friendly fire: `resolve_attack` already only hits the other team, and the spell only hits
    enemies and dummies; a check script confirms it.
- **Rationale**: the spec's credit rule (FR-013) with the smallest change to the shared structs.
- **Alternatives**: crediting from the attack's source node (a lookup on every death); splitting
  points between players (not the spec).

## R12. Telling heroes apart

- **Decision**: `look.players` is a list of `MAX_PLAYERS` entries `{ "rim_color", "weapon_tint" }`
  (player 1's rim is M5a's `hero_rim_color`, which moves here). `hero_body.gd` reads its player's
  rim each frame (as it reads the rim today) and tints the axe pieces by `weapon_tint`. Player 2's
  defaults: a cold blue rim and a steel-blue axe tint.
- **Rationale**: a hero that joins mid-run reads its colours itself; F5 retunes both live.
- **Alternatives**: `LookApplier` pushing colours (the planning notes; misses heroes spawned after
  its last apply, Complexity Tracking).

## R13. HUD, end screens, overlay and cheats

- **Decision**:
  - `Stage::hero(player) -> Option<Gd<Hero>>` (`#[func]`) finds a joined player's hero.
  - The existing HUD pieces (`health_bar.gd`, `magic_meter.gd`, `score_label.gd`,
    `kills_label.gd`) gain an exported `player_index` and read their hero through the stage (or
    their exported hero in Ashen Stand) and their values through `Run.player_score(i)` and
    `player_kills(i)`.
  - Player 2's panel mirrors player 1's at the top right; `ui/join_prompt.gd` shows "P2: press
    Numpad 1 or a gamepad's A to join" while `Run.is_joined(2)` is false.
  - The end screens list each joined player's score and kills, the total, and the best for the
    run's kind.
  - The overlay adds a line per joined hero (position, health, magic) labelled by player; F4 and F9
    refill every joined hero; F10 and F11 move every joined hero (the living and the fallen) with
    the camera.
- **Rationale**: presentation reading Rust, holding no state; one panel script for both players.
- **Alternatives**: a second set of player-2 scripts (duplication).

## R14. Testing

- **`cargo test`** (pure rules): `PlayerId` rejects 0 and 3; the pad-claim rule (no pads, one pad
  claimed by attack or another button before and after the join, two pads, a third pad ignored,
  re-plugged pad); joining refused at Game Over and while frozen (the stage's pure join check);
  camera midpoint ignores fallen heroes, the hold keeps the leftmost on screen and the camera never
  moves left; heroes inside the screen bounds; Game Over only when every joined hero is down;
  revive restores the tuned share (at least 1); kill credit per player, spell kills to the caster;
  a magic press during a cast freeze is dropped; scaling uses the joined count at wave start (and
  adds nothing for one player); target hysteresis; potion tie by step order; joined players and
  pads survive restart while stats reset; two bests by run kind; the new tuning fields' checks.
- **Check scripts** (windowed, as in M6b): join at the start, while travelling and while locked;
  input separation for every diagonal-plus-button combination via the actions, and with synthetic
  pad events; camera with one hero standing; friendly fire (50 blows, 5 casts); revive; Game Over
  only when both are down; scaling counts; the second cast; credit totals; restart keeps both.
- **Owner**: keyboard rollover on the real keyboard; a real gamepad each; the two-person playtest;
  60 fps on the UHD 630.

## R15. One-player play stays as it was

- **Decision**: with only player 1 joined, every new rule reduces to M6b's: the midpoint of one
  hero is that hero; the hold is behind the camera's target; extras are zero; the boss scale is 1;
  `hero_fell` ends the run at once; the best is the one-player best. The M6b, M6a and arena check
  scripts run unchanged apart from player 1's keys (they press actions, not keys).
- **Rationale**: FR-020.

## R16. Size and split point

- **Estimate**: about three to four sessions: (1) identity, roster, keys and pads; (2) joining,
  camera, fall and revive; (3) scaling, targets, freeze, credit; (4) HUD, end screens, overlay,
  checks and the playtest.
- **Split point if it grows**: pads (R4) can move to a follow-up with keyboard co-op complete
  without them; the spec's gamepad checks would move with it, which needs the owner's agreement.

## Found while implementing

- **The overlay's line order.** M6a's stage check reads the overlay's last two lines as the stage's;
  the new per-player lines are added before them, so the older check keeps working unchanged.
- **Typed reads from autoloads.** GDScript cannot infer a type from a `Tuning` call that returns
  through the autoload, so `hero_body.gd` types its colours explicitly (`var rim: Color = ...`).
- **A boss's target and its own doc comment.** Inserting `retargets_on_entry` above `back_off_x`
  first stole that function's doc comment (the slip M6b also met); the comment was moved back.
- **Felling one hero in a check.** A tuning reload lowers current health to a smaller maximum but
  never heals, so the check scripts take both heroes to 1 point by lowering `hero.max_health` for two
  ticks and restoring it, then refill whichever hero should stay up.
- **Check-script timing.** The second `p2_attack` press of the join check starts a swing that holds
  player 2 still for a moment; the input-separation check waits it out. The travelling-join check
  walks only until the camera has scrolled, since four seconds reached encounter 1's lock. A grunt
  mid-wind-up at player 1 stands still before it turns to player 2; the turn check waits two seconds
  and measures the gap instead of the first frames' movement.
- **Not changed: `game_over.gd`.** It serves only Ashen Stand, which stays one-player; the stage's
  end screen (`end_screen.gd`) carries the per-player lines.
- **Potions with two heroes** needed no code change: each hero collects in its own step, player 1
  steps first (it is earlier in `World`), and a potion that would do nothing for a full hero stays
  for the other (`check_m7_potions.gd`).
- **An unexplained batch in the fight check.** In one batch of five consecutive runs, M6b's fight
  check went wrong in phase B, where the hero only stands or steps aside: the boss lost health and
  fell (or a run stalled until its timeout), and some stood-in attacks missed. Only a hero's blow or
  spell can lower the boss's health, and phase B presses neither. Every run before and after was
  clean (nine full runs at 26 of 26, four phase-B probes with no damage to the boss). The windowed
  check runs take the keyboard focus, so an outside key press is the likeliest cause, but this was
  not confirmed; the owner's sitting should watch the boss fight for it.
- **Frame rate (T053), passed by the owner on 2026-12-10**: two heroes in encounter 3 with the
  two-player extras and a cast, 60 s with F1 open, held 60 fps on the UHD 630 with V-Sync on.
- **Two-person playtest (T055), passed by the owner on 2026-12-10**: the stage played together
  from the start: both players wanted another run on the first pass, so no retuning; the
  `coop` values stand as shipped.
