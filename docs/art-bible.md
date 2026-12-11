# Beastrider Art Bible: The Hero

Dec 11, 2026 · @chen

The hero gets real painted art by generating one full-body image with an AI image tool, cutting it into rig pieces in GIMP through the coding agent, and fixing the joints by hand. This doc is the recipe; grunt, brute, Warlord and beast reuse the style guide and the method.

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

The keeper is cut into the same pieces as the M5b rig, each exported as its own transparent PNG with extra paint past every joint so nothing gaps when a limb rotates. The agent does the cutting and exporting in GIMP; extending paint past joints is the hand step.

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
5. **Hand touch-up.** Smooth any visible seam in the overlap areas by hand in Krita or GIMP. Expect about an hour the first time.
6. **Export.** PNG with transparency, no colour profile, sRGB. Scale so the whole hero is twice its in-game height in pixels (crisp on screen), with every piece at the same scale. Save to `godot/art/hero/`.
7. **Pivot list.** Write `godot/art/hero/pivots.txt` with each piece's pivot position in pixels, measured from that piece's top-left corner, so the rig can place them exactly.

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
10. Show me a preview of all pieces reassembled in the original pose, so I can check for gaps.

Do not touch any other file in the repository.
```

The approval stop after pass 1 matters: where a shoulder or hip is cut is an artistic call, and fixing a bad cut after export means redoing every later step.

## Assets log and open questions

The constitution requires every non-placeholder asset to be logged with its source and licence. Add one row per source image to the assets log in the repository:

| Field | Example |
| --- | --- |
| Asset | hero\_source.png and the eleven hero\_\*.png pieces cut from it |
| Source | AI image tool (name and model version) |
| Date | The day it was generated |
| Prompt | Pointer to art/source/hero\_source.txt |
| Licence or terms | The tool's terms for generated images on the plan used, with a link, checked on the day |
| Edits | Cut, extended and touched up in GIMP and Krita by the owner |

Open questions for the M9a spec:

- [ ] **Player 2's look.** With painted art, the M7 blue rim can't come from a code-drawn copy any more. Simplest option: a shader that tints only the cloth and the painted rim light toward blue, using a small mask image of those areas.
- [ ] **Rim light.** The painted warm edge replaces the M5a code rim for the hero. Decide whether enemies keep their code rim until M9b.
- [ ] **Hit flash.** The flash shader must still blend each piece to white; it should, since it works on any texture.
- [ ] **Hitboxes.** The painted hero may be a slightly different size from the silhouette. Hitboxes stay as tuned; only the art is scaled to fit them.
