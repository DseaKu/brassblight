# Cycle 0006

## Build
Passed the gate. Game changed: true.

The ridge, climb and height step is in, and all three gate commands pass: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` (65 core tests, 8 headless tests). I only touched files in `game/` and `assets/`.

**What I changed**
- **Map (`map.rs`):** new ridge terrain, shown as `^` and saved as `"ridge"`. Map generation still makes one roll per hex; ridges take the 30–37 range, so they only replace hexes that used to be plain. Enemy spawns and deck shuffles for a seed are unchanged, and squad start hexes stay plain.
- **Climb (`game.rs`):** new `climb q r` action for 2 AP, allowed only from low ground onto an adjacent free ridge. Walking along a ridge or down from one is a normal 1 AP move; a `move` from low ground onto a ridge is refused and points to `climb`. A rejected climb lists every failed check with the wording from the step; off the map is still reported alone. The legal-actions list now runs moves, climbs, attacks, cards, `end_turn`.
- **Height:** attacks get +15 when the attacker is on a ridge and the target isn't, and −15 the other way round. This applies to squad attacks, jabs and enemy attacks. Hit-chance breakdowns now list base, cover, flank, height, aim, brace in that order.
- **Enemy AI (`ai.rs`):** pathfinding is unchanged. When the next step goes from low ground onto a ridge, an enemy with at least 2 AP climbs; otherwise it ends its turn.
- **Rules text:**
  - The `RULES:` line explains climbing.
  - A new `HIT CHANCE:` line, built from the constants, explains every modifier including flank.
  - The `CARDS:` line now ends with how the deck cycles (in `cards.rs`).
  - The map legend lists `^ ridge`.
  - Each unit line shows the terrain under the unit, e.g. `at (0, 0)   on plain`, and the JSON for each unit has a `terrain` field.
- **Headless:** `climb 1 -1` examples in the server instructions and the `act`/`actions` descriptions. The tool names `observe`, `actions`, `act` and `log` are unchanged.
- **Assets:** a `ridge` entry in `assets/manifest.toml` with status `needs-sprite`.

**Tests**
- **Updated:**
  - The two existing tests that build `HitChance` directly now pass the new `height` value; missing that is what failed the build in cycle 0005.
  - `SEED_7_MAP` is updated, and the old string is kept as `SEED_7_MAP_BEFORE_RIDGES`.
  - `parse_roundtrip` covers `climb 1 -1`, `climb 1`, `fly 1 1` and the JSON form.
  - `replay_is_deterministic` places a ridge next to Ada and its script now includes a climb.
  - `three_enemies_spawn_deterministically`, `deck_shuffle_deterministic` and `defeat_when_all_squad_dead` pass with their expected values unchanged.
- **New in core:** `ridge_terrain`, `ridges_replace_only_plain_hexes`, `climb_onto_ridge`, `move_onto_ridge_rejected`, `climb_rejections`, `legal_actions_list_climb`, `hit_chance_height`, `render_shows_rules`, `enemy_attack_shows_height`, `enemy_ai_climbs`, and `enemy_ai_waits_below_ridge_with_1_ap`.
- **New in headless:** `tools_mention_climb` checks that the `act` description contains `climb` and that the tool names are unchanged; `observe_shows_height_rules` checks the observe output and the `climb 1` error.

**Things I did beyond the step**
- The `RULES:` line says "hit chance applies (see HIT CHANCE)".
- The legend ends with a note that the units list shows the terrain under each unit.
- The `observe` tool description mentions the hit-chance rules and the terrain under each unit.

**Not done:** nothing from the task list was skipped.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 129,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 4,
  "rejected_actions": 9,
  "sessions": 4
}
```

## Next step
Next step: Distance — a ranged basic attack for Ada (range stat and distance modifier)

See next-steps.md.
