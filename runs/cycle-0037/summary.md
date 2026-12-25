# Cycle 0037

## Build
Passed the gate. Game changed: true.

Slice 21 is complete. The build, clippy and all tests pass. `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change to their ranges.

## What I changed

**Escape device**
- `escape` is a new upgrade and a new expedition action (1 AP, from any hex, one use).
- `analyse minerals` unlocks its research, and the research costs 1 mineral.
- After an escape, the pilot, the mech and the other upgrade stay. The device is gone.
- Materials go to the ship only when at least 1 unit extracts at L.
- An escape does not count for VICTORY. The end text states this and the loss of materials.
- A BLIGHT WARNING names `escape` for a unit with the device.

**Session results**
- The new file `report.rs` holds the result of each unit.
- The `game_over` entry has the new fields `units` and `apex_destroyed`.
- LAST EXPEDITION shows one line for each unit.

**Window mode**
- The key `V` does `escape`. The panel shows the key only when the active mech has the device.
- The ship screen can research and fit `escape`.
- The panel removes warnings and end texts last when there is no room.
- I changed the row height of the full-screen text from 17 to 16 pixels, because the ship screen was too long.

**Clear texts**
- The texts for boiler, BLIGHT, carapace, flank and `PARTIAL` are new.
- The rules, the tool descriptions and `game/render/README.md` agree with them.

## Tests I added
- **Core:** 8 tests in `escape_tests.rs` and 3 campaign tests. They cover all core cases of the step.
- **Headless:** 4 tests, for the `game_over` fields, the batch stop after `escape`, the `PARTIAL` line and the tool texts.
- **Render:** 4 tests, for the key `V`, the panel, the ship screen, and the fit of the screens in random campaigns.
- I changed old expectations only for the new texts, the new research and the new report fields.

## Screenshot
The panel for Cog with the device shows `key V   escape (1 AP)`. Below it is the line `! the device is used; an escape carries no materials and does not count for VICTORY`. The panel cuts no text.

## Notes
- A batch always stops after `escape`. After `extract`, a `go` or a second `extract` still runs.
- `damage_taken` counts the HP that the unit really loses. Damage above its last HP does not count.
- The Steam Heart text still says `speed from the next round on`. The step does not include this text, so I did not change it.
- There is no new entity type, so `assets/manifest.toml` has no new entry.
- All parts of the step are done.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 329,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 15,
  "rejected_actions": 16,
  "sessions": 4
}
```

## Next step
Next step: Slice 22: add research gear with a new card, add one ship upgrade, and fix four texts

See next-steps.md.
