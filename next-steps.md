# Next step: Enemy target choice uses hit chance (best odds first, then lowest HP)

## Why
- **I found no engine bugs this cycle.** I checked every report claim against the four session logs.
  - **Rejections:** all 7 rejected actions were correct and had clear reasons: p1 line 12, p2 line 20, p3 lines 3, 4 and 36, and p4 lines 2 and 22.
  - **p3's "flank +20 on Ada's ranged attack with no adjacent ally" is wrong.** Cog moved to (-1, 1) in p3 line 23. Blightling b has been at (-2, 2) since line 16. Those hexes are adjacent, so lines 30 and 39 are correct.
  - **p4's "enemy flank is a bug" is wrong.** The rule applies to both sides, as settled last cycle. In p4 lines 10 and 17, b at (1, -2) stands next to Brask at (1, -1).
  - **p4's "missed twice at 95%" is correct behaviour.** The rolls were 98 (line 16) and 97 (line 34), and any roll of 95 or more misses.
  - **p1's "flank is offered when it adds nothing" is wrong.** The flanker gets +20 because an ally already stands next to the enemy, so the flank still helps.
- **THREATS from cycle 10 works.** All four reports call it accurate. For example, p1 line 28 shows `30% (base 75, cover -25, brace -20)` against Brask, and p1 said THREATS showed that chance.
- **The game is now too easy.**
  - Three sessions won: p2 in round 4, p3 in round 5 and p4 in round 4. p1 stopped in round 4 on its tool-call budget, with one enemy dead and no squad losses.
  - No squad unit died in any session. Damage taken was 4, 4, 6 and 8 of 30 squad HP.
  - Enemies attacked 14 times in total (p1 4, p2 3, p3 3, p4 4). Last cycle they attacked 26 times.
  - All four reports say the enemies are weak or the fights have no tension. p1 says "enemies did not threaten a unit in danger". p2 says "Too easy … No squad unit was in real danger".
- **Enemy target choice ignores hit chance, and the logs show the cost.**
  - The current rule is "lowest HP, tie lowest id" (`ai.rs:32–41`).
  - **p4 line 27:** b at (1, -2) attacked Brask at `60% (base 75, height -15)` because Brask had 6 HP. Cog was also in reach:
    - Cog had stood at (0, -1) since line 14 and had 10 HP.
    - Blightling c at (-1, 0) was next to Cog too (line 20), so b's attack on Cog had flank +20.
    - Cog was not braced (it discarded brace at line 27).
    - So b passed up a flanked attack for a 60% one.
  - Brace, cover and ridges only lower one roll today. They never change the enemy's choice of target. This makes the enemy the only side that does not play the odds.
- **This fits the design.** Pillar 4 says "every step is tactical". With this rule, brace, cover and height also decide which unit an enemy attacks. Enemy flanks also matter more, because a flanked unit becomes the preferred target. The change reuses `Game::hit_chance` and the `attack_target` function that THREATS already shares, so the view stays correct by construction.
- **Not in this step:** the value tuning wishes (enemy HP and damage, jab, the 1 enemy AP lost after each attack, minerals). The data comes from one cycle of 4 sessions, and this AI change already raises enemy damage. Measure first.

## Tasks
1. **`game/core/src/ai.rs`, `attack_target`:**
   - Among living foes within `in_reach(distance, range)`, pick the one with the **highest `game.hit_chance(me, foe).chance`**. On a tie, pick the **lowest HP**, then the **lowest id**.
   - Use the final clamped `chance`, the value the roll uses. Two foes at 95% (clamped) are a tie.
   - Implement it as a `min_by_key((Reverse(chance), hp, id))` or similar.
   - The function still ignores AP. `choose_action` and `Game::threats` keep calling it, with no other change.
2. **`ai.rs`, module doc:**
   - Update rule 1 to: "attack the squad unit in range with the highest hit chance (cover, flank, height, distance, brace all count), tie: lowest HP, then lowest id".
   - Remove the sentence "The hit chance … does not change the choice."
   - Update the doc comment of `attack_target` to match.
3. **`game/core/src/game.rs`, `threats_text` header:** change it to `THREATS (each enemy's attack on its next turn if no unit moves first; an enemy attacks the squad unit in its range with the highest hit chance, tie: lowest HP, then lowest id; enemy attack = {ATTACK_AP} AP)`. Keep building it from the constant.
4. **Update existing tests**, only the ones listed here:
   - **`THREATS_HEADER` constant in the game.rs tests:** use the new header text.
   - **`ai.rs` `enemy_attack_uses_hit_chance` and `game.rs` `enemy_attack_event_shows_breakdown`:** Brask stands on scrub. Also set Ada's hex (0, 0) to `Terrain::Scrub`, so both have the same chance and the HP rule still picks Brask. All asserted strings stay the same.
   - **`ai.rs` `enemy_attack_shows_height`:** Brask stands on a ridge. Also set (0, 0) to `Terrain::Ridge`, so the chances tie. All asserted strings stay the same, including "b stays below the ridge".
   - **`threats_lowest_hp_and_enemy_flank`:** rename it `threats_best_chance_then_lowest_hp` and change it as described in the acceptance criteria.
   - **Comments** that say "lowest HP" as the rule: update them.
