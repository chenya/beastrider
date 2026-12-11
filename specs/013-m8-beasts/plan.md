# Implementation Plan: M8 Beasts

**Branch**: `feat/m8-beasts` | **Date**: 2026-12-10 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/013-m8-beasts/spec.md`

## Summary

Add the game's namesake: one original beast that a grunt rides into the third encounter, that
the heroes knock its rider off and ride themselves. The approach:

- **A `Beast` node** (Rust, `Node2D`, origin at its feet, in the Y-sorted world and a `beasts`
  group) that is in neither team's group, so no attack, spell or potion rule can reach it. Its
  state is `Idle` or `Ridden(Rider)`, with `Rider` either an enemy (instance id) or a player
  (`PlayerId`); a flag remembers that an enemy rider was knocked off ([R1](research.md)).
- **Riding without reparenting**: the rider keeps its place in the tree and holds
  `mount: Option<InstanceId>` beside its mode, so riding combines with walking, attacking and
  casting instead of multiplying modes. Each tick the rider moves the beast with the beast's
  ridden speeds and puts its own feet a tuned hair in front of the beast's, so Y-sort draws it on
  top; its drawing is lifted to the saddle ([R2](research.md)).
- **The tail sweep**: the rider's attack while mounted, on the same `AttackSpec`, `AttackTimer`
  and `resolve_attack`, resolved once to each side of the beast with one shared hit list, so each
  target is hit once per sweep on either side. Team and credit follow the rider. Timing, reach
  and depth are shared; damage and knockback come from one of two sets, by kind of rider
  (clarified) ([R3](research.md)).
- **Mounting and dismounting** by `p1_mount` (L), `p2_mount` (Numpad 3) and a pad's Y, by one
  pure rule: the hero free and unmounted, the beast idle, within the mount reach left-to-right
  and the mount depth tolerance (clarified), and no freeze. Dismount lands on the side with more
  room, inside the screen and the lane ([R4](research.md)).
- **Knock-offs**: any hit or spell that lands on a mounted rider deals its damage, clears the
  mount and idles the beast; an enemy's knock-off sets the beast's flag so no enemy rides it again
  ([R5](research.md)).
- **Enemy riders**: wave entries gain `beast_riders`; the director spawns a grunt and a beast
  entering together, the grunt mounted. The mounted grunt approaches, takes turns and attacks
  with the sweep like any grunt; it counts once towards the wave clear, the beast never
  ([R6](research.md)).
- **Riderless beasts** stand still, stay inside a locked screen, and are freed once fully off
  the left of the screen ([R7](research.md)).
- **Screen bounds**: while mounted, a rider's limits shrink by the beast's half-width, so the whole
  beast stays on screen (owner's answer at planning); the camera rule is unchanged
  ([R8](research.md)).
- **Presentation reading Rust**: a cutout beast silhouette in the M5b rim containers, its bob
  following its speed and the tail swing scrubbed to the rider's sweep; the hero animator's ride
  and lean clips; the rider lifted to the saddle; F2 boxes, with the beast's body as a neutral
  outline (owner's answer at planning); the overlay's mount lines; Shift+F3
  ([R9, R10](research.md)).
- **Tuning**: a `beast` section and `beast_riders` in the stage's wave entries, checked and
  reloaded with F5 ([contracts/tuning-data.md](contracts/tuning-data.md)).

## Technical Context

**Language/Version**: Rust 1.100.0 (the beast, riding, mounting, the sweep, knock-offs, rider
spawning, and their tests); GDScript (Godot 4.7.2) for the beast's drawing, the ride and lean
clips, the saddle lift, the F2 outline, the overlay lines and Shift+F3. Unchanged.

**Primary Dependencies**: Godot **4.7.2-stable**; gdext `=0.5.5` with `api-4-6`. No new crates,
addons or assets.

**Storage**: `godot/data/tuning.json`, extended with a `beast` section and `beast_riders` in the
stage's wave entries. The Input Map in `godot/project.godot` (`p1_mount`, `p2_mount`,
`debug_spawn_beast`). Nothing is saved.

**Testing**: `cargo test` for every rule in the planning notes ([R12](research.md)); windowed
check scripts for the beast's arrival, the sweep's telegraph and hits, knock-offs, mounting,
riding, co-op ties, despawning, the screen edge, F2, F5 and Shift+F3; the M7, M6b, M6a and arena
checks rerun; the owner's solo and co-op playtest ([quickstart.md](quickstart.md)).

**Target Platform**: Ubuntu 24.04 LTS, Intel UHD 630 (Mesa, OpenGL 4.6 core), Compatibility
renderer; release export as before.

**Project Type**: Desktop game: a Godot project plus a Rust GDExtension library.

**Performance Goals**: 60 fps at 1280×720, V-Sync on, with the beast, two animated heroes, the
largest encounter and a cast; restart under 2 s.

**Constraints**: Compatibility renderer; no new shaders or lights; play without the beast
identical to M7 (same waves apart from encounter 3's rider, same keys, same debug keys); GDScript
holds no game state; no networking; one kind of beast.

**Scale/Scope**: Rust: new `beast.rs` (Beast, BeastState, Rider, the mount, dismount, sweep and
despawn rules, tests); changed `hero.rs`, `enemy.rs`, `wave_director.rs`, `fighter.rs` or
`combat.rs` (the two-sided sweep), `tuning.rs`, `tuning_store.rs`, `lib.rs`. Godot:
`project.godot` (three actions), `autoload/input_setup.gd` (a pad's Y to mount), new
`world/beast.tscn` and `world/beast_body.gd`, `world/hero_animator.gd` (ride, lean),
`world/hero_body.gd` (saddle lift), `world/enemy_body.gd` (saddle lift), `stage.tscn` (the
director's beast scene), `debug/debug_hitboxes.gd`, `debug/debug_overlay.gd`, `tuning.json`.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Rule | Pre-research | Post-design | How M8 meets it |
| --- | --- | --- | --- |
| **I. Fun First, Playable Always** | ✅ | ✅ | Twelve of fourteen checks are player-visible; check 11 is the playtest that decides the milestone. Playable after every step: the beast idle via Shift+F3 first, then mounting and riding, then knock-offs, then the enemy rider in encounter 3, then the look. |
| **II. One Milestone at a Time** | ✅ | ✅ | The brief's M8 row only: mount, fight and dismount a beast during a stage. Out: a second beast kind, fire or ranged attacks, enemies remounting, the boss riding, hurting beasts, jump, sound. About three sessions ([R13](research.md)); the split point is named there. |
| **III. Architecture Serves the Game** | ✅ | ✅ | Each addition names its problem: a `Beast` node because the beast outlives its riders and must be found by any hero; `Rider` as a type because a beast's rider is either an enemy or a player and every use must handle both; `mount` beside the mode because riding must combine with walking, attacking and casting; a two-sided sweep because the tail swings round the beast. Not added: a generic vehicle system, reparenting, a third team, a beast health bar. |
| **IV. Data-Driven Tuning** | ✅ | ✅ | Size, speeds, the sweep's timing, reach, depth and both damage sets, the mount reach and depth, the saddle and depth offsets, the despawn margin, the bob and which waves bring riders are in `tuning.json` and reloaded with F5. Key bindings live in the Input Map. |
| **V. Runs Well on Weak Hardware** | ✅ | ✅ | One more cutout rig of a few polygons; no new lights or shaders; measured on the UHD 630 with the beast, two heroes, the largest encounter and a cast ([quickstart.md](quickstart.md) 15). |
| **VI. Original Art, Cheap Animation** | ✅ | ✅ | An original two-legged reptilian silhouette built from Polygon2D pieces in the M5b containers, animated by scrubbing and a bob; nothing from Golden Axe. Placeholder shapes made in the project, so the assets log is unchanged. |
| **VII. Co-op Ready, Local Only** | ✅ | ✅ | A beast's rider is a `PlayerId`, not "the hero"; either player mounts by their own action; ties go to the lower index; no networking. |
| **VIII. Always Debuggable** | ✅ | ✅ | Shift+F3 arrives with the beast; F2 shows the sweep, the rider's hurtbox and the beast's outline; the overlay shows mount states; all absent from release builds; R still restarts under 2 s. |
| **Tech: engine and API level** | ✅ | ✅ | Unchanged. |
| **Tech: Rust/GDScript split** | ✅ | ✅ | Mounting, riding, the sweep, knock-offs, spawning and despawning are Rust (check 13); the silhouette, bob, tail swing, ride pose, saddle lift, outline and overlay read Rust and hold no state. |
| **Tech: types over strings** | ✅ | ✅ | `BeastState`, `Rider`, `SwingKind` and `MountCheck` are enums with exhaustive matches; the group name is a Rust constant; the mount action is built from the index with the others. |
| **Tech: dependencies** | ✅ | ✅ | gdext only. |
| **Tech: one tuning-data format** | ✅ | ✅ | The same file and loader. |
| **Code Style: Rust** | ✅ | ✅ | rustfmt at 100; no `unsafe`; `///` on every public item and `#[func]`; pure rules with tests. |
| **Code Style: GDScript** | ✅ | ✅ | Typed, tabs, `##` docs, the constitution's order. |
| **Code Style: shared naming** | ✅ | ✅ | `Beast`, `mount`, `beast_riders`, `beast.<field>` in both languages and the file. |
| **Quality Gate** | ✅ | ✅ | fmt, build, clippy 0 warnings, `cargo test`, 0 GDScript warnings, every check passed by playing on the UHD 630. |

