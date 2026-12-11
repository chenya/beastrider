# Research: M8 Beasts

Decisions for the plan, each with its reason and the alternatives weighed. Three points in the
planning notes disagreed with the clarified spec (the sweep's damage sets, an F2 body box, screen
clamping); they were put to the owner at planning time, and the plan follows the answers: the
spec's two damage sets, the body drawn under F2 as a neutral outline (the spec reworded to
match), and the whole beast kept on screen.

## R1. The beast

- **Decision**: a new Rust class `Beast` (`Node2D`) in `beast.rs`, origin at its feet, added to
  the Y-sorted `World` like every fighter and to the group `BEASTS_GROUP = "beasts"` (a Rust
  constant). It never joins `team_players` or `team_enemies`, so `FighterRef::in_team`, spells
  and potions never see it, and it implements neither `take_hit` nor `SpellTarget`.
  - `state: BeastState { Idle, Ridden(Rider) }`, `Rider { Enemy(InstanceId), Player(PlayerId) }`;
    every use an exhaustive `match`.
  - `enemy_thrown: bool`: set when an enemy rider comes off; from then on no enemy is ever given
    the beast. Nothing clears it in the run (the restart reloads the scene).
  - `facing: Facing` and `velocity: Vector2`, both written by its rider, read for drawing.
  - Rust-side methods for riders: `is_idle()`, `take_rider(Rider) -> bool` (only when idle, and
    for an enemy only if `!enemy_thrown`), `throw_rider()` (idle; sets `enemy_thrown` if the rider
    was an enemy), `carry(position, facing, velocity)`.
- **Rationale**: the beast outlives its riders and must be found by any hero, so it is its own
  node; staying out of both teams makes "nothing can hurt it" true by construction instead of by
  a check in every attack (FR-005).
- **Alternatives**: the beast as a child of its rider (it would vanish or jump with a knocked-off
  rider); a third team (every team match would gain a case for something that is never a target);
  the beast with health and an "invulnerable" flag (dead code that the spec forbids using).

## R2. Riding without reparenting

- **Decision**: `Hero` and `Enemy` gain `mount: Option<InstanceId>` beside their mode. While it
  is `Some`:
  - the rider reads its own input (hero) or AI (grunt) as usual, but moves with the beast's
    ridden speeds (`beast.grunt_speeds` or `beast.hero_speeds`) and limits widened to the beast
    (R8);
  - after moving, it calls `beast.carry(beast_feet, facing, velocity)` with
    `beast_feet = rider_feet − (0, depth_offset)`: the beast's feet sit `depth_offset` pixels
    behind the rider's in depth, so Y-sort draws the rider on top, and the rider's feet are what
    targeting, the camera and potions already use;
  - the rider's drawing is lifted by `saddle_height` (GDScript reads `mount_lift()` from Rust);
    its hurtbox as drawn by F2 is lifted the same way; the hit rules compare left-right overlap
    and feet depth only, so the lift changes no hit.

  The invariant "mounted implies a mode that can ride" is kept by the knock-off (R5): a hero
  rides only in `Free`, `Attacking` (the sweep) or `Casting`; a grunt only while entering,
  waiting, retreating, approaching or in its sweep. Stun, knock-down, falling and dying always
  clear the mount first.
- **Rationale**: one field beside the mode means riding needs no new modes and every existing
  mode keeps its meaning (planning notes). The rider driving the beast keeps one owner for the
  pair's movement, so the beast never lags a tick behind or fights its rider.
