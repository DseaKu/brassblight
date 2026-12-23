# Cycle 0023

## Build
Passed the gate. Game changed: true.

Slice 7 is complete. `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` all pass. I did not run `cargo fmt`, and I did not commit.

## Changes

**`game/core`**
- **New file:** `src/mutation.rs` contains the constants, the six bonuses and the offer logic.
- **Mutation:** each squad unit has a personal mutation: blight + 2 for each own kill. The blight burn and the blight warning use this value.
- **Offers:** levels 3, 6 and 9 give an offer of 3 bonuses that the unit does not have. Offers use a separate `Rng` from the seed.
- **Action:** `mutate <key>` costs 0 AP and is first in the list. A rejection gives the reason and the offer keys.
- **Late warning fix:** a warning now shows when the arrival round is equal to the death round.
- **Other rules:** `ENEMY_DAMAGE` is 4. `go` shows the `Route:` text only on a longer path.
- **State output:** the UNITS lines, the rules text and the JSON state show the mutation.

**`game/headless`**
- A batch stops at a new mutation level.
- `mutate` does not run after an automatic turn change.
- The `MUTATION:` line is last in the actions list.
- The instructions and tool descriptions are updated. The four tool names are the same.

**`game/render`**
- It handles the new action, and an `--actions` file accepts `mutate`.
- `README.md` is updated.

## Tests
- **Core:** there are 23 new tests in `src/game/tests/mutation_tests.rs` and 2 in `src/mutation.rs`. They cover all the core acceptance criteria.
- **Seeds 1 to 5:** one of these tests compares the map, spawns and hands with values that I recorded before the change.
- **Headless:** 4 new tests cover the batch stop, the turn change, the offer output and the texts.
- **Render:** 1 new test covers the actions file.
- I updated the old tests for enemy damage 4 and for the new texts.

## Measured numbers (seeds 1..20)

| | Enemy damage 3 | Enemy damage 4 |
|---|---|---|
| Round of the first choice (min / median / max) | 4 / 5 / 6 | 4 / 5 / 6 |
| Combat damage to the squad | 329 | 433 |
| Squad deaths (in combat) | 16 (12) | 22 (18) |
| Victories / retreats / defeats | 19 / 1 / 0 | 15 / 3 / 2 |

The combat damage is the sum of the hit values. It includes damage above the remaining HP of a unit that dies, so the real HP loss is a little lower.

To see the numbers again, run `cargo test -p brassblight-core slice7 -- --nocapture`.

## Limits
- **Warning can still be late:** the warning compares the arrival, not the extraction. A unit that arrives with its last AP extracts on its next turn, after one more burn. It can die there without a warning. The step defines the rule this way, so I did not change it.
- **No `mutate` input in the window:** the render mode has no click or key for `mutate`, because new keys are out of scope. A human player cannot choose a bonus there.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 311,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 15,
  "rejected_actions": 11,
  "sessions": 4
}
```

## Next step
Next step: Slice 8: the apex monster "Brassback", and two extract and blight fixes

See next-steps.md.
