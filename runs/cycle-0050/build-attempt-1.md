Slice 30 is built, but **the gate does not pass yet**. `cargo build` and `cargo clippy` are clean, but `cargo test --workspace` has 2 failures, both balance tests: `slice11_measurements_rush_and_grow` and `slice15_measurements`. All other tests pass.

## Balance: your decision
The Spitters make the game much harder. I measured every value the step allows (HP 6–8, damage 2–3), and none meets the required ranges. I kept HP 8 and damage 3 and changed no other numbers or test ranges.

| Victories | Needed | Before / no Spitters | Now (HP 8, damage 3) | Range over all allowed values |
|---|---|---|---|---|
| Rustmoor `grow`, of 100 | 27–33 | 30 | **12** | 12–17 |
| Rustmoor `rush`, of 100 | 9–15 | 12 | **8** | 7–11 |
| Fumefen start squad, of 20 | 8–16 | 10 | **7** | 6–9 |
| Ironreach upgraded squad, of 20 | 4 or more | 6 | **2** | 2–4 |

- **Cause:** it is the Spitters, not the new aim rule. With the aim rule but no Spitters, the numbers are the same as before.
- **Next step:** either set new target ranges or weaken the Spitters in another way, such as one Spitter, shorter range or a start farther out. The full table is in the comment of `slice30_tuning_table`.
- **Side effect:** 17 of the 20 seeds I checked now show a sign in round 1; before, none did.

## What changed
- **Aim:** `play aim` is legal only when the unit can hit something from its current hex afterwards. The rejection says to move into range first, and the old warnings are gone.
- **Spitters:** Spitters `s` [11] and `t` [12] use their own random generator, so nothing else on the map moves. Rules, legends, the enemy count and the headless instructions include them.
- **Rendering:** there is a new `spitter` sprite, and the log view colours Spitter events as enemy actions. Threat lines and attack animations already worked for ranged enemies.
- **Manifest:** the entry has status `draft`, not `needs-sprite`, because a test forbids `needs-sprite` once a sprite exists.

## Tests
- **New:** 15 core tests cover Spitter values, placement on seeds 1–200 on 3 planets, fog, attacks, waking, kills, traps, determinism and the aim rule. Sprite, glyph and log checks were added too.
- **Existing:** single-rule tests now run without Spitters. Some headless and render tests now pick seeds where no Spitter interferes; two mouse tests moved to seeds 22 and 11 with the same minimum counts.

## Screenshots
I checked 1920x1080 and 1280x720 with a Spitter and a Blightling in sight (seed 10, `launch`, `go -8 3`). The tall green Spitter is easy to tell from the low purple Blightling. I mirrored the sprite because its nozzle covered the map label.