**Result**: pass, before and after design. Departures from the planning notes are recorded below.

## Project Structure

### Documentation (this feature)

```text
specs/013-m8-beasts/
├── spec.md
├── plan.md              # this file
├── research.md          # R1–R13
├── data-model.md
├── quickstart.md        # scenarios 1–16
├── contracts/
│   ├── tuning-data.md   # beast section, beast_riders
│   └── beast-nodes.md   # Beast, Hero and Enemy additions, director, inputs, debug, scenes
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
rust/src/
├── beast.rs             # new: Beast, BeastState, Rider, mount/dismount/despawn rules, tests
├── fighter.rs, combat.rs        # the sweep: two attackers, one hit list (no new hit rule)
├── hero.rs              # mount field and action, ridden walk, tail swing, knock-off, saddle
├── enemy.rs             # mount field, ridden approach and sweep, knock-off by blow or spell
├── wave_director.rs     # beast_riders in the queue, beast scene, spawn_beast_beside
├── tuning.rs, tuning_store.rs   # beast section, beast_riders, validation
└── lib.rs

godot/
├── project.godot        # p1_mount (L), p2_mount (KP 3), debug_spawn_beast (Shift+F3)
├── autoload/input_setup.gd      # a claimed pad's Y to that player's mount
├── data/tuning.json     # + beast, + beast_riders in encounter 3's first wave
├── world/beast.tscn     # new: Beast root, Rims/Body containers, body, legs, head, tail pivot
├── world/beast_body.gd  # new: rim, bob, tail swing scrubbed to the sweep
├── world/hero_animator.gd       # ride and lean clips
├── world/hero_body.gd, world/enemy_body.gd   # lifted to the saddle while mounted
├── stage.tscn           # WaveDirector.beast_scene
├── debug/debug_hitboxes.gd      # sweep boxes both sides, lifted hurtboxes, beast outline
└── debug/debug_overlay.gd       # mount lines; Shift+F3; F3 exact so Shift+F3 sends no grunt
```

