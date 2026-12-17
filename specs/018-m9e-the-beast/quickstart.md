# Quickstart: checking M9e The Beast

How to prove the painted beast works and nothing else changed. The details are in
[data-model.md](data-model.md) and the contracts; this is the run order.

## Before you start

- The beast's images are in `godot/art/beast/`, copied from the owner's Google Drive as
  `docs/art-files.md` lists them, and `sha256sum -c docs/art-files.sha256` passes.
- The Rust library is built: `cd rust && cargo build`.
- Windowed checks open a game window, which must stay uncovered. Run them one at a time with
  `--fixed-fps 60 --disable-vsync`:

  ```sh
  godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/<check>.gd
  ```

## 1. Baseline, before any change

Save the output of `fight_trace`, `hero_trace`, `arena_boxes` and `beast_boxes`, and the pictures from
`other_looks` (`-- out=<folder>`). Also save F2 screenshots of a riding hero, a riding grunt and the tail's
attack box. Keep them in `specs/018-m9e-the-beast/screenshots/baseline/`, which is git-ignored.

## 2. Every existing check, unedited

Run every script in `godot/tools/checks/` that existed before M9e. Each must pass with the same counts as in
M9d. `grunt_rider` matters most: the rider's body must stay within 1 px of the saddle through the bob.
After the change, the traces and boxes must match the baseline.

## 3. The beast's own checks

| Check | Expected |
| --- | --- |
| `beast_clips` | Sizes in range; no gaps at any clip's widest pose; tail tip 230–260 px |
| `beast_motion` | Planted feet drift ≤ 2 px in the walk at 170 px/s and the run at 380 |
| `beast_states` | Roles follow the rules; sweep clips match the phases under both riders, before and after F5 |
| `beast_glow` | The tail glows only in a grunt's wind-up, alongside the grunt's own glow; none under a hero |
| `beast_seat` | The rider's hips are within 4 px of the seat in every pose, both facings, hero, player 2 and grunt |
| `beast_record -- out=<folder>` | Widest-pose pictures with and without riders; a recording of each sweep |
| `beast_fps` (V-Sync on, no fixed fps) | 60 fps for one minute with the ridden beast, two heroes, the largest encounter and a cast |

## 4. Quality Gate

```sh
cd rust && cargo fmt --check && cargo build && cargo clippy --all-targets -- -D warnings && cargo test
```

Then run the script-warning check through the editor's language server, as in M9d
(`godot/tools/checks/lsp_check.py`), and check that no GDScript line is over 100 characters.

## 5. Owner checks

1. **Painting**: the previews, the solid-black line-up, the hero and the grunt seated, the beast at real
   scale on the stage, and the size report. Approve before anything is exported.
2. **First moves**: the walk under a grunt, the run under a hero and the wind-up, in the game with riders
   seated. Approve before the other clips are made.
3. **Ten sweeps**: with a grunt riding, each one is seen coming. With a hero riding, none glows.
4. **Playtest**, solo and in co-op: stealing and riding still feel like a reward, and the tail never seems to
   hit beyond its reach.
5. **Release build**: export and play the beast's encounter. The beast, its glow and its riders look as in
   the editor.
