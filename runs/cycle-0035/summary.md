# Cycle 0035

## Build
Passed the gate. Game changed: true.

Slice 19 is complete, but the balance target of part B is missed. `loot2` gets 23 victories and `grow` gets 30. Build, clippy and all workspace tests pass. `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with unchanged ranges.

## Missed target

The table shows victories in 100 games (Rustmoor, seeds 1–100). I applied the changes one at a time.

| Change | grow | loot2 | loot |
|---|---|---|---|
| Slice 18 | 30 | – | 10 |
| One-use items only (2 uses, distance 4–8) | 30 | 18 | 3 |
| Distance 3–6 | 30 | 22 | 18 |
| 3 uses | 30 | 23 | 24 |
| `search` gives +4 HP | 30 | 23 | 24 |

- All three changes stay, as the step says. The table is also in the doc comment of `slice19_measurements`.
- The +4 HP does not change the number of victories.

## What I changed

- **Items:** `surge` and `bore` are one-use items in a separate list of the unit. They are not in the hand or in the piles. UNITS, the JSON state and the window panel show them.
- **Item keys:** In window mode, the number keys after the hand play the items.
- **Turn estimate:** The text mode shows, for example, `mutation 5/15, turns in 10 rounds without kills`. The JSON field is `turns_in`. The panel shows the short form `turns in 10`, and the UNITS heading explains it.
- **Carapace:** The text is now, for example, `carapace 1: no effect (mutation level 2 ignores it)`.
- **Awake rule:** The rules say that a dormant enemy and a roaming apex are not awake. The code agrees with this.
- **Other texts:** I updated the headless tool texts and `game/render/README.md`.

## Tests

- **Core:** New tests cover the item rules, the HP limit of `search`, the turn estimate and the awake rule. I extended the carapace test for full and partial effect.
- **Headless:** One new test compares the texts with the values in the rules.
- **Render:** New tests cover the items with their keys, the turn estimate and the play of an item with a number key. The existing random-game tests show that the panel does not cut the warnings.
- **Old expectations:** I changed them only for the items, the new texts and the cache values.

## Screenshot

I made screenshots with seed 1. After one `play surge`, the `Hand:` line of Ada ends with `Items: [3] surge x2`. Ada has AP 4/3. The action list shows `key 3  play surge (1 AP)`. The text `items: surge x2` is on a second row below the line of Ada, because the line is too long.

## Notes

- The build shows a macOS linker warning for `brassblight-render`. It is not an error, and it is not new.
- I added no new visible entity type, so the manifest has no new entry.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 318,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 14,
  "rejected_actions": 12,
  "sessions": 4
}
```

## Next step
Next step: Slice 20: replace the bore item with a steam trap, and make the carapace text clear

See next-steps.md.
