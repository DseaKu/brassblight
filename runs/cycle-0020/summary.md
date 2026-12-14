# Cycle 0020

## Build
Passed the gate. Game changed: true.

I implemented slice 4 in `game/` only. The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` (no warnings), and `cargo test --workspace` (core 160, headless 27, render 30, sprites 10). I did not run `cargo fmt`.

## What I changed

**Core (`game/core/src/game.rs`, `cards.rs`, `lib.rs`)**
- **Task 1:** I added `awake_enemy_in_sight()`. `hand_fate` and `action_notes` use it, and the flag is renamed to `awake_enemy_at_turn_start` in both places that set it. The event text is now `keeps the unplayed hand (no awake enemy in sight)`. The RULES and CARDS texts say that a dormant enemy does not count.
- **Task 2:** I added `ENEMY_MAX_DISTANCE = 10`. The rng draw order, the spacing rule and the fallback are unchanged. Seeds 1–50 need no fallback.
- **Task 3 helper:** The new `Game::batch_watch()` / `batch_stop_reason()` decide when a batch stops. They name only enemies in sight.
- **Task 4:** I split `render_text()` into three parts. The new `render_text_compact()` leaves out the RULES, HIT CHANCE, CARDS, VISION, DORMANT, SENSING, BLIGHT and Goal lines, and ends with `Rules: call observe.` All other lines stay the same.
- **Task 5:** `move`, `climb` and `flank` lines get `[wakes Blightling x]` only for a dormant enemy in sight. `go` gets no mark.
- **Task 6:** The new blight header has the rounds left, and the JSON `blight` has `rounds_left`.
- **Task 7:** `SPEED_RULE` is in the RULES line, the UNITS header and the instructions.
- **Task 8:** The SENSING line now explains the 6 sectors. I checked this text against `vision::direction`.

**Headless:** `act` accepts up to 6 actions separated by `;`. Each action writes its own log line and counts toward `max_actions`. The batch counts as one call. The batch stops on the conditions in the step, and also when the action limit is reached. A single action works as before, but with the compact state. I updated the instructions, the tool descriptions and the `ALSO ALWAYS AVAILABLE` line.

**Render:** `rounds_left` uses `#[serde(default)]`, and the README mentions it. The screenshot smoke test runs, and the PNG shows `Blight 0/12`.

## Tests added
- **Core:**
  - `dormant_enemy_in_sight_keeps_the_hand`
  - `awake_enemy_in_sight_at_turn_start_still_discards`
  - `attack_wakes_a_dormant_enemy_and_the_hand_is_kept`
  - `replay_gives_the_same_hands`
  - `enemies_spawn_8_to_10_hexes_out_on_the_same_map` (seeds 1–50)
  - `moves_into_the_alert_range_of_a_dormant_enemy_carry_a_wake_mark`
  - `compact_text_has_the_state_without_the_rules`
  - `units_header_and_rules_explain_speed_and_sectors`
  - `slice4_measurements`
  - I also extended the blight test and the spawn test.
- **Headless:**
  - `batch_of_three_goes_is_one_call_and_three_actions` (also checks that the state is the same as with separate calls)
  - `batch_stops_when_an_enemy_wakes`
  - `batch_stops_after_a_rejected_action`
  - `batch_of_seven_runs_nothing`
  - `batch_counts_each_action_and_one_call`
  - `act_result_has_no_rules_but_observe_has`
  - `slice4_act_result_size`

## Measured numbers (seeds 1–20, as min / median / max)

| # | Measure | Before | After |
|---|---|---|---|
| 1 | Nearest enemy | 8 / 8 / 10 | 8 / 8 / 9 |
| 1 | All 6 enemies | 8 / 10 / 12 | 8 / 9 / 10 |
| 4 | `act` result, round 3, seed 1, a `go` | 11135 characters | 6235 characters |

- **Measure 2:** Three walkers start at (0, 0). Each one walks 3 hexes per round straight out (E, NW and SW). The script ignores terrain and fog. It counts a sign when any walker is within 6 hexes of an enemy. All 20 of 20 seeds have a sign within 3 rounds, nearly always in round 1. The other set of directions (NE, W, SE) also gives 20 of 20.
- **Measure 3:** I used `sign_policy` with up to 3 actions per call. A call stops early on the batch stop rules.
  - First wake: 1 / 2 / 3 calls, in all 20 seeds. This counts hidden wakes too.
  - First kill: 11 / 15 / 33 calls, in 15 seeds.
  - The first kill comes within 50 calls in 15 of 20 seeds. Seeds 8, 12, 14, 15 and 16 have no kill within 200 calls.

## Deviations
- **`rounds_left` in rounds 1–3:** I did not use 12 − level here. At level 0 that number is wrong: in round 1 the limit is 14 rounds away, not 12. So I show the real count, `15 − round` (14 in round 1). From round 4 on, the value is 12 − level, and the test checks this.
- **Render test:** The old test `real_game_click_and_key` assumed the seed 1 enemy positions. The new spawn rule changed them. I changed the test to use the first seed (from 1 to 20) where an enemy comes into range.

I did not leave out anything in the step.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 239,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 11,
  "rejected_actions": 17,
  "sessions": 4
}
```

## Next step
Next step: Slice 5: safe batches, wake-tag check, clearer `go` errors, aim warning, text fixes

See next-steps.md.
