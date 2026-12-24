# Cycle 0034

## Build
Passed the gate. Game changed: true.

Slice 18 is complete. `cargo build`, `cargo clippy -D warnings` and all tests of the workspace pass. The build shows one linker warning, which was there before my changes.

## Changes

**Window mode**
- `ActionInfo` has the new field `warning`. The text mode and the panel use the same words.
- The panel shows each warning below its action. It shows the notes and the `RETURN` line above LEGAL ACTIONS.
- When the panel is too small, the moves, climbs, mines and flanks without a warning share one line. The notes and warnings stay.
- A left click on a far hex does `go q r`. The last line shows the result or the reason.
- A threat label covers no unit sprite if a free place exists.

**Supply caches**
- The new module `cache.rs` places 4 caches with its own random generator. `go` also accepts the hex of an open cache.
- The action `search`, the cards `surge` and `bore`, and the perks `boiler` and `barrel` work in both modes.
- The window mode has the key `C` and the sprite `cache` with status `draft`.

**Texts**
- `AP -/3`, the new carapace note and `keeps the mech` are in place.
- The MCP texts and `game/render/README.md` are up to date.

## Tests
- **Core:** the new file `cache_tests.rs` covers placement on seeds 1–200, `search`, `surge`, `bore`, the perks, a new expedition and the warnings.
- **Render:** the new tests cover the warnings and notes, the far click, key `C`, the threat labels and the sprite sheet. Random games check that the panel cuts no warning.
- **Headless:** the new tests cover `search` and the new texts.
- I changed old expectations only for the new texts and the new cache output. The ranges of `slice11` and `slice15` are unchanged.

## Measurement
This is `slice18_measurements` on Rustmoor, seeds 1–100:

| Bot | Victories |
|---|---|
| `grow` | 30 |
| `loot` | 10 |

The bot `loot` wins fewer games than `grow`. I did not examine the cause, and I did not tune values. My first version of `loot` mixed caches and wrecks and won 6 games. The final version searches all caches first, as the step says.

## Screenshots
- **Start of seed 1:** I see 4 cache sprites on unseen hexes, the `Caches (C)` line and the warning `! 3 AP unused, lost`.
- **Round 2:** I see the hunting Brassback on one cache. It hides that cache sprite.
- **Not in a screenshot:** a perk, a kill warning and a `[wakes ...]` warning. Tests check these three.

## Notes for the next step
- The hand limit is 2 cards. After a card cache, the unit loses its old cards at the start of its next turn if it still holds both new cards. The action text says this.
- An enemy on a cache or wreck blocks `go` to it.
- `STATUS.md` and `runs/` had changes before I started. I did not change them.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 297,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 13,
  "rejected_actions": 12,
  "sessions": 4
}
```

## Next step
Next step: Slice 19: make supply caches pay off with one-use items, and clear blight texts

See next-steps.md.
