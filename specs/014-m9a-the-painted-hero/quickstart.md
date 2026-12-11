# Quickstart: checking M9a

How to run and check the painted hero. Values come from [the tuning contract](contracts/tuning-data.md);
names from [the look contract](contracts/hero-look.md) and [the art files contract](contracts/art-files.md).

## Before you start

- `art/source/hero_source.png` and `hero_source.txt` exist (the owner's keeper, passing the art
  bible's checks).
- `cargo build` in `rust/`, then `godot --path godot` runs the debug build.

## 1. The cut lines (owner, before export)

Look at the pass-1 preview: every piece's cut line drawn and labelled. Approve or correct; nothing
is exported before that.

## 2. The reassembled preview

After pass 2, the preview shows the eleven pieces back in the source pose with no gaps; the folder
`godot/art/hero/` holds eleven pieces, eleven masks and `pivots.txt`, nothing else.

## 3. Placing the art

```text
godot --headless --path godot --import
godot --headless --path godot -s res://tools/apply_cutout_art.gd -- res://tools/rigs/hero.json
```

It prints each change; the scene diff shows `Art` sprites, joint positions and shifted hip keys.

## 4. The hero in play (solo)

Start the stage: the hero is painted in idle, walk, attack, hit, cast, ride (Shift+F3, L) and
death. Nothing of the silhouette shows.

## 5. Seams at the widest poses

Run the widest-pose check script; open `specs/014-m9a-the-painted-hero/screenshots/`: every clip,
facing right and left, both players. No gap at the neck, shoulders, elbows, hips or axe grip.

## 6. Facing left

Walk left and right. If the mirrored light looks wrong, raise `look.hero_world_rim` (try 3) and
press F5; keep the value that looks right in `tuning.json`.

## 7. The boxes (F2)

Stand, attack and ride with F2 on: the hurtbox, attack box and mounted hurtbox are where they were
at M8, and the painting fits them.

## 8. Player 2

Join player 2: its cloth, fur trim and painted rim are blue; skin, metal and leather match player
1's. Change `look.players[1].tint_strength` and press F5: the blue changes at once. Set it to 2
and press F5: rejected with `look.players[1].tint_strength` named, the old look kept.

## 9. The flash

Take a hit: the whole hero, axe included, flashes bone.

## 10. Reads at a glance, and as an outline

In encounter 3 with both heroes, a screenshot shows each hero clearly; the check script's black
screenshot shows the helm's horns, the axe and the stance.

## 11. Frame rate (UHD 630)

Two heroes, encounter 3, a cast, F1 open, one minute: 60 fps.

## 12. Logs and files

`docs/assets-log.md` has the keeper and pieces with tool, date, prompt and terms. `git status`
shows no PNG under `art/source/` or `screenshots/`. Any hand step is recorded in `research.md`
and written into `docs/art-bible.md`.

## 13. Quality Gate

`cargo fmt --check`, `cargo clippy` with no warnings, `cargo test`, and no GDScript errors or
warnings.
