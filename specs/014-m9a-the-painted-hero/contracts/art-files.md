# Contract: art files, pivots and the rig map

What the art passes hand to the game, and what the placing tool reads. The same format serves every
later character.

## The art folder: `godot/art/<character>/`

| File | Content |
| --- | --- |
| `<character>_<piece>.png` | A piece: transparent sRGB, no colour profile, at the shared scale. |
| `<character>_<piece>_mask.png` | Its tint mask: greyscale, the piece's exact size; white takes the tint. |
| `*.png.import` | Godot's import settings (text): lossless, no mipmaps. |
| `pivots.txt` | The pivot list below. |

Nothing else goes in this folder; sources and previews stay out of the project.

## `pivots.txt`

Plain text, one record per line, `#` starts a comment, fields separated by spaces:

```text
# figure_height <pixels>
figure_height 192
# piece  pivot_x pivot_y  end_x end_y  origin_x origin_y
head     22 40   20 2    61 0
torso    30 70   31 6    48 34
...
```

- `figure_height`: the whole figure's height in pixels at the shared scale (twice the in-game
  height).
- `pivot`: the joint the piece turns around, in the piece's own pixels from its top-left corner.
- `end`: the point its bone runs to, in the piece's own pixels: the next joint (shoulder to elbow,
  elbow to fist centre, hips to neck, fist to the axe head's centre), the sole of the foot for a
  leg (so the hip height can follow the painted leg), or the top of the helm for the head. It
  only sets the bone's direction and length, so it may lie outside the piece: a thigh's end is
  the sole, and a shin's end is the sole's place along the hip-to-sole line, so a straight leg
  cut at the knee reassembles as painted.
- `origin`: the piece's top-left corner in the assembled figure's pixels, so pieces can be put
  back together (the reassembled preview, and the far limbs share their near limb's origin).
- Every piece in the rig map has exactly one line; an unknown or missing piece is an error that
  stops the tool with its name.

## The rig map: `godot/tools/rigs/<character>.json`

```json
{
  "scene": "res://world/hero.tscn",
  "art": "res://art/hero",
  "prefix": "hero",
  "authored_height": 96,
  "hip_key_track": "Shape/Hips:position",
  "hip_reference": ["thigh_near", "shin_near"],
  "remove": ["Shape/Hips/Torso/Cape", "..."],
  "draw_order": { "Shape/Hips/Torso/ArmFront/ForearmFront": ["Axe", "Art"] },
  "clip_keys": { "ride": { "Shape/Hips/LegFront/ShinFront:rotation": 1.3 } },
  "pieces": {
    "thigh_near": { "pivot": "Shape/Hips/LegFront", "parent": "torso",
                    "rest_direction": [0, 1], "rest_length": 42 },
    "shin_near": { "pivot": "Shape/Hips/LegFront/ShinFront", "parent": "thigh_near",
                   "create": true, "rest_direction": [0, 1] },
    "arm_lower_near": { "pivot": "Shape/Hips/Torso/ArmFront/ForearmFront",
                        "parent": "arm_upper_near", "rest_direction": [0, 1], "rest_length": 16 }
  }
}
```

- `pivot`: the node path under `Body`; it must exist and keep its name, unless `create` is true.
- `create` (optional): the silhouette rig has no such pivot (the hero's knees); the tool adds a
  plain one under its parent node and keys it straight (rotation 0) in every clip, so a pose one
  clip sets never carries into the next. Its authored position is its parent's origin.
- `parent`: the piece this piece's pivot is placed from (sets its position from both pivots'
  places in the figure, turned by the parent's rest angle): the piece whose pivot node is this
  pivot's parent, or a sibling under the same node (the legs are placed from the torso, so the
  painted hips meet the kilt), whose position is then added; `null` keeps the authored position
  (the torso, whose position the clips key).
- `copy_of` (far limbs only): the near piece this one copies; its pivot keeps the M5b offset from
  that near piece's pivot instead of a painted place.
- `copy_offset` (optional, with `copy_of`): that offset in rig units instead of the M5b one, for a
  painted body narrower than the silhouette (the hero's far shoulder, `[-6, -1]`, as painted).
- `rest_direction`: the rig's bone direction at zero rotation, read once from the M5b pieces.
- `rest_length`: the M5b bone's length in rig units; the hip shift compares the painted leg's
  length with the first `hip_reference` piece's. Not needed on other pieces.
- `hip_reference`: the leg piece whose sole sets the hip height, or its chain from hip to sole
  (thigh, shin): the painted foot is the chain's joints plus the last piece's bone, knee straight;
  `hip_key_track`: the keyed hip position shifted in every clip (and on the node).
- `clip_keys` (optional): per clip, tracks whose every key is set to the value (a number, or a
  pair for a vector); a missing track gets one key. The hero's seated ride pose (knees bent) lives
  here, so a rerun of the tool from the M8 scene reproduces it.
- `remove`: the silhouette's decorative nodes the painting replaces.
- `draw_order`: per node, the children to put first, in this order (tree order is draw order).

## The tool: `godot/tools/apply_cutout_art.gd`

```text
godot --headless --path godot -s res://tools/apply_cutout_art.gd -- res://tools/rigs/hero.json
```

- Reads the rig map and `pivots.txt`, writes the rig scene (R4): `Art` sprites, joint positions,
  the hip-height shift on every clip, the shared materials.
- Prints one line per change and a summary; exits non-zero on any error and saves nothing then.
- Never touches files outside the rig scene. The `painted_piece` materials (one per piece) are saved inside
  the rig scene, not local to each scene, so every instance of it (both heroes) shares them.
- Left out of the release export.
