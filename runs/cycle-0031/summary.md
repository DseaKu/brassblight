# Cycle 0031

## Build
Passed the gate. Game changed: true.

Slice 15 is complete. `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` all pass. The build shows one linker warning from macOS for `brassblight-render`, about the size of a section.

## Changes
- **Planets:** The new module `game/core/src/mission.rs` has Rustmoor, Fume Fen and Iron Reach. `Game::on_planet` takes a seed, a planet and a squad.
- **Texts:** All texts and the JSON show the correct planet and apex name.
- **Ship:** `select <planet key>` sets the next planet. Iron Reach opens after one VICTORY on an easy planet. Only a VICTORY gives pay.
- **Clarity:**
  - Offer events and a rejected `mutate` name the unit that chooses.
  - THREATS shows `(lethal)`.
  - Attacks always show `(carapace -N)`, also `-0`.
- **Headless:** `tiles` has only visible and remembered hexes, and `unseen_tiles` counts the others. The instructions explain `select`. The four tool names stay.
- **Window:** A click or the key `P` selects a planet. The README explains this.
- **Assets:** `assets/manifest.toml` has `sporemaw` and `gearhorn` with `needs-sprite`.

## Tuning
The start values satisfy all ranges, so I did not change them. The table shows victories with the `grow` script.

| Planet | Apex HP / damage | Squad | Seeds 1–20 | Seeds 21–100 |
|---|---|---|---|---|
| Rustmoor | 26 / 6 | start | 10 of 20 | 18 of 80 |
| Fume Fen | 34 / 4 | start | 10 of 20 | 22 of 80 |
| Fume Fen | 34 / 4 | upgraded | 12 of 20 | 36 of 80 |
| Iron Reach | 34 / 7 | start | 3 of 20 | 6 of 80 |
| Iron Reach | 34 / 7 | upgraded | 6 of 20 | 13 of 80 |

The victory rate is lower on seeds 21–100 for each row. This is important for later balance work.

`slice11_measurements_rush_and_grow` passes, and its range did not change.

## Tests
- **Core:** I added all the tests that the step lists, and the measurement test `slice15_measurements`. Most of them are in `mission_tests.rs` and `campaign/tests.rs`.
- **Headless:** The new tests check the batch `select fumefen; launch`, the `select` lines with the lock reason, and the `tiles` count of 469.
- **Render:** The new tests check click and `P`, the lock reason, the fit of the ship view, and the name `Sporemaw` in the panel.
- **Old tests:** I changed expectations only for new texts, new signatures, pay and `tiles`.

## Screenshot of the ship view
- The three planets have one row each, with level, state, apex values and rewards.
- Rustmoor is `SELECTED`, Fume Fen is `open`, and Iron Reach is grey and `LOCKED`.
- No row is cut.
- The reason for the lock shows only after a click on the row.

## Not done
- I completed all tasks of the step.
- The expedition panel in the window does not show `(lethal)`. The step asks for it only in THREATS and in the JSON.
- The `game_over` log entry does not have the planet or the pay. The step does not ask for them.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 328,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 15,
  "rejected_actions": 22,
  "sessions": 4
}
```

## Next step
Next step: Slice 16: start MVP 4 with the missing sprites, fix the batch turn bug and ease the first hunt

See next-steps.md.
