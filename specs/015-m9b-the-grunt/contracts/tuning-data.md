# Contract: tuning data for M9b

Only the `look` section changes. Every other value stays exactly as in M9a.

```json
"look": {
  "telegraph_glow_color": "#ff8a3c",
  "telegraph_glow_strength": 1.5,
  "telegraph_glow_ramp": 0.22,
  "enemy_world_rim": 0
}
```

| Field | Meaning | Rule |
| --- | --- | --- |
| `telegraph_glow_color` | The colour added over the striking arm and weapon. Required. | a colour string, `#rrggbb` |
| `telegraph_glow_strength` | How strongly it is added; 0 turns it off, above 1 also lights the darkest paint. Required. | number, 0 or more |
| `telegraph_glow_ramp` | The share of the wind-up it takes to reach full strength; 0 is at once. Required. | number, 0 to 1 |
| `enemy_world_rim` | Width in pixels of a painted enemy's world-space rim; 0 hides it. Optional, default 0, as `hero_world_rim`. | number, 0 or more |

- A bad or missing value is rejected with its field named and the previous values stay (the existing
  all-or-nothing reload).
- `Tuning` gains a getter per value, with the same names.
- The silhouette enemies' `enemy_rim_color`, `windup_rim_color` and `windup_rim_width` stay and still
  drive the brute, the Warlord and the beast.

The values above are starting points, retuned by eye with F5.
