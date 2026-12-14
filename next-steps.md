# Next step: Slice 5: safe batches, wake-tag check, clearer `go` errors, aim warning, text fixes

## Why
- Cycle 20 played slice 4. No session ended: 0 Victory, 0 Defeat, 0 Retreat. All 4 sessions reached round 11 after 52–70 actions.
- Slice 4 works.
  - Kills were 3 of 3 (p1, p3), 2 (p4) and 1 (p2). Two sessions reached all 3 kills for the first time.
  - p3 killed the third enemy in round 9. By round 10 the whole squad stood at or next to the landing zone. The tool-call budget ended the session before `extract`.
  - Batches, the `[wakes ...]` warning, the compact `act` output and the blight countdown all got praise.
  - Dormant enemies no longer cost cards. The log shows `keeps the unplayed hand (no awake enemy in sight)`.
- **Real problem 1: an extra `end_turn` in a batch ends the next unit's turn (all 4 players).**
  - p1, p2, p3 and p4 each lost at least one full turn, and p2 lost two. Each time a unit used its last AP, so its turn ended by itself. The next `end_turn` in the batch then ended the next unit's turn.
  - Example from `runs/cycle-0020/sessions/p3/log.jsonl`, lines 40–41. `play brace; end_turn` made Brask end his turn automatically. Then `end_turn` gave "Ada ends the turn (3 AP unused, lost)" and Ada discarded `aim, jab`.
  - p3 reads this as "no action sent for Ada" (problem 2). The log shows it is the same bug.
  - p1 shows a second form. `go 0 -1; go 0 -2; play aim` played the aim card on the next unit (Brask), not on Cog. The text does not warn the player.
  - The batch code is in `game/headless/src/main.rs`, `act_batch`. `Game::batch_stop_reason` in `game/core/src/game.rs` does not check the active unit.
- **Real problem 2: the budget ends the game, not the rules.**
  - Players need about 50 tool calls. Each lost turn, each rejected input and each single `go` costs calls.
  - p3 spent 3 calls on one return round (log lines 56–58) with three separate `go` calls. One batch can do this. No text tells players about it.
- **Real problem 3: wake tag and event disagree (p4, unconfirmed).**
  - p4 reports that a `move` to a hex 4 from Blightling a had the tag `[wakes Blightling a]`, but no wake event followed.
  - The log (`p4`, lines 32–38) shows no `notices the squad` event. Enemy a attacked from round 9.
  - `refresh` (`game.rs:738`) wakes every dormant enemy within `ALERT_RANGE`, and `wake` logs only when the enemy is in sight. The cause is not clear. The test below checks the property for all seeds.
- Smaller gaps that the reports name:
  - A `play aim` card is wasted when the attack is not affordable (p3, round 3). Ada played aim and moved, 1 AP was left, and `attack` was rejected. The aim card was lost.
  - The `go` error "no known free path" gives no reason (p2).
  - SIGNS names an enemy that is already in sight (p3, round 1).
  - The ENEMIES line says "5 remain" while the list shows "4 more enemies out of sight" (p4). The two numbers differ by the enemy in sight.
  - The turn-order line `(done: ...)` does not show who still acts (p2, p4).
  - Players do not know that a return trip is one batch.
- Unconfirmed or balance, so not acted on:
  - Blightlings are strong: 12 HP, 75% to hit, 3 damage (all 4 players). Jab is weak. Aim is the best card. Brace is weak.
  - Cards are lost often when an awake enemy is in sight. That is the rule.
  - Minerals have no use. Hidden enemy HP is not shown. Enemy reach is not shown (p2).
  - p3 says Blightling c did not move for 2 rounds while "hunting". The log does not show it clearly.
  - Wait for a finished game before any balance change.

## Tasks
1. **Batch safety for the active unit** (`game/headless/src/main.rs` `act_batch`; `game/core/src/game.rs` if a helper is needed):
   - Keep the id of the active unit before each sub-action. A turn change is when the active unit differs from the unit that ran the previous sub-action.
   - After a turn change, the batch must not run `end_turn` or `play ...` as the next sub-action. The batch stops before it.
   - Print `BATCH STOPPED after N of M: the turn of Ada ended; Cog is now active. Not run: end_turn; ...`. The sentence must name the new active unit.
   - Other sub-actions (`go`, `move`, `climb`, `flank`, `attack`, `mine`) still run after a turn change. This keeps `go 0 5; go 1 4; go -1 3` and `attack 5; attack 5; attack 5` (focus fire) valid.
   - Every `RESULT` line of a sub-action already names its unit. Keep that. Do not change the log fields.
   - Update the `act` tool description and the MCP instructions with one sentence: "A turn ends by itself when AP are 0. Do not add end_turn after such an action."
