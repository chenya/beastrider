# Quickstart: checking M9d

How to prove the painted Warlord works and nothing else changed. Details are in the contracts
([source](contracts/animation-source.md), [boss state](contracts/boss-state.md),
[rig](contracts/warlord-rig.md)), [the data model](data-model.md) and [research](research.md).

## Before you start

- The images are in place: `sha256sum -c docs/art-files.sha256`.
- Build and import:

  ```sh
  cargo build --manifest-path rust/Cargo.toml
  godot --headless --path godot --import
  ```

- Run checks in a window, one at a time (headless runs reject the tuning file):

  ```sh
  godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/<script>.gd
  ```

- The baseline of `fight_trace`, `arena_boxes`, `beast_boxes`, `boss_fight` and `other_looks` was saved
  before any code changed.

## 1. The shared animator (before anything uses it)

Every `grunt_*` and `brute_*` check passes unedited. `fight_trace` and `arena_boxes` equal the baseline, and
so do the brute, the dummy and the beast in `other_looks`.

## 2. The painting (owner, before any export)

The Warlord beside the hero, a grunt and a brute; all four in solid black; the Warlord in the stage at real
scale beside a brute and the hero; and the size report. Expect the four told apart at a glance, 230 to 245 px
tall, a body at least 74 px wide and inside the 110 px box, arms, shoulder armour and cloak at most 8 px past
it on each side. The approval goes into `research.md` with its date. The temporary scene is deleted.

## 3. Placing the art

Run the placing tool twice on `res://tools/rigs/warlord.json`: twelve pieces, and no change the second time.

## 4. First moves (owner, before any other clip)

The walk, the Cleave's wind-up and the levelled Charge pose in the game beside the hero. The approval goes
into `research.md`.

## 5. The clips

- Run the builder: fifteen clips, no foot and no far hand out of reach, and both printed speeds equal to the
  config's.
- `warlord_clips.gd -- out=<folder>`: every clip at its widest pose, facing right and left, in both phases.
  No gap at a joint, the far hand on the haft, the cloak on the shoulders.

## 6. Moving and timing

- `warlord_motion.gd`: the planted foot drifts 2 px or less in the entry, walk and back-off; the run's pace
  fits the Charge at 900 px/s and after F5; `velocity()` matches the positions; the cloak swings, settles and
  holds still in a freeze.
- `warlord_states.gd`: every mode shows its clip in step with the rules, at today's tuning and after F5; the
  Cleave is widest while the blow can land; blows during an attack change neither pose nor timing.

## 7. The two glows

- `warlord_glow.gd`: ember on both arms and the polearm in the Cleave's and the Charge's wind-up, and nowhere
  else, the Summon and the phase shift included.
- `warlord_seams.gd`: dark in phase one; rising through the shift; steady after it, in every mode, until
  gone; never lit when killed from phase one; new values shown after F5. It also saves the picture of a
  phase-two Cleave wind-up with crimson and orange side by side.
- `warlord_flash.gd`: the flash covers all twelve pieces and hides both glows, which are back on the next
  frame.
- The owner says for ten phase-two pictures, at least four of them of a wind-up, whether an attack is coming.

## 8. Every attack seen coming (owner)

Ten wind-ups named before they land, at least three Cleaves and three Charges. Then runs from the stage
start: the Warlord beaten within six attempts, and every defeat fair. If not, poses or glows change, not the
fight.

## 9. Nothing else changed

- Every check from M9c passes unedited, `boss_fight` included. `fight_trace` equals the baseline, except the boss's
  lines that T001 found not to repeat, because its pauses are random.
- The F2 boxes equal M9c's, standing, in a Cleave and in a Charge.
- `git diff --stat origin/main -- rust godot` lists no file outside the plan's "Source Code" tree.

## 10. Recordings

```sh
godot --path godot --write-movie <repo>/specs/017-m9d-the-ash-warlord/screenshots/telegraphs.avi \
  -s res://tools/checks/warlord_record.gd
```

The Cleave's, the Charge's and the Summon's warning, in both phases, facing each way. Also pictures of a
wind-up at each screen edge and of the Summon at the far side of the lane.

## 11. Frame rate (UHD 630)

`warlord_fps.gd` in a visible window with V-Sync on, without the two flags above: phase two, two summoned
grunts, two heroes and casts hold 60 fps for one minute.

## 12. Release build, files and Quality Gate

- Export and play the boss fight: art, both glows and clips as in the editor, and no `tools/` inside.
- `git ls-files '*.png' '*.xcf' '*.avi'` lists nothing new; each image has a Drive place, a checksum and an
  assets-log entry.
- `cargo fmt --check`, `cargo build` and `cargo clippy` with no warnings, `cargo test`, and no GDScript errors
  or warnings from the language server.
