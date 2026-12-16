# Research: M9d The Ash Warlord

Decisions the plan rests on. Facts about the code were read from the branch on 2026-12-16 (from `main` at
`019d1b0`, M9c merged).

## R1. Where the art pipeline stands

**Decision**: Run every step. Pass 1, the owner's approval, pass 2, the rig, then the owner's second approval
on three moves in the game (FR-021a), then the remaining clips.

**Rationale**: `godot/art/warlord/` does not exist and `docs/art-files.md` lists no Warlord image. The second
approval comes from M9c, where an approved still had to be repainted once it moved in the game.

**Alternatives considered**: One approval only, as the plan request lists. The owner chose two in
`/speckit-clarify`.

## R2. Pieces and seams

**Decision**: The brief's twelve pieces, and one seam image for each piece that has seams: the head (crown
cracks) and the torso (plate edges) always, a thigh or shin only if its armour is painted with seams. Never
the arms, the polearm or the cloak. A seam image has exactly the same canvas size as its piece, is
transparent outside the seams, and is named `<piece>_seams.png`. It has no line in `pivots.txt`.

**Rationale**: Equal canvases let a seam sprite copy its piece's offset, so the two line up by construction
and the placement tool needs no change. Keeping seams off the arms and the polearm is what separates the two
glows by place as well as by colour (FR-015). The dull crimson is also painted into the piece itself, so
phase one shows unlit cracks.

**Alternatives considered**: One seam image for the whole figure: it would come off the crown as soon as the
head turns. Cropped seam images with their own pivots: smaller, but the tool and `pivots.txt` would need a
second kind of record.

## R3. The animation source

**Decision**: Split `EnemyAnimator` in two.

- The **core** stays in `enemy_animator.gd`: choosing the library clip with the idle fallback, scrubbing,
  looping at a rate, per-instance loop offsets, blending between loops, cutting into everything else,
  freezing with the hit stop and the cast, and the glow sprites and their ramp.
- A **source** answers what the core asks each step: role, loop or progress, rate, and telegraph progress.
  `AnimSource` is the base (a `RefCounted` with the questions as methods). `EnemyAnimSource` holds today's
  `Enemy` logic moved line for line. `BossAnimSource` maps the boss.

The body script makes the source and hands it over: `painted_enemy_body.gd` an `EnemyAnimSource`, the
Warlord's body a `BossAnimSource`. `grunt.tscn`, `brute.tscn` and their configs are not edited. Contract:
[animation-source.md](contracts/animation-source.md).

**Rationale**: This is the owner's design and the smallest cut that leaves one animator. It is made and
proven on grunts and brutes before anything uses it.

Two details keep "unchanged" true:

- A source returns −1, not 0, when nothing is telegraphed. Today a ramp of 0 gives full glow on the wind-up's
  very first step, when progress is 0; a plain 0 for "none" would lose that frame.
- The knocked-down and death roles depend on what is already showing, so the core passes the shown role and
  position to the source.

