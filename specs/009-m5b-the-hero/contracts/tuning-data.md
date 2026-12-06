# Contract: tuning data for M5b

`godot/data/tuning.json` gains one section, `animation`. One file, one loader on the rules side,
the M2a all-or-nothing F5 reload. Every other section, `look` included, is unchanged from M5a, and
no gameplay value changes. Field paths in messages follow the nesting, for example
`animation.stride_length`.

```json
{
  "animation": {
    "stride_length": 46,
    "breath_rate": 0.4,
    "blend_time": 0.08
  }
}
```

| Field | Unit | Valid | Meaning |
| --- | --- | --- | --- |
| `stride_length` | px | > 0 | How far the hero travels per step; the walk plays at speed ÷ `stride_length` steps per second |
| `breath_rate` | breaths per second | > 0 | How fast the idle breathing loops |
| `blend_time` | seconds | ≥ 0 | Smoothing from walking to standing only; starting to walk always cuts; 0 cuts both |

## Rules

- Each field must be present and a number. A missing field, a wrong type, a `stride_length` or
  `breath_rate` of 0 or less, or a negative `blend_time` rejects the whole reload with one message
  naming the field, in the loader's existing wording, for example: ``field
  `animation.stride_length` has invalid value 0 (must be a finite number > 0)``. The previous
  values stay in use. The checks reuse the loader's `positive` and `non_negative` rules.
- The section is required: a file without `animation` is rejected, as one without `look` is.

## Getters (`TuningStore`, the `Tuning` autoload)

| Getter | Returns | Before any valid load |
| --- | --- | --- |
| `stride_length()` | float | 0 |
| `breath_rate()` | float | 0 |
| `blend_time()` | float | 0 |

A caller treats 0 from the first two as "no tuning yet" and holds the current pose rather than
dividing by it.

## Timing

Read every frame by the animator, so a successful F5 shows on the next frame (SC-010). A swing,
stagger or cast already under way keeps the phase lengths it started with (M4b rule); its clip
follows `phase_progress`, so it never runs out of step.
