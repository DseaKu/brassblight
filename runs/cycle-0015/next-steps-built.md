# Next step: A squad unit's turn ends automatically when its AP reaches 0

## Why
- **I found no engine bugs this cycle.** I checked the report claims against the four session logs.
  - **Rejections:** all three were correct and gave clear reasons. In p1 (lines 8–9), Brask tried two moves to hexes 2 away. In p4 (line 6), `move 5 5` was off the map.
  - **The 12 HP / 3 damage step works as specified.** Blightling HP shows `x/12` and every enemy hit does 3 damage (for example p1 line 12, p4 line 17).
  - **p4: "Brask was braced, but its threat line has no brace −20."** Brask played brace at line 37, which was after b's attack at line 35. b hit Brask at 75%, so Brask was not braced when THREATS made that prediction. Not a bug.
  - **p2: "Brask 50% while adjacent with flank."** Enemies get flank only from another enemy next to the target. Brask stood on scrub (cover −25). a then chose Cog at 75%, which matches the best-odds rule (line 12). Not a bug.
  - **p3: "flank only shows up after a move."** Brask started round 2 at (1, −1), and (−2, 0) is 3 hexes from there. A flank is exactly 2 hexes, so it was correctly not listed. Not a bug.
  - **Claims the logs only partly support:**
    - p1 says a and c each hit for 3 at 95% in round 2. In the log, a hit at 95% (line 12) and c missed at 75% (line 21).
    - p4 says Brask and Cog took all their hits at 95%. Brask's second hit was at 75% (line 35).
- **The balance change had a clear effect. More data is needed before any further tuning.**
  - Enemies made 20 attacks, landed 15 hits and did 45 damage. Last cycle it was 9 attacks, 8 hits and 16 damage.
  - The squad lost a unit for the first time in three cycles: Ada in p1, round 4 (line 36).
  - But only p1 and p3 finished (both victories in round 5). **p2 and p4 ran out of tool calls in round 4 with the fight still open:**
    - p2: b 12/12, c 9/12 against a squad at 7/7/4.
    - p4: b 8/12 against a squad at 10/4/4.
  - So half the sessions have no win or loss result. Longer fights will make this worse.
- **Most `end_turn` calls are forced, no-choice actions.**
  - The logs have 47 `end_turn` actions. 42 of them came after the unit already had 0 AP:
    - p1: 12 of 13
    - p2: 10 of 10
    - p3: 10 of 13
    - p4: 10 of 11
  - That is 28% of all 151 actions.
  - Every card and every basic action costs at least 1 AP, so at 0 AP `end_turn` is the only legal action. The call carries no decision.
  - p4 lists it under "Boring": "rounds where a unit had 0 AP and only pressed end_turn".
  - Ending the turn automatically removes about 10 calls per session. Fights can then finish inside the budget, and we get the win or loss data the design asks for (§6).
- **This fits the design.**
  - The game still advances only on an action, and the RNG order does not change.
  - No choice is removed, because at 0 AP the only option was `end_turn`.
  - It serves MVP 1's tactical core: turns are spent on decisions, not on bookkeeping.

## Tasks
1. **`game/core/src/game.rs`, `Game::act`:** after `self.apply(action)` and before `self.run_enemy_turns()`, end the turn automatically when all of these hold:
   - the action was not `Action::EndTurn`;
   - `self.outcome.is_none()`;
   - the active unit (still the squad unit that acted) has `ap == 0`.

   To end it, call the existing `self.end_turn()`. It logs the same events as a manual end turn, in the same order:
   - `"<Name> ends the turn (all AP used)."`
   - `"<Name> discards the unplayed hand: …."` if the hand is not empty
   - then the next turn's events.

   Enemy turns then run as before.

   The return value of `act` stays the action's own message. The end-turn text is only an event.

   Update the doc comment of `act` to describe the rule.
2. **Scope of the rule:**
   - Do not change `apply`, `end_turn` or `run_enemy_turns`. Enemies never go through `act`, and they already end their turns themselves.
   - Test helpers that set state directly (`test_set_ap`, `test_make_active`, and so on) must not trigger the auto end. Only `act`, and `test_act` through it, triggers it.
   - `legal_actions_raw` does not change. At 0 AP it still returns only `EndTurn`, which can now only happen through test helpers.
3. **RULES line in `render_text`** (around `game.rs:1496`):
   - After "unused AP is lost at the end of a turn", add: "a squad unit's turn ends automatically when its AP reaches 0".
   - Update the render tests that compare this text (`rules_line_in_render`, `render_shows_rules`, `render_shows_discard_rule`, or whichever ones match it).
