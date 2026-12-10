# Contract: tuning data for M7

`godot/data/tuning.json` gains a `coop` section, a `look.players` list, `look.fallen_hero_alpha`
and `crowd.target_switch_margin`; `look.hero_rim_color` moves into `look.players`. One file, one
loader, the M2a all-or-nothing F5 reload. No other value changes, so one-player play is as in M6b.
Field paths in messages follow the nesting (`coop.boss_health_multiplier`,
`look.players[1].rim_color`).

Starting values (the owner retunes them in the two-person playtest):

```json
{
  "coop": {
    "extra_grunts_per_wave": 1,
    "extra_brutes_every_n_waves": 2,
    "extra_attack_tokens": 1,
    "boss_health_multiplier": 1.5,
    "revive_health_share": 0.5
  },
  "crowd": {
    "target_switch_margin": 48
  },
  "look": {
    "players": [
      { "rim_color": "#efe6d2", "weapon_tint": "#efe6d2" },
      { "rim_color": "#7fb8ff", "weapon_tint": "#a9c8e8" }
    ],
    "fallen_hero_alpha": 0.4
  }
}
```

(`crowd` and `look` show only their new keys; their other keys are unchanged.)

## Checks (a bad value is rejected with its field named; the previous values stay)

| Field | Rule |
| --- | --- |
| `coop.extra_grunts_per_wave` | integer, 0 or more |
| `coop.extra_brutes_every_n_waves` | integer, 0 (never) or more |
| `coop.extra_attack_tokens` | integer, 0 or more |
| `coop.boss_health_multiplier` | number, 1 or more |
| `coop.revive_health_share` | number, more than 0 and at most 1 |
| `crowd.target_switch_margin` | number, 0 or more |
| `look.players` | a list of exactly `MAX_PLAYERS` (2) entries |
| `look.players[i].rim_color`, `.weapon_tint` | `#rrggbb` colours, as the other look colours |
| `look.fallen_hero_alpha` | number, more than 0 and at most 1 |
| `look.hero_rim_color` | no longer read; a file that still has it is accepted (unknown keys are ignored, as today) |

## When each value applies

| Value | Applies |
| --- | --- |
| `extra_grunts_per_wave`, `extra_brutes_every_n_waves` | From the next wave that starts |
| `extra_attack_tokens` | From the next tick |
| `boss_health_multiplier` | From the next boss spawn |
| `revive_health_share` | At the next revive |
| `target_switch_margin` | From the next tick |
| `look.players`, `fallen_hero_alpha` | From the next frame |
