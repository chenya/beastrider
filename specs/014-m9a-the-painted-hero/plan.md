# Implementation Plan: M9a The Painted Hero

**Branch**: `feat/m9a-the-painted-hero` | **Date**: 2026-12-11 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/014-m9a-the-painted-hero/spec.md`

## Summary

Give the hero painted art cut from one owner-made image, posed by the M5b rig and its clips, with
play unchanged, and prove the recipe the other characters will reuse. The approach:

- **The art passes** follow `docs/art-bible.md` as tasks: check the keeper exists; pass 1 in GIMP
  over MCP (background off, labelled cut lines); the owner approves the cut lines (a manual gate
  nothing later crosses); pass 2 (nine pieces at one shared scale, `pivots.txt`, a reassembled
  preview); a greyscale tint mask per piece; the owner's seam touch-up; the assets log. A step
  the agent cannot do well becomes a recorded hand step and is written back into the art bible
  (clarified) ([R1](research.md)).
- **The rig keeps its pivots and its clips.** Every pivot keeps its name and its animated
  properties; each Polygon2D piece becomes a plain `Node2D` pivot holding one `Art` sprite as a
  leaf, so the clips' rotation, position and leg-scale keys keep working and the art's own scale
  never multiplies into the joints below it ([R2](research.md)). Draw order is tree order: far
  leg, near leg, far arm, torso, head, near upper arm, axe, near forearm, so the kilt covers the
  thighs (as the art bible) and the fist covers the axe haft ([R3](research.md)).
- **A reusable placing tool**, `godot/tools/apply_cutout_art.gd`, reads `pivots.txt` and a small
  rig map and rewrites the rig scene: each `Art` sprite's texture, offset, rest angle and scale,
  each joint's position from the painted proportions, and the hip height keys shifted to the
  painted leg length. It runs headless, so the same job repeats for grunt, brute, Warlord and
  beast ([R4](research.md)).
- **One shader for every painted piece**: flash toward bone and the player tint inside the
  piece's mask, keeping the painted light and shade. Per-instance uniforms work on canvas items in
  this Godot and renderer (probed), so the flash and tint are instance uniforms set per piece by a
  `HeroLook` script, and each piece's material differs only by its mask texture, which instance
  uniforms cannot carry; the nine materials are shared by both heroes ([R5](research.md)).
- **Player 2's tint and an optional world rim come from tuning**: `look.players[i].tint_color`
  and `tint_strength`, and `look.hero_world_rim` (0 = off), all optional so the M8 tuning file
  still loads. Rust's tuning code gains these look values only, with checks and tests (allowed by
  FR-016; confirmed by the owner); no rule, hitbox or fight value changes ([R6](research.md)).
- **Facing left mirrors plainly** (clarified); if it looks wrong, the owner raises
  `hero_world_rim` with F5, which turns on the M5a-style world-space rim (flat copies of the
  painted pieces in the player's rim colour, offset toward the glow) without new code
  ([R7](research.md)).
- **Verification**: check scripts for the boxes against M8, every clip's widest pose facing both
  ways for both players (screenshots kept out of git), the flash on every piece, the tint and its
  F5 reload, the solid-black outline, and 60 fps on the UHD 630 ([R9](research.md)).

## Technical Context

**Language/Version**: Rust 1.100.0 (gdext 0.5.5, API level 4.6) and typed GDScript on Godot 4.7.2;
GDScript shaders (`canvas_item`) for the pieces.

**Primary Dependencies**: gdext (the one approved dependency). Art tools outside the project:
GIMP 3.2.8 driven through the owner's gimp3-mcp server, Krita or GIMP for touch-up, and the
owner's free AI image tool. None is a project dependency (constitution: Technology and
Constraints).

**Storage**: Painted pieces and masks as PNG in `godot/art/hero/` (git-ignored, clarified after the
cut; their `.import` files committed; imported lossless);
`pivots.txt` and the rig map as text; the source image in `art/source/` outside the project and
out of git (clarified); all images kept in the owner's Google Drive, with their path and checksums
in `docs/art-files.md` (clarified); `tuning.json` gains three optional look values.

**Testing**: `cargo test` for the new look values and their checks; windowed GDScript check
scripts run against the stage (the pattern of every milestone since M2b); owner checks by eye
and by play on the UHD 630.

**Target Platform**: Ubuntu 24.04 desktop, Intel UHD 630, Compatibility renderer, 1280x720,
V-Sync on.

**Project Type**: Desktop game (Godot project plus a Rust gdext library).

**Performance Goals**: 60 fps with two painted heroes (18 sprites, plus 18 rim copies hidden at
the default), the largest encounter and a spell cast.

**Constraints**: Play unchanged: no rule, hitbox or fight value changes; the M8 tuning file still
produces the same fight; animation timing still follows Rust. Art fits the boxes, never the
reverse. Only text files and files the game needs go into git (clarified).

**Scale/Scope**: Nine pieces and nine masks for one character; one rig scene; about six GDScript
files and two shaders touched or added; three look values in Rust.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Before | After | How |
| --- | --- | --- | --- |
| **I. Fun First, Playable Always** | ✅ | ✅ | Play does not change; the game stays runnable at every step (the silhouette rig works until the swap task, and the swap is one scene). |
| **II. One Milestone at a Time** | ✅ | ✅ | Only the hero; enemies, the beast and the telegraph glow wait for M9b onward (spec, Out of scope). |
| **III. Architecture Serves the Game** | ✅ | ✅ | Rust owns rules and tuning; the art, shader, look script and placing tool are presentation and tooling. The only Rust change is three look values in the tuning code, because tuning is read and checked there (R6). GDScript holds no game state: it reads the hero and `Tuning` each frame. The placing tool exists because the same job repeats for four more characters (R4). |
| **IV. Data-Driven Tuning** | ✅ | ✅ | Tint colour and strength per player and the world rim width are in `tuning.json`, checked all-or-nothing and reloaded by F5; the art's scale comes from the hero's tuned box. |
| **V. Runs Well on Weak Hardware** | ✅ | ✅ | Compatibility renderer only; one small fragment shader (a texture read, a mask read, a mix); instance uniforms probed working in `gl_compatibility`; lossless textures without mipmaps, under a few MB in all; 60 fps measured on the UHD 630 (T-task). |
| **VI. Original Art, Cheap Animation** | ✅ | ✅ | An original character from the art bible's brief (no artist named, nothing copied); cutout animation on the existing clips; every image logged with source, date, prompt pointer and the tool's terms in `docs/assets-log.md`. |
| **VII. Co-op Ready, Local Only** | ✅ | ✅ | The tint is per player index from the look block; both heroes share the pieces and materials; nothing assumes one hero. |
| **VIII. Always Debuggable** | ✅ | ✅ | F1, F2, F5 unchanged and still debug-only; F2's boxes are the M8 boxes. No new cheat: the silhouette check is done by a check script (R9), not a debug toggle in the game. The placing tool is excluded from the release export. |
| **Code Style** | ✅ | ✅ | GDScript static typing, order and doc comments as the guide; shaders commented like `flash.gdshader`; Rust additions follow the tuning module's patterns (constants for keys, raw and checked structs, a test per rule). |

No violations; Complexity Tracking is empty.

## Project Structure

### Documentation (this feature)

```text
specs/014-m9a-the-painted-hero/
├── plan.md              # This file
├── research.md          # Phase 0: decisions R1–R10
├── data-model.md        # Phase 1: pieces, pivots, rig map, masks, look values
├── quickstart.md        # Phase 1: how to run and check it
├── contracts/
│   ├── art-files.md     # The art folder, pivots.txt and the rig map
│   ├── hero-look.md     # The piece shader, HeroLook, the rig scene, debug
│   └── tuning-data.md   # The new look values and their checks
├── screenshots/         # Check screenshots (git-ignored, R9)
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

