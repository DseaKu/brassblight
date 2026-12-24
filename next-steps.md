# Next step: Slice 16: start MVP 4 with the missing sprites, fix the batch turn bug and ease the first hunt

## Why
- **MVP 3 is complete.** Materials, analysis, research, upgrades, black market and mission selection exist. MVP 4 (graphics) is next.
- **MVP 4 has a clear gap.** `assets/manifest.toml` has 7 entries with `needs-sprite`. All apex monsters use the `blightling` sprite. The asset orchestra does not exist, so the builder draws these sprites.
- **A batch bug kills a pilot** (p1, confirmed). Ada is the only squad unit on the map. p1 sends `repair; end_turn`.
  - `repair` uses the last AP, and the turn of Ada ends.
  - Ada gets the next turn, and `end_turn` ends this new turn (p1 log lines 63 and 64).
  - Ada has 3 AP and is 3 hexes from the landing zone. Ada turns into an enemy.
  - The batch guard in `game/headless/src/main.rs` compares only the unit label.
- **The carapace note confuses 3 of 4 players.**
  - p1 and p3 read `1 damage (carapace -0)` on a jab as a bug.
  - p2 thinks that the carapace falls with the apex HP. The real cause is the mutation level.
- **The first hunt is too long** (p1, p2, p3, p4).
  - At mutation 0, each squad hit does 1 damage to the Brassback.
  - p1 wins. p2 and p3 end in RETREAT. p4 does not finish.
  - The `grow` script wins 10 of 20 on seeds 1–20, but only 18 of 80 on seeds 21–100.

## Tasks
1. **Fix the batch turn bug** (`game/core`, `game/headless`):
   - Add a turn number to `Game`. It increases each time a unit starts a turn.
   - In `act_batch`, compare the turn number and not only the unit label.
   - Keep the current list of guarded actions: `end_turn`, `play`, `mutate`, `salvage`, `repair`, `extract`.
   - Keep the current exceptions: explicit `end_turn`, and `extract; extract`.
   - If the same unit gets the new turn, show: `the turn of Ada ended; a new turn of Ada started`.
   - Update the MCP instructions and the `act` description.
2. **Explain the carapace note** (`game/core/src/game.rs`, `apex.rs`):
   - `N` in `(carapace -N)` stays the damage that the carapace takes off.
   - Add `mutation ignores M` when the mutation level ignores 1 point or more.
   - Add `piercer ignores P` when the piercer upgrade ignores 1 point or more.
   - Add `minimum 1 damage` when the minimum damage rule applies.
   - Examples:
     - `(carapace -2)`
     - `(carapace -0, minimum 1 damage)`
     - `(carapace -1, mutation ignores 1)`
     - `(carapace -0, mutation ignores 2)`
   - Use the same note in the action list, the events and the results. Do not change the damage values.
   - Add this sentence to the CARAPACE rule: `The HP of the apex does not change its carapace.`
3. **Ease the Brassback** (`apex.rs`, `apex_tests.rs`):
   - Measure the `grow` and `rush` scripts with the start squad on seeds 1–100.
   - You can change the Brassback HP from 26 to a value from 20 to 26.
   - You can change its damage from 6 to 5.
   - Target: `grow` wins 38 to 55 of 100. `rush` wins fewer than `grow`.
   - Select the smallest change that meets the target.
   - `slice11_measurements_rush_and_grow` must pass with no change. If no value meets both, keep 26 and 6.
   - Report the result table.
4. **Draw the 7 missing sprites** (`game/sprites/src/sprites/`):
   - `brassback`, `sporemaw`, `gearhorn`, `turned_pilot`, `wreck`, `rampart`, `ripper`.
   - Each sprite is 16x16. Follow the description in the manifest and the rules in `assets/style.toml`.
   - Add each sprite to `sprites::ALL`. Set its manifest status to `draft`.
   - Remove the placeholder sentences from these manifest descriptions.
   - All art is original.
5. **Use the sprites in the window mode** (`game/render`):
   - Each apex uses its own sprite.
   - A turned pilot uses `turned_pilot`. Keep the enemy ring.
   - A wreck uses `wreck` in place of the letter `W`. Show it also on unseen hexes.
   - A squad unit with a `rampart` or `ripper` mech uses that sprite.
   - The other mechs keep the sprite of their place in the squad.
   - Update `game/render/README.md`.
6. **Complete the `game_over` log entry** (`game/headless`):
   - Add `planet` (the planet key) and `pay` (minerals and bio material).

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change to their ranges.
- You can change old test expectations only for new texts, new sprite ids, new `game_over` fields and new Brassback values.
- Core tests that the builder must add:
  - The turn number increases when the same unit gets the next turn.
  - Each of the four carapace examples shows for the correct attacker.
  - A measurement test on seeds 1–100 checks the target of task 3. Add it only if a value meets the target.
- Headless tests that the builder must add:
  - Send `extract; extract` to leave one squad unit. Then send a `go` that uses all AP, plus `end_turn`.
    - The batch stops, and `end_turn` does not run.
    - The new turn has 3 AP.
  - With one squad unit, `end_turn; end_turn` runs both actions.
  - With one squad unit, a `repair` that uses the last AP stops a following `end_turn`.
  - The `game_over` entry has `planet` and `pay`.
- Sprite and render tests that the builder must add:
  - The manifest has no entry with `needs-sprite`.
  - Each apex, a turned pilot, a `rampart` unit and a `ripper` unit give the correct sprite id.
  - A wreck draws the `wreck` sprite until a unit salvages it.
- Make one screenshot of an expedition with the screenshot mode. Show an apex if an `--actions` file can bring it into sight. Report what you see.

## Out of scope
- Escape device, one-use items, perks, points of interest, new cards, ship upgrades and saved games.
- New enemy types and new AI behaviour.
- Changes to the Sporemaw, Gearhorn, Blightling, squad, card, market or mutation values.
- Changes to the carapace value of each apex.
- Sound and animations. Do not redraw the existing sprites.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
- These player reports need no change:
  - p2, `end_turn; end_turn` ends a second unit: this is the intended rule.
  - p3, lost aim card: the action list already warns `no target in range now`.
  - p3, two `fit plating 1`: the p3 log shows the same action two times in one batch. The rejection is correct.
  - p4, apex hunt start: the current hunt rule explains it.
  - p4, `all 3 bonus levels reached, 1 bonus to choose`: both statements are correct.
  - p4, Steam Heart speed: the unit value changes at once, and the turn order changes in the next round.
