# Cycle 0022

## Build
Passed the gate. Game changed: true.

Slice 6 is complete. The build, clippy and all tests pass. I did not commit the changes. `cargo build` shows one linker warning for `brassblight-render` about a section size.

**Changes**
- **Far sign:** The `FAR SIGN` line, the JSON field `far_sign`, `FAR_BANDS` and `vision::far_band` are new. The rule is in the rules text and in the MCP instructions.
- **Blight warning:** The `BLIGHT WARNING` lines and the JSON list `blight_warnings` are new. The calculation uses the blight constants and the `go` path search.
- **Landing hexes:** The `LANDING ZONE` line is under the map. It also names the units in sight that stand on a landing hex.
- **Notes:** `play aim` has the "no target in range" note. The HAND NOTE has the "cards are kept" sentence.
- **Minerals:** The state text and the outcome text are new. The `game_over` log entry has a `minerals` field. The JSON state already had this field.
- **Discard line:** The `act` result already showed this line in the EVENTS section. I added only the test.
- **README:** `game/render/README.md` describes the new lines. The render panel does not show them.

**Tests**
- I added 13 tests: 11 in core and 2 in headless. They cover the acceptance criteria and the measurements.
- I updated the old tests that check the minerals text and the outcome text.

**Numbers for the commit message** (seeds 1 to 20; 15 seeds have a first kill)
1. The far sign shows right after the first kill in 9 seeds.
2. The table shows the rounds from the first kill to the first sight of a second enemy.

| Measurement | Far sign | Seeds with a sighting | Min | Median | Max |
|---|---|---|---|---|---|
| Normal game | without | 14 of 15 | 0 | 0 | 1 |
| Normal game | with | 15 of 15 | 0 | 0 | 2 |
| Search alone | without | 7 of 15 | 0 | 1 | 3 |
| Search alone | with | 14 of 15 | 0 | 2 | 4 |

   - In 13 of the 15 seeds, another enemy is already in sight at the first kill.
   - I added the "search alone" measurement for this reason. It removes the enemies in sight first.
   - The medians include only the seeds with a sighting.
3. A far unit that starts with 5 HP gives 1 `BLIGHT WARNING` line by round 18. With 4 HP it also gives 1 line. With 10 HP it gives 0 lines.

**Points for the next step**
- **The blight warning can come too late.** The step says to warn when the arrival round is later than the death round. A unit dies at the start of its turn, so an equal round is also too late. I followed the step exactly. I recommend that you change "later than" to "the same as or later than".
- **The step does not define a unit with no known `go` route.** I count this unit as never arriving. It gets a warning at any blight level, and its `arrival_round` is `null`.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 310,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 17,
  "rejected_actions": 10,
  "sessions": 4
}
```

## Next step
Next step: Slice 7: mutation levels with 1-of-3 bonuses, stronger Blightlings, late blight warning fix

See next-steps.md.
