# Next step: THREATS — show each enemy's next attack (target and hit chance) in the state

## Why
- **I found no engine bugs this cycle.** I checked every report claim against the four session logs.
  - **Rejections:** all 4 rejected actions were correct and had clear reasons. They are p3 line 3 (`play jab 4` at distance 4), p4 line 5 (`move 5 5` off the map), p2 line 41 (`move -2 2` onto rock) and p2 line 42 (`move -2 1` not adjacent).
  - **Flank from cycle 10 works as specified.** p4 line 9 reads `Brask flanks Blightling a [4]: dashes via (1, -1) to (1, -2). AP left: 2.` p4 line 23 reads `Cog flanks Blightling b [5]: dashes via (-1, 1) to (-1, 2).` The next attacks get `flank +20` (p4 lines 10, 24 and 25).
  - **p3's "enemies get the flank bonus too" is not a bug.** HIT CHANCE says "another unit of the attacker's side", and that rule applies to both sides. In p3 lines 17–30, Ada at (0, 0) had a at (-1, 0) and b at (-1, 1) both next to her. a's `move to (0, 0)` after Ada's death (line 30) confirms her position.
  - **p2's "Blightling attacks cost 2 AP, but this is not stated" is wrong.** RULES says `attack = 2 AP` for every unit. p2 line 11 is correct: a reached (2, 0) with 1 AP left and could not attack.
  - **p4's "the jab list did not show flank":** there is no evidence for it. The actions output is not logged, and the jab event in p4 line 10 shows `flank +20`.
- **MVP 1 has all its listed parts now.** Speed order, AP, all five basic actions, cards and hit chance are in place. The main gap is information.
  - **Design pillar 4:** "every step is tactical".
  - **Design §6:** "Agents must see everything that a human can see."
- **Players cannot see the enemy's next attack, and it decides fights.** Enemy targeting is fully deterministic: the squad unit in range with the lowest HP, tie lowest id (`ai.rs:34–43`). Hit chances come from the visible state. Still, the state shows neither.
  - **p3:** Ada stayed next to a and b and took 5 hits in a row at `95% (base 75, flank +20)` (lines 17, 21, 23, 27, 30) until she died. The report says "no way to see enemy intent, so I could not plan around enemy flank setups".
  - **p2:** b hit Ada 3 times at `90% (base 75, height +15)` from a ridge (lines 25, 34, 43). The report says "Hit chance on attacks from enemies is shown only in the event log. I could not see that Blightling b was going to hit Ada at 90%".
  - **p4:** "the state does not show enemy AP plans or intent".
  - **p1:** Cog stood next to a and took 3 hits (lines 12, 21, 31).
  - **Count:** 26 enemy attacks in total (p1 6, p2 7, p3 8, p4 5). Nearly all of them hit a unit that was already next to the enemy when the squad ended its turns.
- **The context explains why this matters now.** No session reached VICTORY or DEFEAT this cycle. All four stopped on the tool-call budget in round 4–5. Squad turns ended with unused AP 17 times (p2 5, p3 7, p4 5). A clear threat view gives the spare move or flank a purpose: step out of a 95% threat, or brace before it.
- **Balance and card wishes are context only, not for this step.** They include discarded cards, hand size, the 1 AP that enemies lose after each attack, enemy HP and fight length.

## Tasks
1. **`game/core/src/ai.rs`:**
   - Extract `pub(crate) fn attack_target(game: &Game, me: Entity) -> Option<Entity>`. It returns the living foe within `in_reach(distance, range)` with the lowest HP, tie lowest id, and ignores AP.
   - `choose_action` calls it when `ap >= Action::ATTACK_AP`. This must not change behaviour.
   - Add one line to the module doc saying the THREATS view uses the same function.
2. **`game/core/src/game.rs`, new private `fn threats(&self) -> Vec<Threat>`:**
   - One entry per living enemy, in `self.units` order (by id).
   - **`in_range`:** every living squad unit with `in_reach(distance, enemy range)`, sorted by id. Each one comes with `self.hit_chance(enemy, unit)`, so current statuses such as brace count.
   - **`target`:** `ai::attack_target`.
   - Return an empty Vec when `outcome` is `Some`.
3. **`render_text`:** after the `SQUAD MINERALS:` line and before the blank line and `MAP`, add a section. Skip the whole section when the game is over.
   - **Header:** `THREATS (each enemy's attack on its next turn if no unit moves first; an enemy attacks the squad unit in its range with the lowest HP, tie: lowest id; enemy attack = {ATTACK_AP} AP)`. Build it from the constant.
   - **Enemy with a target:** `  {Enemy} [{id}] at {pos}: will attack {Target} [{id}]: {hit.describe()}, {damage} damage.` Take `damage` from the enemy's stats.
   - **More squad units in range:** replace the final `.` with `; also in range: {Name} [{id}] {hit.describe()}` and end with `.`. List several units in id order, joined with `, `.
   - **Enemy with nothing in range:** `  {Enemy} [{id}] at {pos}: no squad unit in range {range}; it walks toward the nearest squad unit.`
