# Research: M9a The Painted Hero

Decisions for the plan. Each has the decision, why, and what else was weighed. Facts about the
code were read from the M8 tree; the instance-uniform facts were probed on this machine.

## R1. The art passes

- **Decision**: Tasks in the art bible's order, with the owner's two manual steps as gates:
  1. Check `art/source/hero_source.png` and `hero_source.txt` exist; stop if not.
  2. Pass 1 in GIMP over MCP: background to full transparency (slightly feathered), the cut line
     of every piece drawn and labelled on one preview image. Nothing is exported.
  3. **Manual gate**: the owner approves or corrects the cut lines. No later art task starts
     before the approval is recorded.
  4. Pass 2: each piece on its own layer, extended about 10% past its joint from the image beyond
     the cut; the axe cut off at the fist with the haft continued through it; the far upper arm,
     far forearm and far leg from copies of the near ones, about 30% darker and a little cooler;
     all layers scaled together so the figure is twice the hero's in-game height (2 × 96 =
     192 px); transparent sRGB PNGs to `godot/art/hero/`; `pivots.txt`
     ([contract](contracts/art-files.md)); a reassembled preview in the source pose.
  5. One greyscale mask per piece, `hero_<piece>_mask.png`, the piece's size: white on cloth, fur
     trim and painted rim light, black elsewhere, soft edges allowed.
  6. **Manual**: the owner touches up joint seams (Krita or GIMP).
  7. The assets log row.
- **Hand steps** (clarified): any step above the agent cannot do well enough is done by the owner
  instead and recorded in "Found while implementing" here (which step, why, roughly how long);
  the art bible is updated to match before the milestone is done.
- **Previews** go to the scratchpad and are shown to the owner; none is committed.
- **Rationale**: The approval stop matters most: a cut line is an artistic call, and a wrong one
  found after export redoes every later step (art bible).
