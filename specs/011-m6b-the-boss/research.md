# Research: M6b The Boss

Decisions for the plan, each with what was chosen, why, and what was rejected. Every item was
checked against the M6a code on `main` (`e8ead13`).

## R1. The boss is its own class, `Boss`

**Decision.** A new Rust class `Boss` (`#[class(base = Node2D)]`), origin at its feet, added to the
Y-sorted `World` and to the enemies' group (`team_enemies`). It composes the shared rules
(`Health`, `AttackTimer` and `AttackSpec`, `Knockback`, `resolve_attack`, `Countdown`) and copies
nothing from `Enemy`.

**Rationale.** The grunt and brute differ only in numbers (`EnemyKind`, one table of values); the
boss differs in behaviour: thirteen modes, three attacks with their own geometry, phases, armour
and a summon. Folding that into `Enemy` would put a boss branch into nearly every one of its
methods and its mode enum. Recorded in the plan's Complexity Tracking.

**Alternatives.** A third `EnemyKind::Boss`: every `EnemyMode` match would gain arms that are
meaningless for grunts, and the boss's modes would leak into the crowd rules. A GDScript boss:
breaks the Rust/GDScript split (decisions and timing are rules).

## R2. Where the code lists fighter classes

**Found.** Three places name each fighter class explicitly and must learn about `Boss`:

- `fighters.rs`: `FighterRef { Hero, Enemy, Dummy }`, used by the hero's swing
  (`FighterRef::in_team(…, Enemies)`) to find targets and apply hits. It gains `Boss`, so the
  hero's blows land on the boss through the shared `resolve_attack` with no special case.
- `world/screen_shake.gd` connects to `was_hit` of `Hero`, `Enemy` and `TrainingDummy`; it gains
  `Boss`.
- `debug/debug_hitboxes.gd` outlines `TrainingDummy` and `Enemy`; it gains `Boss` (hurtbox, and
  the Cleave's box or the Charge's body box while active).

Every match on `FighterRef` is exhaustive, so the compiler finds any place missed.

## R3. Modes and the attack choice

**Decision.**

```rust
enum BossMode {
    Entering, Deciding(Countdown), Approaching,
    Cleave(Attack), ChargeBackOff, ChargeAlign, ChargeWindUp(Countdown), Charging(ChargeRun),
    ChargeStunned(Countdown), Summon(Countdown), Stunned(Countdown), PhaseShift(Countdown),
    Dying(Countdown),
}
enum BossPhase { One, Two }
```

`Deciding` is the pause between attacks (a countdown drawn from the phase's pause range with Run's
RNG). When it ends, a pure function picks the next attack (clarification Q3, FR-006a):

- target within `close_range` (horizontal distance): `Approaching` (walk to Cleave range), always;
- otherwise a roll against the phase's `cleave_weight` and `charge_weight`: Charge, or
  `Approaching` then Cleave;
- `max_repeat` applies to that roll: after `max_repeat` Charges in a row the roll gives Cleave, and
  the reverse. It does not apply at close range, where Cleave is the only answer (SC-005: "within
  close range the boss Cleaves every time"). The planning notes' "never the same attack more than
  max_repeat times" is kept for the far-range roll, where the choice exists.

`Approaching` walks toward the target (horizontal and vertical speeds from tuning) and starts the
Cleave once the target is within the Cleave's reach and the lane's depth tolerance. An approach that has
not reached the target within `approach_max_time` ends in a new far-range choice, so a hero who
keeps backing away still meets a Charge.

The roll is passed in as a number, so the rule is tested with fixed rolls; the node draws it from
Run's generator, as potion drops do.

**Alternatives.** A behaviour tree or a separate "brain" object: one choice function over one enum
covers three attacks.

## R4. The Charge

**Decision.** Pure geometry functions, tested without the engine:

- `ChargeBackOff`: walk to the edge of the locked screen **farther from the target** (its own
  side; spec), at `charge.back_off_speed`, kept inside the view span.
- `ChargeAlign`: move in depth to the target's depth at `charge.align_speed`; ends when aligned (or
  after `charge.align_max_time`, so it never stalls; tuned like every timing, Principle IV).
- `ChargeWindUp`: the depth and the direction are **locked** at its start; rim flare and lean;
  lasts `charge.wind_up_time`.
- `Charging`: runs along the locked depth at `charge.speed` toward the far edge; never turns, never
  changes depth; stops at the view span's far edge (by its half width).
- While charging, the boss's body box is its attack box (`charge.damage`, `charge.knockback_*`),
  resolved each tick with the shared `resolve_attack`; a per-charge hit set means each target is hit
  once. Knockback pushes along the charge's direction.
- `ChargeStunned`: `charge.stun_time` open to full hits (not armoured).

**Fairness rule (FR-005, SC-003).** The loader checks
`charge.wind_up_time ≥ lane.depth_tolerance / hero.vertical_speed + charge.reaction_margin`, so the
warning always leaves the time to step out of the charge's depth band plus a tuned margin.

## R5. Armour and the stagger guard

