# Next step: Slice 9: salvage wrecks, two strong cards, and three usability fixes

## Why
- **The walk has no targets.** All 4 players report boring walks. p4 finds 2 of 6 Blightlings and no Brassback in 14 rounds.
- **Pillar 2 does not work well.** p1 wins in round 12 and meets no Blightling. The p1 log has no Blightling event after the start. The mutation comes from time and from the apex kill.
- **The squad that goes directly to the apex wins too often.** In slice 8, `rush` wins 8 of 20 games, and 24 of 80 games.
- **The design has points of interest and run rewards (3.2).** The game has none.
- **The squad gets no lead before the first kill.** `far_sign` returns nothing while `kills == 0`. p1 sees no lead to a Blightling.
- **`play aim` is a trap.**
  - p1 (round 3) and p2 (round 1) play it with no enemy near.
  - p4 (round 5) plays it with the last AP. The log shows that Ada then discards the second `aim`.
- **The mutation text is confusing.** It shows `13/12` and `14/12` (p2, p4).

## Tasks
1. **Add wrecks** (new module `game/core/src/wreck.rs`). They are crashed mechs of an earlier expedition.
   - Put 3 wrecks on each map, at distance 5 to 8 from (0, 0).
   - Keep a distance of 6 or more between wrecks. Ignore this rule only if no hex agrees with it.
   - Each wreck hex is passable, is not a ridge, and has no unit at the start.
   - A path without climbs connects each wreck to (0, 0).
   - Two wrecks contain `harpoon`. One wreck contains `patch`.
   - Use a separate `Rng` from the seed. Do not change maps, spawns, the apex, decks, offers or attack rolls.
2. **Show the wrecks from the start.** The squad knows the crash sites.
   - Add a text line, for example `WRECKS: (5, -2) harpoon, 5 hexes E of Ada [1]; ...`. Use the nearest squad unit.
   - Add a JSON array `wrecks` with `pos`, `content` and `salvaged`.
   - The text map shows `W` for a wreck that is not salvaged. A unit in sight hides the `W`.
3. **Let `go` walk to a wreck** (`go_path` in `game.rs`):
   - `go q r` accepts a wreck that is not salvaged, also on an unseen hex.
   - For this target only, the path search treats unseen hexes as open.
   - The search must not read the terrain of unseen hexes.
   - The walk stops when the next step is not possible, as it does now.
   - Do not change `go_search` for the blight warnings or for other targets.
4. **Add the action `salvage`** (1 AP):
   - It is legal for a squad unit on a wreck that is not salvaged.
   - The unit discards its hand. It then takes 2 new cards of the wreck content into its hand.
   - The 2 cards stay in the deck of the unit for the run.
   - The current hand rules apply to these cards.
   - Log the unit, the hex, the new cards and the discarded cards.
5. **Add two cards** (`cards.rs`):
   - `play harpoon <id>` (1 AP): attack an enemy in sight within 3 hexes. It does 4 damage and ignores the carapace. It uses the normal hit chance.
   - `play patch <id>` (1 AP): give 4 HP to this unit or to an adjacent squad unit. The limit is the max HP. It is legal only if the target has less than max HP.
   - Each card has a clear rejection reason.
6. **Fix `play aim`:**
   - It is legal only if the unit has 2 AP or more, and an enemy is in sight.
   - The rejection reason says which condition fails. The card stays in the hand.
7. **Show the FAR SIGN before the first kill.** Remove the `kills` condition in `far_sign`. Update the rules text and its test.
8. **Fix the mutation text** (`mutation_text`):
   - Above 12, show for example `mutation 14 (limit 12, level 3: loses 1 HP per turn)`.
   - If the unit has Regrowth and is at the limit, add `Regrowth is off`.
9. **Update the texts and the render mode:**
   - Update the rules text, the legend, the MCP instructions and the tool descriptions.
   - In `game/render`, mark each wreck with an existing sprite or with the glyph `W`.
   - A human player must be able to use `salvage`, `harpoon` and `patch`.
   - Update `game/render/README.md`.
10. **Balance the apex with the new advantages.** Change the scripts in `apex_tests.rs`:
    - `rush` goes directly to the Brassback.
    - `grow` salvages the 2 nearest wrecks first, then goes to the Brassback.
    - Both scripts fight, use legal cards, take the first offered bonus and then extract.
    - Target for seeds 1..20: `grow` wins 10 to 16 games. `rush` wins 6 games or fewer, and fewer than `grow`.
    - You can set `APEX_HP` from 24 to 40 and `APEX_DAMAGE` from 4 to 6.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- Core tests that the builder must add:
  - Seeds 1..20 give 3 wrecks that obey all placement rules. The same seed gives the same wrecks.
  - For seeds 1..5, the map, the unit spawns and the start hands do not change.
  - `salvage` gives 2 cards and discards the old hand. A second `salvage` on the same hex fails.
  - `salvage` fails away from a wreck and at 0 AP.
  - `harpoon` does 4 damage to the Brassback at mutation level 0. It fails at distance 4.
  - `patch` works on the unit and on an adjacent squad unit, and stops at max HP.
  - `patch` fails on an enemy, at distance 2 and on a unit with full HP.
  - `go` to an unseen wreck works. `go` to another unseen hex still fails.
  - A change of terrain on an unseen hex does not change the first planned path to a wreck.
  - `play aim` fails at 1 AP, and fails with no enemy in sight.
  - The FAR SIGN shows with 0 kills.
  - The mutation text above 12 does not contain `/12`.
- Headless tests:
  - `observe` shows the wrecks as text and JSON.
  - `act` accepts `salvage`, `play harpoon <id>` and `play patch <id>`.
- Write these numbers in the commit message, for each script:
  - Victories, retreats, defeats, squad deaths and the median end round.
  - Give the numbers for seeds 1..20 and seeds 21..100. Select values with seeds 1..20 only.
- If you cannot reach the target, report the best values and the reason.

## Out of scope
- More wreck types, more cards, one-use items and perks.
- A pilot that mutates completely and becomes an enemy. This stays for a later step.
- A use for minerals.
- Changes to Blightling stats, blight constants, mutation levels, bonuses, the discard rule and hit chance values.
- Changes to the batch rules. `go` for the next unit after a turn change is intended.
- Two reports that the logs do not support as bugs:
  - p1: the Brassback comes near because of its own roam move, not because of `mine`.
  - p3: the Blightling wakes after its turn in that round, so it moves in the next round.
- New sprites, sound, menus and save games.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
