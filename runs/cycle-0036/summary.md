# Cycle 0036

## Build
Passed the gate. Game changed: true.

Slice 20 is implemented, but the measurement target is missed: `loot2` wins 25 games and `grow` wins 30. The build, clippy and all tests pass. I did not run `cargo fmt`, and I did not commit.

**Missed target**

All numbers are for Rustmoor, seeds 1–100.

| `TRAP_DAMAGE` | `grow` wins | `loot2` wins | `loot` wins | `loot2` traps | `loot` traps |
|---|---|---|---|---|---|
| 4 | 30 | 25 | 27 | 64 placed, 43 triggered | 113 placed, 83 triggered |
| 6 (now) | 30 | 25 | 28 | 64 placed, 42 triggered | 112 placed, 83 triggered |

- Rule 19 sets `TRAP_DAMAGE` to 6, and I keep this value.
- The higher damage does not change the number of `loot2` wins.
- The step has no rule for this case, so you must decide the next change.
- The numbers are in the doc comment of `slice20_measurements`.

**What I changed**
- **Trap:** `trap` replaces `bore`. The rules are in `game.rs`, `ai.rs`, `cards.rs`, `cache.rs` and the new file `trap.rs`.
- **Turn order:** an enemy can now die in its own turn, and the next unit then gets its turn.
- **Text mode and JSON:** they show the glyph `T`, a TRAPS line, `traps`, and `[trap at (q, r) stops it]` in THREATS.
- **Window mode:** the item key and a click on a hex place a trap, and `Esc` cancels. The new sprite `trap` has the status `draft`. The panel shows the items, the traps and the stopped threats.
- **Texts:** I updated the carapace note, the level-up event, the boiler text, the tool descriptions and the render README. The boiler text agrees with the code.
- **Level-up event:** if the level is higher than the carapace, the event says `its hits already ignore the full carapace`.

**Tests**
- **Core:** I added 21 trap tests in `trap_tests.rs` and the ignored `slice20_measurements`. They cover all core cases of the step.
- **Render:** I added 5 tests: the map mark, the key and click mapping, the placement with `Esc`, the panel lines, and the stopped threat. The test for cut warnings now also plays games with traps.
- **Headless:** I added 1 test for the trap texts.
- **Old tests:** old expectations changed only for `bore`, the trap and the new texts. The ranges of `slice11_measurements_rush_and_grow` and `slice15_measurements` did not change, and both tests pass.

**Screenshot (seed 4, round 3)**
- Two traps are on the hexes next to Ada, at (-3, 2) and (-5, 3).
- Each trap shows as low steel jaws on a brass plate, and it looks different from the caches and the wrecks.
- The panel shows `Items: [3] trap x1`, `Traps (T): (-3, 2), (-5, 3)` and three more target hexes.
- No enemy is in sight, so the screenshot does not show a stopped threat. A render test checks this text.
- The file is `/tmp/bb20/trap4.png`, outside the repository.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 298,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 14,
  "rejected_actions": 16,
  "sessions": 4
}
```

## Next step
Next step: Slice 21: add the escape device, record session results, and make three texts clear

See next-steps.md.
