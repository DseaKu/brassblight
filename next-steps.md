# Next step: Enemies use their spare AP to step to a better attack, and THREATS shows the step

## Why
- **I found no engine bugs this cycle.** I checked the report claims against the four session logs.
  - **Rejections:** all 3 rejected actions were correct and had clear reasons: p2 line 14 (dead target), p4 line 12 (1 AP for an attack) and p4 line 25 (no jab in hand).
  - **"Enemies get the flank bonus, is that a bug?" (p1, p2):** not a bug. `Game::hit_chance` (`game.rs:688–706`) applies the same rules to both sides, as settled two cycles ago. The text causes the confusion, though. RULES says "flank = 1 AP, squad only", and the HIT CHANCE line never says that its modifiers also apply to enemy attacks. Three of four reports misread this: p1 and p2 on flank, and p3 thought cover should apply to a Blightling standing on scrub. Cover only counts the target's hex (`game.rs:692`).
  - **p4 "enemies only attacked twice":** the log shows 3 attacks (p4 lines 20, 27, 30). This is a minor miscount.
  - **The cycle 11 rule works.** p3 and p4 both saw an enemy change target after brace. p4 line 30: c attacks Ada at 75% after Cog braced. THREATS and the attacks agree in every case I checked.
- **The game is still too easy after the AI change.**
  - Enemies attacked 18 times (p1 6, p2 3, p3 6, p4 3), up from 14 last cycle, and 16 attacks hit.
  - Damage taken was 8, 6, 12 and 4, so 30 in total, up from 22.
  - Still no squad unit died. p1, p2 and p4 won in round 4. p3 stopped in round 5 with Blightling b at 2 HP.
  - Every report calls enemy turns passive or the fight too easy. p4: "Enemy turns are nearly passive." p2: "the enemy turns were mostly walking and one attack each".
- **Enemies waste AP on almost every attack.**
  - Blightlings have 3 AP and an attack costs 2. 16 of the 18 enemy attacks ended with "AP left: 1" and then "(1 AP unused, lost)".
  - Only p1 lines 8 and 21 used all 3 AP, as one step and then an attack.
  - In those two cases, the step went to the lowest-`Hex` goal of `first_step_toward` (`ai.rs:79–98`). So the target after a step is luck, not choice.
  - An enemy next to a braced unit or a unit in cover never steps 1 hex to a better target, even with the AP to do it.
- **THREATS cannot predict a step followed by an attack.** Before p1 lines 8 and 21, `threats_text` could only print "no squad unit in range 1; it walks toward the nearest squad unit" (`game.rs:1310–1314`), but both enemies then attacked.
- **This fits the design.** Pillar 4 says "every step is tactical". Enemies would now use the hit chance rules with their movement too: they step away from brace and cover, and toward flanks and ridges. The change uses AP the enemies already have and changes no values. THREATS keeps using the same function as the enemy turn, so the prediction stays correct by construction.
- **Value tuning stays out of scope** (Blightling HP and damage, aim, brace, jab). We change one thing per cycle and measure this AI change first.

## Tasks
1. **`game/core/src/game.rs`, hit chance from a hex:**
   - Add `pub(crate) fn hit_chance_from(&self, attacker: Entity, from: Hex, target: Entity) -> HitChance`. It works like `hit_chance`, but the attacker stands at `from`. This hex is used for distance and height.
   - Flank still excludes the attacker itself and the target.
   - `hit_chance(a, t)` becomes `hit_chance_from(a, self.pos(a), t)`. No other behaviour changes.
2. **`game/core/src/ai.rs`, the attack plan:**
   - Add `pub(crate) struct AttackPlan { pub move_to: Option<Hex>, pub target: Entity }` and `pub(crate) fn plan_attack(game: &Game, me: Entity, ap: u32) -> Option<AttackPlan>`.
   - If `ap < Action::ATTACK_AP`, return `None`.
   - **Candidate hexes:**
     - The current hex always counts, with 0 steps.
     - If `ap >= Action::ATTACK_AP + Action::MOVE_AP`, each neighbour also counts, with 1 step, if it is on the map, passable, not occupied by a living unit, and **not a climb**. A climb is a ridge hex while the enemy is not on a ridge. Moves along or down a ridge are allowed.
   - **Choice:** for every candidate hex `h` and every living foe `f` with `in_reach(h.distance(pos f), range)`, use the key `(Reverse(hit_chance_from(me, h, f).chance), hp(f), steps, id(f), h)`. The minimum key wins. So the enemy steps only for a higher final (clamped) chance, or for the same chance on a lower-HP unit. A lower id alone never causes a step.
   - Return `None` if no candidate has a foe in reach.
   - `attack_target(game, me)` stays, with the same result as today (the best target from the current hex). Implement it with the same key and only the current hex.
