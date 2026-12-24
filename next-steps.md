# Next step: Slice 19: make supply caches pay off with one-use items, and clear blight texts

## Why
- **MVP 1–4 features are in the build.** This step improves the run rewards of design §3.2. It supports pillar 2, "Grow before you hunt".
- **Caches do not pay off.**
  - `slice18_measurements`: `grow` wins 30 of 100 games. `loot` wins 10 of 100 games.
  - The builder did not examine the cause.
  - `loot` searches all 4 caches and then 2 wrecks. The walk time is a possible cause.
- **Cache cards can block a hand.**
  - p3 log: Cog gets `bore, bore`. Cog then discards `jab, brace` because of the hand limit.
  - Cog then keeps `bore, bore` for the remaining turns. Cog draws no new cards.
  - The apex is not in range, so `bore` has no use.
  - Design §3.2 has one-use items. Items outside the deck fix this problem.
- **Players use few caches.**
  - Each player searches only 1 cache.
  - No player plays `surge` or `bore`.
- **Players do not know when a unit turns.**
  - p2 and p4 ask for the number of rounds.
  - p3 does not know why mutation rises without kills.
- **Two other texts confuse players.**
  - p1 and p2 do not understand `damage -0`. The p2 log shows that the damage math is correct.
  - p2 and p4 do not know if a roaming apex stops `repair`.

## Tasks

### A. One-use items (`cards.rs`, `cache.rs`, `game.rs`)
1. A card cache puts 2 uses of `surge` or `bore` into a new unit list, `items`.
   - Items are not in the hand, the draw pile or the discard pile.
   - Items do not count for the hand limit.
   - `end_turn`, `salvage` and the hand limit do not discard items.
2. `play surge` and `play bore` keep their names, AP costs and conditions.
   - Each play removes 1 use.
   - The effect still ends with the turn.
3. Only the unit that searches can use its items. A turned pilot and a new expedition have no items.
4. Show the items:
   - UNITS in text mode, for example `items: bore x2`.
   - JSON: `items` for each unit.
   - Window mode: the panel. The player plays an item in the same way as a card.
5. Update these texts to say "one-use item": the rules lines, the `search` description, the result message and the illegal reasons.

### B. Make the growth pay off
6. In `apex_tests.rs`, add the script `loot2`.
   - It searches the 2 caches nearest to (0, 0).
   - It then plays as `grow`.
7. Add the ignored test `slice19_measurements`. It reports the full result text for `grow`, `loot2` and `loot`.
   - Use Rustmoor and seeds 1–100.
8. Target: `loot2` wins at least as many games as `grow`.
9. First, measure with only Tasks 1–5. If `loot2` misses the target, add these changes one at a time. Keep each change, and stop at the target.
   1. Set the cache distance to 3–6.
   2. Give 3 uses for each card cache.
   3. `search` also gives the unit +4 HP, up to its max HP. All texts must say this.
10. Report the numbers after each change. Write them in the doc comment of the test.
    - If all changes miss the target, keep them and report this.

### C. Texts
11. **Turn estimate** (`game.rs`, `panel.rs`):
    - For each squad unit, show the rounds until it turns without new kills.
    - Example: `mutation 12, turns in 3 rounds without kills`.
    - Use the same rule as the blight. Include the rounds before the blight starts.
    - Add the value to the JSON state.
12. **Carapace:** If the carapace takes off 0 damage, use this form: `carapace 1: no effect (mutation level 2 ignores it)`.
    - Name the piercer in the same way, if it applies.
    - Keep the present form if the carapace takes off damage.
13. **Awake rule:** In the rules text for `repair` and for the hand, add one sentence. A dormant enemy and a roaming apex are not awake.
    - Check this against the code first.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change to their ranges.
- You can change old test expectations only for the items, the new texts and the cache values of Task 9.
- **Core tests to add:**
  - `search` on a card cache does not change the hand, the draw pile or the discard pile.
  - Items stay after `end_turn`, after `salvage` and after the start of the next turn.
  - Each `play surge` and `play bore` removes 1 use. With 0 uses, the action is illegal.
  - A unit with items draws cards as usual.
  - A new expedition has no items.
  - The turn estimate is correct before and after the blight starts.
  - A unit with an estimate of 1 turns at its turn in the next round.
  - The carapace note has the correct form for full and partial effect.
  - If you use Task 9.3, `search` does not give more than max HP.
- **Render tests to add:**
  - The panel shows the items and the turn estimate.
  - The player can play an item in the window mode.
  - The panel does not cut the warnings in random games.
- Make one screenshot of a unit with items. Report what you see.
- Update `game/render/README.md`.

## Out of scope
- Changes to the apex, Blightling, squad, market, mutation or blight values.
- Changes to the hand limit, the keep rule or the deck contents.
- Traps, the escape device, ship upgrades, sensors and saved games.
- New enemy types, new AI behaviour and changes to the apex roam.
- New sprites, sound and animations.
- A change of a manifest status to `approved`.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
- These player reports need no change:
  - p1, flank is not explained: the HIT CHANCE rules line explains it.
  - p3, the Brask deck looks stuck: a full kept hand draws no cards. This is the intended rule.
  - p3, `CACHES` does not show `searched`: the code shows it.
  - p4, `play aim` without a target: the warning is correct.
  - p4, successful actions in an error block: the batch contains a rejected action.
