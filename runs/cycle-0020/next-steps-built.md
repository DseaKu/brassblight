# Next step: Slice 4: dormant enemies keep hands, shorter contact distance, batched `act`, compact `act` output

## Why
- Cycle 19 played slice 3. No session ended: 0 Victory, 0 Defeat, 0 Retreat. The sessions stopped at round 7–10 after 27–47 actions. Kills were 1, 1, 2 and 0 of 3 required. After 19 cycles, no run has reached the end of an expedition.
- The slice 3 changes work. The logs and reports agree:
  - Signs: p1 saw a SW 4-6 sign in round 8. p4 saw the sign change from NE to E as Cog moved.
  - Merged signs, the `piles:` header, the BLIGHT line and the `KILLS k/3` header caused no complaints.
  - The HAND NOTE was praised (p1, p3, p4). The kept-hand event text works (p1).
- **Real problem 1: a dormant enemy in sight causes discards (all 4 players).**
  - `hand_fate` (`game/core/src/game.rs:935`) and `enemy_in_sight` (`game.rs:992`) count a dormant enemy as "enemy in sight".
  - A dormant enemy does nothing on its turn. So the squad loses cards while it only scouts.
  - p1: Ada lost jab and aim in round 3. p2: Cog lost aim and jab. p3: Brask lost jab, jab. p4: Ada and Cog lost cards in round 7.
  - p4 says this makes the card system punish the player for scouting. The discard rule is meant to pressure players in a fight, not during scouting.
- **Real problem 2: contact is too slow, so games cannot finish.**
  - p2 found 1 of 6 enemies in 10 rounds and saw no SIGNS line at all. p4 found 1 enemy in 6 rounds. p1 found 2 enemies in 9 rounds.
  - Enemies spawn anywhere from distance 8 to the map edge (`ENEMY_MIN_DISTANCE = 8`, `MAP_RADIUS = 12`, `pick_enemy_hexes` at `game.rs:2568`). That is about 300 hexes at distance 8–12. The usual enemy is 10–12 hexes out.
  - Each unit walks 3 hexes per round. Vision is 5, sense range is 6 and alert range is 4.
  - A win needs 3 kills (about 3 rounds each) and a return. The 50-call budget ends at round 7–10.
- **Real problem 3: each round costs too many tool calls.**
  - p4 used 27 actions for 7 rounds. Scouting needs one `go` per unit, so 3 calls per round.
  - p2 and p3 also say scouting calls are the main cost. p1, p2, p3, p4 call rounds 1–6 "boring" because they have no decisions.
  - A batch of `go` commands in one `act` call removes the empty calls. It does not change any rule.
- **Real problem 4: every `act` result repeats the full rules block (p4).**
  - `game/headless/src/main.rs:167` appends `self.game.render_text()` to each `act` result. That text holds RULES, HIT CHANCE, CARDS, SENSING and BLIGHT.
  - This costs a lot of context on every call. The rules belong in `observe` only.
- Small text gaps that two or more reports name:
  - Enemy "speed 2" looks like a movement value, but an enemy moved 3 hexes (p2). The engine uses speed only for turn order, and all units have 3 AP.
  - A move that wakes a dormant enemy gives no warning (p1, p2). The wake range is 4 and the enemy is already visible, so a warning leaks nothing.
  - The blight header does not say how many rounds are left (p1, p3).
- Unconfirmed or balance, so not acted on:
  - Jab is weak, aim is strong, Blightling HP is high (p3), and the Blightling is too strong for the squad (p3).
  - Minerals have no use (all four reports). This stays a counter until the Ship layer.
  - The map text has gaps (p4). A coordinate ruler is not in this step.
  - The enemy letter changes (p2).
  - Ridge height was never used (p3).
  - The sign direction rule is unclear (p4). The SENSING line already gives the sectors. Check the rules text in task 8 only.

