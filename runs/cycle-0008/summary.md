# Cycle 0008

## Build
Passed the gate. Game changed: true.

Mine is in: a squad unit can spend 1 AP to turn an adjacent rock into scrub and add 1 to the squad's mineral count. `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` all pass (core 79 tests, headless 10, harness 1).

**What changed**
- **`game/core/src/game.rs`**
  - New `Action::Mine { at }` with `MINE_AP = 1`. It parses `mine 1 -1` and `mine (1, -1)`, prints as `mine q r`, and gives the help text when coordinates are missing. `mine` is now in the list of valid verbs and the unknown-action examples.
  - Mine is legal only for squad units, with 1+ AP, on an adjacent rock. There is one action per rock, in neighbor order. The list order is now moves, climbs, mines, attacks, cards, `end_turn`.
  - Rejection reasons follow the spec: off the map and "Blightling a cannot mine" come alone. Too little AP, not adjacent and "not rock (plain)" are listed together.
  - Effect: the rock becomes scrub, the unit spends 1 AP, and minerals go up by 1. It uses no randomness. The event and action-list texts match the spec.
  - The squad's count is a new `minerals` field on `Game`. The observe text shows it in a `SQUAD MINERALS: N (…)` line between the units list and the map, and the JSON state has a top-level `minerals` field. The RULES line has the new mine clause, built from the constants.
  - The doc comments mention mines where the spec asked.
- **`game/core/src/ai.rs`**: only a doc note. The AI logic is unchanged.
- **`game/headless/src/main.rs`**: the `observe`, `actions` and `act` tool texts and the MCP instructions now mention `mine <q> <r>`. No tool was renamed.

**Tests added**
- **Core:**
  - `parse_mine`
  - `mine_rock`, which includes an enemy attack showing `cover -25` on the rubble and a check that the rng is untouched
  - `mine_rejections`
  - `enemies_never_mine`, which includes whole games where the AI never picks a mine
  - `render_shows_mine`
  - `replay_with_mine_is_deterministic`, which uses seed 8, where Ada starts next to two rocks
- **Headless:** `tools_mention_mine` checks the tool texts and does a real mine through the `act` tool.

I also added a test-only helper, `test_make_active(id)`, so a test can put an enemy in the active slot.

**Existing tests changed** (only where the spec allows):
- `parse_roundtrip`: the new verb list and the `'mine 1 -1'` example.
- `legal_actions_list_climb`: the order now includes mines.

All the protected tests, including the AI tests, pass without changes.

**Choices the spec didn't fix**
- I added `Game::MINERALS_PER_ROCK = 1` so the texts can be built from constants.
- I check "cannot mine" right after the off-map check.

**Not done:** nothing from the step was skipped. Rubble is ordinary scrub, not a new entity type, so `assets/manifest.toml` is unchanged. The untracked `runs/cycle-0008/` folder was already there before I started.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 139,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 5,
  "rejected_actions": 5,
  "sessions": 4
}
```

## Next step
Next step: Discard unplayed cards at the end of each turn so the hand keeps cycling

See next-steps.md.
