# Cycle 0028

## Build
Passed the gate. Game changed: true.

Slice 12 is complete. The build, clippy and all workspace tests pass. The range of `slice11_measurements_rush_and_grow` did not change.

## Changes
- **`go`:** It stops when the Brassback starts to hunt, also out of sight. The text does not show the position.
- **Open turn:** An `OPEN TURN` note shows in the `act` result and in `actions`. It says to use `extract` or `end_turn`.
- **Materials and upgrades** (new `gear.rs`):
  - All four material sources and all four upgrades work.
  - `Game::with_squad(seed, squad)` accepts the upgrades. `Game::new(seed)` stays an expedition without upgrades.
- **Campaign** (new `campaign.rs`): It contains the two phases, the stock, analysis, research, `fit`, `launch`, later seeds, the roster and the recruits.
- **Headless mode:**
  - A session starts on the ship. The four tools work in both phases.
  - A batch stops after `launch` and after the end of an expedition.
  - The log has one `game_over` entry for each expedition, with its number and the three materials.
  - The MCP instructions and the tool descriptions explain the ship.

## Changed texts
- `SQUAD MINERALS` is now `SQUAD MATERIALS`. I updated the old tests for this and for the new outcome text.
- After an expedition, the result shows the ship and `LAST EXPEDITION`. It does not show `GAME OVER`, because the session continues.
- I updated the outcome text in `game/render/README.md`.

## Tests
- **Core:** 28 new tests cover all core acceptance criteria.
- **Headless:** 5 new tests, and 1 old test that I rewrote for the return to the ship, cover the headless criteria.

## Not done
- I did not play a session with the real program. The permission rules stopped that command. The headless tests use the same tool calls.
- My unused script `/tmp/bb_edit1.py` is still on the disk. I had no permission to delete it. You can delete it.

There are no new visible entities, so `assets/manifest.toml` did not change.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 306,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 17,
  "rejected_actions": 16,
  "sessions": 4
}
```

## Next step
Next step: Slice 13: add the black market with new mechs and new pilots

See next-steps.md.
