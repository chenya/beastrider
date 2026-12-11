# Data Model: M8 Beasts

Rust holds every value below; GDScript only reads them. Tuning fields are in
[contracts/tuning-data.md](contracts/tuning-data.md); node interfaces in
[contracts/beast-nodes.md](contracts/beast-nodes.md).

## Beast (new, `beast.rs`)

| Field | Type | Meaning |
| --- | --- | --- |
| `state` | `BeastState` | `Idle` or `Ridden(Rider)`. |
| `enemy_thrown` | `bool` | An enemy rider has come off; no enemy is ever given the beast again. |
| `facing` | `Facing` | Written by its rider; kept while idle. |
| `velocity` | `Vector2` | The rider's last move, px/s; zero while idle. For the bob and legs. |

- **`BeastState`**: `Idle` | `Ridden(Rider)`.
- **`Rider`**: `Enemy(InstanceId)` | `Player(PlayerId)`.
- Not in `team_players` or `team_enemies`; in `beasts` (`BEASTS_GROUP`).

**Transitions**:

```text
spawned with a grunt ──► Ridden(Enemy) ──(blow, spell or death on the grunt)──► Idle, enemy_thrown
Shift+F3 ─────────────► Idle
Idle ──(hero mount_check = Mount)──► Ridden(Player)
Ridden(Player) ──(mount press: Dismount)──► Idle
Ridden(Player) ──(a hit lands on the hero)──► Idle
Ridden(_) ──(rider freed)──► Idle
Idle ──(fully off the left of the screen)──► freed
Idle ──(enemy)──► refused if enemy_thrown (and no enemy remounts in M8 anyway)
```

## Hero (changed)

| Field | Type | Change |
| --- | --- | --- |
| `mount` | `Option<InstanceId>` | New. The beast ridden; beside the mode. |
| `Swing.kind` | `SwingKind` | New. `Weapon` (the axe) or `Tail` (started while mounted). |
| `PlayerActions.mount` | `StringName` | New. `p{n}_mount`. |

- Mounted only in `Free`, `Attacking(Tail)` or `Casting`; every hit that lands clears it first.
- While mounted: speeds `beast.hero_speeds`, limits by the beast's half-width, the attack press
  starts a `Tail` swing, the beast is carried each tick.

## Enemy (changed)

| Field | Type | Change |
| --- | --- | --- |
| `mount` | `Option<InstanceId>` | New. Set only by the director at spawn. |
| `Attack.kind` | `SwingKind` | New. `Tail` while mounted. |

- Mounted only while entering, waiting, retreating, approaching or in its sweep; a blow, a spell
  or death clears it first and throws the beast.
- While mounted: speeds `beast.grunt_speeds`, the sweep instead of its blow, limits by the beast's
  half-width, the beast carried each tick.

## SwingKind (new, shared)

`Weapon` | `Tail`. Chooses the spec (the fighter's attack or the beast's tail), the reach shape
(one side, or both sides through `sweep_hits`) and, for a hero, the damage set.

## MountCheck (new, pure rule)

`Mount(InstanceId)` | `Dismount` | `Nothing`, from the hero's mode, its mount, the freeze state and
the idle beasts in reach (left-right within `mount_reach`, depth within `mount_depth_tolerance`,
nearest first).

## WaveSpec and the spawn queue (changed)

| Field | Type | Change |
| --- | --- | --- |
| `WaveSpec.beast_riders` | `u32` | New, default 0. Counted in `total()`. |
| queue item | `Spawn` | Was `EnemyKind`; now `Enemy(EnemyKind)` or `BeastRider`. |

- `WaveExtras` (two players) adds no riders; `composition` (Ashen Stand) gives none.

## Validation (on load and F5, all or nothing)

- `beast` sizes, speeds, `mount_reach`, `mount_depth_tolerance`, tail times, reach, height and
  depth tolerance: greater than 0.
- `depth_offset`, `saddle_height`, `despawn_margin`, `bob_amount`, damages and knockbacks: 0 or
  more.
- `tail.wind_up_time` ≥ `enemies.grunt.attack.wind_up_time`; `tail_by_hero.wind_up_time` 0 or
  more, its active and recovery times greater than 0.
- `beast_riders`: a whole number, 0 or more.
