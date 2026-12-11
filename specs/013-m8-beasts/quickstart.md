# Quickstart: validating M8 Beasts

Run on the target machine (Intel UHD 630, V-Sync on): `cd rust && cargo build && cd ..` then
`godot --path godot`. Back up `godot/data/tuning.json` before editing it. Player 1: WASD, J, K,
**L to mount**; player 2: arrows, Numpad 1, Numpad 2, **Numpad 3 to mount**; a pad's Y mounts.
Debug keys as in M7, plus **Shift+F3** (an idle beast beside player 1). Values:
[contracts/tuning-data.md](contracts/tuning-data.md); nodes and inputs:
[contracts/beast-nodes.md](contracts/beast-nodes.md).

| # | Scenario | Expected |
| --- | --- | --- |
| 1 | Play (or F10 twice) to the third encounter; watch its first wave, ten fresh runs. | A grunt rides in on a beast every time, larger than a brute, rim-lit like the fighters (US1 sc. 1, SC-001). |
| 2 | Stand still in front of the ridden beast, then behind it, then 60 px up or down the lane, then out of reach; 20 sweeps in all. | Each sweep shows its rim-flared wind-up for the tuned time first; standing in, at the same depth on either side, is hit once with the usual effects; another depth or out of reach is missed (US1 sc. 2–3, SC-002). |
| 3 | Hit the rider with the axe (ten tries), then with a spell; then hit the riderless beast 50 times and cast 5 times over it. | The rider takes the damage and comes off beside the beast as a grunt on foot; the beast stands bobbing slowly and never flinches, flashes or loses anything (US1 sc. 4–5, SC-003). |
| 4 | Press L next to the idle beast; ten times from just in reach, ten from just out of reach left-right, ten from just out of reach in depth; press L again while riding. | Mounts in reach, nothing out of it; L while riding dismounts beside the beast on the side with more room (US2 sc. 1–2, 5, SC-004). |
| 5 | Ride across the screen and back; time it against walking; sweep through a group of four grunts (F3 four times); cast while riding. | Faster than on foot by the tuned ratio; each grunt hit once per sweep, on both sides, kills credited to the rider; the cast works and the hero stays mounted (US2 sc. 3–4, SC-005). |
| 6 | Ride into grunts, a brute and (F11) the boss's Cleave and Charge; let a hit bring a mounted hero to 0. | Every hit that lands deals its damage and throws the hero beside the beast, which can be mounted at once; at 0 the hero falls beside an idle beast; the sweep hurts the boss under its armour rules (US3 sc. 1–2, clarified, SC-006). |
| 7 | Co-op: player 1 rides; player 2 presses Numpad 3 beside the beast; player 1 dismounts; both press mount on the same frame. | No second rider; after the dismount either can mount; on the same frame player 1 mounts (US3 sc. 3–4, SC-007). |
| 8 | Throw the grunt rider and keep it alive near the beast for a whole encounter. | It never climbs back on (US3 sc. 5, SC-008). |
| 9 | Leave a riderless beast and travel on; also ride to the right screen edge and the left edge of a locked screen. | The left-behind beast disappears once fully off the left and never returns; while riding, the whole beast stays on screen at both edges (US3 sc. 6, owner's answer at planning, SC-008). |
| 10 | F2 with a ridden beast, a mounted hero, a sweep, and an idle beast. | The sweep's box on both sides during its active part; the riders' hurtboxes on their bodies; each beast's body only as a neutral outline, not a hurtbox; all matching the tuning (US4 sc. 2, FR-012, SC-009). |
| 11 | Change each `beast` value and `beast_riders` and press F5; try bad ones (a tail wind-up shorter than the grunt's, a negative `beast_riders`, a speed of 0). | Each applies as the contract says; each bad value rejected with its field named and the old values kept (US4 sc. 1, SC-010). |
| 12 | Shift+F3 twice; F3; F1 with a mounted hero and two beasts. | Two idle beasts beside player 1, inside the screen and lane; F3 sends one grunt and no beast, Shift+F3 sends no grunt; the overlay shows mount and beast lines (US4 sc. 3, SC-011). |
| 13 | Ride into the next encounter and into the boss fight; press R; F10 and F11 while mounted. | The beast comes along; R brings it back ridden in encounter 3; skipping carries a ridden beast and drops an idle one left behind (edge cases). |
| 14 | Release export: Shift+F3, F1–F12; play encounter 3 and ride. | No debug key does anything; the beast plays normally (US4 sc. 4, SC-011). |
| 15 | The beast, two heroes, the largest encounter (encounter 3 with the two-player extras), a cast, 60 s, F1 open. | 60 fps apart from the first second and the freezes (US4 sc. 6, SC-013). |
| 16 | Run the M7, M6b, M6a and arena check scripts; Quality Gate. Then the playtest: the stage solo and in co-op from the start. | All pass; 0 warnings (SC-014). Stealing the beast feels like a reward and the sweep is satisfying; otherwise find what felt like a chore, retune, repeat (US4 sc. 5, SC-012). |
