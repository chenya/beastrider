# Beastrider: Project Brief and Milestone Plan

As of 2026-12-11. Status: M0, M1, M2a (debug overlay), M2b (hit and feel), M3 (first fight), M4a (waves and the brute), M4b (Ashen Stand), M5a (the mood), M5b (the hero), M6a (the stage), M6b (the boss), M7 (local co-op) and M8 (beasts) done and merged into main (the owner is working through Spec Kit milestone by milestone, one branch each); the first slice is complete. M4b decision: go. The owner's reason: "The spell turned losing fights into wins without making runs easy, and I wanted another run each time." M5 was split in two: M5a gave the game its dusk sky, silhouetted fighters, torchlight and vignette with play unchanged, and the owner approved the look after playing; M5b made the hero a cutout-animated silhouette with a great axe, again with play unchanged. The owner's verdict: "Now it looks like a hero and not a rectangle"; the characters still need more polish, but the direction is good. M6 was split in two as well: M6a turned the single screen into a short side-scrolling stage of four and a half screens with four locked encounters, parallax depth, landmarks along the way and a Stage Clear screen, with the fight unchanged and Ashen Stand kept as a separate scene; the owner played the stage and passed it. M6b ended the stage with the Ash Warlord, a boss with three telegraphed attacks (Cleave, Charge and a phase-two Summon), armour while it attacks and a second phase at half health; the owner beat it within the three to six attempts the fairness check asked for, with every defeat fair. The owner's verdict: "What a lovely game." M7 added a second player on the same machine: player 2 joins at any time with their attack button, each hero has their own health, magic, score and HUD, the camera keeps the pair on screen, a fallen hero gets back up when the encounter is cleared, and two players face more enemies; in the owner's two-person playtest both players wanted another run, so the co-op tuning stands without a retune. M8 added the game's namesake: in the third encounter a grunt rides in on a hunched two-legged beast with a telegraphed tail sweep; knocking the rider off leaves the beast idle, and a hero can climb on, ride faster and sweep the tail instead of swinging the axe until a hit throws them off. The owner's riding check found the hero's sweep too slow, so a hero rider got its own quicker sweep timing ("much better"), and the solo and co-op playtest then passed without further retuning. M8 was the last milestone in the plan; the next one is the owner's choice from the later list. Constitution v1.3.3. The live, editable copy is the doc "Beastrider: Project Brief and Milestone Plan"; this file is the project's shared-memory copy. If the two differ, ask the user which is current. The Spec Kit constitution is in `.specify/memory/constitution.md`.

## Summary

Beastrider is a side-scrolling fantasy brawler in the spirit of Golden Axe, built one playable step at a time, with a dark, painterly mood in the tradition of Frank Frazetta's fantasy art. Characters, creatures and scenes are all original; nothing recreates a specific painting or game asset.

- Genre: 2D side-scrolling beat 'em up on a lane (left/right plus up/down within a strip of ground).
- Target feel: weighty, satisfying hits; grim, mythic atmosphere with heavy shadow, silhouettes, red sky and firelight.
- Platform: Ubuntu 24.04 LTS desktop, single machine, must run smoothly on an Intel UHD 630 integrated GPU (target 60 fps at 1280x720, V-Sync on, stock Mesa driver).
- Engine: Godot 4.7.2, Compatibility renderer (OpenGL), built for older GPUs and integrated graphics and usually good enough for 2D.
- Languages: Rust through gdext (0.5.5, API level 4.6) owns rules and state (hero and enemy state machines, combat and damage, hit detection, wave spawning, loading and checking tuning data). Typed GDScript owns presentation and glue (HUD, menus, debug overlay, flash and shake effects, scene wiring). GDScript holds no game state; it reads Rust objects and reacts to their signals. Rust follows the Google Rust Style Guide; GDScript follows the official GDScript style guide.
- Developer: has built Rust projects before; new to Godot and gdext.
- Players: one player first, then local co-op on one machine. Online play is out of scope. Input actions are named per player (p1_left and so on).
- Art approach: cutout animation (a few separate pieces posed with Godot's animation tools). Art source undecided.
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
8. Multiple stages, title screen, simple story.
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
| M4a Waves and the brute | Escalating waves, the brute, an attacker limit and a score | Five runs rise in difficulty and end in deaths that felt earned |
| M4b Ashen Stand | Potion drops, the magic meter and spell, the refill-magic cheat | A five-minute playtest of the whole slice is fun enough to replay three times; go or no-go decision |
| M5a The mood | Red dusk sky, dark landforms, silhouetted fighters with rim light, two torches, vignette, a restyled HUD | A mid-fight screenshot reads as a dark fantasy battle at dusk; play is unchanged; still 60 fps on the UHD 630 |
| M5b First animation | The first cutout-animated hero | The hero moves with cutout animation instead of a still shape; still 60 fps on the UHD 630 |
| M6a The stage, then M6b The boss | M6a: a four-to-five-screen scrolling stage with parallax, locked encounter zones, a GO sign and Stage Clear; the arena stays as an editor-only scene. M6b: a boss at the end of the stage | You can finish a full stage from the left edge to the boss |
| M7 Local co-op | A second player on the same machine | Two players complete a full stage without input or camera problems |
| M8 Beasts | A mountable creature with its own moves | Mount, fight and dismount a beast during a stage |

## Open decisions

- Versions (decided in the M0 plan): Godot 4.7.2, gdext 0.5.5 with API level 4.6, Rust 1.100.0 (gdext 0.5 needs Rust 1.94 or newer).
- Data format for tuning data (JSON or Godot Resources): chosen in the M0 plan.
- Ubuntu notes (from memory): the UHD 630 uses Mesa's iris driver, well above the OpenGL 3.3 the Compatibility renderer needs; if anything misbehaves under Wayland, test under X11.
- Art source for character pieces: so far simple shapes made in the project (M5a's silhouettes, M5b's cutout hero and its clips, M6a's landform bands and landmark silhouettes, M6b's Ash Warlord, M8's beast); the owner plans more character polish later.
- Pace: about 15 hours a week, roughly one to two weeks per milestone. Estimates only.

## Next step

Every planned milestone (M0 to M8) is done. Choose the next milestone from the later list's remaining items (further playable heroes, multiple stages with a title screen and simple story, sound and music, or a packaged build for friends), add it to the milestone table, then run `/speckit-specify` for it on its own branch.
