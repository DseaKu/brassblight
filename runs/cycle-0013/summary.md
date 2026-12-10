# Cycle 0013

## Build
Passed the gate. Game changed: true.

The step is built and the gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` all succeed (core 104/104, headless 13/13).

## What changed
- **`game/core/src/game.rs`**
  - New `hit_chance_from(attacker, from, target)`. The given hex sets distance and height, and flank still leaves out the attacker and the target. `hit_chance` now calls it with the attacker's own hex, so its results are unchanged.
  - `Threat` and `ThreatView` have a new `move_to` field: a `Hex` in JSON, or `null`. `threats()` now uses `ai::plan_attack` with the enemy's full AP. `in_range` and its hit chances come from the attack hex.
  - With a step, the THREATS line reads `will move to {hex}, then attack …`. The header has the new wording, built from `MOVE_AP` and `ATTACK_AP`.
  - The HIT CHANCE line now ends with "…; the same rules apply to enemy attacks on the squad (enemies flank for each other too)."
- **`game/core/src/ai.rs`**
  - New `AttackPlan` and `plan_attack`. The candidate hexes are the current hex and, with 3 AP, free neighbours that are not a climb. The winner is the smallest key `(Reverse(chance), hp, steps, id, hex)`.
  - `choose_action` moves first when the plan has a step, otherwise it attacks. The pathing fallback is unchanged.
  - `attack_target` uses the same key from the current hex only. Because only tests call it now, it is marked `#[cfg(test)]`; otherwise clippy's dead-code warning would fail the gate.
  - The module doc rewrites rule 1 and the sentence about high ground.
- **`game/headless/src/main.rs`**: no tool text stated the target rule. I extended the THREATS sentence in the instructions and in the `observe` description to say it also shows "the 1-hex move it makes first (if any)". No tools were renamed.

## Tests
- **New in `ai`:** `enemy_ai_steps_to_better_target`, `enemy_ai_moves_only_for_better_odds_or_lower_hp`, `enemy_ai_never_climbs_for_an_attack` and `enemy_ai_steps_along_ridge_for_height`. They use the specified setup and assert the exact lines, events and JSON from the acceptance criteria. Each one also checks that the THREATS `move_to` and target match what b then does.
- **New in `game`:** `hit_chance_from_uses_the_given_hex` covers the match with `hit_chance`, distance, height, the attacker not flanking for itself, and cover.
- **Updated as the step listed:** `THREATS_HEADER`, the HIT CHANCE string in `render_shows_rules` (plus an assert on the new ending), and `threats_best_chance_then_lowest_hp`. In that test, b now has the step line and JSON from the criteria, and the brace JSON check is on a.

## One change outside the listed tests
- **`game::tests::mine_rock`** failed because b now stepped from (2, -2) to (2, -1) to attack Brask at 75% instead of Ada on rubble at 50%. As the step allows, I changed only the setup: a rock on (2, -1). I also added a guard assert that `plan_attack(...)` gives `move_to: None` with target Ada. Its expected values are unchanged.

All other listed tests pass with their values unchanged. Nothing in the step was left undone, and there is no `assets/manifest.toml` entry because no new visible entity was added.

I also saved a memory note for future builder cycles: the HEAD commit title names the next step, not the one already built, and the repo doesn't follow default `cargo fmt`, so it shouldn't be run.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 131,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 5,
  "rejected_actions": 2,
  "sessions": 4
}
```

## Next step
Next step: Blightlings get 12 HP and deal 3 damage

See next-steps.md.