## Tasks
1. **Dormant enemies do not discard hands** (`game/core/src/game.rs`: `hand_fate`, `end_turn`, `enemy_at_turn_start`, `action_notes`, `HandFate::reason`):
   - Add `fn awake_enemy_in_sight(&self) -> bool`: a living enemy that is in sight and not dormant.
   - `hand_fate` uses `awake_enemy_in_sight` instead of `enemy_in_sight`. The `KeepNewSight` condition stays the same, with "awake" in place of "in sight".
   - The state flag `enemy_at_turn_start` is set from `awake_enemy_in_sight` at the start of a unit's turn. Rename it to `awake_enemy_at_turn_start`. Both places that set it (`game.rs:862`, `game.rs:2707`) change.
   - `action_notes` (HAND NOTE and the 1-AP NOTE) use `awake_enemy_in_sight`. With only dormant enemies in sight, they print nothing.
   - `HandFate::KeepNoEnemy` event text becomes `Ada keeps the unplayed hand (no awake enemy in sight): ...`. Update the rules text: "discards all unplayed cards if an awake enemy is in sight (a dormant enemy does not count)".
   - An attack on a dormant enemy wakes it. This is the normal case "awake enemy appeared during the turn". The existing `KeepNewSight` rule applies when fewer than 2 AP are left. Do not add a special case.
   - Check that the replay state stays deterministic.
2. **Enemies spawn closer** (`game.rs`: `pick_enemy_hexes`, constants):
   - Add `pub const ENEMY_MAX_DISTANCE: i32 = 10`. The first candidate pass uses `ENEMY_MIN_DISTANCE <= distance <= ENEMY_MAX_DISTANCE`. The spacing rule (3) stays.
   - The existing fallback stays for maps where fewer than 6 hexes fit. Keep the draw order of the rng the same (map first, then enemies, then decks).
   - Update the tests that assume the old spawn area. Update the text "6 Blightlings lurk somewhere on the map" only if it names a distance.
3. **Batched actions in `act`** (`game/headless/src/main.rs`; the tool name `act` and the argument `action` stay):
   - `action` may hold several actions separated by `;`, for example `go 0 5; go 1 4; go -1 3`. The maximum is 6 per call. Extra actions give an error before any action runs.
   - The server runs the actions in order. It does the same as separate `act` calls. Each sub-action writes its own `act` line in `log.jsonl`, with the same fields as before. A single action behaves as before.
   - The batch stops after a sub-action when one of these is true: the action is rejected, the game is over, an enemy woke, an awake enemy came into sight, a squad unit lost HP or died, or an enemy died. A missed attack alone does not stop the batch.
   - The result text lists the sub-actions: `1) RESULT: ...`, `2) RESULT: ...`. After that it prints the combined EVENTS, one state, and one LEGAL ACTIONS list.
   - If the batch stops early, print `BATCH STOPPED after 2 of 3: <reason>. Not run: go -1 3`. If an action is rejected, print `ERROR` for it. The executed actions stay done.
   - Each sub-action counts toward `max_actions`. A batch counts as one tool call in `calls`.
   - Update the MCP instruction text, the `act` tool description, and the first line of LEGAL ACTIONS (`ALSO ALWAYS AVAILABLE: ...`). Add: `Several actions in one call: act "go 0 5; go 1 4" (max 6, stops when something important happens)`.
4. **Compact `act` output** (`game.rs`: add `render_text_compact()`; `game/headless/src/main.rs`):
   - `observe` keeps the full `render_text()`. It includes the rules, as now.
   - A successful `act` prints RESULT, EVENTS, and the compact state: the first line, the ENEMIES line, the map, UNITS, THREATS, SIGNS, and everything that changes during play. It does not print the RULES, HIT CHANCE rules, CARDS rules, SENSING rules and BLIGHT rules lines.
   - Add the line `Rules: call observe.` at the end of the compact state.
   - The error text and the LEGAL ACTIONS list stay as they are.
   - Check what `render_text` prints in the middle and keep all changing information. Do not hide the hit-chance breakdown of the attack actions.
5. **Wake warning in the actions list** (`game.rs`, `legal_actions_text` in headless or the action description in core):
   - If a `move`, `climb` or `flank` target hex is within `ALERT_RANGE` of a dormant enemy that is in sight, append `[wakes Blightling f]` to that action line. Use the name the game already uses for visible enemies. Never name an enemy that is not in sight.
   - Do not add a warning to `go`. Its result already says "enemy woke".
6. **Blight countdown** (`game.rs`: `blight_text`, JSON `blight`):
   - The header becomes `BLIGHT 5/12 (limit in 7 rounds; at the limit each unit loses 1 HP per turn)`. At the limit it says `BLIGHT 12/12 (limit reached: each unit loses 1 HP per turn)`. The rule "rises by 1 each round from round 4" stays in the BLIGHT rules line.
   - Add `rounds_left: u32` to the JSON `blight` object with `#[serde(default)]` in the render crate. It is 0 at the limit.
