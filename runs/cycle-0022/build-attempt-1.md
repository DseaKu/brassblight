Slice 6 is built and the gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` (core 181, headless 36, others unchanged). I did not run `cargo fmt`.

**What changed** (only `game/core/src/{vision.rs,game.rs,lib.rs}` and `game/headless/src/main.rs`):
1. **Far sign:** added `FAR_BANDS` and `vision::far_band`. `SENSE_RANGE` and `distance_band` are unchanged.
   - After the first kill, when no normal sign shows and an enemy is hidden, a `FAR SIGN: Cog [3] senses a trace to the W, 7-9 hexes away` line appears after SIGNS. Ties go to the lowest unit id, then the lowest enemy id.
   - The JSON state has `far_sign`, null when there is none. The `signs` field is unchanged.
   - The required sentence is in the SENSING rules and the MCP instructions.
2. **Blight warning:** `BLIGHT WARNING: …` lines under ENEMIES and a `blight_warnings` JSON list. Each entry has unit, hp, death_round and arrival_round, plus two extra fields: `turns` and `known_path`.
   - The first burn round comes from the current blight level and the constants. A unit that is active or has already acted counts from the next round.
   - Arrival uses the `go` path rule, the unit's AP this turn and then full AP per turn. With no known path it falls back to hex distance and prints "at least".
3. **LANDING ZONE line** under the map. It lists all 12 real landing hexes and any unit in sight standing on one. The render output did not change, so `game/render/README.md` is untouched.
4. **Aim with no target:** `play aim` gets `[no target in range now: aim ends with this turn]` when no enemy in sight (awake or dormant) is in range. The AP warning wins, so there is one note at most.
5. **Discard in the `act` result:** the line was already in the EVENTS section after RESULT, so I only added the test. The HAND NOTE gets the keep sentence only when `hand_fate(Action::ATTACK_AP - 1)` would keep the cards.
6. **Minerals:** the minerals line now reads "kept if the squad extracts: they go to the ship (not used in this fight)". Outcome texts add `Minerals carried home: N` (Victory, Retreat) or `Minerals lost: N` (Defeat). The headless `game_over` log entry has a `minerals` field.

**Tests added:** every core and headless test in the acceptance list, plus `far_band_edges` in `vision.rs`. I updated 8 old tests: 7 for the new minerals and outcome texts, and one where the rules text now legitimately contains "7-9".

**Measured numbers** (`cargo test slice6 -- --nocapture`):
1. The far sign shows right after the first kill in **9 of 20** seeds (`sign_policy`). 5 seeds had no kill by round 30.
2. Rounds from the first kill to the first sight of an enemy not seen before the kill, within 20 rounds:
   - with a walk toward the far sign: (min, median, max) **(1, 2, 4)**, found in **6 seeds**;
   - without it: **(1, 1, 1)**, found in **2 seeds**.

   I first counted any enemy in sight, but enemies the squad was already fighting made almost every value 0. So I only count enemies not seen before the kill.
3. **2 BLIGHT WARNING lines** up to round 18 (rounds 17 and 18). The script leaves Ada alone 10 hexes out with 5 HP while Brask and Cog extract in round 1.

**Where I went beyond the letter of the step:**
- **Warning condition:** the warning shows when the arrival round is the same as or later than the death round, not only later. A unit dies at the start of its turn in the death round, so arriving in that round is already too late. The round-17 line in number 3 is this case.
- **Arrival with 0 AP left:** a unit that reaches the landing zone with no AP left can only extract next turn, and the arrival round does not count that extra turn.
- **No round setter existed:** the round-16 test needed a new test-only helper, `test_set_round`.