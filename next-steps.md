# Next step: Blightlings get 12 HP and deal 3 damage

## Why
- **I found no engine bugs this cycle.** I checked the report claims against the four session logs.
  - **Rejections:** both rejected actions were correct and had clear reasons. p2 line 7 was a second jab with 0 AP, sent as a parallel call. p4 line 2 was `play aim` with no aim card in hand, a deliberate test.
  - **The cycle 12 AI step works.** Two enemies stepped and then attacked, and both steps improved the attack:
    - p1 line 20: c moved along the ridge to (-1, -2), then attacked Cog at 90% with height +15. p1 says THREATS predicted exactly this.
    - p4 line 18: b moved to (0, 2), then attacked Brask at 95% with flank +20 from c.
  - **The other 7 enemy attacks were made from where the enemy already stood.** All 7 ended with "1 AP unused, lost": p1 line 34, p2 lines 11, 16, 19 and 28, p3 line 25 and p4 line 27. In each case the enemy was already next to a target.
  - **Unsupported claims:**
    - p2 says "c will move to (0, 2), then attack Cog" happened. In p2's log, c never moves. Brask flanked onto (0, 2) at line 17, and c then attacked Brask from where it stood (line 19). The prediction was probably correct for the state at that moment, and the squad's move changed it.
    - p4 says c attacked Brask at 90% with height +15. c never attacked in p4's log; it died in round 2 (line 19).
    - p2 says the squad took 4 damage. The log shows 6: Cog lost 4 HP and Brask lost 2.
    - None of these points to a bug.
  - **p1: Brask "stuck" in round 4 (line 34, 3 AP unused).** Units cannot move through other units, and flank needs a free path, so this is plausibly a correct block by allies and terrain. The log has no state, so I cannot check the map. Not a bug.
  - **The other report items are wording or UI, not bugs:** "rubble" vs "scrub", AP 0/3 shown for units that are waiting, and no warning before the hand is discarded.
- **Every report says the game is far too easy, and the logs agree.**
  - The squad won all 4 fights: in round 5 (p1) and round 4 (p2, p3, p4). No squad unit died, and none went below 6 HP.
  - Enemies attacked only 9 times in 4 sessions (p1 2, p2 4, p3 1, p4 2), with 8 hits. Damage taken was 4, 6, 2 and 4, so 16 in total out of 120 squad HP.
  - This is the second cycle in a row with no squad death. Last cycle had 18 attacks and 30 damage, also with no death.
  - p3: "the outcome was never in doubt after round 1."
- **The AI change from last cycle has now been measured, and it did not fix this.**
  - The cause is the stats, not the targeting.
  - A Blightling (8 HP) dies to three 3-damage hits. With flank (+20) and aim (+20), squad attacks land at 70–95%, so most enemies die within about one round of reaching the squad, and the squad acts first on them.
  - Enemy hits do only 2 damage against 10 HP mechs.
  - Last cycle's step deferred "Blightling HP and damage" tuning until the AI was measured. That is now done.
- **Why both values in one step:** each one alone is too small. +50% damage on 9 attacks is still only about 6 damage per session. More HP alone gives more attacks, but each still does 2 damage.
  - With 12 HP, a Blightling needs 4 squad hits (or 3 hits plus jabs), so it gets about one more turn of attacks.
  - With 3 damage, a mech (10 HP) falls after 4 hits instead of 5.
  - Both are values on one enemy type, and nothing else changes, so the effect is still easy to read next cycle.
- **This fits the design.** Pillar 2 says the squad starts too weak. MVP 1 needs a fight in which hit chance, brace and positioning matter. Today brace is rarely worth a card (p3, p4) because enemy hits barely matter.

## Tasks
1. **`game/core/src/game.rs`, constants:**
   - Add `pub const ENEMY_MAX_HP: u32 = 12;` next to `ENEMY_DAMAGE`, with a short doc comment.
   - Change `ENEMY_DAMAGE` from 2 to 3.
   - In `Game::new`, build the enemy `Stats` with `max_hp: Self::ENEMY_MAX_HP` instead of the literal `8`.
   - Change no other value.
