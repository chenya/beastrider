# Quickstart: validating M7 Local Co-op

Run on the target machine (Intel UHD 630, V-Sync on): `cd rust && cargo build && cd ..` then
`godot --path godot`. Back up `godot/data/tuning.json` before editing it. Player 1: WASD, J, K;
player 2: arrows, Numpad 1, Numpad 2. Debug keys as in M6b. Values:
[contracts/tuning-data.md](contracts/tuning-data.md); inputs and nodes:
[contracts/coop-nodes.md](contracts/coop-nodes.md).

| # | Scenario | Expected |
| --- | --- | --- |
| 1 | Start the stage alone; play a little with player 1. | As in M6b; the arrows, Z and X do nothing for player 1; the top right shows the join prompt (US1 sc. 1, FR-020). |
| 2 | Press Numpad 1 at the start; then, in fresh runs, while travelling and inside a locked encounter. | Player 2 drops in at the left edge, lane middle, full health, first press every time; the prompt becomes player 2's panel; a cold blue rim and a blue-steel axe set them apart (US1 sc. 2–3, SC-001). |
| 3 | Both players hold a diagonal and attack or cast at once, every combination, on the owner's keyboard; note any combination the keyboard cannot report. | Each hero follows only its own player, nothing stuck or missed; any hardware rollover limit recorded (US1 sc. 4, SC-002). |
| 4 | With one gamepad: press A on it before player 2 joins (fresh run); in another fresh run, press its D-pad or B first; wiggle the stick of a resting pad. With two gamepads, one each. | A joins player 2 with that pad; the D-pad or B first makes it player 1's; the stick alone claims nothing; with two pads each hero follows only its own pad and keys; unplugging and re-plugging returns it to the same player (US1 sc. 5–6, FR-004, SC-002). |
| 5 | Player 1 walks right while player 2 stands at the left; then both walk right; then reach an encounter apart. | The camera stops where player 2 would leave the screen and player 1 stops at the right edge; together it scrolls as before; the lock holds both inside (US2, SC-003). |
| 6 | Swing through and cast over the partner 50 times and 5 times; each walks over potions. | No damage, push or flash on the partner; each potion goes to whoever touches it (a full hero leaves a health potion for the other) (US3 sc. 1–3, SC-004). |
| 7 | Stand apart with enemies on screen; then stand at equal distance from one enemy; fight the boss from F11 with both. | Each enemy goes for the nearer hero and does not twitch between them; the Charge lines up with the nearer living hero and hits each hero in its path once; the Cleave hits both if both are in it (US3 sc. 4, SC-005). |
| 8 | Count the enemies of each wave with one player, then with two (F8 to move through). | Two players: each wave has `extra_grunts_per_wave` more grunts and every nth wave one more brute, more enemies attack at once, the boss has more health; one player: exactly M6b (US3 sc. 5, SC-006). |
| 9 | Player 1 casts (F9); player 2 presses magic during the freeze, and both press on the same frame. | Both heroes and all enemies freeze for the cast; the second press does nothing and spends no magic (US3 sc. 6, SC-007). |
| 10 | Let player 2 fall during an encounter; clear it with player 1. | Player 2 lies faded and ignored; on the clear they get up with half their health and a short blink; no Game Over (US4 sc. 1–2, SC-008). |
| 11 | Let both fall; read Game Over; press R. | Game Over only when both are down, with each player's score and kills, the total and the two-player best; R restarts under 2 s with both joined, at full health (US4 sc. 3, 5, SC-008, SC-009). |
| 12 | Clear the stage with two players, then a run alone after a fresh start of the game. | Stage Clear lists both players, the total, the two-player best and "Ash Warlord defeated"; the one-player run keeps its own best (US4 sc. 4, FR-015, SC-009). |
| 13 | Change each `coop` and new `look` value and F5; try bad ones (a revive share of 0, a boss multiplier of 0.5, one entry in `look.players`). Open F1 with two heroes; F4, F9, F10, F11. | Each applies as the contract says; each bad value rejected with its field named; the overlay shows both heroes; the keys act on both (US5 sc. 1–3, SC-010). |
| 14 | Two heroes in the largest encounter (encounter 3 with the extras), a cast, 60 s, F1 open. | 60 fps apart from the first second and the freezes (US5 sc. 6, SC-012). |
| 15 | Release export: join with Numpad 1; try F1–F12. | Joining works; no debug key does anything (US5 sc. 4, SC-010). |
| 16 | Run the M6b, M6a and arena check scripts alone; Quality Gate. Then the playtest: two people play the stage from the start. | All pass; 0 warnings (SC-013). Both want another run; otherwise find what felt unfair or confusing, retune, repeat (US5 sc. 5, SC-011). |
