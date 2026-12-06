# Data Model: M5b The Hero

Nothing new is saved, and no rule changes. The model is the hero's state as the animation reads
it, the animation tuning, and the rig.

## Hero state (rules side, read-only)

| Value | Type | Meaning |
| --- | --- | --- |
| `state` | `HeroState` | `FREE` (0), `ATTACKING` (1), `HIT_STUN` (2), `CASTING` (3), `DEAD` (4) |
| `attack_phase` | `HeroAttackPhase` | `WIND_UP` (0), `ACTIVE` (1), `RECOVERY` (2); `WIND_UP` unless attacking |
| `phase_progress` | float, 0–1 | through the current swing phase, the hit-stun or the cast; 0 when free or dead |
| `velocity` | Vector2, px/s | the hero's own walk in the last step, after the lane clamp; zero otherwise |
| `facing_x` | float | −1 facing left, 1 facing right |
| `is_stunned_from_behind` | bool | the blow that started the hit-stun came from behind the hero; false otherwise |

**Rules** (all already true in M4b; nothing here changes them):

- `state` follows `HeroMode` exactly: `Free` → `FREE`, `Attacking` → `ATTACKING`, `HitStun` →
  `HIT_STUN`, `Casting` → `CASTING`, `Dead` → `DEAD`.
- `phase_progress` while attacking is the time spent in the current phase over that phase's
  length from the swing's spec (fixed at the swing's start, so a reload applies from the next
  swing); a zero-length phase reads 1. In hit-stun it is 1 − remaining / length; casting, it is
  `cast_progress`.
- `facing_x` never changes while `state` is `ATTACKING`, `HIT_STUN`, `CASTING` or `DEAD`.
- While `HitStop` is frozen, none of these change.

**State changes the animation must follow** (from M4b's hero; the animation adds none):

```text
FREE ──attack──▶ ATTACKING(WIND_UP → ACTIVE → RECOVERY) ──end──▶ FREE
  │                 │   └─recovery + queued press──▶ ATTACKING(WIND_UP)
  │                 ├──blow taken──▶ HIT_STUN ──end──▶ FREE
  │                 └──magic──▶ CASTING ──impact──▶ FREE
  ├──blow taken──▶ HIT_STUN ──magic──▶ CASTING
  ├──magic──▶ CASTING
  └──health 0 (from FREE, ATTACKING or HIT_STUN)──▶ DEAD (until restart)
```

## Animation tuning (`animation` section)

| Field | Unit | Rule | Starting value |
| --- | --- | --- | --- |
| `stride_length` | px per step | > 0 | 48 (measured from the authored walk at T021; see research) |
| `breath_rate` | breaths per second | > 0 | 0.4 |
| `blend_time` | seconds | ≥ 0 | 0.08 |

Loaded, checked and reloaded with everything else: one F5 accepts or rejects all sections
together. Details in [contracts/tuning-data.md](contracts/tuning-data.md).

## Clips

| Clip | Shown when | Driven by | Length | Loops | Starts | Ends |
| --- | --- | --- | --- | --- | --- | --- |
| `idle` | `FREE`, `velocity` zero | `breath_rate` | 1.0 s (one breath) | yes | rest pose | rest pose |
| `walk` | `FREE`, `velocity` not zero | `max(|vx|, |vy|)` / `stride_length` (research, found while implementing) | 1.0 s (two steps) | yes | rest-like contact | same |
| `wind_up` | `ATTACKING`, `WIND_UP` | scrubbed | 1.0 s | no | rest pose | axe drawn back |
| `strike` | `ATTACKING`, `ACTIVE` | scrubbed | 1.0 s | no | axe drawn back | follow-through; widest arc at 0.25 |
| `recovery` | `ATTACKING`, `RECOVERY` | scrubbed | 1.0 s | no | follow-through | rest pose |
| `hit_stun` | `HIT_STUN`, from the front | scrubbed | 1.0 s | no | recoil back | rest pose |
| `hit_stun_behind` | `HIT_STUN`, from behind | scrubbed | 1.0 s | no | lurch forward | rest pose |
| `cast` | `CASTING` | scrubbed | 1.0 s | no | rest pose | axe overhead, held |
| `death` | `DEAD` | played once | about 0.3 s | no | any | lying on its back, held |

Scrubbed clips are authored on a 1-second timeline, so a key's time is the fraction of the phase.
A change from `walk` to `idle` blends over `blend_time`; every other change cuts, starting to walk included, so the stride begins at once.

## Rig

The hero's `Body` keeps M4b's invisible box polygon (read by Rust). Under it: `Rim` (flat list of
rim copies, built at ready), `Shape` (the rig, with the flash material), and `HeroAnimator`.
Pieces and pivots as in [research R2](research.md); every node under `Shape` sets
`use_parent_material`. Each piece is near-black (`Silhouette.SHAPE_COLOR`); each rim copy is white,
tinted by the `Rim` container.

| Pivot | Joint | Piece(s) | Draws |
| --- | --- | --- | --- |
| `Hips` | hip, about 40 px above the feet | none (root) | — |
| `LegBack`, `LegFront` | hip | one leg each, thigh to foot | back behind its parent |
| `Torso` | waist | `TorsoPiece` (chest and pauldrons) | — |
| `Cape` | shoulders | cape | behind its parent |
| `Head` | neck | `Helm`, `HornBack`, `HornFront` | — |
| `ArmBack` → `ForearmBack` | shoulder, elbow | upper arm, forearm | upper arm behind its parent |
| `ArmFront` → `ForearmFront` | shoulder, elbow | upper arm, forearm | — |
| `Axe` | front hand | haft and crescent head | — |

At rest, the torso, head and legs together cover the 48 × 96 hurtbox, as M5a's body did.
