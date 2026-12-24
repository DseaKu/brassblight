# Cycle 0032

## Build
Passed the gate. Game changed: true.

Tasks 1, 2, 4, 5 and 6 of slice 16 are complete. For task 3, no Brassback value meets the target, so the Brassback keeps HP 26 and damage 6. Build, clippy and all workspace tests pass. I ran the tests as two parallel parts, core and all other crates. The debug build shows one macOS linker warning for the render program. It is not a code warning.

## Changes
1. **Batch turn bug:** `Game` now has a turn number, and `act_batch` compares it. If the same unit gets the new turn, the text is `the turn of Ada ended; a new turn of Ada started`. The MCP instructions and the `act` description explain this.
2. **Carapace note:** The note now shows `mutation ignores M`, `piercer ignores P` and `minimum 1 damage` when they apply. The damage values did not change. The CARAPACE rule has the new sentence about the HP.
3. **Brassback:** No values changed (see the table below).
4. **Sprites:** The 7 missing sprites exist, and their manifest status is `draft`.
5. **Window mode:** Each apex, a turned pilot, a wreck, a `rampart` and a `ripper` use their own sprites. A turned pilot keeps the red ring, but I removed the red tint. The render README is up to date.
6. **Log:** `game_over` has `planet` and `pay`.

## Brassback measurement
Victories with the start squad:

| HP | Damage 6: `rush` / `grow`, seeds 1–100 | Damage 6: `grow`, seeds 1–20 | Damage 5: `rush` / `grow`, seeds 1–100 | Damage 5: `grow`, seeds 1–20 |
|---|---|---|---|---|
| 20 | 11 / 31 | 9 | 16 / 33 | 9 |
| 21 | 11 / 31 | 9 | 15 / 32 | 9 |
| 22 | 9 / 29 | 8 | 12 / 30 | 7 |
| 23 | 8 / 28 | 8 | 12 / 29 | 8 |
| 24 | 8 / 28 | 9 | 11 / 28 | 8 |
| 25 | 6 / 27 | 9 | 10 / 28 | 8 |
| 26 | 6 / 28 | 10 | 9 / 28 | 9 |

- The target is 38 to 55 victories for `grow`, but the best result is 33.
- Only HP 26 with damage 6 also passes `slice11_measurements_rush_and_grow`.

## Tests
- **Core:** the turn number, the four carapace examples, and all parts of the note.
- **Headless:** `go; end_turn`, `end_turn; end_turn` and `repair; end_turn` with one squad unit, plus the new `game_over` fields.
- **Sprites and render:** no `needs-sprite` entry, the sprite ids, and the wreck mark until the salvage.
- I changed old test expectations only for the new texts, sprite ids and log fields.
- I also added the ignored test `slice16_tuning_table`, which prints the table again.

## Screenshots
- **Rustmoor, seed 1:** The Brassback is on a ridge next to Ada. Its brass dome and purple body look different from a Blightling. Three wrecks show, and one of them is on an unseen hex.
- **Fume Fen, seed 4:** The green Sporemaw with its red mouth is easy to tell apart from the purple Blightlings.
- **Overlap:** At scale 2, the hit chance text covers a part of units that stand next to each other. This text is not new.
- **Not seen in the game:** I saw the Gearhorn, the turned pilot, the `rampart` and the `ripper` only on a temporary sprite sheet.

## Not done
- The first hunt is not easier.
- I did not add the measurement test for seeds 1–100, because no value meets the target.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 329,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 14,
  "rejected_actions": 16,
  "sessions": 4
}
```

## Next step
Next step: Slice 17: finish MVP 4 for human players and lower the Brassback carapace

See next-steps.md.
