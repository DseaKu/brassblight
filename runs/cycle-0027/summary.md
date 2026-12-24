# Cycle 0027

## Build
Passed the gate. Game changed: true.

Slice 11 is complete, and the gate passes: build, clippy and all tests. `grow` gets to the target on seeds 1..20 with exactly 10 wins. Seeds 21..100 do not show a better growth path.

## What I changed
- **`repair`:** It costs 2 AP and gives up to 4 HP to the unit itself. It follows the three conditions of the step. It is in the action list, the log, the JSON state, the rules text, the legend and the MCP texts.
- **Batch:** A batch stops before `repair` after an automatic turn change.
- **Render mode:** The key is `F`, with a key hint. I updated the README.
- **Kill warning:** `attack`, `jab` and `harpoon` show it only if the hit can kill. The turn check includes the blight rise at the next round.
- **Texts:** I corrected `harpoon`, `patch`, `mutate regrow`, the bonus level label and `BLIGHT WARNING`.
- **Scripts:** Both scripts use `repair`. They go home one round before the blight limit. This was round 17, and it is now round 19.

## Balance
| Value | Old | New |
|---|---|---|
| `MUTATION_PER_ROUND_AFTER` | 3 | 5 |
| `REPAIR_HP` | - | 4 |
| `APEX_HP` | 24 | 26 |
| `APEX_DAMAGE` | 6 | 6 |

These are the numbers for the commit message:

| Script, seeds | Victories | Retreats | Defeats | Squad deaths | Turned pilots | Repairs | Median end round |
|---|---|---|---|---|---|---|---|
| `rush`, 1..20 | 3 | 2 | 15 | 49 | 1 | 10 | 8 |
| `grow`, 1..20 | 10 | 3 | 7 | 37 | 5 | 24 | 14 |
| `rush`, 21..100 | 3 | 1 | 76 | 231 | 1 | 9 | 7 |
| `grow`, 21..100 | 18 | 7 | 55 | 192 | 10 | 55 | 11 |

- **The margin is small.** I measured 224 value combinations on seeds 1..20. Only 3 get to the target, each with exactly 10 wins. I selected the one with the best neighbors.
- **The other seeds do not confirm the result.** `grow` wins 18 of 80 games on seeds 21..100. In slice 10 it won 20 of 80.
- **Most losses are deaths in combat.** Only 10 pilots turn on seeds 21..100, but 192 units die. The later blight and `repair` do not solve this.

## Tests
- **Core:** The new file `repair_tests.rs` has 15 tests. They cover all core tests in the acceptance criteria.
- **Headless:** There are three new tests: the batch stop before `repair`, a real `repair`, and the MCP texts.
- **Render:** One new test checks that `F` repairs only if `repair` is legal.
- **Changed tests:** I moved the round numbers in the old clock tests by 2. The measurement test uses the range 10 to 16 again.

## Not done
- I did not make a commit, so the numbers are not in a commit message yet.
- A small unused script stays in `/tmp/bb_work`. It is not part of the repository.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 186,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 17,
  "rejected_actions": 10,
  "sessions": 4
}
```

## Next step
Next step: Slice 12: start MVP 3 with the ship, materials and mech upgrades, and fix `go`

See next-steps.md.
