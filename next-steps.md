# Next step: Add 3 enemies, a basic attack, simple enemy AI, and a win/loss outcome

## Why
- **No enemies exist.** In `game/core/src/game.rs`, `Game::new` creates only the three squad units, and `Action` has only `Move` and `EndTurn`. All three logs agree: the only successful actions in `runs/cycle-0001/sessions/p{1,2,3}/log.jsonl` are `move` and `end_turn`. p3 tried `attack` and got `unknown action` (log line 10). This means MVP 1 ("3 units against 3 enemies … basic actions") cannot be tested yet. All three reports rate the build "Boring" for this reason.
- **Leftover AP display (a confusing UI bug, reported by all 3 players and confirmed in code).** `begin_turn` refills AP only for the unit whose turn starts. Units that are not active keep showing last turn's leftover AP. p1 saw Brask and Cog at 2/3 while Ada was active and thought it was a reset bug. Ending a turn also never says that unused AP is lost.
- **Unclear move text (all 3 reports).** The move description says "Move one hex to (1, -2)", but the argument is an absolute target hex. p1 had to work this out by trial.
- **Claims that were not confirmed and need no fix:**
  - p3 said the round 1 log is "missing". This is expected: `log` returns the last n events, and p3 asked for n=10.
  - The reported action counts are too high. p1 claims about 17 moves, but its log has 8 successful moves. p2 claims about 14, but its log has 5.
  - Reports say the turn order "never changes". That is correct for the current rules: speed is fixed and nobody dies.
- **Metrics note.** `action_kinds` also counts rejected inputs. p3's `attack: 1` and p2's `fly: 1` were both rejected. Read it with this in mind. This step does not change the harness.
- **No crashes or rule errors.** Rock, occupied hexes and off-map hexes were all rejected correctly in the logs, for example p2 `move 1 -2` (rock) and `move 1 0` (occupied).

## Tasks
1. **AP clarity fix** (`game/core/src/game.rs`):
   - On `EndTurn`, set the ending unit's AP to 0.
   - The result text names any AP that was not used, for example `Ada ends the turn (1 AP unused, lost).`
   - Add the line `Rule: unused AP is lost at the end of a turn.` to the `render_text` header.
2. **Move description:** change it to `Move to the adjacent hex (q, r) (<terrain>). Arguments are absolute target coordinates.`
3. **Enemies** (`game.rs`):
   - In `Game::new`, spawn 3 units with `Faction::Enemy`, ids 4, 5 and 6, named `Blightling a`, `Blightling b` and `Blightling c`.
   - Stats: speed 6, 4 and 2; max_ap 3; max_hp 8.
   - Positions use the seeded `rng`, drawn **after** map generation so that the same seed still gives the same map. Candidate hexes must be passable, not occupied, reachable from (0,0) by BFS over passable hexes, and at distance ≥ 4 from (0,0).
   - Sort the candidates by `Hex` order and pick with `rng.below(len)`, removing each pick from the list. If there are fewer than 3 candidates, fill up with the farthest reachable hexes.
   - Enemies join the speed order. Ties keep the existing rule: lower unit index first, so squad before enemies.
4. **Basic attack:**
   - Add `Action::Attack { target: u32 }`. The text form is `attack <unit id>`. It costs 2 AP, needs an adjacent living enemy of the other faction, and does 3 damage for the squad (2 damage for enemies).
   - It always hits in this step. List legal attacks in `legal_actions`, with the description `Attack <name> [id] at (q, r), HP x/y, for 3 damage.`
   - Update `parse`, `Display` and the `unknown action` error. That error must list the valid verbs: `move`, `attack`, `end_turn`.
5. **Death:**
   - A unit at 0 HP is removed from `units`, `order` and the map. Keep `active` correct, and skip a dead unit's coming turn this round.
   - Log `<name> is destroyed.`
