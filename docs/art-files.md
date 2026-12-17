# Art Files

No image made for the game is in git from M9a on. The images live in the owner's Google Drive, in
the folder [Beastrider art](https://drive.google.com/drive/folders/1Ox4HeBOUcPn7rZV8YV-uanpCq-a1jySW).
It is private: opening it needs the owner's account, or access given by the owner.

| Google Drive folder | Goes in the repository at | What it holds |
| --- | --- | --- |
| [Beastrider art/hero](https://drive.google.com/drive/folders/1QoyN4B7uKsrHpI7lLpIFVpzlT5xPcL8A) | `godot/art/hero/` | The hero's 11 painted pieces and 11 tint masks; the game loads these |
| [Beastrider art/grunt](https://drive.google.com/drive/folders/1TY3D-uGeAuMHPd1I6kn_ONQKz0L5orng) | `godot/art/grunt/` | The grunt's 10 painted pieces; the game loads these |
| [Beastrider art/brute](https://drive.google.com/drive/folders/1uEBwRs5bNhlw0B86UE9xp0s8Xoq-GmUh) | `godot/art/brute/` | The brute's 11 painted pieces; the game loads these |
| [Beastrider art/warlord](https://drive.google.com/drive/folders/1HlrGQdh_9upv3BOAet4rzHPpYNFMcCqM) | `godot/art/warlord/` | The Ash Warlord's 12 painted pieces and 2 seam images (the crimson cracks of its crown and armour, on the same canvas as their piece); the game loads these |
| [Beastrider art/beast](https://drive.google.com/drive/folders/1YtGajqAfuQ14UHDDcPbwKaAbosH0PCFd) | `godot/art/beast/` | The beast's 14 painted pieces; the game loads these |
| [Beastrider art/source](https://drive.google.com/drive/folders/1HDv7ySf6AHnrCfDZiLlW2tGJHPJyk_zp) | `art/source/` | `hero_source.png`, the painting the pieces were cut from, and [`hero_layers_v2.xcf`](https://drive.google.com/file/d/1u7ew_QZigP7_s7tmxHjYR4W4aYEVa1Bs/view), the same painting as a layered GIMP file (each leg is still one layer, uncut at the knee), [`grunt_layers.xcf`](https://drive.google.com/file/d/1eNUsbZq9kfxDnyrM0l8rNMJGFZSW4GWL/view), the grunt's painting with one layer per piece, and [`brute_layers.xcf`](https://drive.google.com/file/d/1hK5ttFCY_le2ZJ1p0MaqBDrt2pHJjOSK/view), the brute's, made the same way, and [`warlord_layers.xcf.xz`](https://drive.google.com/file/d/1GZnIQ2IRYs9mWkL0RcVnE-TBcoFg8Y25/view), the Ash Warlord's, with its seams on layers of their own, compressed because the file is too big to upload as it is, and [`beast_layers.xcf.xz`](https://drive.google.com/file/d/1w1crredCFxZNamxfesMfZ3sBtOKGWkAZ/view), the beast's, compressed the same way; the game does not load them |

## After a fresh clone

1. Download the files from each Drive folder into the repository folder beside it in the table. Do
   this before opening the project in Godot: the hero, the grunt, the brute, the Ash Warlord and the beast have no
   art without them. Unpack the Warlord's and the beast's layered files:
   `xz -d art/source/warlord_layers.xcf.xz art/source/beast_layers.xcf.xz`.
2. From the repository root, check that every file is present and is the right version:

   ```sh
   sha256sum -c docs/art-files.sha256
   ```

The pieces' `.import` settings and `pivots.txt` are in git already.

## When an image changes

1. Upload the new version to its Drive folder, replacing the old one. Compress the Warlord's or the beast's
   layered file first: `xz -9 -k art/source/warlord_layers.xcf` (or `beast_layers.xcf`).
2. From the repository root, refresh the checksums:

   ```sh
   sha256sum godot/art/hero/*.png godot/art/grunt/*.png godot/art/brute/*.png godot/art/warlord/*.png godot/art/beast/*.png art/source/*.png art/source/*.xcf > docs/art-files.sha256
   ```

3. Commit `docs/art-files.sha256` together with the scene or pivot change that needs the new image.