2. **Doc comments and examples:** update every doc comment and example string in `game.rs` and `ai.rs` that gives a Blightling's HP as `/8` or its damage as 2. One example is the `strike_description` doc example `HP 8/8` (around `game.rs:1081`).
3. **Update existing tests**, only where the expected value comes from these two constants:
   - Blightling HP strings: `HP 8/8` → `HP 12/12`, and `HP x/8` → the new value out of 12.
   - Enemy damage strings: `2 damage` → `3 damage` in THREATS lines and enemy attack events.
   - The squad HP after an enemy hit, for example `Ada HP 8/10` → `Ada HP 7/10`, and `Brask HP 2/10` (from 4) → `Brask HP 1/10`.
   - The UNITS check `"  damage 2  range 1"` → `"  damage 3  range 1"`.
   - **If a test needs an enemy to die or survive after a set number of hits** (for example a kill from full HP): keep what it checks, and change only the setup (`test_set_hp`, `test_damage`) so it still holds.
   - Do not change hit chances, rolls, targets, AP values or event order.
   - List every changed test in your report.
4. **`game/headless/src/main.rs`:** if any instruction or tool text gives Blightling HP or damage, update it. (I found none.) Do not rename any tool.

## Acceptance criteria
- `cargo build`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
- **New test `game::blightling_stats`** (seed 1, fresh `Game::new(1)`):
  - For ids 4, 5 and 6, `stats(e).max_hp == Game::ENEMY_MAX_HP == 12`, `stats(e).damage == Game::ENEMY_DAMAGE == 3`, and HP is 12.
  - Each enemy's UNITS line in `render_text()` contains `HP 12/12` and `  damage 3  range 1`.
  - `snapshot()` reports `max_hp` 12 and `damage` 3 for each enemy.
  - Squad units are unchanged: `max_hp` 10, damage 3.
- **New test `game::blightling_takes_four_attacks`:**
  - Setup: a Blightling at full HP next to the active squad unit, forced roll 0. Give the attacker AP between attacks with the existing test helpers.
  - The first three attacks leave it at `HP 9/12`, `HP 6/12` and `HP 3/12`, and it is still alive.
  - The fourth attack logs `HP 0/12` and then `Blightling … is destroyed.`
- **New test `ai::enemy_hit_deals_three_damage`:**
  - Setup: seed 1, `test_clear_map()`, an enemy next to a full-HP squad unit, forced roll 0.
  - Before the enemy turn, THREATS ends with `, 3 damage.` for that enemy (or has `3 damage;` before "also in range").
  - The enemy attack event contains `HIT for 3 damage. <Name> HP 7/10.`
- **Unchanged tests:**
  - All AI target and step tests keep their targets, move hexes, hit chances and event order. Only the HP and damage numbers change.
  - `defeat_when_all_squad_dead` (seeds 1, 2, 3, 7, 42), `victory_when_all_enemies_dead`, the spawn, `SEED_7_MAP`, flank, mine, climb, discard, shuffle and replay determinism tests pass.
  - The headless tests pass, including `tools_mention_threats` and the `"\nHIT CHANCE: base 75; "` check.
- **Reproducibility:** the opening events of `Game::new(s)` are unchanged for seeds 1, 2, 3, 7 and 42. These are the spawns, enemy moves and draws up to the first squad turn. The RNG call order does not change.

## Out of scope
- **Other value changes:** squad HP and damage, AP, speed, range, enemy count, spawn distance or positions, hit-chance modifiers, `MIN_HIT`/`MAX_HIT`, card values, deck contents, `HAND_SIZE`, the discard rule.
- **AI changes of any kind:** targeting, stepping, pathing, retreat, focus fire, using the spare AP.
- **Movement rules**, for example moving or flanking through allies (p1's Brask block).
- **UI and wording items from the reports:**
  - "rubble" vs "scrub" wording.
  - The AP shown for units that are waiting.
  - A discard warning before end_turn.
  - Total enemy HP.
  - The jab vs attack damage-per-AP hint.
  - Showing which unit gives a flank.
  - An "acts before you" note.
- **Minerals:** any use for them (MVP 3).
- **Metrics:** adding damage taken or materials to the `game_over` log record or to metrics.
- **Harness and tools:** changes to the harness crate, `harness.toml` or `tools/`, and renaming the MCP tools `observe`, `actions`, `act` or `log`.
- **Content:** new actions, cards, terrain, enemy types.
- **Anything from MVP 2 or later.** Changes to `docs/DESIGN.md`.
