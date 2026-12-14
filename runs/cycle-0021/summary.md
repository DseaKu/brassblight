# Cycle 0021

## Build
Passed the gate. Game changed: true.

I finished Slice 5 and did not commit. The gate passes: `cargo build`, `cargo clippy -D warnings` and `cargo test --workspace` (169 core tests and 34 headless tests). I changed only `game/core/src/game.rs`, `game/core/src/cards.rs` and `game/headless/src/main.rs`.

**What I changed**
1. **Batch safety:** a batch now stops before `end_turn` or `play ...` when the active unit changed by itself since the last action. The stop text is `BATCH STOPPED after N of M: the turn of Ada ended; Cog is now active. Not run: ...`. `go`, `move`, `attack` and the other actions still run.
   - **Deviation from the step:** an explicit `end_turn` passes the turn on purpose, so the next action is not stopped. The slice 4 tests use `end_turn; end_turn; ...`, and without this rule they fail.
   - The `act` description and the MCP instructions now contain the required sentence about the turn ending at 0 AP.
2. **Wake tag:** the new test found the p4 bug. The tag and the wake always agreed. But `wake` logged no event when the step took the enemy out of sight, because the new hex sees less than the old hex.
   - **Fix:** `refresh` now logs the wake when the enemy was in sight before the step. The event then ends with `; it is now out of sight`.
   - `batch_stop_reason` and the `go` stop now also report this wake. The test has a code comment that explains the cause.
3. **Aim warning:** `play aim` gets `[AP after this card: N; attack costs 2]` when the AP after the card are fewer than the attack cost. `play brace` never gets it.
4. **`go` errors:** the error now gives the real reason when one is known: units in sight, ridges, hexes not seen yet, or rock. Otherwise the old text stays.
5. **SIGNS and ENEMIES:** SIGNS already skipped enemies in sight, so I only added a test. The ENEMIES line now shows `5 remain: 1 in sight, 4 out of sight` when both numbers are above 0.
6. **Turn order:** the line now ends with `(acted: ...; still to act: ...)`.
7. **RETURN line:** after 3 kills, a new `Game::return_hint` adds a RETURN line to LEGAL ACTIONS.
   - **Deviation from the step:** a unit that reaches its landing hex with AP left gets `go q r; extract`, and a unit already on L gets `extract`. With only `go`, the next `go` in the batch runs for the same unit and moves it away again.
8. **Old tests:** I changed the tests that checked `(done:`, `6 remain (` and "no known free path" to the new texts.

**Tests I added**
- **Headless:**
  - A 3-step `go; end_turn` stops before `end_turn`, and Cog keeps 3/3 AP.
  - `play brace; end_turn` with 1 AP before the card stops (the p3 case).
  - `play brace; end_turn` with 3 AP runs both actions.
  - `go; play aim; end_turn` stops before `play aim`.
  - Three `go`s for three units run with no stop.
  - `attack N; attack N; attack N` runs across a turn change. All three ran in seeds 14, 18, 20 and 21.
  - The texts contain the new sentence.
- **Core:**
  - The wake-tag test over seeds 1..20 (4267 steps).
  - The seed 13 case of a wake out of sight.
  - The aim warning, the `go` error reasons, SIGNS, the ENEMIES line, the turn order with 3 units, and the RETURN line (it ends in a VICTORY).
  - A measurement test for number 2.

**Measured numbers for the commit message**
1. The wake-tag test found mismatches in **11 of 20 seeds** before the fix, and in 0 after it. All 11 were a missing wake event, not a wrong tag.
2. `act` calls until the first kill: **min 11, median 15, max 33**, in 15 of 20 seeds. These are the same as in slice 4, because `sign_policy` never sends `end_turn` or `play` after a turn change.
3. The `go` error for the rock wall: **106 characters before, 73 after**.

**What I could not do**
- No headless test checks the RETURN line in the LEGAL ACTIONS text. Headless cannot make kills without core test helpers. The core test checks `return_hint`, and `legal_actions_text` only adds its line.
- The new turn-order text is longer, because "still to act" repeats the units of the main list. This is what the step asks for.
- No new entity type was added, so `assets/manifest.toml` is unchanged. The render output is also unchanged, so `game/render/README.md` is unchanged.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 313,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 19,
  "rejected_actions": 13,
  "sessions": 4
}
```

## Next step
Next step: Slice 6: far sign after the first kill, blight death warning, landing hexes, minerals text

See next-steps.md.
