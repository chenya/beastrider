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
  sprites use linear filtering. The `.import` files are text and committed; the PNGs themselves are git-ignored (clarified
  after the cut: only text files go into git) and kept in the owner's Google Drive, with the path and
  checksums in `docs/art-files.md`.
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
- **The keeper was painted in GIMP by the agent, not generated by an AI tool** (2026-12-11, at
  the owner's request). A first attempt looked unfinished; the second, kept, shades each part as
  a rounded form lit from the upper right, with an oil-paint texture on the figure only. It is
  1024 × 1536 and was painted with each rig piece on its own layer, so the cuts follow real edges
  and every joint already has paint behind it. Its limits: a stiff pose and simple hands; an
  AI-generated keeper can still replace it later and be re-cut. `hero_source.txt` keeps the art
  bible's prompt, which did not make this image; the assets log (T024) records how it was made.
  The art bible gets the painted-in-GIMP route before the milestone is done.
- **T016: the owner accepted the keeper** (2026-12-11): all seven "Pick the keeper" checks pass.
- **T017 and T018: the cut lines.** Pass 1 removed the keeper's background (a contiguous colour
  select from the corner, grown 1 px and feathered 2 px: no grey fringe) and outlined each piece
  from the painting's own layers, so every outline includes the paint hidden behind other pieces:
  head with horns and neck; torso with mantle, kilt, belt and cloth; upper arm; forearm with fist;
  axe; near leg; the far arm and leg are not cut (pass 2 copies the near ones). The owner approved
  the cut lines without corrections (2026-12-11).
- **T019 to T021: pass 2.** Each piece is its painting layers merged, given the keeper's own
  texture (HSV noise, then oilify at radius 3), scaled with NoHalo by 146/1024 so the figure, sole
  to helm top (1347 px), is 192 px, cropped to its paint plus 2 px and exported without a colour
  profile or metadata. Joint overlap needed no extension: the layers already hold the paint behind
  each joint, and the axe's haft runs whole under the fist. The far limbs are copies of the near
  ones multiplied by `#a8aec0` (about 30% darker, a little cooler) and share their numbers.
  Painted bone lengths against the rig's rest lengths, in rig units: leg 42.5 (42), torso 37.4
  (40), head 18.6 (14), upper arm 14.7 (17), forearm 15.1 (16). The axe's end is on its haft at
  the socket, not the blade's centre, so the tool turns the haft onto the rig's bone and the
  blade faces forward. Masks are made at full size with the same scale and crop: white on the
  mantle, the kilt's fur hem, the red cloth, the boot cuffs and a 7 px band on each piece's lit
  edge (the painted rim), feathered 2 to 3 px.
- **The painted axe is much shorter than the M5b axe**: 23.8 rig units from fist to head against
  58. The attack box does not change (FR), so a swing may look short of what it hits; the owner
  checks it in play at T032, where the remedy, if needed, is a longer haft in the painting (a
  re-cut of the axe only), not a change to the box.
- **T022: no hand touch-up.** The reassembled preview shows no seam at any joint (each piece
  carries the paint behind its joints), so the owner skipped the touch-up (2026-12-11); seams are
  checked again in game at T030 to T032. The owner also chose to judge the axe's length in play.
- **T025: no hand steps.** The agent did every step of T017 to T021; the owner approved the cut
  lines and skipped the touch-up, and did nothing by hand. What changes the art bible's recipe is
  the keeper's source (painted in GIMP, with a layer per piece), recorded above for T040.
- **T026 to T031: the swap.** The tool placed all nine pieces: the hips lowered 0.79 units for the
  painted leg (64 keys shifted); the painted torso is shorter than M5b's, so the neck and shoulders
  sit about 6 units lower, inside the unchanged boxes. Checks: no polygons left; nine `Art`
  sprites with their materials and masks; the same 11 clips; in every standing clip the painted
  soles stay within 0.09 units of M8's ground line (the clips key a leg's bone end, not its toe,
  onto the ground; ride, lean and death leave it by design). The F2 boxes and the hero's position
  traced over 149 frames (standing, a swing each way, a walk, a turn) are identical with the
  painted and the M8 scene, and the four M8 checks pass on the painted hero (77 of 77). A hit
  flashes all nine pieces; player 2 is tinted at 0.8, player 1 not; the materials are shared; the
  world rim is hidden at 0.