5. **`game/headless/src/main.rs`:** if any instruction or tool text states the enemy target rule, update it to the new rule. Do not rename any tool.

## Acceptance criteria
- `cargo build`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
- **These tests pass with their expected values unchanged:**
  - `enemy_ai_attacks_lowest_hp_adjacent` and `ai_attack_target_unchanged`. Ada and Brask have equal hit chances in these setups, so HP decides. If seed 1 terrain makes their chances differ, stop and report. Do not change the expected values.
  - `threats_single_target` (only the header constant changes) and `threat_matches_enemy_attack`.
  - All other AI tests, and the flank, mine, discard, shuffle, spawn, `SEED_7_MAP` and replay determinism tests.
- **Expected values may change only in the tests listed in Task 4.** If any other test fails, report it and do not edit it.
- **`threats_best_chance_then_lowest_hp`** (base setup from the flank tests, plus Ada at (1, 0) and b at (1, 1)):
  - **Base:** a's line is `  Blightling a [4] at (2, 0): will attack Ada [1]: 95% to hit (base 75, flank +20), 2 damage; also in range: Brask [2] 75% to hit (base 75).` In JSON, a's `target` is 1 and b's `target` is 1.
  - **After `test_set_hp(2, 4)`:** a's line is **unchanged**, and its target is still Ada, because 95 > 75 beats the lower HP. JSON `target` for 4 is 1.
  - **Ada plays brace** (`test_set_hand(1, &[Card::Brace])`, then `play brace`). Ada is now at 75 (flank +20, brace -20), the same as Brask, so the tie goes to the lower HP:
    - a's line is exactly `  Blightling a [4] at (2, 0): will attack Brask [2]: 75% to hit (base 75), 2 damage; also in range: Ada [1] 75% to hit (base 75, flank +20, brace -20).` JSON `target` for 4 is 2.
    - b's line is exactly `  Blightling b [5] at (1, 1): will attack Ada [1]: 75% to hit (base 75, flank +20, brace -20), 2 damage.`, because Ada is the only unit in its range. JSON `in_range[0].hit_chance.brace` is `BRACE_MODIFIER`.
- **New test in `ai.rs`, `enemy_ai_prefers_best_hit_chance`**, on seed 1 with `test_clear_map()` and b placed at (1, -1), next to Ada (0, 0) and Brask (1, 0):
  - **Cover beats low HP:**
    - Setup: `test_set_hp(2, 4)`, set (1, 0) to `Terrain::Scrub`, `test_force_rolls(&[0])`. Ada and Cog end their turns.
    - The event `Blightling b attacks Ada [1]: 75% to hit (base 75), roll 0, HIT for 2 damage. Ada HP 8/10. AP left: 1.` is present.
    - Brask's HP is still 4.
    - Before the turns, `ai::attack_target` on b returns Ada.
  - **Brace moves the attack:**
    - Setup: a new game with the same setup but no scrub. Then `test_set_hp(1, 4)`. Ada is active: `test_set_hand(1, &[Card::Brace])`, `play brace`, then Ada and Cog end their turns, with forced roll 0.
    - b attacks Brask at `75% to hit (base 75)`, not Ada at 55%. Ada's HP stays 4.
    - Before Ada's end_turn, the THREATS line for b names Brask.
  - **The flank tie is clamped:**
    - Setup: both candidate chances clamp to 95. For example, Ada on a ridge and both Ada and Brask flanked. Or use any setup where `hit_chance(...).chance == 95` for two units that have different raw totals.
    - The lower-HP unit is chosen.
- **THREATS stays consistent:** in every new test, the THREATS `target` equals the unit that the enemy then attacks.
- **Headless:** the existing tests pass, including the THREATS checks.

## Out of scope
- **Other AI changes:** movement and pathing, seeking ridges or flank hexes, using the spare enemy AP, focus fire across enemies, and kill-priority rules.
- **Value changes:** HP, damage, AP, speed, range, hit-chance modifiers, `MIN_HIT`/`MAX_HIT`, card values, deck contents, `HAND_SIZE`, the discard rule.
- **New UI:** wasted-card or "AP unused" warnings, a raw (unclamped) hit total, and changes to legal-action or card descriptions.
- **Content:** new actions, cards, terrain, enemy types, line of sight, mineral use.
- **Harness and tools:** changes to the harness crate, metrics, call limits, `harness.toml` or `tools/`, and renaming the MCP tools `observe`, `actions`, `act` or `log`.
- **Anything from MVP 2 or later.** Changes to `docs/DESIGN.md`.