**Facing** is used inside the source (a stride's sign), while mirroring the drawing stays in the body
scripts, which read `facing_x()` as they do today. Sending it through the animator would add a step and
change nothing.

**Alternatives considered**: A copied animator: two places to fix every bug, and the request forbids it. The
core testing `is Enemy` or `is Boss`: every new class would edit the shared core. Choosing the source in an
exported field: it would mean editing both finished scenes.

## R4. What Rust must report

**Decision**: Three new getters on `Boss`, and no change to an existing one
([boss-state.md](contracts/boss-state.md)):

- `mode()`: exactly what it is doing, 15 values.
- `mode_progress()`: 0 to 1 through the current timed part, from that part's own countdown.
- `velocity()`: its own walk or run in its last step.

`state()`, `telegraph()` and `dying_progress()` stay.

**Rationale**: `state()` reports the Cleave and all of the Charge as "attacking", and the banner, the boss
fight check and the trace use its numbers. `telegraph()` also rises in the phase shift and is read by
`other_looks.gd`, `boss_fight.gd` and `fight_trace.gd`, which must pass unedited; the new source simply does
not use it. `Boss` stores no velocity today, so `velocity()` needs one private field, written at the end of
each step and read by no rule.

**Alternatives considered**: Adding values to `BossStatus`: breaks the banner and the checks. Working the
velocity out in GDScript from positions: it would include knockback, and the cloak and stride would jump.

## R5. From mode to animation

**Decision**: As the request maps it, with two changes forced by the rules:

| Part of the Charge | Request | Plan | Why |
| --- | --- | --- | --- |
| Back-off | scrubbed | `back_off`, a loop played at its real speed | It has no duration: it ends on reaching the edge. There is nothing to scrub, and FR-005 asks its feet to follow its speed |
| Align | scrubbed | `align`, a loop of small steps with the polearm half lowered | It has a limit of 1.0 s but ends as soon as the Warlord is lined up, often at once. A scrubbed pose would be cut off part-way, at a different place each time |

The Charge's wind-up starts with the polearm already level, so the warning reads from its first frame even
when the back-off and the line-up took no time (FR-012, edge cases). The facing is locked only then, which is
why `align` must not level the polearm: it could point the wrong way.

Other choices:

- **Approaching** plays the walk at its real speed. When it moves almost only in depth (under
  `walk_min_speed` along the lane) it shows `shuffle`, as grunts do, so it does not stride on the spot.
- **The run** plays at `velocity ÷ run_reference_speed`.
- **The run is over** (every hero fallen): idle, no ember glow, seams still lit, as for grunts.
- **Recoil and death** cut in, as for every painted enemy, under the white flash. Both start bent, with the
  knees already giving, so a stunned Warlord does not snap upright first.
- **The fade** starts half-way through the death, so the kneeling is seen before it goes. It still ends
  exactly with Rust's death time. The 60 px sink into the ground is dropped, since the clip now kneels.

**Alternatives considered**: A minimum time for the back-off or line-up in Rust: changes the fight. One
scrubbed clip across the whole Charge: its parts have no common clock.

## R6. Clips and the two-handed grip

**Decision**: `build_warlord_clips.gd`, a copy of the grunt's builder with the Warlord's joints. A pose gives
the near arm and the polearm as turns, and a **grip point on the haft** for the far hand. The builder works
out the far upper arm and forearm from that point with the same two-bone solution the legs use, at every key
it writes, and reports any key where the hand is more than 3 px off.

**Rationale**: The owner asked for a copy. Solving the far arm instead of posing it by hand makes the 3 px
limit (SC-002) a property of the builder, for poses between the key poses as well, and the polearm can be
re-posed without touching the arm.

**Alternatives considered**: Far-arm turns typed by hand: each change to the polearm would mean doing them
again, and the hand would drift between keys. Solving the grip in the game every frame: new runtime code for
something a clip can hold.

M9c noted that a third copy would be the moment to share the solver. The owner chose a copy again; it is
recorded in Complexity Tracking.

## R7. Phase-two seams

**Decision**: A Warlord-only script, `warlord_seams.gd`, on a node under `Body`. Once the body is ready it
adds a sprite named `Seam` under the `Art` of each listed piece, with the seam image and the piece's own
offset, all sharing `warlord_seams.tres` (additive, unshaded). Their level is 0 in phase one, follows
`mode_progress()` through the phase shift, and is 1 afterwards. It never falls again, so a Warlord killed
during the shift keeps the level it had while it fades. The white flash hides the seams as it hides the glow.

**Rationale**: It is how the telegraph glow is made, for the same reason: the silhouette script takes every
sprite it finds when ready for a piece and copies it into the rim, and `PaintedLook` flashes sprites named
`Art`. Sprites added later under another name are in neither list. Phase two begins when the phase shift
starts, so a threshold crossed mid-attack lights nothing until the attack is over.

**Alternatives considered**: Seam sprites saved in the scene: they would be copied into the rim. A shader
with a seam mask on the piece: a second material for two pieces, and the shared shader would change.

## R8. Seam colours and the note in the tuning file

**Decision**: Three values in the `look` section, and a note beside them:

| Field | Start | Rule |
| --- | --- | --- |
| `boss_seam_color` | `#d81030` | a colour |
| `boss_seam_strength` | 1.2 | 0 or more |
| `boss_seam_pulse` | 0 | 0 to 0.5; the share the glow dips by, slowly |
| `boss_seam_note` | text | not read by the game |

The note records both colours and the rule: "Seam crimson #d81030 must stay clearly redder than the telegraph
orange `telegraph_glow_color` #ff8a3c; change one only while looking at both." The final values are chosen
by eye at the side-by-side picture.

`boss_phase_two_rim_color` and `boss_lean_degrees` are **removed** in the same commit that replaces the
silhouette: only `boss_body.gd` reads them, and they would change nothing on F5.

**Rationale**: JSON has no comments. The loader asks for fields by name and ignores any other, so a text
field is safe and travels with the values. A pulse above 0 would work against "steadily" in FR-014, so it
stays 0 unless the owner asks, and the limit of 0.5 means the seams can never go dark.

**This changes Rust beyond the Boss getters** (`tuning.rs`, `tuning_store.rs`), which the request did not
expect. Every look value is read and checked there (Principle IV); no fight value is touched.

**Alternatives considered**: The values in the config `.tres`: F5 would not reload them and they would sit
away from the orange they must differ from. Writing the note only in the documents: the request asks for the
tuning file.

## R9. The cloak

**Decision**: `warlord_cloak.gd`, on the cloak's pivot, turns the cloak's **`Art` sprite**, not the pivot, by
a damped spring that follows the Warlord's velocity. The sprite's origin is the joint, so it swings from the
shoulders. It holds still during the impact freeze and the cast, and the swing is limited.

**Rationale**: The request asks for sway "on top of whatever the clip poses", applied after the player. No
clip writes the sprite's own turn, so the two add up whatever the order. Adding to the pivot itself would
pile up on every frame on which the player is not advanced, such as during a freeze.

The pivot sits under `Hips`, before the legs, so the cloak is drawn behind everything; its clips keep it on
the shoulders.

**Alternatives considered**: The pivot under `Torso`: the cloak would be drawn over the legs. A `z_index`:
it would fall behind other fighters, who are sorted by lane position. Sway keyed in the clips: cannot react to speed. Remembering and undoing the last
sway on the pivot: more state for the same picture.

## R10. The hit flash

**Decision**: As for the grunt and the brute: all pieces share `painted_piece.tres`, and `PaintedLook` sets
the flash on each.

**Rationale**: The request says "pieces using the parent material, as for the others". The others do not use
the parent material: since M9a, painted pieces flash through a per-sprite value. "As for the others" is the
part that gives the wanted result with no new code.

**Alternatives considered**: One flash material on `Body`: a second flash mechanism for one character.

## R11. The Warlord's body script

**Decision**: Rewrite `boss_body.gd`, which only the Warlord uses. It extends `Silhouette` as now, makes the
`BossAnimSource`, poses the animator after the boss's step, passes the flash to the look, the glow and the
seams, mirrors the drawing and fades it. The rim is off, as for painted enemies.

**Rationale**: `painted_enemy_body.gd` is typed to `Enemy` and handles riding, which the Warlord never does.
What the two have in common is a few one-line overrides.

**Alternatives considered**: One body for both classes: a second adapter, and a second shared change, to save
about ten lines.

## R12. Config

**Decision**: `EnemyVisualConfig` gains one field, `run_reference_speed`. `back_off` is drawn at the walk's
ground speed, so it needs no field.

**Rationale**: The request asks for it. The default leaves both existing configs as they are, and only
`BossAnimSource` reads it.

## R13. Size and reach

**Decision**: Painted at twice in-game size like the others, with `authored_height` the approved height, 230
to 245 px. The size report measures what FR-017 limits. The Cleave's blade reaches 205 px from the body's
centre (half the 110 px hurtbox plus the 150 px reach), leaning the torso if the arms fall short, as the
brute does.

**Rationale**: At 110 px wide the box is nearly twice the width of a slim figure, so the 74 px must come from
the armour. Better found in the size report than after export.

## R14. Proving nothing else moved

**Decision**:

1. **Baseline first**, from untouched `main`: `fight_trace`, `arena_boxes`, `beast_boxes`, `boss_fight` and
   `other_looks`.
2. **Adapter next**: every grunt and brute check, with traces equal to the baseline, before any other code is
   built on it.
3. **Boss checks** beside the others: `warlord_check` (helpers), `_clips`, `_motion`, `_states`, `_flash`,
   `_glow`, `_seams`, `_record` and `_fps`.
4. `other_looks.gd` compares the brute, dummy and beast with the baseline. The Warlord's own pictures differ
   by design.

**Rationale**: It worked for M9c. Checks run in a window, one at a time, because some change the tuning file
and put it back.
