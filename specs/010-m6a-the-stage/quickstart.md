# Quickstart: validating M6a The Stage

Run on the target machine (Intel UHD 630, V-Sync on). Build first:

```sh
cd rust && cargo build && cd ..
godot --path godot          # or press Play in the editor; the game starts on the stage
```

Back up `godot/data/tuning.json` before any scenario that edits it, and restore it after.
Debug keys: F1 overlay, F2 boxes, F3 grunt, F4 refill health, F5 reload tuning, F6 dummy, F7
brute, F8 next wave, F9 refill magic, F10 next encounter (new), R restart. Field names are in
[contracts/tuning-data.md](contracts/tuning-data.md); the stage's states in
[data-model.md](data-model.md).

| # | Scenario | Expected |
| --- | --- | --- |
| 1 | Start the game. | The hero stands near the stage's left edge; the overlay (F1) shows camera x 0 and encounter 1 ahead (US1 sc. 1). |
| 2 | Walk right to the first encounter, then turn and walk left; walk up and down on the way. | The view follows smoothly once the hero passes a little left of centre; walking left, the view stays and the hero stops at the screen's left edge; it never leaves the lane (US1 sc. 2–4, SC-002). |
| 3 | Walk the stage watching the background. | The sky never moves; the far band moves least, the near band more, the ground and torches with the hero; landmarks differ on every screen; landform tones match an M5a screenshot (US1 sc. 5, FR-005a, SC-003). |
| 4 | At each encounter, push the hero against both screen edges; knock enemies into the edges; cast the spell (F9) with enemies near an edge. | The view stops exactly at the encounter and stays; no hero or enemy is seen leaving the screen; enemies enter from both edges (US2 sc. 1–3, SC-004). |
| 5 | Fight each encounter; compare its waves with `stage.encounters` in the file. | Each wave opens with the banner; counts and make-up match the data; turns, spacing, drops and score as in Ashen Stand (US2 sc. 3–4, SC-005). |
| 6 | Kill an encounter's last enemy, then walk on. | Within a second, "GO →" blinks; the view unlocks; the sign hides once the view has moved on (US2 sc. 5, SC-006). |
| 7 | Leave a potion behind and walk on. | It is gone once it scrolls off the left edge; a potion inside a locked screen stays until taken or expired (FR-009). |
| 8 | Clear the final encounter; note the clock time of the run. | Stage Clear shows score, kills, time (m:ss, within a second of the clock), the session best and "Press R to play again" (US3 sc. 1, SC-007). |
| 9 | Die in the second encounter. | Game Over shows score, kills, time, best and "Encounter 2 of 4" (US3 sc. 2). |
| 10 | Press R from Stage Clear, from Game Over and mid-run, 10 times in all. | Each new run starts at the stage's left edge in under 2 s, with score, kills, magic and time reset, every encounter ready, the best kept and raised by a better run of either ending (US3 sc. 3–4, SC-007). |
| 11 | From a fresh run, press F10 repeatedly; press F10 while locked and after the last encounter. | Each press outside a lock jumps to the next encounter, which locks; while locked and after the last, nothing happens; the overlay shows camera x, state and encounter (US4 sc. 3–4, SC-009). |
| 12 | Change the third encounter's `x` and waves, F5 while at the first; walk there. Then, while locked in an encounter, change its own waves and F5. | The third encounter uses the new values; the locked one is not rebuilt (US4 sc. 1, SC-008). |
| 13 | Try each bad value: `stage_length` 1000; an `x` beyond `stage_length − 1280`; two encounters out of order; an encounter with `"waves": []`; a missing `stage` section; `camera_smoothing` 0; F5 after each. | Each is rejected with a message naming the field; the previous values stay (US4 sc. 2, SC-008). |
| 14 | With F2 on, compare the boxes of the hero, a grunt, a brute and the dummy with M5b screenshots. | Sizes and positions match to the pixel (US5 sc. 1, SC-010). |
| 15 | Walk the whole stage, then in the final encounter add enemies with F3/F7 to ten, cast with F9, fight 60 s (F4 to stay alive). | FPS stays at 60 apart from the first second and the intended freezes (US5 sc. 2, SC-011). |
| 16 | Open `arena.tscn` in the editor and run it (F6 in the editor); rerun the M4a, M4b, M5a and M5b check scripts against it. | Ashen Stand plays as in M5b: one screen, endless waves, Game Over with "Wave reached"; the scripts pass (US5 sc. 3, SC-010). |
| 17 | Build a release export and run it. | F1–F10 do nothing; no overlay lines (US4 sc. 5). |
| 18 | Run the Quality Gate. | `cargo fmt --check`, `cargo build`, `cargo clippy` and `cargo test` clean; 0 GDScript errors or warnings; `git status` clean after the commit (US5 sc. 4, SC-012). |
| 19 | Play the stage three times from the start without F10. | The owner reaches every encounter by walking and clears the final one at least once, and judges the march and the locks to feel like a brawler stage (SC-001). |
