# Assets Log

Every non-placeholder art or audio asset in the game, with where it came from and its licence
(constitution, Principle VI). An asset made outside this repository, such as a texture, a font, a
sound or a model, gets a row before it is committed.

| Asset | Source | Licence | Where used |
| --- | --- | --- | --- |
| None | Every visual is made in the project from shapes, gradients, lights and shaders (M5a), and the hero's cutout pieces, great axe and animation clips are made in the project too (M5b), as are the stage's landform bands, landmark silhouettes, ground pieces and GO sign (M6a), and the Ash Warlord's silhouette (M6b) | — | — |
| The hero's painting (M9a): the keeper `art/source/hero_source.png` and the eleven pieces and eleven tint masks cut from it (the legs cut at the knee); the images are in Google Drive, not in git: see [art-files.md](art-files.md) | Painted on 2026-12-11 in GIMP 3.2.8 by the coding agent (Claude Opus 5.5) through the gimp3-mcp server, at the owner's request, with each rig piece on its own layer; not made with an AI image generator, so the art bible's prompt in `art/source/hero_source.txt` describes the look but did not make the image. Pass 1 removed the background and proposed the cut lines (approved by the owner); pass 2 cut the pieces from the layers, added the keeper's texture, scaled them to a 192 px figure, made the far arm and leg as darkened copies of the near ones, and painted the masks. No hand touch-up | Made in the project; no third-party terms | `godot/art/hero/` (the hero, both players) |
