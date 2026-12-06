# Quickstart: M5a The Mood

How to see and check the mood. Behaviour is in [spec.md](spec.md); values in
[contracts/tuning-data.md](contracts/tuning-data.md); nodes in
[contracts/look-nodes.md](contracts/look-nodes.md).

## Build and run

```sh
cd rust && cargo build && cd ..
godot --editor --path godot          # then Play, and click the game window
```

Keys are unchanged from M4b: arrows/WASD walk, **J**/**Z** swing, **K**/**X** cast, **R** restart;
debug builds **F1**–**F9**. Before editing `godot/data/tuning.json`, note the starting `look`
values (contract) and restore them afterwards. Run everything on the UHD 630 machine.

## Validation scenarios

| # | Spec | Do | Expect |
| --- | --- | --- | --- |
| 1 | US1 sc. 1–3, FR-001–FR-004 | Start a run; look before the first enemy arrives | Crimson-to-black sky with a low glow; three landform layers, nearer darker; dark ground lighter at its back edge; darker screen edges |
| 2 | US1 sc. 4, FR-004 | F6 a dummy and hit it repeatedly, watching every screen edge | No edge of the scene ever shows during the shake |
| 3 | US2 sc. 1, US2 sc. 5, SC-002 | F3 and F7 to eight or more enemies; pick 10 fighters at random and name each by outline | All 10 right; the hero (bone rim) is never lost |
| 4 | US2 sc. 2, FR-006, SC-003 | Watch 20 enemy attacks, half of them near a torch | Every wind-up shows a clear rim flare for its whole length |
| 5 | US2 sc. 3, FR-007, SC-003 | Land blows, take hits, cast (F9 then K), get knocked down to Game Over | Hit flash, freeze, shake, invulnerability blink, knocked-down shapes, the hero's fall and the spell flash all read as clearly as in M4b |
| 6 | US2 sc. 4, FR-008, SC-004 | Leave potions near a torch and far from one; let one reach its last 2 s | Potions are the brightest things in the lane; the blink is easy to see |
| 7 | US3, FR-009, SC-005 | Walk the hero to each torch and away; walk along the very back of the lane past a torch, then further forward | The rim and ground warm near a torch and fade away from it; the flicker never strobes; at the very back the hero passes behind the torch, further forward in front; no pillars remain |
| 8 | US4, FR-010 | Play to Game Over and back with R, looking at the HUD, a wave banner and the Game Over screen | Palette colours throughout and easy to read; an untouched enemy has no health bar, a hurt one has until it dies |
| 9 | US5 sc. 1, FR-011, SC-006 | F2 on; compare every box with M4b's sizes (contract values in `tuning.json`) | Every hero, grunt, brute, dummy and potion box matches; each silhouette sits over its box |
| 10 | US5 sc. 2–3, SC-006 | Play a run with the M4b tuning values; press R ten times | The fight plays as in M4b; every restart under 2 s |
| 11 | US6, FR-012, SC-007 | Game running: change each `look` value in turn and press F5 | "Tuning reloaded" and the change shows on the next frame |
| 12 | US6 sc. 2, FR-012 | Set `look.sky_horizon` to `"red"`, `look.torch_flicker` to 1.5, `look.potion_glow_scale` to 0.5, one at a time, F5 after each | Each rejected with a message naming the field; the look stays as it was |
| 13 | US4 sc. 4, FR-015 | Release export (M2a quickstart scenario 12 steps); play, cast, press F1–F9 | Looks the same as the debug build; F1–F9 do nothing |
| 14 | US7 sc. 1, SC-008 | F3/F7 to ten enemies gathered near the torches, F2 on, panel open; fight 60 s with a cast, F4 to stay alive | FPS 60 throughout, apart from the first second and the intended freezes |
| 15 | US7 sc. 2, FR-013, SC-009 | Open `docs/assets-log.md` | Lists every outside asset with source and licence, or says none was used |
| 16 | SC-001 | Mid-fight, take three screenshots (one of a crowded wave saved as `specs/008-m5a-the-mood/acceptance.png`) | Owner's judgement: each reads as a dark fantasy battle at dusk |
| 17 | FR-014, FR-016 | Rerun the M4a and M4b check scripts; read the new `.gd` files | All pass; no look script decides a rule or holds game state |
| 18 | US7 sc. 3, SC-010 | `cd rust && cargo fmt --check && cargo build && cargo clippy --all-targets && cargo test`; check every `.gd` file through the editor's language server | All pass, 0 warnings, 0 GDScript errors or warnings |
| 19 | SC-010 | After committing: `git status` | Clean |

## If something goes wrong

- **The hit flash looks grey**: the flash shader lost `render_mode unshaded` (research R2).
- **Potions look dull near the edges**: their material lost its unshaded light mode.
- **F2 outlines are hard to see**: the debug drawing lost its unshaded material.
- **An edge shows during the shake**: `effects.shake_strength` is above the 64 px margin.
- **No torchlight at all**: `look.torch_energy` is 0, or the lights were moved off the world layer.
