# Next step: Flank bonus +10 instead of +20

## Why
- **The auto end-turn step works, and every session now finishes.**
  - All 4 sessions ended in victory (rounds 5, 4, 6 and 6), and no session hit the call limit (`limit_reached` 0). Last cycle, 2 of 4 sessions ran out of calls.
  - There were 121 actions, down from 151. `end_turn` was called 5 times, down from 47, and every one of the 5 left AP unused (p2 lines 4 and 9; p3 lines 5, 16 and 27).
  - The auto end fires as specified. In p1 line 3, the `ends the turn (all AP used)` event comes before the discard and the next turn. In p4 line 21 it comes after `b is destroyed.`.
  - A victory with AP left does not trigger an auto end (p1 line 27, p2 line 24).
  - I found no engine bugs. Every roll follows the "hit when roll < chance" rule; for example, 95% with roll 95 is a MISS in p4 line 7, and 80% with roll 74 is a HIT in p1 line 20. All 3 rejections are correct and give clear reasons (p2 lines 3 and 8, p4 line 22).
- **Flank is almost always active, so the squad nearly always hits at 95%.**
  - The rule (`game.rs:711-715`) gives flank when any other unit of the attacker's side stands next to the target. Enemies walk into melee, and three squad units focus one enemy, so this is nearly always true.
  - Squad attacks and jabs: 56 of 62 had `flank +20`, 34 of 62 were at the 95% cap, and 59 of 62 hit. Only 3 missed: p4 lines 18, 30 and 35.
  - p1 had 15 hits from 15 attacks, p2 15 from 15 and p3 13 from 13.
  - Enemies are less affected: only 8 of their 23 attacks had flank, and they landed 17 hits for 51 damage.
- **Other modifiers stop mattering because flank fills the cap.**
  - With `75 + 20` already at 95%, Aim often adds little or nothing. For example, p4 lines 15 and 21 add up to 105, clamped to 95, so Aim was worth +10. p1 line 26 adds up to 100, so Aim was worth +5.
  - Players said the same:
    - p2: "aim was never useful because the flank bonus was already high … the fight felt too easy because flanking was always available."
    - p4: "Aim plus any attack (+20) and flank (+20) together gave 95% hits almost every time."
    - p2: the fight was mostly "flank, attack, attack" per unit.
  - Only p3, where enemies stood on scrub, had real 50–80% choices.
- **The fights are not trivial in HP, so a moderate cut fits.**
  - A squad unit ended at 1 HP in p1 (Cog), p2 (Brask) and p4 (Brask), and Ada died in p3 (line 35).
  - Cutting only the flank bonus hurts the squad more than the enemies (56 of 62 flanked attacks against 8 of 23).
  - The typical squad attack drops from 95% to 85%. Aim then lifts it back to 95%, so Aim becomes a real choice.
  - Flanked enemy attacks drop from 95% to 85%, and from 75% to 65% against a braced unit.
  - The most calls any session used was 42 of 50 (p3), so slightly longer fights should still fit the budget.
  - This serves pillar 4 and MVP 1: cover, height, distance, Aim and Brace should all change decisions, not disappear under the cap.
- **Report claims the logs do not support (no action needed):**
  - **p1, "a on the ridge hit Cog at 95%":** the log shows 90% (`flank +20, height +15, brace -20`, line 14).
  - **p4, "almost no hits on the squad":** the log shows enemies hit 4 of 6 attacks (lines 11, 17, 27 and 33).
  - **p3, "enemies never used extra AP":** a was already adjacent with no better hex. 3 AP minus a 2-AP attack leaves 1 AP, which is not enough for a step plus an attack.
  - **p2, "flank list names units when Brask is not adjacent":** the list shows the units next to the target, as designed.