3. **`ai.rs`, `choose_action`:**
   - If `plan_attack(game, me, ap)` returns a plan with `move_to: Some(h)`, return `Action::Move { to: h }`.
   - If it returns a plan with `move_to: None`, return `Action::Attack { target }`.
   - Otherwise, keep the current pathing and end-turn logic unchanged.
   - After the move the enemy has 2 AP, so the next call attacks the planned target from the new hex.
4. **`ai.rs`, module doc:**
   - Rewrite rule 1 to describe the plan: the candidate hexes, the key, staying on ties, and no climb.
   - Change the sentence "Enemies do not seek high ground on purpose" to say that they take a 1-hex step along or down a ridge when it gives a better attack, but never climb for one.
5. **`game.rs`, THREATS:**
   - Add `move_to: Option<Hex>` to `Threat`.
   - In `threats()`, call `ai::plan_attack(self, enemy, self.stats(enemy).max_ap)`. The enemy has full AP on its next turn.
   - `target` comes from the plan. `in_range` lists the squad units in range of the **attack hex** (`move_to` or the current hex), sorted by id, with `hit_chance_from` from that hex.
   - **Text:** with a step, the line is `  {label} at {pos}: will move to {hex}, then attack {target}: {hit}, {dmg} damage[; also in range: …].` Without a step, the line is unchanged. The "no squad unit in range …" line is unchanged.
   - **JSON:** add `move_to` to `ThreatView`. It is a `Hex` (the same serialization as a unit's `pos`) or `null`.
   - **Header:** change it to `THREATS (each enemy's attack on its next turn if no unit moves first; an enemy attacks the squad unit in its range with the highest hit chance, tie: lowest HP, then lowest id; with AP for both, it first moves 1 hex (never a climb) when that gives a higher hit chance, or the same chance on a lower-HP unit; enemy move = {MOVE_AP} AP, enemy attack = {ATTACK_AP} AP)`. Build it from the constants.
6. **`game.rs`, `hit_chance_rules`:** change the end `clamped to {MIN_HIT}..{MAX_HIT}.` to `clamped to {MIN_HIT}..{MAX_HIT}; the same rules apply to enemy attacks on the squad (enemies flank for each other too).` Leave the rest of the line and the RULES line unchanged.
7. **Update existing tests**, only these:
   - The `THREATS_HEADER` constant.
   - The `threats_single_target` assertion that the header ends with `enemy attack = 2 AP)`. It still holds; keep it.
   - The exact HIT CHANCE string in the render test (around `game.rs:3073`).
   - `threats_best_chance_then_lowest_hp`, as described in the acceptance criteria.
8. **`game/headless/src/main.rs`:** if any instruction or tool text states the enemy turn or target rule, update it. Do not rename any tool.

## Acceptance criteria
- `cargo build`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
- **These tests pass with their expected values unchanged:**
  - `enemy_ai_attacks_lowest_hp_adjacent` (b still stays at (1, -1) and ends with "1 AP unused, lost") and `ai_attack_target_unchanged`.
  - `enemy_attack_uses_hit_chance`, `enemy_attack_shows_height` (b still stays below the ridge), `enemy_ai_prefers_best_hit_chance`, `enemy_ai_steps_then_attacks` and `enemy_range_one_still_walks`.
  - `threats_single_target` (only the header constant changes) and `threat_matches_enemy_attack`.
  - All climb, pathing, flank, mine, discard, shuffle, spawn, `SEED_7_MAP` and replay determinism tests.
  - By my calculation, no candidate step in these setups beats staying.
- **If any other existing test fails because an enemy now steps:**
  - Do not change its expected values.
  - Change only the setup so that no step is better, for example by placing a rock on the step hex.
  - Add an assert that guards the setup (for example `plan_attack(...).move_to == None`).
  - List every such change in your report.
- **`threats_best_chance_then_lowest_hp`:**
  - The base part and the part after `test_set_hp(2, 4)` stay unchanged. In the base, b stays because Ada at 95% and HP 10 ties with Brask at 95% and HP 10.
  - In the brace part, a's line is unchanged: `… will attack Brask [2]: 75% to hit (base 75), 2 damage; also in range: Ada [1] 75% to hit (base 75, flank +20, brace -20).`
  - b's line is now exactly `  Blightling b [5] at (1, 1): will move to (2, 1), then attack Brask [2]: 95% to hit (base 75, flank +20), 2 damage.` a at (2, 0) flanks Brask at (3, 0), and Brask has 4 HP.
  - In JSON, b has `target` 2, `move_to` (2, 1), and `in_range` holds only unit 2, with `flank` 20.
  - Move the brace JSON check to a: `threat_json(&g, 4)["in_range"][0]["hit_chance"]["brace"] == BRACE_MODIFIER`.
- **All new tests use the same setup:** seed 1, `test_clear_map()`, Blightling a moved to (0, -5), Ada at (0, 0), Brask at (1, 0), Cog at (0, 1), forced roll 0. Each test first asserts the hit chances it relies on.
- **New test `ai::enemy_ai_steps_to_better_target`:**
  - Setup: b at (2, -1), next to Brask only. (1, 0) is set to `Terrain::Scrub`.
  - `plan_attack(&g, b, 3)` returns `move_to: Some((1, -1))` with target Ada.
  - `plan_attack(&g, b, 2)` returns `move_to: None` with target Brask.
  - Before Ada's end_turn, b's THREATS line is exactly `  Blightling b [5] at (2, -1): will move to (1, -1), then attack Ada [1]: 75% to hit (base 75), 2 damage; also in range: Brask [2] 50% to hit (base 75, cover -25).` JSON `move_to` is (1, -1) and `target` is 1.
  - After Ada and Cog end their turns, the events are in this order:
    - `Blightling b moves to (1, -1). AP left: 2.`
    - `Blightling b attacks Ada [1]: 75% to hit (base 75), roll 0, HIT for 2 damage. Ada HP 8/10. AP left: 0.`
    - `Blightling b ends the turn (all AP used).`
- **New test `ai::enemy_ai_moves_only_for_better_odds_or_lower_hp`:**
  - Setup: b at (2, -1), all plain.
  - With Ada at HP 10, b stays and attacks Brask at 75%. A lower id alone never causes a step. The turn ends with `(1 AP unused, lost)`.
  - With `test_set_hp(1, 4)`, b moves to (1, -1) and attacks Ada at 75%.
- **New test `ai::enemy_ai_never_climbs_for_an_attack`:**
  - Setup: b at (2, -1), Brask on scrub, (1, -1) set to `Terrain::Ridge`.
  - The plan has `move_to: None`, and b attacks Brask at 50% from (2, -1).
- **New test `ai::enemy_ai_steps_along_ridge_for_height`:**
  - Setup: b at (2, -2). Both (2, -2) and (2, -1) are `Terrain::Ridge`.
  - `first_step_toward` from (2, -2) returns (1, -1). This is the old target, so the new rule must differ.
  - b moves to (2, -1) and attacks Brask with `90% to hit (base 75, height +15)`.
  - The THREATS line before the turn is `  Blightling b [5] at (2, -2): will move to (2, -1), then attack Brask [2]: 90% to hit (base 75, height +15), 2 damage.`
- **THREATS stays consistent:** in every new test, the THREATS `move_to` and `target` match what the enemy then does.
- **HIT CHANCE text:** the render test asserts the new ending exactly. The headless check `"\nHIT CHANCE: base 75; "` still passes.
- **Headless:** the existing tests pass, including `tools_mention_threats`.

## Out of scope
- **Value changes:** HP, damage, AP, speed, range, hit-chance modifiers, `MIN_HIT`/`MAX_HIT`, card values, deck contents, `HAND_SIZE`, the discard rule.
- **Other AI changes:**
  - Lookahead of more than 1 step.
  - Climb then attack.
  - Moving after an attack (retreat).
  - Coordination or focus fire between enemies, and planning around another enemy's move.
  - Changes to pathing when no attack is possible this turn (`first_step_toward` is unchanged).
- **Other THREATS changes:** the "no squad unit in range …" line, and any multi-enemy simulation in THREATS.
- **UI items from the reports:** brace duration display, a "destroyed" note in UNITS, turn-order or round-start hints, discard warnings, a draw-pile display, mineral use, and changes to the RULES line or to card and action descriptions (except Task 6).
- **Content:** new actions, cards, terrain, enemy types, line of sight.
- **Harness and tools:** changes to the harness crate, metrics, call limits, `harness.toml` or `tools/`, and renaming the MCP tools `observe`, `actions`, `act` or `log`.
- **Anything from MVP 2 or later.** Changes to `docs/DESIGN.md`.
