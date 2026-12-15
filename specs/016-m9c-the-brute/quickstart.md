# Quickstart: checking M9c

How to prove the painted brute works and nothing else changed. Details are in
[the rig contract](contracts/brute-rig.md), [the data model](data-model.md) and [research](research.md).

## Before you start

- The images are in place: `sha256sum -c docs/art-files.sha256`.
- Build and import:

  ```sh
  cargo build --manifest-path rust/Cargo.toml
  godot --headless --path godot --import
  ```

- Run checks in a window (headless runs reject the tuning file):

  ```sh
  godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/<script>.gd
  ```

- The baseline output of `fight_trace.gd`, `arena_boxes.gd` and `other_looks.gd` was saved before
  `brute.tscn` changed.

## 1. The painting (owner, before any export)

The brute beside the hero and a grunt, all three in solid black, a rough glowing wind-up, and the size
report. Expect the three told apart at a glance; 120 to 130 px tall; a body (below the shoulder armour) at least 48 px wide and
inside the 72 px box; arms and shoulder armour at most 8 px past it on each side; a club reach of about 110 px. The
approval goes into `research.md` with its date.

## 2. Placing the art

Run the placing tool twice on `res://tools/rigs/brute.json`. Expect eleven pieces, and no change the second
time.

## 3. The clips

Run the builder: eleven clips, no foot out of reach, and the printed walk speed equal to the config's. Then
`brute_clips.gd -- out=<folder>`: no gap at a joint or at the club's grip, facing right or left.

## 4. Moving and timing

- `brute_motion.gd`: the planted foot drifts 2 px or less; it backs off backwards and shuffles when drifting.
- `brute_states.gd`: every state shows its clip in step with the rules, at today's tuning and after F5; the
  widest reach falls while the blow can land; blows during an attack change neither its pose nor its timing.
- By eye beside a grunt: slower and heavier, and a shudder, not a stagger, when hit while waiting.

## 5. The telegraph

- `brute_glow.gd` and `brute_flash.gd` pass.
- The owner names the attacker and its kind before the strike lands, in ten wind-ups in mixed waves, at least
  five of them by brutes.
- The owner plays three runs from the stage start: every hit taken from a brute could be seen coming.

## 6. Everywhere a brute appears

Stage encounters 2 and 3, Ashen Stand, a co-op wave with an extra brute, and F7: always the painted brute.

## 7. Nothing else changed

- Every existing check in `godot/tools/checks/` passes unedited.
- `fight_trace.gd` and `arena_boxes.gd` give the same output as the baseline.
- `other_looks.gd`: the Warlord, the beast and the dummy match the baseline pictures, apart from torch
  flicker, camera shake and drop colours.
- `git diff --stat origin/main -- rust godot` lists no file outside the plan's "Source Code" tree.

## 8. The recording

```sh
godot --path godot --write-movie <repo>/specs/016-m9c-the-brute/screenshots/crowd.avi \
  -s res://tools/checks/brute_crowd.gd
```

A mixed wave in which the attacker is easy to pick out. The script also saves a picture of a brute winding up at
each edge of the screen: enough of its body and glow shows to be noticed.

## 9. Frame rate (UHD 630)

`brute_fps.gd` in a visible window with V-Sync on, without the two flags above: six grunts, four brutes, two
heroes, the beast and casts hold 60 fps for one minute.

## 10. Release build, files and Quality Gate

- Export and play a wave with a brute: art, glow and clips as in the editor, and no `tools/` inside.
- `git ls-files '*.png' '*.xcf' '*.avi'` lists nothing new; each image has a Drive place, a checksum and an
  assets-log entry.
- `cargo fmt --check`, `cargo build` and `cargo clippy` with no warnings, `cargo test`, and no GDScript errors
  or warnings from the language server.
