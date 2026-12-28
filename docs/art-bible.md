# Beastrider Art Bible: The Hero

Dec 11, 2026 · @chen

The hero gets real painted art by generating one full-body image with an AI image tool, cutting it into rig pieces in GIMP through the coding agent, and fixing the joints by hand. This doc is the recipe; grunt, brute, Warlord and beast reuse the style guide and the method. M9a ran it for the hero with a few changes, listed in [How the hero was made](#how-the-hero-was-made-m9a).

## Style guide

Every Beastrider character is painted in one shared look: grim painterly fantasy at dusk, lit by a burning sky from the upper right. The look is described by its qualities, never by an artist's name, so every character stays original.

**The style paragraph.** Paste this, unchanged, into every image prompt:

> Painterly fantasy illustration with visible brush texture, heavy chiaroscuro, stylised heroic anatomy with strong silhouettes, desaturated earth tones with ember and blood-red highlights. Warm orange dusk light from the upper right rims the edges facing it; deep cool shadow on the left side. Full body, strict side view facing right, plain flat light grey background, whole figure visible from head to feet, nothing cropped. No text, no frame, no scenery, no cast shadow on the ground.

| Element | Rule |
| --- | --- |
| Light | One warm key light from the upper right, matching the M5a sky glow. No light from the left or front. |
| Palette | Bone, ember orange, blood red, iron grey, earth brown, near-black shadow. One accent colour per character at most. |
| Values | Shadow side dark enough that the figure still reads as a silhouette at a glance. |
| Pose | Side view, facing right, limbs slightly apart so no limb hides another. |
| Outline | Each character's shape must be recognisable filled solid black: the M5a silhouette rules still apply. |

Don't: name any real artist, copy any existing painting or game character, use front or three-quarter views, add a background scene, or mix light directions between characters.

## The hero: character brief

The hero is a scarred, grim barbarian who fights so others don't have to: heavy, patient and unstoppable once moving. Everything about the design should say weight and endurance, not speed. Names and backstory are open; these notes cover only what the art must show.

| Aspect | Brief |
| --- | --- |
| Personality | Grim, protective, weary but unbroken. Three words: weathered, stubborn, steady. |
| Silhouette | Broad shoulders, thick arms, slightly forward lean. Horned iron helm (two horns curving forward and up) as the signature shape, kept from M5a. |
| Body | Muscular and scarred, bare arms, bound forearms. Not a bodybuilder: a worker's strength, heavy through the chest and back. |
| Clothing | Fur mantle over the left shoulder, leather harness across the chest, wide belt with a bronze buckle, short fur-trimmed kilt over leather leggings, wrapped worn boots. |
| Weapon | Two-handed great axe with a single crescent iron blade, dark wood haft wrapped in leather, longer than the hero's legs. Kept from M5b. |
| Colours | Iron grey helm and blade, dark brown leather and fur, tanned skin in warm shadow. Accent: one faded red cloth strip at the belt. |
| Face | Mostly hidden by helm shadow; a hard jaw, beard, one visible eye glint. No expression needed. |
| Player 2 | Same character; told apart in game by a blue tint on cloth and rim (see open questions), not a second painting. |

## Generating the image

Generate one full-body image of the hero, pick the best of several, and cut every piece from that single image so all pieces match. Use a portrait aspect ratio (2:3 or 3:4) and the highest resolution the tool offers, ideally at least 1024 pixels tall.

**Prompt** (the style paragraph goes after it, unchanged):

> A grim, scarred barbarian warrior, broad-shouldered and heavily muscled, wearing a horned iron helm with two horns curving forward and up, a fur mantle over his left shoulder, a leather chest harness, a wide belt with a bronze buckle and a faded red cloth strip, a short fur-trimmed kilt, leather leggings and wrapped worn boots. Bare scarred arms with leather-bound forearms. He stands in a neutral relaxed pose, feet apart, knees slightly bent, both arms held a little away from his body. His right hand (the near hand) grips a two-handed great axe with a single crescent iron blade and a long leather-wrapped haft, held low and angled forward and down, away from his legs, so the axe does not overlap his body. His left arm hangs slightly behind him.

**Pick the keeper.** Generate at least eight, then choose the one that passes every check:

- [ ] Strict side view facing right, whole body visible, feet on one level.
- [ ] Near arm and both legs clearly separated from the torso, with background showing between them.
- [ ] The axe crosses nothing but the hand holding it.
- [ ] Light comes from the upper right only; the left side falls into shadow.
- [ ] The helm's horns read clearly when you squint.
- [ ] Hands have a believable number of fingers, or are hidden in a fist.
- [ ] Plain background with no scenery or floor shadow.

If the tool supports image editing (inpainting), fix small flaws on the keeper rather than regenerating. Save the keeper as `art/source/hero_source.png` with the prompt next to it in `art/source/hero_source.txt`.

## Cutting plan

The keeper is cut into the same pieces as the M5b rig, each exported as its own transparent PNG with extra paint past every joint so nothing gaps when a limb rotates. The agent does the cutting, the overlaps and the exporting in GIMP; a hand touch-up follows only if a seam shows.

| Piece | File | Pivot (joint it rotates around) | Overlap needed |
| --- | --- | --- | --- |
| Head and helm | hero\_head.png | Base of the neck | Neck extends about 10% down into the torso |
| Torso (with mantle and belt) | hero\_torso.png | Hips | Hip area extends down into the kilt |
| Near upper arm | hero\_arm\_upper\_near.png | Shoulder | Rounded shoulder cap extends into the torso |
| Near forearm and fist | hero\_arm\_lower\_near.png | Elbow | Rounded elbow extends into the upper arm |
| Far upper arm | hero\_arm\_upper\_far.png | Shoulder | Same as near upper arm |
| Far forearm | hero\_arm\_lower\_far.png | Elbow | Same as near forearm |
| Near thigh | hero\_thigh\_near.png | Hip joint | Top of thigh extends up under the kilt; a round disc around the knee |
| Near shin and boot | hero\_shin\_near.png | Knee | A round disc around the knee, so the bent knee never opens |
| Far thigh, far shin | hero\_thigh\_far.png, hero\_shin\_far.png | Hip, knee | Same as the near ones |
| Axe | hero\_axe.png | Centre of the fist | Haft continues through where the fist was |

1. **Background.** Remove the plain background so everything outside the figure is fully transparent. Keep edges soft (slightly feathered), not jagged.
2. **Cut along joints.** Cut each piece at the middle of its joint, then use a copy of the area beyond the cut as the overlap: the piece should continue a little past the joint so it hides the gap when it turns.
3. **The axe and the fist.** Cut the axe off at the fist, then repaint the haft through the area the fist covered. In Godot the fist is drawn on top of the axe, so the join stays hidden.
4. **Far limbs.** The side view hides the far arm and leg. Make them by copying the near limb, then darkening it by about 30% and shifting it slightly cooler, so it reads as further from the light. This is the classic cutout trick. The far arm is two pieces, copied from the near upper arm and the near forearm, because the rig bends the far arm at the elbow too; each leg is two pieces, thigh and shin, because a rider sits with the knee bent.
5. **Hand touch-up, if needed.** Smooth any visible seam in the overlap areas by hand in Krita or GIMP. Expect about an hour the first time. The hero needed none.
6. **Export.** PNG with transparency, no colour profile, sRGB. Scale so the whole hero is twice its in-game height in pixels (crisp on screen), with every piece at the same scale. Save to `godot/art/hero/`.
7. **Pivot list.** Write `godot/art/hero/pivots.txt` with each piece's pivot position in pixels, measured from that piece's top-left corner, so the rig can place them exactly.
8. **Tint masks.** For every piece, export `hero_<piece>_mask.png` at the same size: white on cloth, fur trim and the painted rim light, black elsewhere, with softened edges. The game recolours only the white areas for player 2.
9. **Store the images.** Images do not go into git. Upload the keeper, pieces and masks to Google Drive and refresh the checksums, following [art-files.md](art-files.md).

## Prompt for the coding agent (GIMP over MCP)

Paste this to your coding agent once the keeper is saved. It works in two passes so you approve the cut lines before anything is exported.

```text
Using the GIMP MCP tools, prepare the Beastrider hero's cutout pieces from art/source/hero_source.png, following the Cutting plan in the Beastrider Art Bible.

Pass 1 (stop after it):
1. Open the image in GIMP. Remove the plain grey background to full transparency, with slightly feathered edges.
2. Propose the cut for each piece in the Cutting plan table (head, torso, near upper arm, near forearm with fist, near thigh, near shin and boot, axe) as a selection or polygon, and show me a preview image with every cut line drawn on the figure in a bright colour, labelled.
3. Wait for my approval or corrections.

Pass 2 (after I approve):
4. Put each piece on its own layer, extending each one past its joint by roughly 10% of the piece's length using the image content beyond the cut.
5. Cut the axe off at the fist and continue the haft through the area the fist covered.
6. Make the far upper arm, far forearm, far thigh and far shin by duplicating the near ones, darkening by about 30% and shifting slightly cooler.
7. Scale all layers together so the full figure is twice the hero's in-game height, keeping one shared scale.
8. Export each layer as a transparent sRGB PNG into godot/art/hero/ with the file names from the table.
9. Write godot/art/hero/pivots.txt with each piece's pivot in pixels from its own top-left corner.
10. Export a tint mask for each piece, hero_<piece>_mask.png, the same size as the piece: white on cloth, fur trim and painted rim light, black elsewhere.
11. Show me a preview of all pieces reassembled in the original pose, so I can check for gaps.

Do not touch any other file in the repository.
```

The approval stop after pass 1 matters: where a shoulder or hip is cut is an artistic call, and fixing a bad cut after export means redoing every later step.

## How the hero was made (M9a)

What differed from the recipe above, and what to carry into the next character:

- **The keeper was painted in GIMP by the coding agent, not generated by an AI image tool.** The owner accepted it against the same seven checks. It is simpler and flatter than the prompt aims for, but it reads well at the hero's in-game size. An AI-generated keeper can still replace it: save it, cut it again and rerun the placing tool.
- **Each rig piece was painted on its own layer.** The paint behind every joint already existed, so no overlap had to be invented, no seam showed, and nothing was touched up by hand. A generated keeper is one flat image and will need the overlap steps as written.
- **The legs need knees from the start.** They were first cut as one piece each, and the mounted hero looked as if he stood on the beast. Cutting thigh and shin apart, with a round disc of paint at the knee on both, fixed it. Any character that rides needs the same cut.
- **The far arm sits closer to the near one than in the silhouette rig.** The painted back is slimmer, so the far shoulder stuck out until the rig map moved it (`copy_offset`).
- **The painted axe is much shorter than the silhouette's**, while the attack box stayed the same. The owner judged it in play and kept it.
- **Placing is done by a tool, not by hand.** `godot/tools/apply_cutout_art.gd` reads `pivots.txt` and the character's rig map (`godot/tools/rigs/hero.json`) and updates the scene.

## Assets log and open questions

The constitution requires every non-placeholder asset to be logged with its source and licence. Add one row per source image to the assets log in the repository:

| Field | Example |
| --- | --- |
| Asset | hero\_source.png and the eleven hero\_\*.png pieces cut from it |
| Source | AI image tool (name and model version), or who painted it and in what |
| Date | The day it was generated |
| Prompt | Pointer to art/source/hero\_source.txt |
| Licence or terms | The tool's terms for generated images on the plan used, with a link, checked on the day |
| Edits | How it was cut and exported, and any touch-up by hand |

Questions M9a answered:

- [x] **Player 2's look.** A shader tints only the cloth, fur trim and painted rim light toward blue, using each piece's mask. The colour and strength are in the tuning file's `look` section.
- [x] **Rim light.** The painted warm edge replaces the M5a code rim for the hero, and looks right facing left too, so the optional code rim (`look.hero_world_rim`) stays at 0. Enemies keep their code rim until they are painted.
- [x] **Hit flash.** The same shader blends every piece to white.
- [x] **Hitboxes.** They stayed as tuned; only the art was scaled to fit them.

## The grunt (M9b)

The grunt is the enemy players see most, so it must read instantly in a crowd and look like it belongs in the painted hero's world, using the recipe that worked in M9a: the coding agent paints it in GIMP, one layer per rig piece, with the painted hero open beside it as the style reference.

| Aspect | Brief |
| --- | --- |
| Personality | Starved, cowardly, vicious in packs. Brave only when others are near; flinches when hit. |
| Silhouette | Hunched and forward-leaning, head low, shoulders rounded. A ragged hood with a torn, pointed tip is the signature shape, kept from M5a. Shorter than the hero by about a head and much thinner. |
| Body | Wiry and underfed, long arms, knobbly joints, bare grey-brown skin on the forearms and shins. |
| Clothing | Ragged hooded cloak in dirty bone and ash tones, a crude leather belt hung with a bone charm, wrapped feet. No armour. |
| Weapon | A short, notched, hooked blade, crude and rusted, held in the near hand. Clearly smaller than the hero's axe. |
| Colours | Ash, bone, dried-blood brown. Accent: dull yellow eye glints in the hood's shadow. No blue, which is player 2's colour. |
| Light | Same as the hero: warm dusk light from the upper right, deep shadow on the left. |

**Pieces.** Grunts ride the beast in M8, so cut the legs at the knee from the start: head and hood, torso and cloak, near upper arm, near forearm with fist, far arm, near thigh, near shin, far thigh, far shin, blade. Keep the striking arm and the blade on their own layers: M9b's new telegraph glow lights the piece that is about to strike.

**Size check while painting.** Before exporting, compare the grunt's body width with its hurtbox from the tuning data, in pixels at in-game scale. The hero came out at 25 px in a 48 px box; aim for the grunt's body to fill at least two thirds of its box, so hits never seem to land on thin air.

**Prompt for the coding agent:**

```text
Using the GIMP MCP tools, paint the Beastrider grunt for M9b, following the grunt brief and the style guide in docs/art-bible.md, with the painted hero pieces in godot/art/hero/ open as the style reference.

Pass 1 (stop after it):
1. Paint the whole grunt in a strict side view facing right, one layer per piece from the brief's piece list, at the same scale convention as the hero (twice in-game height).
2. Show me a preview of the assembled grunt beside the hero, and a second preview with the grunt filled solid black, so I can judge the style match and the silhouette.
3. Report the body width against the grunt hurtbox width from the tuning data, in pixels at in-game scale.
4. Wait for my approval or corrections.

Pass 2 (after I approve):
5. Extend each piece past its joint, export transparent sRGB PNGs to godot/art/grunt/, write pivots.txt and a rig map for the placement tool, and make per-piece masks only if a later tint needs them (none for now).
6. Show a reassembled preview to check for gaps.

Do not touch any other file in the repository.
```

## How the grunt was made (M9b)

The [brief](#the-grunt-m9b) was followed as written, and the owner approved the painting at the first showing. What to carry into the brute:

- **Every joint's zero rotation is the approved painting.** The rig map gives each piece the direction it was painted in (`rest_direction`), so a clip with all turns at 0 shows exactly what was approved, and the placing tool reports "turned 0.0 deg" for every piece.
- **Clips live outside the scene**, in `godot/world/grunt_clips.tres`, and `godot/world/grunt_visual.tres` says which clip plays in which state, how fast the walk is and which pieces glow. Scripts are shared: a new character needs art, a rig map, clips and that one file.
- **Clips are built from poses** by `godot/tools/build_grunt_clips.gd`. To change an animation, change its poses there and run it again; a hand edit to the clips file is lost on the next run. The brute's clips can start from a copy with its own leg measurements and poses.
- **Feet are placed first and the legs worked out from them.** Keying foot positions and calculating hip and knee turns kept the planted foot within 0.04 px of its spot. Keep the hips a few pixels below the painted height in every moving clip, or the legs run out of reach.
- **Falling, lying and getting up need a ground check.** A turned hip pushes feet below the ground line, so the body is lifted until no sole is under it.
- **The striking limb glows; nothing else does.** Each glowing piece has a second copy of its painting added on top in ember orange. It reads because the cloak is grey-green and dark: keep the brute's striking arm and club away from orange.
- **A seated pose needs the thighs well forward.** With the hips 13 px above standing height and the knees bent by about 50°, the grunt sits on the beast instead of standing on it.

## The brute (M9c)

The brute is the heavy enemy: slow, armoured in hide, and the one players learn to fear when it joins a wave. It can't be stopped once it swings, so its painting must say "get out of the way" before it moves. It is painted the same way as the grunt, with the painted hero and grunt open beside it as style references, and it keeps the grunt's piece structure, apart from a second piece in the far arm, so the grunt's clip script can be copied as a starting point.

| Aspect | Brief |
| --- | --- |
| Personality | Dull, patient, unstoppable. Moves like a falling wall, never hurries, and never flinches mid-swing. |
| Silhouette | A giant: heavy rounded shoulders and a broad barrel body above short thick legs, the back sloping naturally from the neck to the waist with no hump, and a bald head on a thick neck as its highest point. About twice as wide as the hero, and taller by a quarter to a third. Recognisable filled black from its bulk alone. No horns, hood, cape or crown: those belong to the hero, the grunt and the Ash Warlord. |
| Body | Thick, heavy limbs, a barrel chest, a short thick neck, long arms ending in fists as big as its head. Grey-brown skin crossed with old scars, colder and darker than the hero's. |
| Clothing | A fitted vest of stitched hide with a studded strap across the chest, a hide pad on the near shoulder, iron bands on the forearms, a heavy belt of chain, a ragged hide kilt, bare feet with wrapped ankles. |
| Weapon | A huge club of blackened wood that swells towards a blunt end, bound with iron bands and studded with iron, held in the near hand alone. Visibly heavier than the hero's axe, which takes two hands. The thick end is about as big as the brute's head. |
| Resting pose | Feet wide, weight forward, the club held low in front with its thick end just above the ground. The wind-up then lifts it high behind the shoulder, the biggest change of outline the brute can make. |
| Colours | Iron dark, ash grey, dried-mud brown. Accent: one stripe of dull ember-red war paint across the face, and nowhere else. No orange or red on the near arm or the club, where the ember glow has to show; no blue, which is player 2's colour; no yellow eye glints, which are the grunt's. |
| Light | Same as the others: warm dusk light from the upper right, deep shadow on the left. Keep the warm edge thin on the near arm and the club. |

**Pieces.** Eleven: head, torso (with the hide vest, strap, belt and kilt), near upper arm, near forearm with fist, far upper arm, far forearm with fist, near thigh, near shin, far thigh, far shin, club. The brute never rides, but its legs still need knees to walk, to fall and to get up. The far arm is two pieces, unlike the grunt's, because an arm this big has to bend when it pushes itself off the ground. The near upper arm, the near forearm and the club will glow in the wind-up, so each stays on its own layer.

**Sizes.** All at in-game scale, from the tuning data, which doesn't change:

| Measure | Target | Why |
| --- | --- | --- |
| Height, sole to crown | 120 to 130 px | The hurtbox is 140 px tall; the hero stands 96 px and the grunt 83.5 px |
| Body width, without arms and club | At least 48 px, better 55 px | Two thirds of the 72 px hurtbox is 48 px |
| Arms and shoulder armour past the hurtbox, at rest | At most 8 px on each side; head and body stay inside, the club is free | As far as the silhouette brute's arms go today, so blows that look like hits are hits |
| Reach of the club at full stretch | About 110 px in front of the body's centre | The blow lands up to 111 px out: half the hurtbox (36 px) plus the attack's reach (75 px) |

**How it should move.** These are for the clips, but the painting has to allow them:

- **Walk:** 100 px a second against the grunt's 150, so short, heavy steps with a dip on every one.
- **Wind-up:** 0.7 seconds, the longest of any common enemy. The club goes up slowly, then hangs at the top just before it falls.
- **Strike and recovery:** the club comes down in front and stays there while the brute drags it back. Those 0.6 seconds are the player's chance.
- **Being hit:** outside its attack it gives a short shudder and settles; it doesn't stagger like the grunt. During its attack a blow only flashes it white and the swing goes on.
- **Knocked down:** the spell floors it like any other enemy. It falls like a tree, lies still and pushes itself up on both arms.

**Prompt for the coding agent:**

```text
Using the GIMP MCP tools, paint the Beastrider brute for M9c, following the brute brief and the style guide in docs/art-bible.md, with the painted hero pieces in godot/art/hero/ and the grunt pieces in godot/art/grunt/ open as the style reference.

Pass 1 (stop after it):
1. Paint the whole brute in a strict side view facing right, in the brief's resting pose, one layer per piece from the brief's piece list, at the same scale convention as the others (twice in-game height). Paint each piece past its joints from the start, with a round disc at each knee and elbow.
2. Show me a preview of the assembled brute beside the hero and the grunt at the same scale, and a second preview with all three filled solid black, so I can judge the style match and the silhouette.
3. Show me a rough wind-up pose, with the near arm and the club raised behind the shoulder and tinted ember orange, so I can judge the telegraph before the art is final.
4. Report the height, the body width against the hurtbox width, and the club's reach against the attack's, in pixels at in-game scale.
5. Wait for my approval or corrections.

Pass 2 (after I approve):
6. Export transparent sRGB PNGs to godot/art/brute/, and write pivots.txt there and the rig map godot/tools/rigs/brute.json for the placement tool. The rig map's rest directions match the painting, so zero rotation shows exactly what I approved. No tint masks.
7. Show a reassembled preview with every joint turned 40 degrees both ways, to check for gaps.
8. Save the layered file as art/source/brute_layers.xcf, put the images in Google Drive, and update docs/art-files.md, docs/art-files.sha256 and docs/assets-log.md.

Do not touch any other file in the repository.
```

## How the brute was made (M9c)

The [brief](#the-brute-m9c) was followed and the owner approved the painting, but asked for a change once the brute was in the game: the upper back was too big. The torso, the head and the near shoulder pad were repainted, and the brief above describes the new figure. What to carry into the Warlord:

- **Judge the outline in the game before finishing the clips.** The still preview was approved with a shoulder hump that the owner disliked once it moved. Place the pieces and show a walk and a wind-up beside the hero first; a change of shape after that costs a repaint, a new export and new lying poses.
- **The grunt's shared parts were enough.** The brute added its art, a rig map, clips and `godot/world/brute_visual.tres`, and swapped the figure in `godot/world/brute.tscn`. No shared script, material or tool changed, and the fight came out identical step for step.
- **Copy the clip script, then change the measurements and the poses.** `godot/tools/build_brute_clips.gd` started as the grunt's. The brute's heel lifts in a step and its foot turns about the toe, so check heel and toe separately for sliding; a planted foot drifts 0.06 px at most.
- **A lean can supply missing reach.** The club reaches 97 px with the body upright, and the blow lands up to 111 px out. Leaning the torso about 15° forward in the strike brings the club to 110 px.
- **A change to the back changes every lying pose.** Without the hump to prop the body up, the fall and the deaths had to lean further back and drop the head.
- **Keep the glow on the upper arm.** When a brute winds up 36 px from the edge of the screen, the club and the forearm are out of sight, and the glowing shoulder is the warning that remains. The owner still saw every hit coming.

## The Ash Warlord (M9d)

The Warlord is the stage's final opponent: tall, armoured, deliberate, the one figure on screen that should look like it rules the others. It is painted the same way as the grunt and brute, with all three painted characters open as style references. Lesson from M9c: the brute's oversized back only showed once it stood in the game, so the Warlord gets an in-game look at real scale before the owner approves the painting.

| Aspect | Brief |
| --- | --- |
| Personality | Cold, proud, unhurried. Every move is deliberate; it never flails. |
| Silhouette | Tall and upright, clearly taller than the brute but slimmer, with a tall crown of blackened horns or spikes as the signature shape, and a long-bladed polearm that reaches above its head when held upright. Upright where the brute hunches and the grunt crouches, so the three never read alike. |
| Body | Lean, long-limbed and powerful, mostly hidden under armour. |
| Armour and clothing | Overlapping plates of soot-blackened iron, edged in dull bone, with a tattered ash-grey cloak hanging from the shoulders to the calves. |
| Weapon | A long polearm with a broad, curved single-edged blade and a dark iron haft, longer than the Warlord is tall, held in both hands. |
| Colours | Soot black, iron grey, ash grey, bone. Accent: deep crimson in the crown's cracks and the cloak's lining. Not ember orange, which is the telegraph glow, and not blue, which is player 2's. |
| Phase two | The crimson in the crown cracks and armour seams brightens to a smouldering glow. It must stay clearly redder and steadier than the orange telegraph glow, so players never confuse "angrier" with "about to strike". |
| Light | Same as everyone: warm dusk light from the upper right, deep shadow on the left. |

**Pieces.** Head with crown, torso with armour, cloak (its own piece behind the torso, so it can sway), near upper arm, near forearm with fist, far upper arm, far forearm with fist, near thigh, near shin, far thigh, far shin, polearm. The polearm attaches to the near fist; the far fist is posed in each clip to sit on the haft, so the grip looks two-handed. The polearm, both arms and the crown's crimson seams need separate layers: the arms and polearm carry the telegraph glow, and the seams carry the phase-two glow.

**Size check while painting.** Body width at least two thirds of the Warlord's hurtbox width, as for the others.

**Prompt for the coding agent:**

```text
Using the GIMP MCP tools, paint the Beastrider Ash Warlord for M9d, following the Ash Warlord brief and the style guide in docs/art-bible.md, with the painted hero, grunt and brute (godot/art/hero/, grunt/, brute/) open as style references.

Pass 1 (stop after it):
1. Paint the whole Warlord in a strict side view facing right, polearm held upright, one layer per piece from the brief's piece list, plus a separate layer for the crimson crown and armour seams, at the same scale convention as the others.
2. Show me a preview beside the hero, a grunt and a brute, and a second preview with all four filled solid black.
3. Place the assembled Warlord, unrigged, into a temporary scene at its final in-game scale on the stage, beside a brute and the hero, and show me a screenshot. Do not commit that scene.
4. Report the body width against the Warlord's hurtbox width from the tuning data, in pixels at in-game scale.
5. Wait for my approval or corrections.

Pass 2 (after I approve):
6. Extend each piece past its joint, export transparent sRGB PNGs to godot/art/warlord/, export the seam layer as its own PNG, and write pivots.txt and a rig map for the placement tool.
7. Show a reassembled preview to check for gaps.

Do not touch any other file in the repository.
```

## How the Ash Warlord was made (M9d)

The [brief](#the-ash-warlord-m9d) was followed, and the owner approved the painting and then the first three moves without corrections. What to carry into the beast:

- **Three moves before the other twelve.** The walk, the Cleave's draw-back and the Charge's warning were shown in the real fight before anything else was animated. Nothing had to be repainted, but a change then would have cost three clips and not fifteen.
- **The animator is shared by asking, not by copying.** `godot/world/enemy_animator.gd` plays clips and lights the glow; a small source script for each class tells it what the fighter is doing (`enemy_anim_source.gd`, `boss_anim_source.gd`). A new class needs a source of its own and no change to the animator.
- **Two hands on one weapon: place the fists and work the arms out.** A pose names the near fist's place, the polearm's turn and where the far hand grips. `godot/tools/build_warlord_clips.gd` solves both arms, so the far hand is on the haft at every key.
- **Armoured feet do not bend.** Foot and shin are one piece, so a foot whose shin tilts has to rise onto its toe. The clip script does that for every pose.
- **A cloak needs its own lean.** It hangs behind the legs from the shoulders, so when the body leans forward it drifts in front of them unless it is turned back, and it goes through the ground when the figure kneels. The sway from walking is a separate script on the cloak's picture, on top of the clips.
- **A second glow stays apart by place as well as colour.** The crimson is only on the crown, chest and kilt, the ember only on the arms and the polearm, and the crimson never moves while the ember comes and goes.
- **Check the attack poses filled black, side by side.** Drawn back, level, raised and low are four shapes; the phase shift first passed through a level polearm, which looked like a Charge, and was changed.

## The beast (M9e)

The beast is the game's namesake: a low, two-legged reptilian mount that a grunt rides in on and a hero can steal. It is the only character that carries another, so its painting is judged with a rider on it as much as alone. It is painted the same way as the others, with the painted hero, grunt, brute and Warlord open as style references. It is the last silhouette.

| Aspect | Brief |
| --- | --- |
| Personality | A beast of burden that is still half wild: heavy, patient under a rider, vicious with its tail. It doesn't fight on its own; it only stands, carries and sweeps. |
| Silhouette | Long and low, wider than it is tall: a level back with no hump, a big head with long toothed jaws carried low and forward on a short thick neck, and a long, heavy tail behind that is the signature shape. Two powerful hind legs bent like a bird's, and two small forelimbs held under the chest. Nothing like the upright humans on its back. |
| Body | Thick scaled hide over a barrel body, heavy thighs, a deep jaw. A low ridge of bone spines along the neck and tail, stopping before the saddle. |
| Saddle and gear | A worn leather saddle lying low and flat on the back, with nothing that stands up like a hump, its seat where a rider's hips sit, with a girth strap under the belly and a short, frayed rein to the jaw. Crude, as if the grunts made it. |
| Colours | Dusky olive-grey hide, darker along the back, a dull bone belly, bone spines, dark leather. Accent: pale bone on the spines and claws, and nothing bright. No ember orange or red on the tail, where the ember glow has to show; no blue, which is player 2's; no yellow eye glints, which are the grunt's; no crimson, which is the Warlord's. |
| Light | Same as everyone: warm dusk light from the upper right, deep shadow on the left. |

**Pieces.** Sixteen: head with jaw and rein, neck, torso with saddle and girth, near forelimb, far forelimb, near thigh, near shin, near foot, far thigh, far shin, far foot, and the tail in five pieces, base, upper, middle, lower and tip, so it curves as it whips. The feet are their own pieces, unlike the Warlord's armoured ones: a bird-like leg steps on its toes, and the foot has to stay flat on the ground while the shin turns. The tail pieces will glow in the sweep's wind-up, so they stay on their own layers, apart from the body.

**Sizes.** All at in-game scale, from the tuning data, which doesn't change. The beast can't be hit, but its box is how wide it is for mounting and for the edges of the screen:

| Measure | Target | Why |
| --- | --- | --- |
| Body box | 200 wide and 150 tall | `beast.body_width` and `beast.body_height` |
| Height, feet to the top of the back or head | 100 to 115 px | Inside the box, low enough that the neck never stands up: the first painting, at 132 px, looked like a camel |
| Body width, head and torso without the tail | At least 133 px, inside x from −100 to 100 | Two thirds of the box, as for the others |
| Saddle seat | 70 px above the beast's feet, at the middle of the body | Riders are drawn `saddle_height` (70) px higher; the seated hero's and grunt's hips must land on the seat, their legs either side of the flank |
| Tail at full stretch | Reaches 135 to 160 px either side of the centre in the sweep | Each half of the sweep starts at the beast's feet, so it hits out to `tail.reach` (150) from the centre, up to 90 px high. The tail can be as long as that at rest; it reads as long because it is the biggest shape behind the body |

**How it should move.** These are for the clips, but the painting has to allow them:

- **Idle:** stands with its head low and breathes; the bob is slow. An idle beast without a rider waits where it was left.
- **Walk and run:** 170 px a second under a grunt and 380 under a hero, so the same stride has to work slowly and at a near sprint. Long steps on the toes, the body level enough to sit on, the tail held out behind for balance.
- **Tail sweep:** the tail is drawn back and up, then the beast spins and the tail lashes out where it was facing, so that it passes both sides of the beast, then it turns back and settles. Under a grunt the warning takes 0.55 seconds and is the player's cue; under a hero it takes 0.15. The spin is the end of the warning, so the tail arrives as the blow lands. The rider turns with the beast, and the saddle stays under them.
- **With a rider:** the rider stays on the seat through every step and sweep; their near leg hangs in front of the flank and their far leg is hidden behind it. A hit throws the rider off; the beast itself never flinches, because nothing can hurt it.

**Prompt for the coding agent:**

```text
Using the GIMP MCP tools, paint the Beastrider beast for M9e, following the beast brief and the style guide in docs/art-bible.md, with the painted hero, grunt, brute and Warlord pieces (godot/art/hero/, grunt/, brute/, warlord/) open as style references.

Pass 1 (stop after it):
1. Paint the whole beast in a strict side view facing right, unridden, standing, one layer per piece from the brief's piece list, at the same scale convention as the others.
2. Show me a preview beside the hero, a grunt, a brute and the Warlord, and a second preview with all five filled solid black.
3. Show the painted hero and the painted grunt seated on it at the tuned saddle height, so I can judge the seat before anything is exported.
4. Place the assembled beast, unrigged, into a temporary scene at its final in-game scale on the stage, beside the hero, and show me a screenshot. Do not commit that scene.
5. Report the height, the body width against the 200 px box, the saddle seat's height and the tail's length, in pixels at in-game scale.
6. Wait for my approval or corrections.

Pass 2 (after I approve):
7. Extend each piece past its joint, export transparent sRGB PNGs to godot/art/beast/, and write pivots.txt and a rig map for the placement tool.
8. Show a reassembled preview with every joint turned both ways, to check for gaps.

Do not touch any other file in the repository.
```

## How the beast was made (M9e)

The [brief](#the-beast-m9e) above describes the beast as it is now. The first painting was approved as a still and then rejected in play: the owner said it looked "like a camel" and its tail unnatural, so it was repainted, and called "much better" once played. What to carry into later characters:

- **Judge a mount with its rider, moving, before the clips.** The first beast passed as a still on the stage with both riders seated. Its upright neck (painted to a 130 px height target), a shoulder hump and the saddle's raised ends only read as a camel once it walked. The height target was lowered to 100 to 115 px, and the back made level.
- **A tail that whips needs five pieces with round ends.** Three straight pieces read stiff. The tail was painted whole, then cut into base, upper, middle, lower and tip, each round at both joints, so it bends 20° at every joint with no gap.
- **A sweep that passes both sides is a spin.** Slapping the tail up and down behind the beast missed the hero standing in front. The wind-up coils the tail, then the beast turns right round (its picture flipped in steps, never narrower than 0.3 so it is never edge-on), so the tail is arriving as the blow can first land. Turning during the strike instead showed a hit while the tail was still behind.
- **Bird-like legs need their own feet.** The foot stays flat while the shin turns. The placing tool puts the ankle, not the sole, on the ground, so the hips are raised by the ankle's height after placing.
- **A rider drawn over the beast hides its far leg.** The hero's `ride` and `lean` clips held their near leg differently and the leg jumped between them; both now use one pose, the grunt's, with the near thigh down the flank and the far leg hidden.
- **Step in place when moving only up or down the lane.** A stride there slid the planted feet about 59 px a step. `beast_march` lifts each foot and puts it down where it rose, and the walk and run are timed to the speed along the lane only, so slants do not slide either.
- **Draw the mount after its rider.** The beast was posed before its rider's step, so the tail glowed one frame after the grunt's arm. Giving the beast a later physics priority lines them up to the frame.
- **The shared parts were enough again.** The beast added its art, rig map, clips, `godot/world/beast_visual.tres` and its own animation source; the animator, glow, rig and clip approach were unchanged. The one rule that changed was the owner's: a rider now picks up potions with the beast's body too, because the ride limits kept potions by the screen's edge out of reach.
