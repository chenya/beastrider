# Quickstart: validating M5b The Hero

Run on the target machine (Intel UHD 630, V-Sync on). Build first:

```sh
cd rust && cargo build && cd ..
godot --path godot          # or press Play in the editor
```

Back up `godot/data/tuning.json` before any scenario that edits it, and restore it after.
Debug keys: F1 overlay, F2 boxes, F3 grunt, F4 refill health, F5 reload tuning, F6 dummy, F7
brute, F8 next wave, F9 refill magic, R restart. Field names are in
[contracts/tuning-data.md](contracts/tuning-data.md); the hero's moves and clips in
[data-model.md](data-model.md).

| # | Scenario | Expected |
| --- | --- | --- |
| 1 | Stand still for 10 s. | The hero breathes slowly, shoulders rising and falling; never perfectly frozen (US2 sc. 1). |
| 2 | Walk left, right, up, down and on both diagonals, with taps and long walks; then press into each lane edge. | Legs stride and arms swing; a planted foot slides no more than 2 px along the lane (step frame by frame with a screen recorder if unsure); walking straight up or down, the steps match the speed. The walk starts on the first moving frame. Against an edge the hero breathes, not walks. If feet slide, adjust `animation.stride_length` and F5 until they do not (US2 sc. 2–4, SC-002). |
| 3 | Turn back and forth while walking and while standing. | The whole body faces the new way on the same frame; the axe is on the facing side (US2 sc. 5). |
| 4 | F6 for the dummy, F2 on; swing at it 20 times. | Wind-up draws the axe back, strike sweeps through, recovery returns to rest. The dummy flashes while the axe is at or within a few frames of its widest arc; the axe head passes through the attack box outline (US1, SC-003). |
| 5 | Double `hero.attack.wind_up_time`, `active_time` and `recovery_time`, F5, swing 10 times; halve them, F5, swing 10 times; restore, F5. | Each part of the swing lasts its new time; the widest arc still meets the hit (US1 sc. 3, SC-003). |
| 6 | Take screenshots of every move facing left and facing right, including beside a torch. | Every piece, the axe's haft included, shows its rim on the side toward the glow and none on the far side (US4 sc. 3, SC-005). |
| 7 | Let grunts hit the hero in each move (walking, mid-swing, casting is immune, standing). | The bone flash covers every piece, axe included; the blink after a hit is as visible as in M4b (US3 sc. 5, US4 sc. 4). |
| 8 | Let a grunt hit the hero from the front, then from behind. | From the front it recoils backwards; from behind it lurches forward; each lasts exactly the hit-stun, and it can move the moment it ends (US3 sc. 1). |
| 9 | With F9, cast while free, while mid-swing (10 times), and while staggered; get hit mid-swing (10 times). | The cast raises the axe overhead and holds it until the impact, then returns to rest; a cast or a hit mid-swing starts its pose on that very frame (US3 sc. 2–3, SC-004). |
| 10 | Let the hero die; then press R. | It falls onto its back in about 0.3 s, lies still without breathing until Game Over; after R the new hero stands in its breathing pose (US3 sc. 4, edge cases). |
| 11 | Spawn grunts, brutes and the dummy; compare with an M5a screenshot from the same spots. | Enemies and the dummy look exactly as in M5a, rims and wind-up flare included (FR-014). |
| 12 | Change `animation.stride_length`, `breath_rate` and `blend_time`, F5 after each; then try 0, a negative value and a missing field for each. | Each change shows on the next frame; each bad value is rejected with a message naming the field and the previous values stay (SC-010). |
| 13 | F3/F7 to ten enemies near the torches, F2 on, F1 open, cast with F9, fight 60 s by the clock (F4 to stay alive). | FPS stays at 60 apart from the first second and the intended freezes (US5 sc. 1, SC-007). |
| 14 | F2 on: watch the hero's boxes through idle, walk, swing, stagger, cast and fall; then play a run with the M4b tuning values; rerun the M4a, M4b and M5a check scripts. | Hurtbox and attack box match the M4b baseline to the pixel in every move; the fight plays as before; the scripts pass; R restarts in under 2 s, 10 times out of 10 (US4 sc. 1–2, SC-006). |
| 15 | Export a release build and play a minute. | The hero looks and moves as in the debug build; no debug overlay (FR-015). |
| 16 | Save one screenshot per move (idle, walk, wind-up, strike at its widest arc, recovery, hit-stun, cast, death) to `specs/009-m5b-the-hero/poses/`. | The owner names each move from the pose alone, 8 out of 8, and sees no broken or snapping pose over a full run (SC-001). |
| 17 | Read `docs/assets-log.md`; run `cargo fmt --check`, `cargo build`, `cargo clippy`; check the editor for GDScript warnings; commit; `git status`. | The log still says no outside asset is used; 0 warnings; the tree is clean after committing (US5 sc. 2–3, SC-008, SC-009). |
