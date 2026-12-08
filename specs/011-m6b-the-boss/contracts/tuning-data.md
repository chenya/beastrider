# Contract: tuning data for M6b

`godot/data/tuning.json` gains a `boss` section, three `look` keys and an optional `kind` on stage
encounters. One file, one loader, the M2a all-or-nothing F5 reload. No other value changes. Field
paths in messages follow the nesting (`boss.charge.wind_up_time`, `boss.phase_two.charge_weight`).

Starting values (the owner retunes them in the fairness playtest):

```json
{
  "boss": {
    "max_health": 400,
    "hurtbox_width": 110,
    "hurtbox_height": 230,
    "horizontal_speed": 110,
    "vertical_speed": 70,
    "entry_speed": 90,
    "knockback_resistance": 0.7,
    "points": 500,
    "close_range": 220,
    "approach_max_time": 3.0,
    "phase_threshold": 0.5,
    "max_repeat": 2,
    "stun_time": 0.5,
    "stagger_guard_time": 1.5,
    "phase_shift_time": 0.8,
    "summon_time": 1.0,
    "summon_count": 2,
    "death_time": 1.2,
    "beat_time": 0.6,
    "cleave": {
      "wind_up_time": 1.0, "active_time": 0.15, "recovery_time": 0.7,
      "reach": 150, "height": 120, "damage": 30,
      "knockback_distance": 140, "knockback_time": 0.3
    },
    "charge": {
      "back_off_speed": 220, "align_speed": 140, "align_max_time": 1.0, "wind_up_time": 0.8, "reaction_margin": 0.4,
      "speed": 900, "damage": 35, "knockback_distance": 160, "knockback_time": 0.3,
      "stun_time": 1.4
    },
    "phase_one": { "cleave_weight": 3, "charge_weight": 1, "pause_min": 1.2, "pause_max": 2.0 },
    "phase_two": { "cleave_weight": 2, "charge_weight": 2, "pause_min": 0.6, "pause_max": 1.2 }
  },
  "look": {
    "boss_phase_two_rim_color": "#ff7a3c",
    "boss_lean_degrees": 8,
    "boss_dim": 0.15
  },
  "stage": {
    "encounters": [
      "… the first three unchanged …",
      { "x": 4480, "kind": "boss" }
    ]
  }
}
```

## Rules

| Field | Valid |
| --- | --- |
| `max_health`, `hurtbox_width`, `hurtbox_height`, speeds, `entry_speed`, `close_range` | > 0 |
| `knockback_resistance` | 0 to 1 |
| `points` | whole, ≥ 1 |
| `phase_threshold` | > 0 and < 1 |
| `max_repeat` | whole, ≥ 1 |
| `summon_count` | whole, ≥ 0 |
| `stun_time`, `phase_shift_time`, `summon_time`, `death_time`, `beat_time`, `approach_max_time` | > 0 |
| `stagger_guard_time` | ≥ 0 (0 allows a stun-lock; the owner's choice) |
| `cleave.*` | as any fighter's `attack` object |
| `charge.back_off_speed`, `align_speed`, `align_max_time`, `speed`, `wind_up_time`, `stun_time` | > 0 |
| `charge.reaction_margin`, `damage`, `knockback_distance`, `knockback_time` | ≥ 0; knockback time > 0 while there is a distance |
| `charge.wind_up_time` | ≥ `lane.depth_tolerance / hero.vertical_speed + charge.reaction_margin` (the fairness rule) |
| `phase_one`, `phase_two`: `cleave_weight`, `charge_weight` | ≥ 0, not both 0 |
| `phase_*.pause_min`, `pause_max` | > 0, min ≤ max |
| `phase_two.pause_max` | ≤ `phase_one.pause_max` (phase two attacks more often, FR-007) |
| `look.boss_phase_two_rim_color` | `#rrggbb` |
| `look.boss_lean_degrees` | 0 to 45 |
| `look.boss_dim` | 0 to 1 |
| `stage.encounters[i].kind` | `"waves"` (default if absent) or `"boss"`; a boss has no `waves`; at most one boss, and only last |

A bad value rejects the whole reload with a message naming the field; the previous values stay.
The `boss` section is required (the arena loads it too, unused).

## Getters (`Tuning` autoload, for GDScript)

`boss_phase_two_rim_color()`, `boss_lean_degrees()`, `boss_dim()`; everything else is read in Rust
through `TuningValues::boss()`.
