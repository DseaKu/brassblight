# Next step: Slice 10: complete mutation, a local discard rule, and two safety fixes

## Why
- **MVP 2 is not complete.** Design 3.4 says that a pilot with too much mutation becomes an enemy. The game only removes 1 HP per turn.
- **The mutation danger is weak (pillar 3).**
  - p3: Ada reaches mutation 13, loses 1 HP, and wins.
  - p4 wins and extracts all 3 units. The blight does no damage to them.
- **A far enemy removes the salvaged cards (pillar 2).** The discard rule uses the sight of the full squad.
  - p3 log: Brask salvages 2 `patch` cards and discards them in the same turn. Blightling c is about 13 hexes away.
  - p2 log: Ada discards 2 new `harpoon` cards. The awake Blightling d is about 11 hexes away.
  - All 4 players report lost cards. Some of these losses are near a fight and are correct.
- **Bug: a batch can give an action to the wrong unit.** p2 sends `go 1 -5; salvage` for Ada. Ada uses all AP. The game then tries `salvage` for Cog. On a wreck, Cog loses the hand.
- **Bug: the Brassback starts to hunt without an event.** In the p3 log, it moves 3 hexes as a hunter. No event tells the player that it starts to hunt.

## Tasks
1. **Fix the batch** (`act_batch` in `game/headless/src/main.rs`):
   - After a turn that ends without `end_turn`, stop before `salvage` and before `extract`.
   - Use the same stop text as for `play`.
   - Do not change the behavior of `go`, `move` and `attack`.
2. **Always log the start of the apex hunt** (`wake_seen` in `game.rs`):
   - If the squad does not see the Brassback, log `The Brassback starts hunting.`
   - This text gives no position.
   - A batch also stops for this event.
   - Do not change the wake events of Blightlings.
3. **Make the discard rule local** (`hand_fate`):
   - Add `DISCARD_RANGE = 6`.
   - A unit discards its hand only if an awake enemy in sight is 6 hexes or less from this unit.
   - "Sight" stays the sight of the full squad.
   - Apply the same distance to the check at the start of the turn.
   - Update the keep reason, the HAND NOTE and the other NOTE texts that use this rule.
   - `salvage` still discards the hand.
4. **Replace the blight damage with complete mutation:**
   - `MUTATION_LIMIT` stays 12. At 12 or more, a unit is `unstable`. Regrowth stops, as it does now.
   - Remove `BLIGHT_BURN`.
   - Add `TURN_LIMIT = 15`. The blight now rises to `TURN_LIMIT`, not to 12.
   - A squad unit with mutation `TURN_LIMIT` or more turns at the start of its own turn.
   - A kill during a turn does not turn the unit immediately.
   - Keep the mutation offers at 3, 6 and 9.
5. **Add the turned pilot:**
   - The unit changes to the enemy faction. It is awake. It stays on its hex.
   - It keeps its id, HP, max HP, damage, range, speed, AP and mutation bonuses. It has no cards.
   - Its label is `Turned Ada [1]`. Its map glyph is `X`, `Y` or `Z` for id 1, 2 or 3.
   - It uses the normal enemy AI. It acts in the same turn in which it turns.
   - The squad can attack it. A kill of it counts as a normal kill.
   - It gives no sight to the squad. THREATS and SIGNS treat it as an enemy.
   - For the result, the squad loses this unit. Use the current VICTORY, RETREAT and DEFEAT rules.
   - Always log the change with the unit name and the hex.
6. **Update the warnings and texts:**
   - The BLIGHT line shows `BLIGHT x/15`.
   - The blight warning says in which round a unit turns. It also says the distance to the landing zone, as now.
   - The mutation text shows, for example, `mutation 13 (unstable, turns at 15, level 3)`.
   - Update JSON, the rules text, the legend, the MCP instructions and the tool descriptions.
7. **Update the render mode** (`game/render`):
   - Draw a turned pilot with its sprite and a clear enemy mark.
   - Show the new mutation and blight values.
   - Update `game/render/README.md`.
8. **Check the balance** (`apex_tests.rs`):
   - Keep the `rush` and `grow` scripts.
   - Target for seeds 1..20: `grow` wins 10 to 16 games. `rush` wins 6 games or fewer, and fewer than `grow`.
   - If necessary, set `APEX_HP` from 24 to 40, `APEX_DAMAGE` from 4 to 6, or `TURN_LIMIT` from 14 to 16.
   - Change the slice label in the measurement text.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- Core tests that the builder must add:
  - A unit 7 hexes from the only awake enemy in sight keeps its hand. A unit 6 hexes away discards it.
  - A unit that salvages far from all awake enemies keeps the 2 new cards.
  - A Brassback that starts to hunt out of sight logs the event without a position.
  - A unit at mutation 12 to 14 loses no HP from the blight.
  - A unit at 15 turns at the start of its turn. A unit that gets to 15 with a kill turns only at its next turn.
  - A unit with 0 kills turns when the blight is 15.
  - A turned pilot keeps its HP and attacks a squad unit in range.
  - A kill of a turned pilot adds 2 mutation to the attacker.
  - If all units turn, the result is DEFEAT. If one unit extracted before, use RETREAT or VICTORY.
  - A turned pilot out of sight is not in UNITS, on the map or in the JSON.
  - The same seed and actions give the same result with a turned pilot.
- Headless tests:
  - `salvage` and `extract` in a batch do not run after an automatic turn change.
  - `go ...; extract` for the same unit still runs.
- Write these numbers in the commit message, for each script:
  - Victories, retreats, defeats, squad deaths, turned pilots and the median end round.
  - Give the numbers for seeds 1..20 and seeds 21..100. Select values with seeds 1..20 only.
- If you cannot get to the target, report the best values and the reason.

## Out of scope
- Changes to harpoon, patch, jab, brace or aim. This includes the `play aim` rule.
- New cards, wrecks, perks, one-use items or a use for minerals.
- Changes to Blightling stats, hit chance values, mutation bonuses or offer levels.
- Changes to other batch stop rules. A dormant enemy that comes into sight does not stop a batch.
- A wake event for a Blightling that is out of sight (p1). The rules hide it.
- The climb text in THREATS (p2). It describes only the attack plan.
- New sprites, sound, menus and save games.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