## Tasks
1. **`game/core/src/game.rs`:** change `FLANK_BONUS` from `20` to `10`. Do not change the flank rule itself (any other living unit of the attacker's faction next to the target) or any other constant. The RULES text (`hit_chance_rules`) and the flank action description already use the constant, so they update by themselves. Check that no prose still says "+20" for flank. Comments that give worked examples (for example `ai.rs:15`, `ai.rs:391`, `ai.rs:588`, `ai.rs:621`) must show the new numbers.
2. **Update existing tests in `game.rs` and `ai.rs` that hard-code flank numbers:** chances such as 95/90/85/70, `flank +20` texts, THREATS lines and event texts.
   - Where possible, compute expected chances from the constants (`BASE_HIT + FLANK_BONUS`, …) instead of literals.
   - Each test must keep checking the same rule. Some setups only worked because of the +20. One example is the AI test near `ai.rs:391-413`, where two targets tie at the 95% cap: with +10, Ada becomes 85% and Brask stays at 95%. For such a test, change the setup (for example add height, Aim or another flanker) so the rule (a tie at the cap, best odds first, lowest HP on a tie, step to a better hex) is still what the test proves. Do not delete assertions or weaken them.
   - List every changed test in your report, with the old and new numbers.
3. **`game/headless/src/main.rs`:** no rule text changes are needed, because INSTRUCTIONS do not name the flank value. Update any headless test whose expected output contains a flank number. Do not rename tools.

## Acceptance criteria
- `cargo build`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
- **New test `game::flank_bonus_is_ten`:**
  - `FLANK_BONUS == 10`.
  - In a setup with a squad unit attacking an adjacent enemy on plain while another squad unit is also next to that enemy (no height, no Aim, no Brace), `hit_chance(...).describe()` is `"85% to hit (base 75, flank +10)"`.
- **New test `game::aim_reaches_cap_on_flanked_attack`:**
  - Same setup as above, with the attacker active and holding an Aim card.
  - After `play aim`, the chance is 95 and `describe()` contains `flank +10, aim +20`.
  - The attack event text shows the same breakdown.
- **New test `game::enemy_flank_is_ten`:**
  - An enemy attacks a squad unit on plain while another enemy stands next to that unit. The chance is 85.
  - When the target is braced (`test` helper or `play brace`), the chance is 65 (`flank +10, brace -20`).
- **New test `game::rules_show_flank_ten`:**
  - `render_text` RULES contain `flank +10 if another unit of the attacker's side stands next to the target`.
  - The `flank` action description in `legal_actions` contains `flank +10`.
- **Unchanged:**
  - The opening events of `Game::new(s)` for seeds 1, 2, 3, 7 and 42 (spawns do not depend on flank).
  - The RNG call order.
  - `replay_is_deterministic`, `replay_with_mine_is_deterministic`, `defeat_when_all_squad_dead`, `victory_when_all_enemies_dead`, `blightling_stats`, `blightling_takes_four_attacks`, `auto_end_turn_at_zero_ap`, `auto_end_not_after_victory` and `act_never_leaves_zero_ap_turn`.
  - The headless tests `tools_mention_threats`, `no_legal_actions_after_game_over`, `act_auto_ends_turn_at_zero_ap` and `instructions_mention_auto_end`.
- AI tests may get new numbers or setups (Task 2), but each one still checks the same rule it checked before.

## Out of scope
- **Changing how flank works:**
  - Geometry (opposite-side or "behind" rules).
  - Counting more than one flanker.
  - The flank dash distance, AP cost or listing.
  - Showing "flank bonus active" after a dash (p1).
- **Other value changes:** `BASE_HIT`, `COVER_SCRUB`, `HEIGHT_BONUS`, `DISTANCE_PENALTY`, `AIM_BONUS`, `BRACE_MODIFIER`, `MIN_HIT`/`MAX_HIT`, HP, damage, AP, enemy count or spawns. Measure the flank change first.
- **AI changes:** target rules, step logic, use of spare AP.
- **Card changes:**
  - Hiding a wasted Aim.
  - Keeping unplayed cards, or warning before they are discarded.
  - Forecasting reshuffles in the state.
  - Changing the jab value.
- **Wording items:** "rubble" vs "scrub", reachability hints, "why this target" in enemy events.
- **Minerals:** any use for them (MVP 3).
- **Metrics:** log or metrics format changes.
- **Harness and tools:** the harness crate, `harness.toml`, `tools/` or the call budget. Renaming or adding MCP tools (`observe`, `actions`, `act` and `log` keep their names and arguments).
- **Content:** new actions, cards, terrain or enemy types. Anything from MVP 2 or later. Changes to `docs/DESIGN.md`.
