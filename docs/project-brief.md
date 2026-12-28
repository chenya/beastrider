# Beastrider: Project Brief and Milestone Plan

As of 2026-12-28. Status: M0, M1, M2a (debug overlay), M2b (hit and feel), M3 (first fight), M4a (waves and the brute), M4b (Ashen Stand), M5a (the mood), M5b (the hero), M6a (the stage), M6b (the boss), M7 (local co-op), M8 (beasts), M9a (the painted hero), M9b (the grunt), M9c (the brute) and M9d (the Ash Warlord) done and merged into main, and M9e (the beast) done and waiting to merge (the owner is working through Spec Kit milestone by milestone, one branch each); the first slice is complete. M4b decision: go. The owner's reason: "The spell turned losing fights into wins without making runs easy, and I wanted another run each time." M5 was split in two: M5a gave the game its dusk sky, silhouetted fighters, torchlight and vignette with play unchanged, and the owner approved the look after playing; M5b made the hero a cutout-animated silhouette with a great axe, again with play unchanged. The owner's verdict: "Now it looks like a hero and not a rectangle"; the characters still need more polish, but the direction is good. M6 was split in two as well: M6a turned the single screen into a short side-scrolling stage of four and a half screens with four locked encounters, parallax depth, landmarks along the way and a Stage Clear screen, with the fight unchanged and Ashen Stand kept as a separate scene; the owner played the stage and passed it. M6b ended the stage with the Ash Warlord, a boss with three telegraphed attacks (Cleave, Charge and a phase-two Summon), armour while it attacks and a second phase at half health; the owner beat it within the three to six attempts the fairness check asked for, with every defeat fair. The owner's verdict: "What a lovely game." M7 added a second player on the same machine: player 2 joins at any time with their attack button, each hero has their own health, magic, score and HUD, the camera keeps the pair on screen, a fallen hero gets back up when the encounter is cleared, and two players face more enemies; in the owner's two-person playtest both players wanted another run, so the co-op tuning stands without a retune. M8 added the game's namesake: in the third encounter a grunt rides in on a hunched two-legged beast with a telegraphed tail sweep; knocking the rider off leaves the beast idle, and a hero can climb on, ride faster and sweep the tail instead of swinging the axe until a hit throws them off. The owner's riding check found the hero's sweep too slow, so a hero rider got its own quicker sweep timing ("much better"), and the solo and co-op playtest then passed without further retuning. After M8 the owner decided the silhouettes feel unfinished and opened a character design track (M9a to M9e) that gives every character painted art, starting with the hero in M9a; the recipe is `docs/art-bible.md`. M9a replaced the hero's silhouette with a painted barbarian in the same rig and the same fight: player 2 is told apart by blue cloth, fur trim and rim light, the legs gained knees so the hero sits on the beast, and the owner passed the release build solo and in co-op. The painted body is slimmer than its unchanged hurtbox, which the owner accepted. M9b did the same for the grunt, on foot, riding the beast and summoned by the Warlord, with the fight unchanged: it has its own animations, and its wind-up is a drawn-back blade with an ember glow on the striking arm and blade in place of the rim flare. The owner named the attacker before every strike in the ten-strike check, saw every grunt hit coming in three full runs, and passed the release build. M9c did the same for the brute, with the fight and every shared part unchanged: it added only its art, a rig map, clips, a config file and its own checks, as M9b promised. After seeing the first version in the game the owner rejected its huge upper back, and approved a repaint. The owner saw every brute hit coming and passed the release build. M9d painted the Ash Warlord, with the fight unchanged: a tall armoured figure with a horned crown, a cloak that sways and a polearm in both hands, fifteen animations, the ember glow in the Cleave's and the Charge's warnings, and crimson seams from phase two on that stay apart from the orange. It was the first character to need a shared change: the enemy animator now asks a small per-class source what a fighter is doing. The owner approved the painting and the first three moves before the rest were made, judged the fight done, accepted small frame-rate dips under outside load, and passed the release build. M9e painted the beast and closed the character design track, with the fight unchanged apart from one rule the owner chose: a low, level reptile with a big toothed head and a five-piece tail, eight animations, a tail sweep that spins so the tail passes both sides, stepping in place when it moves only up or down the lane, and the ember glow along the tail only when a grunt rides. Riders sit on the painted saddle with their far leg hidden. The first painting was approved as a still and then rejected in play because it looked "like a camel"; the repaint was "much better". Playing it, the owner found potions by the screen's edge out of reach while riding, and chose to let a rider collect potions with the beast's body. The owner saw every grunt sweep coming, judged stealing and riding still good, and passed the release build. No silhouettes remain. Constitution v1.3.3. The live, editable copy is the doc "Beastrider: Project Brief and Milestone Plan"; this file is the project's shared-memory copy. If the two differ, ask the user which is current. The Spec Kit constitution is in `.specify/memory/constitution.md`.

