# Contract: tuning data for M8

`godot/data/tuning.json` gains a `beast` section and a `beast_riders` count in the stage's wave
entries; the third encounter's first wave brings one rider. One file, one loader, the M2a
all-or-nothing F5 reload. No other value changes, so play away from the beast is as in M7. Field
paths in messages follow the nesting (`beast.tail.wind_up_time`,
`stage.encounters[2].waves[0].beast_riders`).

Starting values (the owner retunes them in the playtest):

```json
{
  "beast": {
    "body_width": 200,
    "body_height": 150,
    "grunt_speeds": { "horizontal_speed": 170, "vertical_speed": 100 },
    "hero_speeds": { "horizontal_speed": 380, "vertical_speed": 220 },
    "tail": {
      "wind_up_time": 0.55,
      "active_time": 0.15,
      "recovery_time": 0.5,
      "reach": 150,
      "height": 90,
      "depth_tolerance": 24,
      "damage": 20,
      "knockback_distance": 120,
      "knockback_time": 0.3
    },
    "tail_by_hero": {
      "wind_up_time": 0.15,
      "active_time": 0.12,
      "recovery_time": 0.25,
      "damage": 25,
      "knockback_distance": 140,
      "knockback_time": 0.3
    },
    "mount_reach": 120,
    "mount_depth_tolerance": 30,
    "depth_offset": 2,
    "saddle_height": 70,
    "despawn_margin": 64,
    "bob_amount": 4
  },
  "stage": {
    "encounters": [
      "...",
      "...",
      { "x": 3200, "waves": [
        { "grunts": 4, "brutes": 0, "beast_riders": 1 },
        { "grunts": 3, "brutes": 1 },
        { "grunts": 4, "brutes": 1 }
      ] },
      "..."
    ]
  }
}
```

(`stage` shows only the changed wave; `beast_riders` may be left out of any wave entry, meaning
0.)

## Meaning

| Field | Meaning |
| --- | --- |
| `beast.body_width`, `body_height` | The beast's drawn size and the F2 outline; its half-width bounds a mounted rider (R8). No hurtbox. |
| `beast.grunt_speeds` | Walk speeds while a grunt rides it (and while the pair enters). |
| `beast.hero_speeds` | Walk speeds while a hero rides it ("moves faster"). |
| `beast.tail` | The sweep for both riders: reach from the beast's feet to each side, height, depth tolerance; its timing, damage and knockback are used when a grunt rides. |
| `beast.tail_by_hero` | The sweep's timing, damage and knockback when a hero rides (clarified). |
| `beast.mount_reach`, `mount_depth_tolerance` | How close a hero must be to mount (clarified): left-to-right from the beast's feet to the hero's feet, at most `mount_reach`; in depth, the feet at most `mount_depth_tolerance` apart. With the starting 200 px body and a reach of 120, a hero must stand within about 20 px of the beast's side. |
| `beast.depth_offset` | How far in front of the beast (in depth) the rider's feet sit, so the rider draws on top. |
| `beast.saddle_height` | How high the rider's drawing and drawn hurtbox are lifted. |
| `beast.despawn_margin` | How far past the left screen edge, beyond its half-width, an idle beast is freed. |
| `beast.bob_amount` | The bob's depth in pixels. |
| `…waves[i].beast_riders` | Grunts that enter riding a beast with that wave; each counts as one of the wave's enemies. |

## Checks (a bad value is rejected with its field named; the previous values stay)

| Field | Rule |
| --- | --- |
| `beast.body_width`, `body_height` | number, greater than 0 |
| `beast.grunt_speeds.*`, `hero_speeds.*` | number, greater than 0 |
| `beast.tail.wind_up_time` | number, greater than 0 and at least `enemies.grunt.attack.wind_up_time` |
| `beast.tail.active_time`, `recovery_time`, `reach`, `height`, `depth_tolerance` | number, greater than 0 |
| `beast.tail_by_hero.wind_up_time` | number, 0 or more (no grunt floor) |
| `beast.tail_by_hero.active_time`, `recovery_time` | number, greater than 0 |
| `beast.tail.damage`, `tail_by_hero.damage` | number, greater than 0 (the shared attack rule) |
| `beast.tail.knockback_distance`, `tail_by_hero.knockback_distance` | number, 0 or more |
| `beast.tail.knockback_time`, `tail_by_hero.knockback_time` | number, 0 or more; greater than 0 whenever its knockback distance is |
| `beast.mount_reach`, `mount_depth_tolerance` | number, greater than 0 |
| `beast.depth_offset`, `saddle_height`, `despawn_margin`, `bob_amount` | number, 0 or more |
| `stage.encounters[i].waves[j].beast_riders` | integer, 0 or more; may be absent (0) |

## When a reload applies

- The sweep's values: from the next sweep. The mount reach and depth: at the next press.
- Speeds, the offsets, the saddle height, the bob and the drawn size: at once.
- `beast_riders`: from the next wave the stage starts.