4. **`snapshot`:**
   - Add `threats` as an array of `{"enemy": id, "target": id|null, "in_range": [{"unit": id, "hit_chance": HitChance}]}`.
   - Use the existing `HitChance` serde.
   - When the game is over, `threats` is `[]`.
5. **`game/headless/src/main.rs`:**
   - In the MCP `instructions` and the `observe` tool description, add one sentence: the state has a THREATS section that shows which squad unit each enemy will attack next and at what hit chance.
   - Do not rename any tool.

## Acceptance criteria
- `cargo build`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
- **These tests pass with their expected values unchanged:**
  - all AI tests, flank, mine, discard, shuffle and spawn tests
  - `SEED_7_MAP`, and the replay determinism tests
- **Existing tests may change only for one reason:** a test that asserts exact render text or line positions around `SQUAD MINERALS` and `MAP`. It may be updated for the new section.
- **Test setup for the new tests** (the same base as the flank tests):
  - `test_clear_map` and `test_make_active(1)`.
  - Ada (1) at (0, 0), Blightling a (4) at (2, 0) and Brask (2) at (3, 0).
  - Cog (3) at (-2, 4), Blightling b (5) at (-5, 0) and Blightling c (6) at (0, -5).
- **New tests in `game.rs`:**
  - `threats_single_target` (base setup):
    - The text contains the line `  Blightling a [4] at (2, 0): will attack Brask [2]: 75% to hit (base 75), 2 damage.`
    - The text contains the line `  Blightling b [5] at (-5, 0): no squad unit in range 1; it walks toward the nearest squad unit.`
    - The text contains the header starting with `THREATS (each enemy's attack on its next turn`.
    - The section comes after `SQUAD MINERALS:` and before `MAP`.
    - In the snapshot, the threat for 4 has `target` 2 and one `in_range` entry: unit 2, `hit_chance.chance` 75. The threat for 5 has `target` null and `in_range` `[]`.
  - `threats_lowest_hp_and_enemy_flank`:
    - Setup: the base setup plus Ada at (1, 0) and b at (1, 1).
    - The text contains `  Blightling a [4] at (2, 0): will attack Ada [1]: 95% to hit (base 75, flank +20), 2 damage; also in range: Brask [2] 75% to hit (base 75).`
    - The text contains `  Blightling b [5] at (1, 1): will attack Ada [1]: 95% to hit (base 75, flank +20), 2 damage.`
    - Then `test_set_hp(2, 4)`. The line for a now reads `will attack Brask [2]: 75% to hit (base 75), 2 damage; also in range: Ada [1] 95% to hit (base 75, flank +20).`
  - `threat_matches_enemy_attack`:
    - Setup: the base setup, b and c destroyed with `test_damage(…, 99)`, and `test_set_hp(2, 4)`.
    - The THREATS line for a names Brask at `75% to hit (base 75)`.
    - With `test_force_rolls(&[0])`, squad units only `end_turn` until a has acted. The first `Blightling a attacks` event starts with `Blightling a attacks Brask [2]: 75% to hit (base 75), roll 0, HIT`.
  - `threats_hidden_when_game_over`: after a victory (all enemies destroyed), `render_text` has no `THREATS` line and `snapshot()["threats"]` is `[]`.
  - `ai_attack_target_unchanged`: `ai::attack_target` returns the same unit that the existing `enemy_ai_attacks_lowest_hp_adjacent` setups attack (Brask, then Ada on the HP tie).
- **Headless:** the existing tests pass. A new test checks three things:
  - the `instructions` contain `THREATS`
  - the `observe` tool description contains `THREATS`
  - an `observe` call on a new session returns text that contains `THREATS (`

## Out of scope
- **AI behaviour changes:** target choice, enemies using spare AP, enemy flanking on purpose, seeking ridges.
- **Movement prediction:** predicting enemy paths or steps, a multi-turn forecast, and "can reach you this turn" for enemies that are not in range.
- **Value changes:** HP, damage, AP, speed, range, hit-chance values, card values, deck contents, `HAND_SIZE`, or the discard rule.
- **Other UI:** lethal-hit markers, "AP unused" or "cards will be discarded" warnings on `end_turn`, reshuffle previews, neighbour lists per enemy, and changes to legal-action descriptions.
- **Line of sight, minerals use, new terrain, new actions or cards.**
- **Harness and tools:** changes to the harness crate, metrics, call limits, `harness.toml` or `tools/`, and renaming the MCP tools `observe`, `actions`, `act` or `log`.
- **Anything from MVP 2 or later.** Changes to `docs/DESIGN.md`.