```text
art/source/                      # Owner's keeper (ignored) and its prompt (committed)
├── hero_source.png
└── hero_source.txt
godot/
├── art/hero/                    # New: 9 pieces, 9 masks, their .import files, pivots.txt
├── tools/
│   ├── apply_cutout_art.gd      # New: places pieces into a rig scene (headless)
│   └── rigs/hero.json           # New: the hero's rig map
├── world/
│   ├── hero.tscn                # Pieces become Node2D pivots with Art sprites; Hips keys shifted
│   ├── hero_body.gd             # Hands flash and tint to HeroLook; world rim from tuning
│   ├── hero_look.gd             # New: sets flash and tint instance uniforms on every piece
│   ├── silhouette.gd            # Collects Sprite2D pieces too; rim copies of sprites
│   ├── painted_piece.gdshader   # New: flash and masked player tint
│   └── rim_fill.gdshader        # New: a sprite's alpha in a flat colour, for the world rim
├── data/tuning.json             # look.players[i].tint_color, tint_strength; look.hero_world_rim
└── export_presets.cfg           # Excludes tools/ from the release export
rust/src/
├── tuning.rs                    # The three look values: raw, checked, defaults, tests
└── tuning_store.rs              # Getters for GDScript
docs/
├── assets-log.md                # The keeper and its pieces
└── art-bible.md                 # Hand steps written back, if any (clarified)
.gitignore                       # art/source/*.png, specs/*/screenshots/
```

**Structure Decision**: The existing layout. The new `godot/tools/` folder holds editor-side tools
that are not part of the game and are left out of the release export; `godot/art/<character>/`
holds each character's finished art.

## Complexity Tracking

None.