**Structure Decision**: The existing layout. The beast gets its own module, because the hero,
the enemy, the director and the overlay all use it.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --- | --- | --- |
| Planning notes: one tail `AttackSpec`. The plan adds a second damage and knockback set for a hero rider (R3). | The spec's clarification (owner's answer B), confirmed at planning. | One set ties the stolen beast's strength to the enemy beast's fairness. |
| Planning notes: a body box "for F2 display". F2 draws it as a neutral outline, never as a hurtbox, and the spec says so (R10). | Owner's answer at planning: the size can be tuned by eye without suggesting the beast can be hit. | A hurtbox-coloured box tells the tester the beast can be hit; no box at all leaves its size untunable by eye. |
| Planning notes: screen clamping unchanged. A mounted rider's limits shrink by the beast's half-width (R8). | The spec's edge case, confirmed by the owner at planning: the whole beast stays on screen. | Clamping the rider alone lets half the beast hang off the edge. |
| Planning notes: mount within `depth_tolerance`. The plan uses its own `mount_depth_tolerance` (R4). | The spec's clarification asks for a tuned mount depth tolerance. | Sharing the hit tolerance couples mounting to every attack's tuning. |
| Planning notes silent: F3 matched exactly. The plan makes `debug_spawn_grunt` match only a bare F3 (R10). | Godot matches an action without modifiers on Shift+F3 too, so Shift+F3 would also send a grunt and break "F3 unchanged". | A separate key for the beast cheat is not what the spec asks. |
| Planning notes: "knockback away from the attacker". Kept; the spec's "lands beside the beast" holds because the rider starts on the beast and the slide is short (R5). | Knock-offs reuse the hit's knockback, so no second slide rule. | A fixed landing spot beside the beast ignores which way the blow pushed. |
| Planning notes: a rider hurtbox offset. Kept for drawing and F2 only; hit rules compare left-right overlap and feet depth, so the lift changes no hit (R2). | Keeps the drawn hurtbox on the rider's body. | Moving the feet up would break depth sorting and every depth check. |
| Possible, as in M5b–M7: the beast scene, the ride and lean clips and the stage's new export built by the agent with builder scripts, if the owner hands those tasks over at `/speckit-implement`. | The agent cannot use the editor GUI; the results are ordinary scenes the owner can edit. | Describing every polygon and keyframe in prose for the owner. |
