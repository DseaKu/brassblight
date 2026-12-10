# Cycle 0007

## Build
Passed the gate. Game changed: true.

Ada now has a ranged basic attack (range 4), and hit chance has a distance modifier. Build, clippy with `-D warnings` and all workspace tests pass: 73 core tests and 9 headless.

**What changed**
- **`game/core/src/game.rs`**
  - **Range:** `Stats` has `range`. Ada gets `Game::ADA_RANGE = 4`; Brask, Cog and all Blightlings get 1. There is also a `JAB_RANGE = 1` constant. Spawn order, rng use, map and decks are unchanged.
  - **Legal attacks:** an attack is legal at distance 1 to range with 2 AP. The new `foes_in_range(e, range)` lists targets sorted by id and replaces `adjacent_foes`. Jab uses it with distance 1, so it stays adjacent only. Terrain and units never block an attack.
  - **Rejection text:** `target_problem` takes the maximum distance. For 1 it keeps `... is not adjacent (distance 2)`. Above 1 it says `... is out of range (distance 5, Ada's range 4)`.
  - **Distance modifier:** `DISTANCE_PENALTY = -10`. `HitChance` has a `distance` field and `HitChance::new` takes it. `describe()` lists base, cover, flank, height, distance, aim, brace. The `hit_chance` doc comment is updated.
  - **Descriptions:** attack and jab entries now include `distance N`.
  - **Rules text:** `RULES:` has the new attack text. `HIT CHANCE:` has `distance -10 per hex beyond the first`, built from the constant. Each UNITS line shows `range N`, and the JSON units have a `range` field.
- **`game/core/src/ai.rs`:** rule 1 uses `distance <= range`, which is the same behaviour for range 1. The module doc is updated; pathing is unchanged.
- **`game/headless/src/main.rs`:** the `actions` and `act` descriptions, the action argument text and the MCP instructions now say attacks reach enemies within the unit's range (Ada 4, others 1) and jab is adjacent only. The tool names are unchanged.

**Tests added**
- Core: `hit_chance_distance`, `ada_ranged_attack`, `melee_range_one`, `jab_stays_adjacent`, `ranged_from_ridge` and `render_shows_range`, as listed in the step.
- AI: `enemy_range_one_still_walks`.
- Two extras:
  - `foes_in_range_sorted_by_id`: the attack list is sorted by id.
  - Part of `ada_ranged_attack`: rock and a unit between Ada and the target don't block the shot.
- `replay_is_deterministic` now checks that its script includes an Ada attack at distance 2 or more.
- Headless: `tools_mention_range` checks that the `act` description contains `range`, plus the other descriptions, the instructions and the observe output.

**Existing tests I changed**
- Updated only for the new `HitChance::new` argument, the added `distance 1` in attack and jab descriptions, the new RULES and HIT CHANCE text, and Ada's new out-of-range rejection text.
- `rejected_attack_gives_reason` (headless) now targets Blightling c instead of Blightling a. After Ada's two moves, a is inside her new range, so it no longer shows the "every failed check is listed" case.
- `SEED_7_MAP`, `three_enemies_spawn_deterministically`, `deck_shuffle_deterministic`, `defeat_when_all_squad_dead` and all existing AI tests are unchanged.

**Notes**
- No new visible entity type, so `assets/manifest.toml` is unchanged.
- I didn't run the headless binary by hand because that command needed approval; the tests cover its output.
- The RULES text uses the step's wording exactly. As a result, ", hit chance applies (see HIT CHANCE)" now comes right after "jab is adjacent only", so a player could read it as applying only to jab.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 155,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 5,
  "rejected_actions": 5,
  "sessions": 4
}
```

## Next step
Next step: Mine — a 1-AP basic action that breaks an adjacent rock into rubble

See next-steps.md.