- **Alternatives**: One pass with no stop (rejected by the art bible); the owner cutting by hand
  (defeats proving the agent's recipe).

## R2. Pieces in the rig

- **Facts (M8 rig)**: `Body` (the hit-flash/silhouette script) → `Rim`, `Shape` → `Hips` →
  `LegBack`, `LegFront`, `Torso` → `Cape`, `ArmBack` → `ForearmBack`, `TorsoPiece`, `Head` →
  `Helm`, `HornBack`, `HornFront`; `ArmFront` → `ForearmFront` → `Axe` → `AxeHaft`, `AxeHead`.
  Several pivots are themselves Polygon2D pieces (`LegBack`, `ArmFront`, `ForearmFront`...). The
  11 clips key `Hips:position` (the hip height, about −41.8: an absolute leg length), `Hips` and
  `Torso` rotation and position, every arm and forearm rotation, the axe's rotation, and the legs'
  `rotation` and `scale`.
- **Decision**: Keep every pivot's name and path. Each pivot that was a Polygon2D piece becomes a
  plain `Node2D` with the same transform; each piece's art is a `Sprite2D` named `Art`
  (`centered = false`), a leaf child of its pivot, with the art's scale, offset and rest angle on
  it. The decorative pieces that never moved apart go: `Cape` (the mantle is on the torso piece),
  `TorsoPiece` (its art becomes `Torso/Art`), `Helm`, `HornBack`, `HornFront` (one `Head/Art`),
  `AxeHaft` and `AxeHead` (one `Axe/Art`).

  | Piece (file) | Pivot node | Joint |
  | --- | --- | --- |
  | `hero_leg_far` | `Hips/LegBack` | hip |
  | `hero_leg_near` | `Hips/LegFront` | hip |
  | `hero_torso` | `Hips/Torso` | hips |
  | `hero_arm_upper_far` | `Torso/ArmBack` | shoulder |
  | `hero_arm_lower_far` | `ArmBack/ForearmBack` | elbow |
  | `hero_head` | `Torso/Head` | neck |
  | `hero_arm_upper_near` | `Torso/ArmFront` | shoulder |
  | `hero_arm_lower_near` | `ArmFront/ForearmFront` | elbow |
  | `hero_axe` | `ForearmFront/Axe` | centre of the fist |

- **Rationale**: The clips key `scale` on the legs; a sprite that is itself the pivot would have
  its art scale overwritten by those keys, and an art scale on a pivot would also shrink every
  joint position below it. A leaf `Art` sprite keeps art and joints apart, and no clip track path
  changes. (The owner's note had the pivot itself become the sprite; this is the same idea with
  the art one level down, for those two reasons.)
- **Alternatives**: Skeleton2D with bones and polygons (a rebuild of the rig and the clips, against
  "no new animations"); the pivots themselves as sprites (above).

## R3. Draw order

- **Decision** (owner, at planning): tree order inside `Shape`, back to front: far leg, near leg,
  far arm (upper, then forearm), torso, head, near upper arm, axe, near forearm. In the tree:
  `Hips` → `LegBack`, `LegFront`, `Torso`; `Torso` → `ArmBack`, `Art`, `Head`, `ArmFront`;
  `ArmFront` → `Art`, `ForearmFront`; `ForearmFront` → `Axe`, `Art`. The `Axe` pivot is listed
  before the forearm's `Art`, so the fist is drawn over the haft.
- **Rationale**: The art bible tucks the near thigh under the kilt, so the hip seam hides behind
  the torso; this is also today's order, so nothing moves in the hierarchy except the axe going
  under its fist.
- **Alternatives**: The near leg over the torso (the owner's first note; the owner chose the art
  bible's order when asked); `z_index` per piece (harder to read than tree order).

## R4. The placing tool

- **Decision**: `godot/tools/apply_cutout_art.gd`, a `SceneTree` script run headless
  (`godot --headless --path godot -s res://tools/apply_cutout_art.gd -- <rig map>`). From the rig
  map ([contract](contracts/art-files.md)) and `pivots.txt` it:
  1. computes the art-to-rig scale `s = authored_height / figure_height` (96 / 192 = 0.5 for the
     hero), so art pixels are only ever drawn smaller;
  2. for each piece, the rest angle that turns its painted bone (pivot to its end point) onto the
     rig's bone direction from the rig map, and sets `Art.texture`, `Art.offset = −pivot`,
     `Art.rotation` and `Art.scale = s`;
  3. sets each child pivot's position from the painted figure: (the child's pivot − its parent
     piece's pivot), both in figure pixels (`origin + pivot`), turned by the parent piece's rest
     angle, times `s`. This places every joint as painted: the neck, the shoulders (not at a
     bone's end), the elbows and the fist. A far limb is a copy of its near limb with no painted
     place of its own, so it keeps its M5b offset from its near limb (`ArmBack` stays 14 px
     behind `ArmFront`). Pieces hanging from `Hips` keep their authored position;
  4. shifts every `Hips:position` key in every clip by the change in hip height (the painted leg
     length against the M5b one), keeping the feet on the ground; other keys are left alone;
  5. assigns each piece its material (R5), saved inside the scene and not local to each scene,
     so both heroes share it, and saves the scene.

  It is excluded from the release export. It prints what it changed, and the scene diff is
  reviewed before commit.
- **Rationale**: Nine pieces now and about 40 over the track; placing them from numbers by hand is
  error-prone, and the hip-height shift touches every clip.
- **Alternatives**: An `EditorScript` run from the editor menu (needs the editor open; not
  scriptable by the agent); hand placement in the editor (rejected by the owner's reason).

## R5. The piece shader and per-instance uniforms

- **Probe** (this machine, Godot 4.7.2): `instance uniform float` and `instance uniform vec4` are
  accepted in `canvas_item` shaders, and two squares sharing one material drew 0.25 and 0.75 grey
  from their own instance values under `gl_compatibility`. `instance uniform sampler2D` is
  refused ("not supported for sampler types").
- **Decision**: `painted_piece.gdshader`, `render_mode unshaded` (as the flash: the painted light
  is baked in, and the flash must reach full bone in the dark):
  - material uniform `mask : sampler2D` (one material per piece, nine in all, saved as resources
    and shared by both heroes, never local to scene);
  - instance uniforms `flash_amount` (0–1), `tint_color` (colour), `tint_strength` (0–1);
  - colour = the texture times the vertex colour (so `modulate` still works: the blink, the
    fallen hero's fade, a black fill for the silhouette check); inside the mask, mix toward the
    tint colour scaled by the pixel's own luminance (the painted light and shade survive) by
    `mask × tint_strength`; then mix toward bone by `flash_amount`.
- **`HeroLook`** (`hero_look.gd`, a child of `Body`): collects the `Art` sprites, sets the tint
  instance uniforms from `Tuning` each frame for the hero's player index, and the flash amount
  when `HitFlash` drives it (`hero_body.gd` overrides the flash setter to forward to it).
- **Rationale**: Instance uniforms remove per-hero material copies: both heroes' pieces share nine
  materials, and the per-hero values cost nothing to set. The mask must stay a material uniform.
- **Alternatives**: One `ShaderMaterial` per piece per hero (18 materials, every value set twice;
  works, more to keep in step); the mask in a `CanvasTexture`'s specular slot so one material
  covers all (clever but obscure; the slot means something else).

## R6. Look values in tuning

- **Decision**: three optional look values, read and checked by Rust's tuning code like every
  look value:
  - `look.players[i].tint_color`: colour, default white;
  - `look.players[i].tint_strength`: 0–1, default 0 (no tint);
  - `look.hero_world_rim`: pixels, 0 or more, default 0 (off).

  `tuning.json` sets player 1's strength to 0 and player 2's to about 0.8 toward a cold blue.
  `rim_color` and `weapon_tint` stay (the world rim's colours). Getters for GDScript in
  `tuning_store.rs`. Tests: defaults when absent, each bad value rejected with its field named.
- **Rationale**: F5 must retune the tint (acceptance check 5), and only the Rust tuning code can
  check values all-or-nothing. Optional keys keep the M8 tuning file loading (SC-004). The owner
  confirmed this Rust change is allowed (FR-016).
- **Alternatives**: GDScript constants (no F5; drops check 5); GDScript reading the JSON itself
  (breaks all-or-nothing reload).

## R7. Facing left and the world rim

- **Decision**: The body flips as today (`scale.x = facing`), the painted light with it
  (clarified). The `Rim` container stays: `Silhouette` also copies sprite pieces, as `Sprite2D`
  copies drawn with `rim_fill.gdshader` (the texture's alpha in a flat colour), placed onto their
  piece and moved toward the glow in screen space exactly as the M5a rim. For the hero, the rim
  width is `look.hero_world_rim` and the copies are hidden while it is 0; the colours are the
  player's `rim_color` and `weapon_tint` (M7). If facing left looks wrong in play, the owner
  raises the value with F5 and the chosen value is recorded in `tuning.json`; no new code.
- **Rationale**: A ready fallback for the one look risk the spec names, at no cost while off.
- **Alternatives**: A lighting correction shader planned up front (option B at clarify, not
  chosen); no fallback (a look problem late in the milestone would need new code).

## R8. Import, files and git

- **Decision**: Pieces and masks import as lossless (`compress/mode = 0`), no mipmaps; the pieces'
  sprites use linear filtering. The `.import` files are text and committed with the PNGs.
  `.gitignore` gains `art/source/*.png` (the keeper stays out of git, clarified) and
  `specs/*/screenshots/`. `export_presets.cfg` excludes `tools/*`.
- **Rationale**: VRAM compression smears painted edges; mipmaps are useless at half size and
  cost memory; only text and files the game needs go into git (clarified).

## R9. Verification

- **Decision**: Windowed check scripts in the scratchpad, as every milestone:
  - the hero's `Shape` holds no Polygon2D, every pivot has one `Art` with a texture, in every clip;
  - F2's boxes equal M8's (hurtbox, attack box, mounted hurtbox) to within 1 px, and a scripted
    fight on the M8 tuning gives the same damage, reach and timing;
  - every clip sampled across its length, the widest pose (largest painted bounds) saved as a
    screenshot, facing right and left, for both players, to `screenshots/` (git-ignored) for the
    owner's seam check;
  - a hit sets the flash on every piece; player 2's pieces carry the tint and player 1's none; an
    F5 change applies and a bad value is rejected with its field named;
  - one screenshot with `Body.modulate` black for the silhouette check (a check script, not a
    debug toggle in the game);
  - the frame rate with two heroes, encounter 3 and a cast (the M8 probe adapted), and the
    owner's measurement on the UHD 630.
- **Rationale**: Seams and looks are the owner's eye; boxes, timing, flash, tint and reload are
  checked by script so play is proven unchanged.

## R10. Size and split point

- **Decision**: Two halves. Code first (tuning values, shaders, `HeroLook`, `Silhouette` for
  sprites, the placing tool, tested on stand-in pieces cut from the M5b shapes), so the swap is
  ready when the art is; then the art passes, the swap, the checks and the owner's sittings.
- **Rationale**: The keeper may arrive late, and the code must not wait on it; the stand-in run
  also proves the tool before real art meets it.

## Found while implementing

- **The legs are placed from the torso.** They are the torso's siblings under `Hips`, so the
  painted hip joints would otherwise keep their M5b places whatever the painting does; the rig
  map's `parent` may name a sibling, whose position is then added. A leg's `end` is the sole of
  its foot, so the hip height follows the painted leg (the contract says so now).
- **The rig map carries what the tool needs beyond the contract's first draft**: `rest_length`,
  `hip_reference`, `remove` and `draw_order` (contract updated).
- **Stand-in proof (T014).** The M5b pieces drawn at 2 px per unit, with pivots and test masks
  (torso white), placed by the tool into `hero.tscn`: 0 polygons left; every clip sampled at 9
  points, 9207 polygon corners compared with the M8 silhouette, worst distance 0.000 units (the
  stand-ins sit at the rig's rest angles, so the tool's turns were 0: the turn itself is first
  exercised by the real art). In the stage: nine pieces found; a hit flashes all nine and fades;
  player 1 untinted, player 2 at 0.8; both heroes share each piece's material; the world rim is
  hidden at 0 and shows nine copies in the players' colours at 3. A mid-grey test sprite read
  back through `painted_piece.gdshader`: untinted 0.498 grey; tinted inside the mask
  (0.33, 0.53, 0.80), the same brightness; untouched outside it; flashed to bone. The M8 scene was
  restored byte for byte and the stand-ins deleted.
- **Check scripts must not name `HeroLook`'s class**: a script run with `-s` compiles the classes
  it names before the autoloads exist, and `HeroLook` uses `Tuning`; call its methods by name.
- **A tuning reload stalls the frame**, and physics catches up several steps before the next
  drawn frame; a check reading a drawn property after a reload waits for process frames.