6. **Enemy AI** (new module `game/core/src/ai.rs`, deterministic and with no randomness):
   - When an enemy's turn starts, the game runs it automatically.
   - If the enemy is adjacent to a squad unit and has AP ≥ 2, it attacks. The target is the squad unit with the lowest HP; on a tie, the lowest id.
   - Otherwise, if it has AP ≥ 1, it takes one step along a BFS shortest path, through passable unoccupied hexes, toward the nearest hex next to any squad unit. Repeat until it has no AP or no step is possible. Then it ends its turn.
   - Control returns only when a squad unit is active or the game is over.
   - Every enemy action goes into `events`.
7. **Outcome:**
   - Add `outcome: Option<Outcome>` with the values `Victory` (all enemies dead) and `Defeat` (all squad units dead).
   - When the game is over, `legal_actions` is empty, `act` returns `Err("The game is over: <victory|defeat>.")`, and `render_text` shows `GAME OVER: VICTORY` or `GAME OVER: DEFEAT`.
   - Add `outcome` to the JSON snapshot. Its value is `null` while play continues.
8. **Map and state display:**
   - Enemies are shown as `a`, `b` and `c` (ids 4, 5 and 6). Update the legend.
   - The UNITS list shows enemies with HP.
9. **Headless** (`game/headless/src/main.rs`):
   - The `act` result text includes all events created during that action, including the enemy turns that ran after `end_turn`, before the new state.
   - The `log.jsonl` `act` entry gets an `events` array with the same texts.
   - When the game ends, write one entry: `{"type":"game_over","outcome":...,"round":...}`.
   - Keep the tool names `observe`, `actions`, `act` and `log`. Update the tool descriptions and examples so they mention `attack <id>`.

## Acceptance criteria
- `cargo test` and `cargo clippy -- -D warnings` pass for the workspace.
- New unit tests in `game.rs` and `ai.rs`:
  - `three_enemies_spawn_deterministically`: the same seed gives identical enemy positions; enemies are on passable, distinct hexes at distance ≥ 4 from (0,0); and the map for seed 7 is the same as before this change (compare tiles).
  - `turn_order_includes_enemies`: order by speed is Blightling a (6), Ada (5), Cog (4), Blightling b (4), Brask (3), Blightling c (2).
  - `game_starts_on_squad_turn`: after `Game::new`, the active unit is a squad unit, because enemy turns before it ran automatically.
  - `end_turn_zeroes_ap`: after `end_turn`, the previous unit shows AP 0, and the result text contains "unused".
  - `attack_costs_ap_and_deals_damage`: place a squad unit next to an enemy using a test helper. The attack costs 2 AP and takes 3 HP from the enemy.
  - `attack_not_adjacent_is_rejected`, and `attack_own_faction_is_rejected`.
  - `dead_unit_removed_from_order_and_map`.
  - `enemy_ai_moves_toward_squad`: the enemy's distance to the nearest squad unit decreases after its turn, when a path exists.
  - `enemy_ai_attacks_lowest_hp_adjacent`.
  - `victory_when_all_enemies_dead` and `defeat_when_all_squad_dead`: `legal_actions` is empty and `act` returns Err.
  - `replay_is_deterministic`: the same seed and the same action list give an identical snapshot and identical events.
  - `parse_roundtrip`: extend it with `attack 4`.
- A manual check through headless: a session of `end_turn` only reaches an outcome (expected: defeat) without panics. Enemies move on the map and attack. The `log.jsonl` file contains `events` arrays and a `game_over` entry.

## Out of scope
- Hit chance, cover, flanking and height. Attacks always hit in this step; hit chance is the next step.
- Cards, decks and hands.
- Terrain movement costs, and the mine, climb and flank actions.
- More detailed reasons for rejected moves (off-map, non-adjacent, blocked).
- Making `observe` output shorter, or removing the JSON tile list.
- Changes to the harness crate, metrics or `harness.toml`.
- Fog of war, larger maps, mutation, the apex, and anything else from MVP 2 or later.
- Renaming the MCP tools, or changing `docs/DESIGN.md`.