**Decision.** A pure `is_armoured(mode)`: true in `Cleave`, `ChargeBackOff`, `ChargeAlign`,
`ChargeWindUp`, `Charging`, `Summon` and `PhaseShift`. A hit while armoured does damage and plays the hit effects (`was_hit`, flash,
freeze, shake) but no stun and no knockback.

A hit in `Deciding`, `Approaching` or `ChargeStunned` staggers
(`Stunned` for `stun_time`, knockback reduced by `knockback_resistance`) **unless the stagger guard
is up**. The guard (clarification Q1, FR-006) starts when a stagger ends and lasts
`stagger_guard_time`: while it is up, hits do damage and effects only. After a stagger the boss goes
back to `Deciding` with the pause it had left, so it attacks on schedule. Hits in `Entering` and
`Dying` do nothing (not targetable). The whole Charge, from backing off to the end of the run,
is one attack and is armoured (FR-006: hits never interrupt an attack); its punish window is
`ChargeStunned` at the far edge.

The planning notes did not include the guard; it comes from the spec's clarification.

## R6. The spell: a `SpellTarget` trait

**Found.** The spell (`Hero::impact`) walks `World`'s children and calls `Enemy::take_spell(damage,
from_x)` or `TrainingDummy::take_spell(from_x)`, each with its own cast.

**Decision.** A small trait in `magic.rs`:

```rust
pub trait SpellTarget {
    /// Takes the spell's `damage` cast from `from_x`, if its feet are on screen and it can be hit.
    fn take_spell(&mut self, damage: f32, from_x: f32);
}
```

implemented by `Enemy` (as now: damage, knocked down), `TrainingDummy` (as now: slides) and `Boss`
(damage only, never knocked down, armour irrelevant; nothing while `Entering` or
`Dying`, as it cannot be hit then). One helper turns a node into the right `Gd`
and calls the trait, so the spell's loop has no per-class branch. The dummy is included (the notes
named only Enemy and Boss) because it is the third thing the spell hits today.

## R7. Phases

**Decision.** `BossPhase::{One, Two}`. When a hit brings health to `phase_threshold × max_health` or
below while in phase One, a `phase_pending` flag is set; the switch happens at the next
non-armoured moment (when the current attack ends, or at once if not attacking): `PhaseShift`
(armoured, `phase_shift_time`), then `Summon` (armoured, `summon_time`, `summon_count` grunts), then
`Deciding` with phase Two's values. It happens once; a hit that kills crosses no phase. Pure and
tested.

## R8. Turns: reserving the attack tokens

**Found.** `AttackTokens` grants free tokens each tick; a grunt with a token walks in and swings.
Blocking new grants is not enough for SC-006 ("summoned grunts start 0 attacks while the boss is
mid-attack"): a grunt granted a turn a moment before the boss starts would still walk in and swing.

**Decision.**

- `AttackTokens` gains `reserve(owner)` and `release(owner)`: while a reservation exists, `grant`
  gives nothing (pure, tested).
- The director also **takes back the turns of grunts not yet swinging** while the reservation is up:
  `Enemy` gains `revoke_turn()`, which sends an `Approaching` grunt back to its waiting spot
  (`Retreating`); a grunt already `Attacking` finishes its swing.
- The boss reserves when it enters an armoured attack mode and releases when it leaves it; it holds
  a `Gd<WaveDirector>` given by the `Stage` when it spawns. The boss steps before the director
  (the director's physics priority is later), so no one is bound twice.

This is a small change to grunt code (one method), recorded as a departure from the notes'
"without any change to grunt code".

## R9. Stage integration

**Decision.**

- `stage.encounters[i]` gains `"kind": "waves"` (default when absent) or `"boss"`. A boss encounter
  has no `waves`; at most one boss encounter, and only as the last (checked by the loader).
  `EncounterSpec` becomes `{ x, content: EncounterContent::{Waves(Vec<WaveSpec>), Boss} }`.
- When a boss encounter locks, the `Stage` instances its exported `boss_scene` just beyond the
  right edge at a middle lane depth, in `Entering`, and gives it the director; no waves run.
- The boss emits `boss_defeated` when it starts dying. The `Stage` then: frees every `Enemy` left
  (no points, as F8; clarification Q2), freezes play for `boss.beat_time` (HitStop), and when the
  boss's `Dying` ends (it frees itself after its fade), goes to `Finished` and calls
  `Run.clear_stage(boss_defeated = true)`.
- `RunRecord` keeps `boss_defeated`; `stage_cleared` gains it as a fifth argument, and the end
  screen shows "Ash Warlord defeated" when it is true.
- F11, `Stage.skip_to_boss()`: while travelling, marks every encounter before the boss as reached,
  then does what F10 does for the boss encounter. F10 keeps its meaning.

## R10. Presentation

**Decision.** `world/boss.tscn`: a `Boss` root with a `Body` silhouette (original horned crown,
long-bladed polearm, larger than the brute) built by a builder script, using M5a's silhouette
rules through `world/boss_body.gd` (a `silhouette.gd` subclass, like `enemy_body.gd`):

- rim flare during a warning, its strength from `Boss.telegraph()` (0 to 1, the warning's progress);
- a lean of the body toward the target, by the same value (`look.boss_lean_degrees`);
- phase two: a brighter rim (`look.boss_phase_two_rim_color`);
- `Dying`: sink and fade from `Boss.dying_progress()`.

HUD: `ui/boss_bar.gd` (a long bar at the bottom with "Ash Warlord", the shared Theme) and a banner
(`ui/boss_banner.gd`), both reading the boss the `Stage` reports (`Stage.boss()`). The darkening:
`ui/boss_mood.gd` raises the vignette's strength by `look.boss_dim` while a boss is alive, read each
frame (so F5 applies), lifted on its death. The name is a presentation constant, like the banner's
"Wave" text.

## R11. Tuning

**Decision.** A new `boss` section (contract: [tuning-data.md](contracts/tuning-data.md)), plus three
`look` keys (`boss_phase_two_rim_color`, `boss_lean_degrees`, `boss_dim`) and the encounter `kind`.
Every time > 0 except where 0 makes sense, weights ≥ 0 with at least one > 0 per phase, pause
min ≤ max, phase two's longest pause no longer than phase one's, `phase_threshold` in (0, 1), `max_repeat` ≥ 1, `summon_count` ≥ 0, and the Charge fairness
rule (R4). The arena loads the same file, so it must hold the `boss` section too.

## R12. Debug keys

F11 (`debug_skip_to_boss`, physical keycode 4194342) and F12 (`debug_boss_threshold`, 4194343),
handled by the debug overlay, absent from release builds like F1–F10. F12 calls
`Boss.set_health_near_threshold()`: health to one point above the threshold, in phase One only.

## R13. Tests

`cargo test`, pure, with fixed rolls: the attack choice (close range always Cleave; weights;
`max_repeat`; reach and depth for starting the Cleave); armour per mode; the stagger guard; the
phase switch once, deferred past an attack, skipped on a kill, followed by one Summon; the Charge
(farther edge, locked depth and direction, stops at the bound, one hit per target); the spell on
the boss (damage, no knockdown) and on enemies (knockdown as before); token reservation (no new
grants, current holders kept, revoke list); the encounter `kind` checks and the fairness rule;
`RunRecord`'s `boss_defeated`.

## R14. Milestone size

About three sessions: (1) rules: tuning, armour, choice, Charge, phases, tokens, spell trait, with
tests; (2) the boss node, scene, stage integration and HUD; (3) checks, frame rate and the owner's
fairness playtest with retuning. If the playtest needs many passes, retuning is the part to grow;
no new attacks.

## Found while implementing

- **The spell's helper lives in `hero.rs`.** The `SpellTarget` trait is in `magic.rs`, which has no
  Godot types; the helper that finds a node's class and strikes it (`cast_spell_on`) sits beside
  the spell in `hero.rs`, so `magic.rs` stays engine-free. The loop has no per-class branch.
- **The Summon's edges.** The director gained `spawn_from(kind, edge)`, a one-off spawn from a
  given edge; the Summon alternates left and right (analysis A2), instead of the random edge of
  F3/F7's one-offs.
- **Run's generator.** `RunTracker::roll()` gives the boss its pauses and choices, as potion drops
  already use the run's generator; the choice rule itself takes the roll as a number, so its tests
  use fixed rolls.
- **The charge's reaction margin is checked, not kept.** `boss.charge.reaction_margin` only enters
  the fairness rule on load; the checked values do not carry it (clippy flagged the unused
  getter).
- **A ceiling and the stagger.** A stagger keeps the pause the boss had left, so it attacks on
  schedule after its stun and guard (SC-004); a hit that crosses the threshold while not armoured
  starts the phase shift at once instead of a stagger.
- **The lean and the mirror.** The boss's body is mirrored to its facing, so the `Shape`'s lean is a
  positive turn either way (a facing factor would have leaned it backwards facing left).
- **Check scripts.** Phase D's spells once crossed the threshold early, and the following casts
  killed the two summoned grunts before phase E counted them; the check now keeps the boss above
  the threshold until phase E. A dedicated run with a 2000-health boss measured SC-004's 30 blows
  during attacks: none staggered or moved it. M6a's stage checks were adapted to a boss finale
  (spells bring the boss down where F8 cleared waves), and M6a's US3 check now faces the nearest
  enemy before swinging (one baseline run had scored no kills facing away).
- **A rebuild during a run.** An early `cargo build` replaced the library while the baseline suite
  was still running, so its last four arena checks loaded the new library before the tuning file had
  the `boss` section; their results were discarded and the suite was rerun in full at T047.
- **A freed boss read by the HUD (found in the owner's first launch).** The fallen boss frees
  itself a frame before the stage's physics tick forgets it, and the bar, banner and mood ask
  `Stage.boss()` every frame. The getter cloned the reference before checking it, and cloning a
  freed object panics under gdext's strict safeguards. It now checks first and clones only a live
  boss. The fight check's phase C also holds its swings while the boss attacks once it has three
  armoured hits, since its small health budget once went entirely to blows during one long attack
  and left no chance for a stagger.