## Summary

Beastrider is a side-scrolling fantasy brawler in the spirit of Golden Axe, built one playable step at a time, with a dark, painterly mood in the tradition of Frank Frazetta's fantasy art. Characters, creatures and scenes are all original; nothing recreates a specific painting or game asset.

- Genre: 2D side-scrolling beat 'em up on a lane (left/right plus up/down within a strip of ground).
- Target feel: weighty, satisfying hits; grim, mythic atmosphere with heavy shadow, silhouettes, red sky and firelight.
- Platform: Ubuntu 24.04 LTS desktop, single machine, must run smoothly on an Intel UHD 630 integrated GPU (target 60 fps at 1280x720, V-Sync on, stock Mesa driver).
- Engine: Godot 4.7.2, Compatibility renderer (OpenGL), built for older GPUs and integrated graphics and usually good enough for 2D.
- Languages: Rust through gdext (0.5.5, API level 4.6) owns rules and state (hero and enemy state machines, combat and damage, hit detection, wave spawning, loading and checking tuning data). Typed GDScript owns presentation and glue (HUD, menus, debug overlay, flash and shake effects, scene wiring). GDScript holds no game state; it reads Rust objects and reacts to their signals. Rust follows the Google Rust Style Guide; GDScript follows the official GDScript style guide.
- Developer: has built Rust projects before; new to Godot and gdext.
- Players: one player first, then local co-op on one machine. Online play is out of scope. Input actions are named per player (p1_left and so on).
- Art approach: cutout animation (a few separate pieces posed with Godot's animation tools). Painted art replaces the silhouettes one character at a time (see the character design track).
- Incremental rule: nothing from the later list starts until the current milestone is playable and feels good.
- Working method: spec-driven development with Spec Kit, one feature branch per milestone.
- Time budget: about 15 hours a week.

## Core loop and first slice

Advance, fight, collect, survive, repeat until a boss falls or you do.

1. Move into the lane and push right as the screen scrolls.
2. Fight groups of enemies with attack and jump.
3. Pick up health and magic potions that enemies drop.
4. Spend magic on a screen-clearing spell when swamped.
5. Beat the boss, or die and restart.

First slice, "Ashen Stand": one hero on one screen under a red sky, fighting escalating waves of two enemy types, with potion drops and a magic spell, ending in game over and a restart. Done when the user replays it voluntarily three times in a row.

## Must-have for the first slice

- Hero moving in four directions inside lane bounds, with attack and one magic spell. Jump is deferred until after the first slice.
- Two enemy types: a grunt (walks to you and strikes) and a brute (slower, hits harder, takes more blows).
- Hit feedback: brief freeze on impact, knockback, white flash, small screen shake.
- Escalating waves until the hero dies, with a score at game over.
- Health bar, magic meter, health and magic potion drops.
- Restart key returning to wave one in under two seconds.
- Placeholder art only (coloured shapes) until the loop is fun.
- All tuning values (damage, speed, health, wave sizes) in data files.
- Debug overlay (F1) with live tuning reload (F5); cheats arrive with what they act on: show hitboxes and spawn an enemy (M2b), refill health (M3), refill magic (M4b).
- Version control from the first session, and a player index in the code instead of a hard-coded "the player", so co-op stays possible.

## Later list (roughly in order)

1. Painted background, dramatic lighting, vignette.
2. Cutout animation for the hero, replacing coloured shapes.
3. Scrolling stage with encounter zones (screen locks until a group is beaten).
4. More enemy types and one boss.
5. Further playable heroes with different attacks.
6. Local two-player co-op on one machine.
7. Mountable beasts.
8. Multiple stages, title screen, simple story. The Ashen Stand arena could return here as a selectable mode.
9. Sound effects and music.
10. A packaged build to send to friends.

## Not doing

- Online multiplayer of any kind.
- Procedurally generated levels.
- A custom engine, 3D, or heavy shaders beyond a simple vignette and colour grade.
- Frame-by-frame hand-drawn animation.
- Save system, inventory, levelling.
- Cutscenes and voice acting.
- Mod support, console or mobile ports.
- Recreating any specific Frazetta painting, or any Golden Axe character, creature or asset.
- Starting any later-list item while the current milestone is unfinished.

## Working agreements

1. Each milestone is written as a short spec with acceptance checks before any code; it is done only when every check passes by playing.
2. If a session changes the plan, update the spec first, then the code.
3. One milestone at a time, two or three sessions each, always ending with something runnable.
4. Add a pattern only when a concrete problem demands it, and name the problem.
5. Numbers and content in data files from day one.
6. Commit to version control at the end of every passing milestone.
7. If it is unclear whether the loop is fun, stop and playtest first.
8. If a session stalls, shrink the next step; never guilt.

## Milestones (about two or three sessions each; M2a is about one)

| Milestone | End state | Acceptance check |
| --- | --- | --- |
| M0 Setup | Godot project, Rust gdext library and version control on Ubuntu 24.04 | Rust builds and loads in Godot; a GDScript scene calls into a Rust class; a window opens with the Compatibility renderer and a Rust-driven coloured square holds 60 fps (V-Sync on) on the UHD 630 |
| M1 Lane movement | A hero rectangle moves in four directions inside a lane strip, with pillars to sort against | Instant start and stop, diagonals no faster, vertical slower than horizontal, stays in bounds, sorts by depth via Y-sort with origins at the feet |
| M2a Debug overlay | F1 overlay with FPS, hero position, speeds, lane-limit lines and origin marker; F5 reloads tuning data live | Editing a speed and pressing F5 changes the hero with no restart; a bad value is rejected with a clear message; absent from release builds |
| M2b Hit and feel | A still dummy enemy you can hit; show-hitboxes and spawn-dummy cheats | A hit gives knockback, flash, impact freeze and shake, all tunable from a data file |
| M3 First fight | A chasing grunt, health bars, death, game over, restart, refill-health cheat | Play from start to game over and restart in under two seconds |
| M4a Waves and brute | Escalating waves from data, the brute, an attacker limit with waiting enemies, score and session best at Game Over; spawn-brute and next-wave cheats | Five runs rise in difficulty and end in deaths that felt earned |
| M4b Ashen Stand | Potion drops, magic meter and screen-clearing spell, refill-magic cheat | Five-minute playtest of the whole slice is fun enough to replay three times; go or no-go decision |
| M5a The mood (done) | Burning sky shader, layered landforms, lit ground with two flickering torches, rim-lit silhouettes, potion glow, vignette, palette Theme; all look values in tuning data | Mood reads in a screenshot; play unchanged; 60 fps on the UHD 630 |
| M5b The hero | The hero as a cutout-animated silhouette: idle, walk, attack phases, hit-stun, cast, death, synced to Rust timing | Animations follow tuning times, hitboxes unchanged, rim light correct in every pose; 60 fps |
| M6a The stage (done) | A four-to-five-screen scrolling stage (replacing the arena as the main scene; arena kept as an editor-only scene), parallax landforms, one-way camera following the Players group, locked encounter zones running finite wave lists from stage data, GO sign, Stage Clear with score, kills and time; F10 skip cheat | Walk from the left edge through every encounter to Stage Clear at 60 fps; camera never scrolls back; F5 changes only encounters not yet reached |
| M6b The boss (done) | The Ash Warlord: Cleave, lane-dodgeable Charge, Summon; armoured while attacking; two phases; token reservation so grunts wait | Beaten in three to six attempts, every defeat fair |
| M7 Local co-op (done) | A second player on the same machine | Two players complete a full stage without input or camera problems |
| M8 Beasts (done) | One original rideable beast brought into encounter three by a grunt rider; knock the rider off, mount with a mount button (no jump), tail-sweep attack, any hit knocks the rider off; either hero can ride; enemies do not remount; beast cannot be hurt | Stealing and riding the beast feels like a reward, solo and in co-op |

### Character design track (after M8)

| Milestone | End state | Acceptance check |
| --- | --- | --- |
| M9a The painted hero (done) | Painted hero pieces in the M5b rig; player 2 blue tint via mask | Plays exactly as before; hit flash works; 60 fps on the UHD 630 |
| M9b The grunt (done) | Painted grunt; shared enemy rig and scrubbing animator (idle, walk, waiting, wind-up, strike, recovery, hit-stun, knocked down, dying); styled from the hero image; a new telegraph style for painted enemies (wind-up pose plus a warm glow shader) | Wind-ups readable; style checkpoint with hero, else consider Blender fallback |
| M9c The brute (done) | Painted brute reusing the grunt animator with heavier clips | Recognisable in a crowd; telegraphs readable |
| M9d The Ash Warlord (done) | Painted boss with Cleave, Charge, Summon, phase-two and death clips | Attacks readable; still beatable in three to six attempts |
| M9e The beast (done) | Painted beast with tail clip; hero sits on painted saddle | Stealing and riding still feel good |

What M9a taught about the recipe (details in `docs/art-bible.md`, "How the hero was made"):

- The coding agent painted the hero in GIMP, one layer per rig piece, instead of cutting up an AI-generated image. The paint behind each joint already existed, so no joint needed touching up by hand. The route through a generated image is still untried.
- Legs need a cut at the knee from the start for any character that rides.
- A tool, `godot/tools/apply_cutout_art.gd`, places the pieces from a pivots file and a rig map per character, so M9b needs a rig map for the grunt rather than hand placing.
- Compare the body's width with its hurtbox while painting: the hero came out at 25 px in a 48 px box.
- Images stay out of git; they go to the owner's Google Drive, with links and checksums in `docs/art-files.md`.

What M9b added to it (details in `docs/art-bible.md`, "How the grunt was made (M9b)"):

- The enemy body, animator, look and glow are shared code. A new painted enemy needs its art, a rig map, its clips and one config file; a stand-in brute ran this way with no shared file edited.
- Clips are built from poses by a script, `godot/tools/build_grunt_clips.gd`; the brute's can start from a copy.
- Ten painted grunts, two heroes, the beast and casts hold 60 fps on the UHD 630 without packing the pieces into one sheet.
- The in-game checks are kept in `godot/tools/checks/`, so M9c can prove that play did not change.

After the track: level design pass on the existing stage, then the packaged build. Roughly two months at about 15 hours a week (estimate).

## Open decisions

- Versions (decided in the M0 plan): Godot 4.7.2, gdext 0.5.5 with API level 4.6, Rust 1.100.0 (gdext 0.5 needs Rust 1.94 or newer).
- Data format for tuning data (JSON or Godot Resources): chosen in the M0 plan.
- Ubuntu notes (from memory): the UHD 630 uses Mesa's iris driver, well above the OpenGL 3.3 the Compatibility renderer needs; if anything misbehaves under Wayland, test under X11.
- Jump: deferred since the first slice; not placed in any milestone (Later list).
- AI image terms: M9a used no AI image tool. If a later character does, check that tool's terms first; log every image in the assets log.
- Files: art sources in art/source/ outside godot/; images are in the owner's Google Drive, not in git (`docs/art-files.md`); art bible at docs/art-bible.md.
- Enemy animation and character polish: deferred by the owner ("more character polish later"); no M6c. Enemies stay static silhouettes until their M9 milestones; the grunt left them in M9b, the brute in M9c, the Warlord in M9d and the beast in M9e.
- Art approach: M5a used rim-lit silhouettes, and every character so far is simple shapes made in the project (M5a's silhouettes, M5b's cutout hero and its clips, M6a's landform bands and landmark silhouettes, M6b's Ash Warlord, M8's beast). On 2026-12-11 the owner decided silhouettes feel unfinished and wants real painted characters, made with free AI image tools (no paid art), cut into rig pieces in GIMP 3.2.8 driven by the coding agent through the gimp3-mcp server (working), with hand touch-up of joints. Recipe in the doc "Beastrider Art Bible: The Hero", copied to `docs/art-bible.md`. M9a then proved the pipeline on the hero, painted in GIMP by the coding agent rather than by an AI image tool. M9b repeated it for the grunt. M9c repeated it for the brute, with no change to the shared parts. M9d repeated it for the Ash Warlord, splitting the animator from a per-class source. M9e repeated it for the beast with a source of its own and no shared change. Planned next: a level design pass on the existing stage, then the packaged build. Blender considered and kept only as a fallback if AI style consistency fails.
- Pace: about 15 hours a week, roughly one to two weeks per milestone. Estimates only.

## Next step

Merge M9e, which ends the character design track. Then the level design pass on the existing stage, then the packaged build.
