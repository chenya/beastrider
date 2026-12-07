# Quickstart: validating M6b The Boss

Run on the target machine (Intel UHD 630, V-Sync on): `cd rust && cargo build && cd ..` then
`godot --path godot`. Back up `godot/data/tuning.json` before editing it. Debug keys as in M6a plus
F11 (jump to the boss) and F12 (boss one hit from phase two). Values: [contracts/tuning-data.md](contracts/tuning-data.md).

| # | Scenario | Expected |
| --- | --- | --- |
| 1 | F11 from a fresh run. | Camera locks at the last encounter, the screen dims a little, the Ash Warlord walks in from the right; banner and bottom bar "Ash Warlord" at full health; no waves (US1, SC-001). |
| 2 | Stand beside it with a brute (F7). | It is clearly the largest figure, crowned and with a polearm, rim on the sky side (US1 sc. 4). |
| 3 | Stay close; watch 20 Cleaves; step out of its depth or reach during the wind-up, then stay in place for a few. | Flare and lean before each; stepping out avoids every one; staying is hit every time (US2 sc. 1, SC-002). |
| 4 | Stay far; watch 20 Charges; change depth during each warning, then stay for a few. | Backs off to the far edge, lines up, flares, charges straight; changing depth avoids every one; staying is hit once per charge (US2 sc. 2, SC-002, SC-003). |
| 5 | Hit it at the end of each Charge. | Stunned for a moment; hits land with full effect (US2 sc. 3). |
| 6 | Hit it during its attacks; hit it non-stop between attacks; cast the spell (F9). | Attacks are never interrupted; the first hit between attacks staggers, later ones only damage, and it still attacks on schedule; the spell damages without a knockdown (US3 sc. 1–3, SC-004). |
| 7 | F12, then one hit. | Phase two once: brighter rim, two grunts summoned, shorter pauses, more Charges at range (US3 sc. 4, SC-005). |
| 8 | In phase two, watch the grunts while the boss attacks. | No grunt starts an attack while the boss is mid-attack (US3 sc. 5, SC-006). |
| 9 | Defeat it (F12, F9, hits); note the clock. | Flash, sink, fade, a beat's freeze; remaining grunts fall; Stage Clear with score, kills, time, best and "Ash Warlord defeated" (US4 sc. 1, SC-007). |
| 10 | Fall to it; press R; F11 again. | Game Over "Encounter 4 of 4"; R restarts in under 2 s; the boss is back at full health in phase one (US4 sc. 2–3, SC-007). |
| 11 | Change each boss value and F5; try bad values (a phase threshold of 1, both weights 0, a charge wind-up below the fairness rule, a boss encounter not last). | Changes apply from the next decision; each bad value rejected with its field named (US5 sc. 1, SC-008). |
| 12 | Phase two with two grunts, cast, 60 s, F1 open. | 60 fps apart from the first second and the freezes (US5 sc. 6, SC-011). |
| 13 | Release export: F11, F12. | Nothing happens (US5 sc. 4, SC-009). |
| 14 | Run the M6a check scripts on the stage and the M4a–M5b ones on the arena; Quality Gate. | All pass; 0 warnings (SC-012). |
| 15 | Playtest: from F11, fight the boss until it falls, up to six attempts. | Beaten within three to six; every defeat felt like the player's mistake; otherwise retune and repeat (US5 sc. 5, SC-010). |
