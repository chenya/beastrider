# Contract: tuning data for M6a

`godot/data/tuning.json` gains one section, `stage`. One file, one loader on the rules side, the
M2a all-or-nothing F5 reload. Every other section is unchanged from M5b, and no fight value
changes. The `waves` section stays: Ashen Stand's endless mode uses it, and the stage shares its
timing values (`spawn_interval`, `breather_time`, `banner_time`, `max_on_screen`) but not its
`list`, `extra_grunts_per_wave` or `brute_every_waves`. Field paths in messages follow the
nesting, for example `stage.encounters[2].x` or `stage.encounters[1].waves[0].grunts`.

Starting values (the owner tunes them by playing):

```json
{
  "stage": {
    "stage_length": 5760,
    "camera_lead": 560,
    "camera_smoothing": 6.0,
    "potion_despawn_margin": 64,
    "go_sign_distance": 320,
    "encounters": [
      { "x": 640,  "waves": [ { "grunts": 2, "brutes": 0 }, { "grunts": 3, "brutes": 0 } ] },
      { "x": 1920, "waves": [ { "grunts": 3, "brutes": 0 }, { "grunts": 3, "brutes": 1 } ] },
      { "x": 3200, "waves": [ { "grunts": 4, "brutes": 0 }, { "grunts": 3, "brutes": 1 }, { "grunts": 4, "brutes": 1 } ] },
      { "x": 4480, "waves": [ { "grunts": 4, "brutes": 1 }, { "grunts": 5, "brutes": 1 }, { "grunts": 4, "brutes": 2 } ] }
    ]
  }
}
```

| Field | Unit | Valid | Meaning |
| --- | --- | --- | --- |
| `stage_length` | px | ≥ screen width (1280) | The stage's width; the camera stops at `stage_length − 1280` |
| `camera_lead` | px | 0 to screen width | How far left of the rightmost player the camera's left edge aims; 560 keeps the hero a little left of centre |
| `camera_smoothing` | 1/s | > 0 | How fast the camera eases toward its target; higher is snappier |
| `potion_despawn_margin` | px | ≥ 0 | How far past the screen's left edge a potion or a training dummy goes before it is removed |
| `go_sign_distance` | px | > 0 | How far the camera moves past a cleared encounter before the GO sign hides |
| `encounters` | list | not empty | The encounters, left to right; the last is the final one |
| `encounters[i].x` | px | 0 to `stage_length − 1280`, strictly increasing | The camera's left edge while this encounter is locked |
| `encounters[i].waves` | list | not empty | The encounter's waves, in order |
| `encounters[i].waves[j].grunts`, `.brutes` | count | whole numbers ≥ 0, not both 0 | As `waves.list` |

## Rules

- Each field must be present and of the right type. A bad value rejects the whole reload with
  one message naming the field, in the loader's existing wording, for example: ``field
  `stage.encounters[2].x` has invalid value 3000 (must be greater than the previous encounter's x
  (3200))``. The previous values stay in use.
- The section is required: a file without `stage` is rejected, as one without `animation` is.
- A valid reload applies at once to the camera values, the potion margin and the GO distance, and
  to the encounters not yet reached; the locked or cleared ones keep their data (research R8).

## Getters (`TuningStore`, the `Tuning` autoload)

| Getter | Returns | Before any valid load |
| --- | --- | --- |
| `stage_length()` | float | 0 |
| `revision()` | int | 0; +1 on every successful load |

Rust reads the whole section through `TuningValues::stage()`; GDScript needs only
`stage_length()` (the ground).