- **Alternatives**: reparenting the rider under the beast (breaks Y-sort by the rider's feet, the
  camera's hero lookup and every position the hero exposes); a `Riding(...)` mode in each enum
  (doubles attacking and casting); the beast moving itself and the rider following (two movers,
  one tick of lag).

## R3. The tail sweep

- **Decision**: the rider's attack while mounted. `Hero`'s `Swing` and `Enemy`'s `Attack` gain a
  `kind: SwingKind { Weapon, Tail }`, fixed at the start; a mounted press or turn starts a `Tail`
  swing with the beast's tail `AttackSpec` on the usual `AttackTimer`, so wind-up, active and
  recovery work as every attack does.
  - **Two-sided reach**: while active, the rider builds two `Attacker`s at the beast's feet, one
    facing right and one left, each with `half_width: 0` and the tail's `reach` (measured from the
    beast's feet) and the tail's `depth_tolerance`, and calls `resolve_attack` for each with the
    swing's single `hit_this_swing` list. A target in both boxes is hit once, pushed away from the
    beast on its own side. No new hit rule; one small helper `sweep_hits(...)` with tests.
  - **Damage sets** (clarified): the tail spec carries the grunt-ridden timing, damage and
    knockback; a hero rider replaces them with `beast.tail_by_hero` (wind-up, active and recovery
    times, damage, knockback distance and time). Reach, height and depth tolerance are shared.
    (The hero's own timing was added after the T021 playtest; see below.)
  - **Team and credit**: `team` is the rider's (`Players` or `Enemies`), `by` the rider's
    `PlayerId` or `None`, so a grunt's sweep hits heroes, a hero's sweep hits enemies, the boss
    and dummies, and kills go to the riding player (FR-007). Hit-stop as for any landed blow.
  - **Queued attacks**: a press during recovery queues the next swing as today; its kind comes
    from the mount when it starts, so a rider never swings the axe.
  - **A grunt rider's turn**: it approaches until the sweep's box reaches its target (the same
    `resolve_attack` probe it uses for its own blow), then winds up; the wind-up's rim flare is
    the beast's (R9). Its token cost is a grunt's.
- **Rationale**: reusing `AttackSpec`, `AttackTimer` and `resolve_attack` is acceptance check
  13; two attackers over one hit list gives "every target in its arc, once per sweep, on both
  sides" (FR-003) with the hit rule unchanged.
- **Alternatives**: a symmetric attack box in `combat.rs` (a second box shape every attack path
  would have to know about); the beast owning the sweep timer (the rider's mode would no longer
  say whether it is attacking, and the drawing would read two clocks).

## R4. Mounting and dismounting

- **Decision**: `p1_mount` (L) and `p2_mount` (KP 3) in the Input Map, built into
  `PlayerActions` with the others; `InputSetup` adds a claimed pad's `JOY_BUTTON_Y` to its
  player's mount action. A pad's first press of Y claims it like any non-attack button (M7).
  - One pure rule, `mount_check(...) -> MountCheck { Mount(beast), Dismount, Nothing }`, from:
    the hero's mode (`Free` only), whether it is mounted, whether play is running and unfrozen
    (no hit-stop, no cast freeze), and the candidate beasts (idle, `|dx| ≤ mount_reach` with `dx`
    between the beast's and the hero's feet, `|dy| ≤ mount_depth_tolerance`, nearest first). The
    clarified depth check uses its own `mount_depth_tolerance`, not the hit tolerance.
  - Ties: heroes step in player order (as for potions in M7), and the first `take_rider` makes
    the beast `Ridden`, so player 1 wins a same-frame press and player 2's press finds no idle
    beast (FR-010).
  - Mounting is immediate (spec assumption): the rider snaps to the beast's feet plus
    `depth_offset`.
  - Dismount: `dismount_x(beast_x, beast_half_width, hero_half_width, span)` puts the hero beside
    the beast on the side with more room on screen, clamped to the screen; depth unchanged inside
    the lane; the beast becomes `Idle`.
- **Rationale**: one rule with tests covers every "does nothing" case in the spec's edge list;
  player order already settles ties elsewhere.
- **Alternatives**: a mount radius (rejected by the clarification); a mount animation lock (not
  asked for; adds a vulnerable window).

## R5. Knock-offs

- **Decision**: in `Hero::take_hit` and `Enemy::take_hit` (and `Enemy::take_spell`), when the
  blow lands and the fighter is mounted: `throw_rider()` on the beast, clear `mount`, then the
  usual reaction (damage, the hit's knockback from the rider's position, stun or death,
  invulnerability for a hero). The rider starts on the beast, so the short slide leaves it beside
  the beast. A hero who is casting cannot be hit, so a cast never loses the beast. A grunt
  rider's death also throws it (the dying grunt is no rider).
- **Rationale**: one place per fighter catches every source of harm: enemy blows, the boss's
  Cleave and Charge, a hero's blow or sweep, a spell (FR-004, FR-009).
- **Alternatives**: the beast detecting hits on its rider (it would need a hurt group, against
  R1); a fixed landing spot beside the beast (ignores the blow's direction).

## R6. Enemy riders in the waves

- **Decision**: `WaveSpec` gains `beast_riders: u32` (default 0), read from the stage's wave
  entries (`"beast_riders": 1`); `spawn_queue` yields `Spawn { Enemy(EnemyKind), BeastRider }`,
  riders after the wave's first grunt. `WaveExtras` (M7) adds no riders. A `BeastRider` spawn
  instantiates a grunt and a beast (`WaveDirector.beast_scene`) just off the same edge at the same
  depth; the grunt takes the beast before entering the tree, so both enter together at the grunt
  ridden speed. The grunt counts in `total()` and `living` like any grunt; the beast is never in
  the enemies' list, so it neither holds a wave open nor counts towards a clear.
  Ashen Stand's endless waves have no riders (`composition` gives 0).
- **Rationale**: the stage data already says which waves bring what; the rider is a grunt in every
  rule that counts enemies, so the wave, tokens and clear need no beast case.
- **Alternatives**: a stage-level "beast at encounter N" (cannot say which wave); the beast
  spawning its own rider (two spawn paths for enemies).

## R7. Riderless beasts

- **Decision**: `Beast::physics_process`, while `Idle`: stand still; keep inside the current
  screen and the lane (the screen only moves while travelling, so this matters only for a beast
  thrown at the edge of a locked screen); and once
  `span.left_behind(x, half_width + despawn_margin)` (fully off the left), `queue_free()`. While
  `Ridden`, it does nothing itself; if its rider no longer exists (freed) it goes `Idle`. Frozen
  by hit-stop and cast freeze like everything.
- **Rationale**: the potion's despawn rule (M6a) already says "left behind"; the owner's answer
  at specify: a riderless beast never moves on its own.
- **Alternatives**: a timer (a beast vanishing while the heroes stand beside it).

## R8. Screen bounds while riding

- **Decision** (owner's answer at planning): while mounted, the rider's movement limits use the
  beast's half-width (`body_width / 2`) instead of its own on both sides, so the whole beast
  stays on screen; the lane limits keep the beast's feet inside the lane (`lane_top` to
  `lane_bottom − depth_offset` for the beast). The camera's midpoint and hold rules (M7) are
  unchanged; they read the heroes' positions as before.
- **Rationale**: FR-017 and the spec's edge case; the hero's half-width is the wrong size for a
  rider whose beast is three times as wide.
- **Alternatives**: the planning notes' unchanged clamping (half the beast off screen).

## R9. Presentation

- **Decision**:
  - `world/beast.tscn`: the `Beast` root; the M5b `Rims` and `Body` containers; Polygon2D pieces
    for the body, two legs, the head and a tail on its own pivot; built from simple shapes, the
    size set by `beast.body_width` and `body_height`, noticeably larger than a brute.
  - `world/beast_body.gd` (no state): the rim colour from the look data like every fighter; a bob
    whose speed follows the beast's `velocity()` and whose depth is `bob_amount` (a slow bob
    while idle); the tail pivot's angle scrubbed to `sweep_progress()` through wind-up, swing and
    recovery; the rim flare during the wind-up, as the enemies' wind-up flare in M5a; legs
    stepping with speed. The beast exposes, by reading its rider: `sweep_phase()`,
    `sweep_progress()`, `velocity()`, `facing_x()`, `is_idle()`.
  - `world/hero_animator.gd`: a `ride` clip (seated) while mounted and not sweeping or casting,
    and a `lean` clip scrubbed to the sweep's progress; `_available()` already falls back when a
    clip is missing, so the game runs before the clips exist.
  - `world/hero_body.gd` and `world/enemy_body.gd`: the rig lifted by `mount_lift()`; the M7
    player rim colour is untouched.
- **Rationale**: the M5b rig, containers and scrubbing already make the hero; the beast reuses
  every technique (Principle VI, check 13).
- **Alternatives**: an AnimationPlayer for the beast's walk (the bob and the scrubbed tail are
  enough for a creature that mostly stands, walks and swings).

## R10. Debug tools

- **Decision**:
  - F2 (`debug_hitboxes.gd`): for every rider in its sweep's active part, both halves of the
    sweep's box; every rider's hurtbox lifted as drawn; every beast's body as a thin outline in a
    neutral colour from the debug palette, never the hurtbox colour (owner's answer at planning).
    The beast exposes `body_rect()` for it.
  - Shift+F3: a new action `debug_spawn_beast` (F3 with Shift) calls
    `WaveDirector.spawn_beast_beside(hero)` with player 1's hero, placing an idle beast beside
    it, on the side with more room, inside the screen and the lane. `debug_spawn_grunt` is
    checked with exact matching, so Shift+F3 does not also send a grunt; F1 to F12 otherwise keep
    their actions.
  - The overlay adds, per joined hero, whether it is mounted, and a line per beast: idle or
    ridden by whom, and whether an enemy has been thrown from it.
- **Rationale**: Principle VIII: the cheat arrives with the beast; Godot matches an action without
  modifiers on Shift+F3 too, so without exact matching F3's behaviour would change.
- **Alternatives**: another function key (the spec names Shift+F3).

## R11. Tuning and validation

- **Decision**: the `beast` section and `beast_riders` per wave entry as in
  [contracts/tuning-data.md](contracts/tuning-data.md); checked on load and on F5, all or nothing,
  the field named on rejection. Rules: sizes, speeds, reaches and times positive; offsets and the
  despawn margin not negative; the tail's wind-up at least the grunt's wind-up (the telegraph
  must be at least as readable as a grunt's). Because the timing is shared (clarified), this rule
  also sets the fastest a hero's sweep can be; a faster hero sweep would need the owner to reopen
  that answer. `beast_riders` a whole number, not negative. A
  reload applies to the next sweep, the next mount check and the next spawn; a beast's drawn
  size follows at once.
- **Rationale**: Principle IV; the M2a reload rules.
- **Alternatives**: a separate beast data file (one format and one loader are the rule).

## R12. Testing

- **Decision**: `cargo test` covers, each in pure functions:
  - `mount_check`: allowed only when free, unmounted, unfrozen, in reach and depth, beast idle;
    nothing otherwise; dismount when mounted;
  - one rider per beast: `take_rider` refused while ridden; player order settles a tie;
  - `dismount_x` inside the screen at both edges, on the side with more room;
  - a hit on a mounted rider throws it and idles the beast, for a hero and for a grunt, from a
    blow and from a spell; a killed rider too;
  - `take_rider` refused to an enemy after `enemy_thrown`;
  - `sweep_hits`: both sides, each target once per sweep, team follows the rider, credit is the
    riding player's, damage set by kind of rider;
  - ridden speeds only while mounted; mounted limits use the beast's half-width;
  - casting while mounted keeps the mount;
  - `left_behind` with the beast's half-width and margin;
  - `spawn_queue` with riders: one rider counts once in the wave's total;
  - tuning: each new field's rule and rejection message.

  Windowed check scripts in the session scratchpad for the quickstart's scenarios; the M7, M6b,
  M6a and arena checks rerun.
- **Rationale**: the planning notes' list, plus the two-sided sweep and the bounds.

## R13. Size and split point

- **Decision**: three sessions: (1) `Beast`, mounting, riding, the sweep and knock-offs with
  Shift+F3 and a placeholder shape; (2) enemy riders in the waves, despawning, F2, the overlay
  and tuning; (3) the silhouette, bob, tail swing, ride and lean clips, the checks and the
  playtest. If it grows, the split is after session 1's riding works: M8a "ride the beast"
  (Shift+F3 beasts only) and M8b "the beast rider" (the encounter, the look).
- **Rationale**: Principle II.

## Found while implementing

- **The hero's sweep was too slow (T021, 2026-12-11).** With shared timing the hero's sweep took
  1.2 s (0.55 + 0.15 + 0.5) against the axe's 0.36 s, and the grunt's wind-up floor kept it from
  being retuned. The owner chose to give a hero rider its own timing in `tail_by_hero`, set to
  0.15 / 0.12 / 0.25 s (0.52 s); the grunt rider's sweep and its floor are unchanged. Owner's
  verdict on replaying: "much better".

- **A thrown rider lands clear of the beast.** Starting the blow's slide from the saddle left a
  thrown rider inside the beast's body (an 80 px slide from its centre, with half a body of 100 px).
  A pure rule, `thrown_x`, now puts a thrown rider (hero or grunt) beside the beast, clear of its
  body, on the side the blow pushes, or on the other side if that is off screen; the slide starts
  from there. This is the spec's "lands beside the beast" (FR-004, FR-009); R5 assumed the short
  slide would be enough.
- **Idle beasts are not clamped to the screen.** R7 said an idle beast stays inside the current
  screen; clamping it while the stage travels would drag a left-behind beast along and it could
  never despawn. An idle beast never moves (the owner's answer at specify), and a rider always
  keeps the whole beast on screen (R8), so an idle beast is always where a rider left it; only the
  left-behind rule acts on it.
- **The beast has no `was_hit`.** Its silhouette reuses the fighters' `Silhouette`, whose
  `HitFlash` base connected to every parent's `was_hit` signal; it now connects only if the parent
  has one, so the beast (which cannot be hit) never flashes.
- **The tail's damage must be above 0.** The contract allowed a damage of 0; the tail reuses the
  shared attack rule, which requires a damage above 0 and a knockback time above 0 whenever there
  is a knockback distance. The contract now says so.
- **One queue item, two nodes.** The wave queue's items became `Spawn { Enemy(kind), BeastRider }`;
  the director seats the grunt on the beast before either enters the tree, so the pair always
  enters together, and only the grunt is counted.
- **F3 and Shift+F3.** As planned, `debug_spawn_grunt` is now matched exactly; the US2 and US4
  checks confirm Shift+F3 sends no grunt and F3 sends no beast.
- **Skipping to an encounter in checks.** F10 does nothing while an encounter is locked, so the
  check scripts reach encounter 3 and the boss by alternating F10 with F8 until the encounter
  wanted is locked.
- **Check-script timing.** Grunts take turns and strike a rider while a check waits for them, so the
  checks read the "before" health before sending an enemy, count sweep hits on training dummies
  (which never strike back), and keep the one grunt used for kill credit beyond its own reach.
- **Baseline (T001).** The M7 checks `us1` to `us4` passed on M7's code at the start of the
  session. The baseline run was then broken off: a `cargo build` during it replaced the library
  that the remaining check runs loaded. The other baselines (`us5`, M6b, M6a, the arena suite) were
  not rerun on M7's code; they passed at M7's T052 on the same code. T037 reruns everything on M8's
  code. Building the library while windowed checks run is a mistake to avoid.
- **Frame rate on this machine.** A 30 s probe with two heroes in encounter 3 (its beast rider and
  the two-player extras), F1 open and a cast held 59–61 fps; the FPS label's low reading in the
  first second of a scene is its start-up average. The owner's measurement on the UHD 630 is T039.
  **T039 passed (2026-12-11)**: the owner's sitting on the UHD 630 held 60 fps.
- **Release export (T040, 2026-12-11).** Exported from `1ffb09a`; five timed starts ran cleanly.
  One of them printed "1 ObjectDB instance was leaked at exit" on its forced quit; the other four,
  one verbose, did not, so it looks like a quit-timing artifact, not confirmed. The owner passed
  the presses: Shift+F3 and F1–F12 do nothing, and the beast plays normally.
- **Playtest (T041, 2026-12-11).** One pass, solo and in co-op, on the tuning after T021's sweep
  retune (the hero rider's sweep at 0.52 s). The owner's verdict: passed; no further retune.