7. **Speed text** (`game.rs`: rules text, UNITS text, MCP instructions): add one sentence: "speed only sets the turn order; every unit has 3 AP and an enemy moves up to 3 hexes per turn".
8. **Sign rule text** (`game.rs`: SENSING rules line): say how the direction is made: "direction = one of 6 sectors of 60 degrees around the squad unit; the sector is taken from the map axes in the table E, NE, NW, W, SW, SE". Keep the text correct. Read `vision::direction` first. Do not change the code.
9. **Render crate** (`game/render`): it must compile and run with `rounds_left`. Show `Blight 5/12` as before. Add no sprites. Run the single-command screenshot smoke test only if render code changed, and Read the PNG.
10. **Docs:** only the in-game rules text, the MCP instruction text and `game/render/README.md`. Do not edit `docs/DESIGN.md`. Keep all new fixed text free of the words "Blightling a" followed by a letter (fog tests check this).

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- Unit tests the builder must add (core):
  - Dormant hand:
    - A unit ends its turn with a dormant enemy in sight and no awake enemy. It keeps the hand. The event reads `keeps the unplayed hand (no awake enemy in sight)`.
    - There is no HAND NOTE and no 1-AP NOTE with only a dormant enemy in sight.
    - With an awake enemy in sight at the start of the turn, the hand is still discarded (old test stays, text unchanged).
    - A unit attacks a dormant enemy from distance 2. It wakes, the unit has 1 AP left, and the unit keeps the hand (`an enemy came into sight during the turn`).
    - The hand never exceeds `HAND_SIZE` after the next draw.
    - A replay with the same actions gives the same hands.
  - Spawn:
    - For seeds 1..50, every enemy is at distance 8 to 10 from (0, 0) when the map allows. The spacing is at least 3. The map is the same as before for each seed.
    - Every enemy starts dormant and on a reachable hex.
  - Wake warning:
    - A `move` into the alert range of a dormant enemy in sight carries the `[wakes ...]` mark. A `move` outside the range has no mark.
    - An enemy out of sight is never named in the actions list.
  - Blight text: the header shows `limit in N rounds`. `rounds_left` in the JSON is 12 − level and 0 at the limit.
  - Compact state: `render_text_compact()` has no `RULES:` line and no `CARDS:` line. It has the map, UNITS, ENEMIES and the first line. `render_text()` is unchanged in these respects.
- Unit tests the builder must add (headless):
  - A batch of three `go` actions runs three actions and one `act` call. The log has three `act` lines.
  - A batch stops after an action that wakes an enemy. The text contains `BATCH STOPPED after`. The remaining actions do not run.
  - A batch stops after a rejected action. The earlier actions stay done.
  - A batch with 7 actions gives an error and runs nothing.
  - A single action behaves as before. The scripted session from slice 2 (`go` out and back, then `extract`) still passes.
  - An `act` result has no `RULES:` line. `observe` still has it. The tool names `observe`, `actions`, `act`, `log` are unchanged.
  - A batch counts each sub-action for `max_actions` and one call for `max_calls`.
- Render: the panel test still shows `Blight` and the `x2` count. `rounds_left` is optional in old JSON.
- Measured numbers to report (core test API, seeds 1..20, no new agent session):
  1. The distance to the nearest enemy and the median distance of all 6 enemies, before and after task 2 (min, median, max).
  2. The number of seeds with a sign within 3 rounds when all three units walk 3 hexes per round straight out in the 3 directions that are 120 degrees apart. Describe the script.
  3. With the slice 3 `sign_policy` script and batching: the number of `act` calls (3 units per call) until the first wake, and until the first kill. Report min, median, max. State if the first kill happens within 50 calls in how many seeds.
  4. The size of one `act` result in characters before and after task 4, for a typical round 3 state.

## Out of scope
- Any change to hit chance, damage, HP, AP, deck contents, card effects, flank, ridge bonus or range. Jab, aim and Blightling HP wait until games finish.
- Real mutation: levels, the choice of 1 of 3, a unit becoming an enemy, bonuses from the blight. The blight effect at the limit does not change.
- The apex monster, other resources, points of interest, traps and other threats.
- A use for minerals, healing, extract confirmation, auto end of turn, a squad-wide `go` command, a `discard` action, a coordinate ruler on the map, enemy names instead of letters, a change of the win condition (3 kills).
- A change of `SENSE_RANGE`, `ALERT_RANGE`, `VISION_RANGE` or `MAP_RADIUS`.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`, new sprites, sound, menus, save games.
