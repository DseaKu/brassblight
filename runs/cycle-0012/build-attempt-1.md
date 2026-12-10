The new targeting rule is in, but the gate fails: `cargo test` has 2 failures, in tests the step said not to edit. Build and clippy pass, the other 97 core tests pass, and all 13 headless tests pass.

**Why two protected tests fail:** the step assumes Ada and Brask have equal hit chances on seed 1. They don't. The cause is a unit, not terrain. Blightling a (speed 6) moves first in round 1 and ends at (1, 1), next to Brask. So from b at (1, -1), Brask is flanked: b hits Brask at 95% (base 75, flank +20) and Ada at 75%.
- `ai::enemy_ai_attacks_lowest_hp_adjacent`: the HP-tie case (5/5) expects Ada, but b now attacks Brask (Ada stays at 5 HP, expected 3).
- `game::ai_attack_target_unchanged`: the `(5, 5, 1)` case returns target 2 instead of 1.
- The lower-HP-Brask cases in both tests still pass.

As the step says, I stopped and did not edit either test. Two possible fixes for the next step:
- Add `g.test_place(4, Hex::new(0, -5))` to both setups, so the chances are equal and the expected values hold.
- Or accept Brask as the new expected target in the HP-tie case.

**What changed:**
- **`game/core/src/ai.rs`:** `attack_target` now picks the foe in range with the highest final, clamped hit chance, then lowest HP, then lowest id. `choose_action` and THREATS call it as before. I updated the module doc (rule 1, and removed the "does not change the choice" sentence) and the function's doc comment.
- **`game/core/src/game.rs`:** the THREATS header now uses the new rule text and is still built from `ATTACK_AP`.
- **Updated tests (only those in Task 4):**
  - `THREATS_HEADER` has the new text.
  - `enemy_attack_uses_hit_chance` and `enemy_attack_event_shows_breakdown` set (0, 0) to scrub; `enemy_attack_shows_height` sets it to ridge.
  - `threats_lowest_hp_and_enemy_flank` is now `threats_best_chance_then_lowest_hp`, with the exact lines and JSON targets from the acceptance criteria.
  - Comments that called lowest HP the rule now say HP is the tie-break.
- **`game/headless/src/main.rs`:** no change. Its text never states the target rule.

**New test, `ai::enemy_ai_prefers_best_hit_chance`** (passes; the THREATS target matches the actual attack in every case):
- **Cover beats low HP:** b attacks Ada and the exact event line is present; Brask keeps 4 HP.
- **Brace moves the attack:** b attacks Brask at `75% to hit (base 75)` instead of Ada at 55%. Before Ada's end turn, the THREATS line names Brask. Ada keeps 4 HP.
- **Clamped tie:** b and Ada stand on ridges, a flanks Ada and c flanks Brask. Ada's raw total is 95 and Brask's is 110, both clamped to 95. The lower-HP unit wins, whichever of the two it is.

The new test moves Blightling a to (0, -5), an extra step the spec didn't list. Without it, a flanks Brask and the step's exact 75%/55% numbers can't occur. No new visible entities, so `assets/manifest.toml` is unchanged.