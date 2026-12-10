# Cycle 0014

## Build
Passed the gate. Game changed: true.

Blightlings now have 12 HP and deal 3 damage. Build, clippy (`-D warnings`) and tests all pass: core 107, harness 1, headless 13.

When I started, an earlier attempt had already made the stat changes and most test updates in `game/`, without committing them. I checked that work and added the one required test that was missing.

**What changed**
- **Constants in `game/core/src/game.rs`:** `ENEMY_DAMAGE` is now 3. I added `ENEMY_MAX_HP = 12` with a doc comment, and `Game::new` uses it instead of the literal `8`. No other values changed.
- **Doc examples:** the `strike_description` example now shows `HP 12/12`, and the `strike` example shows `HP 11/12`.
- **`game/headless/src/main.rs`:** no text there gives Blightling HP or damage, so it is unchanged. No tools were renamed.
- **`assets/manifest.toml`:** no new entity type, so no entry was needed.

**New tests**
- `game::blightling_stats`: checks the stats, the UNITS lines (`HP 12/12`, `  damage 3  range 1`) and the snapshot for ids 4–6, and that the squad is unchanged (10 HP, 3 damage).
- `game::blightling_takes_four_attacks`: three hits leave the Blightling at `HP 9/12`, `6/12` and `3/12`, still alive. The fourth logs `HP 0/12` and then `Blightling a is destroyed.`
- `ai::enemy_hit_deals_three_damage`: THREATS ends with `, 3 damage.`, and the attack logs `HIT for 3 damage. Brask HP 7/10.`

**Changed tests** (only HP and damage numbers; targets, moves, hit chances, AP and event order are the same)
- `game.rs`:
  - `attack_costs_ap_and_deals_damage`, `attack_hit_and_miss`, `rejection_reasons`, `attack_not_adjacent_is_rejected`
  - `play_brace`, `play_jab`, `play_rejections`, `map_shows_enemy_letters`
  - `ada_ranged_attack`, `melee_range_one`, `jab_stays_adjacent`, `render_shows_range`
  - `flank_moves_and_sets_up_attack`, `threats_single_target`, `threats_best_chance_then_lowest_hp`, `threat_matches_enemy_attack`, `ai_attack_target_unchanged`
- `ai.rs`:
  - `enemy_ai_attacks_lowest_hp_adjacent`, `enemy_ai_prefers_best_hit_chance`, `enemy_ai_steps_to_better_target`
  - `enemy_ai_moves_only_for_better_odds_or_lower_hp`, `enemy_ai_never_climbs_for_an_attack`, `enemy_ai_steps_along_ridge_for_height`, `enemy_ai_steps_then_attacks`

No test needed a setup change to keep a kill or a survival. For example, `play_jab` already sets the target to 1 HP first.

**Could not do:** I could not compare the opening events by running the binary. Running it, and building HEAD in a temp folder, both needed approval that wasn't available. I checked the code instead: the AI and the random number generator never read enemy HP or damage, and the opening has no attacks. So the opening events for seeds 1, 2, 3, 7 and 42 should be unchanged. The spawn, `SEED_7_MAP` and replay tests pass, but none of them checks the full opening event list.

I also added two notes to my memory file for future builder runs: check for an uncommitted earlier attempt first, and which shell commands need approval here.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 151,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 5,
  "rejected_actions": 3,
  "sessions": 4
}
```

## Next step
Next step: A squad unit's turn ends automatically when its AP reaches 0

See next-steps.md.