2. **Wake tag consistency** (`game.rs`, tests only unless a bug shows):
   - Add a test over seeds 1..20. In each seed, play the `sign_policy` script. For every legal `move`, `climb` and `flank` that carries `[wakes ...]`, clone the game, apply that action, and compare. The set of enemies that woke must equal the set named in the tag.
   - Do the same for every action with no tag: no enemy in sight wakes.
   - If the test fails, fix `wake_note` (around `game.rs:1804`) or `refresh`. Report the cause in the commit message.
   - Also write down for p4's case, in a code comment on the test, why the move to distance 4 gave no wake event.
3. **Aim warning** (`legal_actions_text` in headless or the action description in core):
   - When a `play aim` or `play brace`-like card leaves fewer AP than the cost of an `attack` or `jab`, and the card says "next attack", append `[AP after this card: N; attack costs M]`. Use real values from the game rules.
   - Show it only for `aim` and other cards that need a later attack. Do not show it for `brace`.
4. **`go` error reasons** (`game.rs`, `go` handling):
   - Replace "no known free path" with the real reason when it is known: the target is rock, a unit stands on it, the target is not known on the map, or a ridge blocks the route. Keep the old text when no reason fits.
   - Keep error messages short: one sentence, at most 25 words.
5. **SIGNS and ENEMIES text** (`game.rs`: SIGNS builder, ENEMIES line):
   - Do not print a sign for an enemy that is in sight.
   - The ENEMIES line says `k remain: n in sight, m out of sight` when both numbers are above 0. Keep the old text when n is 0.
6. **Turn-order line** (`game.rs`: the order text):
   - Change `(done: ...)` to `(acted: ...; still to act: ...)`. List only squad and enemy units by label. Keep the order the same. Print nothing if the lists are empty.
7. **Return hint** (`game/headless/src/main.rs` or `game.rs`):
   - When kills are 3 of 3 and the squad has not extracted, add one line to LEGAL ACTIONS: `RETURN: nearest landing hex (x, y); send one call: go x y; go x y; go x y`. Use the real nearest hex for each unit.
8. **Docs:** only the in-game rules text, the MCP instruction text and `game/render/README.md` if the render output changes. Do not edit `docs/DESIGN.md`. Keep all new fixed text free of "Blightling a" followed by a letter (fog tests check this).

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- Headless tests the builder must add:
  - `go 0 5; end_turn` where the `go` uses all AP: the batch stops before `end_turn`. The text contains `BATCH STOPPED after 1 of 2` and names the new active unit. The next unit keeps all AP.
  - `play brace; end_turn` for a unit that has 1 AP after the card: the batch stops before `end_turn`. The same holds for the p3 case (log lines 40–41).
  - `go ...; play aim` after a turn change: the batch stops before `play aim`.
  - `go a; go b; go c` for three units still runs all three and gives no stop for the turn change.
  - `attack 5; attack 5; attack 5` across a turn change still runs all three (when no other stop reason applies).
  - A batch with no turn change and `end_turn` last (for example `play jab 5; end_turn` with AP left) still runs both.
  - The slice 4 tests for batches (three `go`, wake stop, rejected action, seven actions, action limit) still pass.
- Core tests the builder must add:
  - The wake tag test of task 2 for seeds 1..20.
  - `play aim` with 1 AP left after the card carries the AP warning. With 2 AP left it has none. `play brace` never has it.
  - The `go` errors for rock target, unit on target and unknown hex each give a different reason text.
  - SIGNS has no line for an enemy in sight. SIGNS still lists an enemy out of sight.
  - The ENEMIES line shows `n in sight, m out of sight` when both are above 0.
  - The turn-order line lists `still to act` with the right units in a 3-unit state.
  - The RETURN line appears at 3 of 3 kills. It names a landing hex for the active unit. It does not appear before 3 kills.
- Existing tests that check the old texts (`(done:`, "5 remain", "no known free path") are updated to the new texts.
- Measured numbers to report in the commit message:
  1. The number of seeds (1..20) in which the wake tag test finds a mismatch before any fix.
  2. For the `sign_policy` script with batching, the number of `act` calls until the first kill. Report min, median and max.
  3. The `go` error text length in characters, before and after task 4, for the rock case.

## Out of scope
- Any change to hit chance, damage, HP, AP, deck contents, card effects, spawn, flank, ridge bonus or range. Wait for a finished game first.
- Changes to the discard rule or to the dormant rule.
- A squad-wide `go` command, auto end of turn, a `discard` action, unit prefixes in batch actions, and a batch longer than 6.
- A path preview for `go`, enemy reach display, hidden enemy HP display, a coordinate ruler, enemy names.
- Use for minerals, healing, extract confirmation, mutation, levels, an apex monster, other threats.
- Changes to `SENSE_RANGE`, `ALERT_RANGE`, `VISION_RANGE` or `MAP_RADIUS`.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`, new sprites, sound, menus, save games.
