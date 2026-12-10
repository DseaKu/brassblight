# Cycle 0011

## Build
Passed the gate. Game changed: true.

The THREATS view is in. `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` all pass (98 core tests, 13 headless). No existing test needed changing, and I only touched files in `game/`.

**What changed**
- **`game/core/src/ai.rs`:** I pulled the targeting rule out into `pub(crate) fn attack_target(game, me)`: the living foe in range with the lowest HP, tie lowest id, ignoring AP. `choose_action` now calls it when the enemy has at least 2 AP, so enemies behave exactly as before. The module doc has a line saying the THREATS view uses the same function.
- **`game/core/src/game.rs`:**
  - **`threats()`:** one entry per living enemy, by id. Each entry has the target from `ai::attack_target` and every squad unit in range, sorted by id, with `hit_chance(enemy, unit)`, so statuses like brace count. It returns nothing once the game is over.
  - **`render_text`:** the THREATS section sits between the `SQUAD MINERALS:` line and the blank line before `MAP`. The header is built from `Action::ATTACK_AP`. Each enemy line says either who it will attack (hit chance and damage, plus any other units in range) or that nothing is in range and it walks toward the nearest squad unit. The section is left out when the game is over.
  - **`snapshot`:** a new `threats` array of `{enemy, target|null, in_range: [{unit, hit_chance}]}`, using the existing `HitChance` serde. It is `[]` when the game is over.
- **`game/headless/src/main.rs`:** the MCP `instructions` and the `observe` description each have the THREATS sentence. The tool names are unchanged.

**Tests added**
- **In `game.rs`:** `threats_single_target`, `threats_lowest_hp_and_enemy_flank`, `threat_matches_enemy_attack`, `threats_hidden_when_game_over` and `ai_attack_target_unchanged`, using the setups and expected lines from the step.
- **Extra checks beyond the spec:**
  - The section sits in the exact place: header, one line per enemy, blank line, `MAP`.
  - The `hit_chance` in the snapshot equals `Game::hit_chance`.
  - After Ada plays brace, both threat lines on her show `brace -20`.
  - `attack_target` returns `None` for an enemy with nothing in range.
  - In each `ai_attack_target_unchanged` setup, the enemy then actually attacks the predicted unit.
- **Headless:** `tools_mention_threats` checks the instructions, the `observe` description and a fresh `observe` output (text `THREATS (` and JSON `"threats":[`).

**Not done:** I couldn't eyeball a live `observe` from the headless binary because that shell command needed approval. The exact output lines are covered by the tests instead. No new visible entity was added, so `assets/manifest.toml` is unchanged.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 134,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 5,
  "rejected_actions": 7,
  "sessions": 4
}
```

## Next step
Next step: Enemy target choice uses hit chance (best odds first, then lowest HP)

See next-steps.md.
