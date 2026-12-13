# Contract: tuning data for M9a

Only the `look` section changes. Every other section keeps its M8 contract, so the M8 file loads
and plays the same.

## Shape

```json
"look": {
  "hero_world_rim": 0,
  "players": [
    { "rim_color": "#efe6d2", "weapon_tint": "#efe6d2",
      "tint_color": "#ffffff", "tint_strength": 0 },
    { "rim_color": "#7fb8ff", "weapon_tint": "#a9c8e8",
      "tint_color": "#5a8fd8", "tint_strength": 0.8 }
  ]
}
```

| Field | Meaning |
| --- | --- |
| `look.hero_world_rim` | Width in pixels of the hero's world-space rim (the M5a-style copies, in the player's rim colours); 0 hides it. Optional, default 0. |
| `look.players[i].tint_color` | The colour that player's hero's masked areas (cloth, fur trim, painted rim light) move to. Optional, default white. |
| `look.players[i].tint_strength` | How far they move, 0 to 1; 0 leaves the painting as painted. Optional, default 0. |

## Checks (a bad value is rejected with its field named; the previous values stay)

| Field | Rule |
| --- | --- |
| `look.hero_world_rim` | number, 0 or more |
| `look.players[i].tint_color` | a colour string, as `rim_color` |
| `look.players[i].tint_strength` | number, 0 to 1 |

The values above (player 2's blue and 0.8) are starting values, retuned by eye with F5.
