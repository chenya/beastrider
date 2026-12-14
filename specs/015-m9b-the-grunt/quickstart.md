# Quickstart: checking M9b

How to prove the painted grunt works. Details are in the [contracts](contracts/) and the
[data model](data-model.md).

## Before you start

- The grunt's images are in `godot/art/grunt/`: `sha256sum -c docs/art-files.sha256`.
- Build and import:

  ```sh
  cargo build --manifest-path rust/Cargo.toml
  godot --headless --path godot --import
  ```

- Check scripts are in `godot/tools/checks/`. Run them in a visible window: headless runs reject the
  tuning file, and hidden windows are slowed to about 1 fps.

  ```sh
  godot --path godot -s res://tools/checks/<script>.gd
  ```

- For "same as M9a" checks, run the same script in a second checkout of `main` and compare the output.

## 1. The painting (owner, before any export)

Three previews: the grunt beside the hero, the grunt filled solid black, and the size report. Expect the
hood and hunch to read at a glance, a torso at least 35 px wide and a figure 82 to 85 px tall. The
approval is written into `research.md` with its date.

## 2. Placing the art

Run the placement tool twice on the grunt's rig map. Expect ten pieces placed, and no change the second
time. For the hero, run it in a copy of the project on `hero.tscn` from commit `4fdd0aa`; the result equals
today's scene apart from random ids ([R3](research.md)). Never run it on today's `hero.tscn`.

## 3. Every clip, both ways

Screenshots of each clip at its widest pose, facing right and left. Expect no gap at a joint or at the
blade's grip.

## 4. Walking and waiting

- A grunt crosses the stage at a steady speed: the planted foot drifts 2 px or less.
- A retreating grunt steps backwards. A drifting one, or one moving only in depth, shuffles.
- Waiting grunts move, and not in step with each other.

## 5. The telegraph

- With three or more grunts on screen, the owner names the attacker before each of ten strikes.
- The glow reaches full strength in about 0.1 s, holds, and is gone on the first active step.
- A grunt hit or knocked down in its wind-up loses its glow at once.
- When the last hero falls during a wind-up, the grunt goes to idle with no glow.
- The owner plays three runs: every hit taken from a grunt could be seen coming.

## 6. Timing

Log the strike's position when the hit can land, at today's tuning and after changing the phase times and
pressing F5. Expect the widest arc inside the active part each time.

## 7. Being hit

White flash on all ten pieces, over the glow. Flinch, knockdown, getting up, and dying on foot. Killed
while down: stays down and fades. Hit by a second spell while down: doesn't fall again from standing.
Killed or hit by a second spell when nearly back on its feet: doesn't snap flat.

## 8. The rider and the summoned grunts

Encounter 3: the rider sits with bent legs, follows the bob, and leans in time with the tail, its arm and
blade glowing in the wind-up. Warlord fight: summoned grunts look and move like the rest. Ashen
Stand: the same grunt, animations and glow.

## 9. Live tuning

Change each of the four look values and press F5: each shows at once. Set each to a bad value: it is
rejected by name and the look stays.

## 10. Play unchanged

Against `main`: the F2 boxes match to 1 px (standing, attacking, riding and the tail sweep), the scripted fight gives the same damage, reach, speeds and
timing, and the brute, the Warlord, the beast and the dummy look the same in matching screenshots.

## 11. The recording

```sh
godot --path godot --write-movie <repo>/specs/015-m9b-the-grunt/screenshots/crowd.avi \
  -s res://tools/checks/<crowd script>.gd
```

A few seconds of a crowded wave in which the attacker is easy to pick out.

## 12. Frame rate (UHD 630)

Ten grunts, two heroes, the beast and a cast, in a visible window with V-Sync on: 60 fps for one minute.

## 13. Release build

Export and play one wave: painted grunts, glow and clips as in the editor, and no `tools/` inside.

## 14. Files and Quality Gate

- `git ls-files '*.png' '*.xcf' '*.avi'` lists nothing new; each image has a Drive place, a checksum and an
  assets-log entry.
- `cargo fmt --check`, `cargo build` and `cargo clippy` with no warnings, `cargo test`, and no GDScript
  errors or warnings from the language server.
