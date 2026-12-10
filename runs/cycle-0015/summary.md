# Cycle 0015

## Build
Passed the gate. Game changed: true.

A squad unit's turn now ends automatically when an action leaves it at 0 AP. Build, clippy with `-D warnings`, and all tests pass (110 core tests and 15 headless).

**What I changed**
- **`Game::act`** (`game/core/src/game.rs`): after the action, if it wasn't `end_turn`, the game isn't over and the active unit has 0 AP, it calls the existing `end_turn()`. Enemy turns then run as before. So the events are the same as a manual end turn: "X ends the turn (all AP used).", then the discard line if the hand isn't empty, then the next turn. `act` still returns the action's own text. I updated the doc comment. `apply`, `end_turn`, `run_enemy_turns`, `legal_actions_raw` and the test helpers are unchanged, and nothing new uses the RNG.
- **RULES line**: now ends with "…unused AP is lost at the end of a turn; a squad unit's turn ends automatically when its AP reaches 0."
- **Headless** (`game/headless/src/main.rs`): `INSTRUCTIONS` has the suggested sentence. The `act` description now says an action that uses the unit's last AP ends the turn automatically, and enemy turns then run. Tool names are unchanged.

**Existing tests I changed**
- `end_turn_zeroes_ap`, `rules_line_in_render`, `render_shows_cards`: updated to the new RULES text.
- `climb_onto_ridge`: `move 2 -2` now ends Ada's turn. The test checks that Cog is active, then makes Ada active again with `test_make_active(1)` and `test_set_ap(1, 1)`. The checks and expected texts are the same.
- `flank_moves_and_sets_up_attack`: the attack is no longer the last event. The test now finds the attack event and checks that "Ada ends the turn (all AP used)." comes right after it.

No existing test in `game.rs`, `ai.rs` or headless called `end_turn` right after a unit used its last AP through `act`, so I removed no `end_turn` calls. All the tests listed as unchanged pass without edits.

**New tests**
- Core: `game::auto_end_turn_at_zero_ap`, `game::auto_end_not_after_victory`, `game::act_never_leaves_zero_ap_turn`.
- Headless: `act_auto_ends_turn_at_zero_ap`, `instructions_mention_auto_end`.

**Not done:** nothing from the step. I didn't add a manifest entry because there's no new visible entity. Nothing is committed.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 121,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 6,
  "rejected_actions": 3,
  "sessions": 4
}
```

## Next step
Next step: Flank bonus +10 instead of +20

See next-steps.md.