4. **Existing tests in `game.rs` and `ai.rs`:**
   - Where a test calls `end_turn` (by `act` or `test_act`) right after the active squad unit spent its last AP through `act`, remove that `end_turn` call. The turn has already passed.
   - Expected event texts must not change. Only the action sequence changes.
   - If a test inspects the state while a squad unit has 0 AP (between the last action and `end_turn`), keep what it checks. Set the state with the test helpers instead, for example `test_set_ap(id, 0)`, so no auto end fires.
   - Do not change hit chances, rolls, targets or event order.
   - List every changed test in your report.
5. **`game/headless/src/main.rs`** (do not rename any tool):
   - `INSTRUCTIONS`: add a sentence such as "When a squad unit has 0 AP left after an action, its turn ends automatically (unplayed cards are discarded) and enemy turns run; end_turn is only needed to end a turn with AP left."
   - `act` tool description: change "Enemy turns run automatically after end_turn" so that it also covers an action that uses the unit's last AP.
   - Update any headless test that sends `end_turn` after a unit reached 0 AP.

## Acceptance criteria
- `cargo build`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
- **New test `game::auto_end_turn_at_zero_ap`:**
  - Setup: seed 1, `test_clear_map()`, and a squad unit X that is active with 3 AP.
  - Do three legal moves taken from `legal_actions_raw`.
  - After the first and second moves, X is still the active unit, and there is no `"X ends the turn"` event.
  - The third `act` returns the move text, which ends in `AP left: 0.`.
  - The events after that move are, in order:
    - `"X ends the turn (all AP used)."`
    - `"X discards the unplayed hand: …."` (the hand X held)
    - the next unit's `"Round …: <next>'s turn (3 AP)."`
  - `active_unit()` is now a different unit.
- **New test `game::auto_end_not_after_victory`:**
  - Setup: kill or remove the enemies so only one is left, with 3 HP and next to the active squad unit. Set the unit to `test_set_ap(id, 2)` and force roll 0.
  - The unit attacks.
  - `outcome()` is `Victory`, the last event is the `VICTORY` line, and there is no `ends the turn` event after the attack.
- **New test `game::act_never_leaves_zero_ap_turn`:**
  - Setup: for seeds 1, 2, 3, 7 and 42, play up to 200 steps with a fixed policy (attack if possible, else play a card if possible, else the first move, else `end_turn`).
  - After every successful `act`, either `outcome()` is `Some`, or the active unit is a squad unit with `ap > 0`.
  - Across all seeds, at least one auto end happens: an `"… ends the turn (all AP used)."` event for a squad unit that follows an action other than `end_turn` in the same `act`.
- **New headless test `act_auto_ends_turn_at_zero_ap`:**
  - Setup: in a session, use the active unit's AP with moves (or a move plus a card).
  - The last `act` output's EVENTS contain `ends the turn (all AP used).`.
  - Its `LEGAL ACTIONS for` line names a different unit.
- **New headless test `instructions_mention_auto_end`:**
  - `INSTRUCTIONS` contains "ends automatically".
  - The `act` tool description mentions the last AP.
- **Unchanged:**
  - The opening events of `Game::new(s)` for seeds 1, 2, 3, 7 and 42.
  - The RNG call order.
  - All AI target, step and THREATS tests (their targets, hexes, hit chances and event texts).
  - `replay_is_deterministic`, `replay_with_mine_is_deterministic`, `defeat_when_all_squad_dead`, `victory_when_all_enemies_dead`, `blightling_stats`, `blightling_takes_four_attacks`.
  - The headless tests `tools_mention_threats` and `no_legal_actions_after_game_over`.

## Out of scope
- **Ending the turn automatically with AP left**, for example when no useful action remains. Only `ap == 0` triggers it.
- **Card rule changes:**
  - Hiding `play aim` when no attack or jab can follow (p1 line 3).
  - A warning when aim is wasted by the 95% cap (p3 line 20).
  - Keeping unplayed cards, or a discard warning.
- **Value changes of any kind:** HP, damage, AP, hit modifiers, `MIN_HIT`/`MAX_HIT`, enemy count or spawn. Measure 12 HP / 3 damage again with complete sessions first.
- **AI changes**, including enemy pathing around ridges and spare AP use.
- **Wording items:** "rubble" vs "scrub", flank text length, the AP shown for waiting units, "why this target" in enemy events.
- **Minerals:** any use for them (MVP 3).
- **Metrics:** any change to the log or metrics format.
- **Harness and tools:** changes to the harness crate, `harness.toml`, `tools/` or the call budget. Renaming or adding MCP tools (`observe`, `actions`, `act`, `log` keep their names and arguments).
- **Content:** new actions, cards, terrain or enemy types.
- **Anything from MVP 2 or later.** Changes to `docs/DESIGN.md`.