- **The far shoulder needed the painting's offset.** At M5b's 14 units between the shoulders, the
  far upper arm stuck out behind the slimmer painted back (M5b's broad silhouette hid it). The rig
  map's new optional `copy_offset` puts it 6 units behind and 1 up, as in the keeper; the far
  hand then meets the haft in idle as M5b intended (contract updated). No widest pose shows a gap
  at the neck, shoulders, elbows, hips or the grip, facing either way, so T031 needed no re-cut.
- **T034: the tint holds in every state.** With player 2 joined, all nine of player 2's pieces
  carry `tint_strength` 0.8 and all nine of player 1's carry 0, idle, with player 2 mounted, with
  player 1 casting, stunned by a blow and fallen. Screenshots `screenshots/tint_<state>.png`.
- **T035: F5 retints live.** `#d85a5a` at 0.5 for player 2 reaches all nine pieces in the first
  frame drawn after the reload (HeroLook applies it in `_process`, so a check that reads straight
  after `process_frame` is one step early). `tint_strength` 2, `hero_world_rim` −1 and the colour
  `blueish` are each rejected naming `look.players[1].tint_strength`, `look.hero_world_rim` and
  `look.players[1].tint_color`, and the previous tint stays. The tuning file was restored byte for
  byte.
- **T037: encounter 3.** `screenshots/encounter3.png` and `encounter3_outline.png` (each hero's
  `Body.modulate` black): both heroes stand out against the dusk ground, and filled black the
  outline still shows the horns, the axe and the stance.
- **T038: frame rate.** The M8 probe unchanged (two painted heroes, encounter 3 with its beast
  rider and the two-player extras, F1 open, a cast at 10 s, 30 s) held 59–61 fps on two runs. A
  split probe put the GPU at about 3 ms a frame and render CPU at about 1 ms in every stage. One
  earlier run read 1–2 fps throughout, and the same probe with the M8 hero dropped to 1–2 fps
  part-way through, so that was the machine, not the art: most likely the game window was hidden
  (GNOME throttles hidden windows to about 1 fps), with the machine's swap full at the time.
- **The rider stood instead of sat: the legs got knees (T032, owner, 2026-12-11).** Each painted leg
  was one piece turning at the hip, so the ride clip's legs (near 38° forward, far 28° back) made a
  straight-legged stride on the beast's flank; the M8 silhouette had the same pose, hidden by its
  near-black legs on the near-black beast. Angling both legs forward was not enough, so (owner's
  choice) each leg was cut in GIMP over MCP at the knee (18.75, 48 in the leg's pixels) into a
  thigh and a shin+boot, each keeping a 6 px disc round the knee: eleven pieces and masks. The
  tool learnt to create pivots the M8 rig lacks (`ShinFront`, `ShinBack`, held straight in every
  clip), a hip chain (thigh, shin), and per-clip keys from the rig map; the ride clip's legs are
  now thigh −1.2 and shin +1.3 (near), −1.0 and +1.15 (far), scale 1. With the knee straight the
  two halves reassemble the painted leg (13 edge pixels differ), the hips drop 0.78 as before, and
  T027's soles stay within 0.8 units of M8's ground line (the shin's bone end lies on the
  hip-to-sole line, not exactly on the sole).
- **The owner's play checks passed** (T032, T033, T036 and T039, 2026-12-12), after the knees: solo,
  facing left, co-op, and encounter 3 in co-op with a cast. No tuning value was changed, so
  `look.hero_world_rim` stays 0 (the mirrored painted light is fine), player 2's tint stays
  `#5a8fd8` at 0.8, and the painted axe keeps its length.
- **T040: the art bible now tells the recipe as it was done**: the keeper painted in GIMP with a
  layer per piece, no touch-up by hand, the legs cut at the knee, the masks and the Google Drive
  step added, and its open questions answered.
- **T041: every check rerun on the painted hero** (2026-12-12): M8, M7, M6b, the M6a stage scripts,
  the arena suite and M9a's own. All pass except the body-covers-the-box check below. Adapted,
  because they looked for the hero's `Polygon2D` pieces: M7 `us5` and M5b `t017`, `t019`, `t027`,
  `t029` and `t031_m5a`. They now read the eleven `Art` sprites by their solid pixels, count them
  (so none passes on an empty list) and measure the rim at `hero_world_rim` 3 instead of
  `rim_width`. M9a's `t027` loads the M8 scene from a copy outside the project.
- **Three checks misbehaved in the long run and passed when rerun.** The boss fight and M9a `t034`
  stopped part-way with no error, and M5b `t022` (breathing, planted feet) failed 4 of 21. Run in
  turn on the painted and the M8 hero, twice each, `t022` and the boss fight passed every time on
  the painted hero (the M8 hero failed one boss-fight check once); `t034` passed on its rerun. So
  it was not the art; the cause was not found, window timing being the likely one.
- **The painted body is slimmer than its hurtbox.** At rest the torso, head and legs span 25 px of
  the 48 px box (41 px with the arms); the silhouette's spanned 50. About 12 px behind the back is
  empty, so a blow there can look like a near miss. The box is unchanged (FR, SC-003) and the owner
  passed the boxes by eye at T032. The owner accepted the
  slimmer body after playing the release build (2026-12-13). If it ever bothers play, the remedy is
  a broader painting.
- **T042: the language server found eight warnings** that a headless load and `--check-only` do not
  show: six in `apply_cutout_art.gd`, two in `silhouette.gd` (shadowed names, one mixed ternary).
  Fixed; the tool rebuilds the same scene from M8's, and the checks that touch both scripts pass
  again.
- **T043: the release export** holds the painted pieces and masks and nothing from `tools/`, and
  starts cleanly. Every forced quit prints "1 ObjectDB instance was leaked at exit": one `Timer`.
  An export with the M8 hero prints it every time too, so it is not M9a's (M8 saw it once in five).
- **The owner passed the release build** (T043, T044, 2026-12-13): the painted hero and player 2's
  tint show, the debug keys do nothing, and solo and co-op play as before.
