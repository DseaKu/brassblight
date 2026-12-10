# Next step: Hit chance with cover and flanking, plus visible opening events and reasons for rejected actions

## Why
- **The "skipped" round-1 turn of Blightling a is not a game bug, but the player never sees that turn.** All 4 reports say Blightling a "skipped its round-1 turn silently". The logs disagree. The `start` entry (line 1) of every session log shows that Blightling a took its round-1 turn and moved 3 hexes. In p1 it moved to (3, -2), in p2 to (-2, 2), in p3 to (2, -1) and in p4 to (1, -1). These events happen inside `Game::new`, before the player's first call. `observe` shows no events, and `act` only shows events from the current action. The only way to see the opening events is the `log` tool, and no player found them. This is a real visibility bug: the design requires that "agents must see everything that a human can see".
- **Rejected actions give no reason.** All 8 rejections in this cycle return the same text, `'<action>' is not a legal action now`:
  - p1 log line 4, p4 line 3 and p3 line 15: attack with 1 AP.
  - p1 line 6 (`move 9 9`) and p2 line 13 (`move 5 5`): off-map or non-adjacent moves.
  - p4 line 4: move to an occupied hex.
  - p2 line 12: attack on a target that is not adjacent.

  p1 wrote that the attack was "not offered … and the rule is not stated anywhere". p1, p3 and p4 were all confused about attacks that were missing with 1 AP. The attack rules (2 AP, adjacent targets only) appear only indirectly in the `actions` list.
- **Claims checked against the logs. They are correct behaviour; only the explanation is missing:**
  - p4 said Blightling b "ignored an attack" in round 1. Log line 9 shows that it moved twice to (1, 1), which is next to Brask, and then had 1 AP left. An attack needs 2 AP, so it could not attack.
  - The same holds for p1's Blightling c in round 1 (log line 11).
  - p3 saw Blightling a end its turn with "1 AP unused" after an attack. That follows the rules: enemies also pay 2 AP per attack.
- **MVP 1 is not finished.** Hit chance and cards are still missing. The last step named hit chance as the next step. Every attack always hits right now, and p2 and p4 point this out ("flat 3 damage with no roll", "no terrain effects … affect combat"). Scrub has no effect at all (p2). The design (§3.3) says that cover and flanking change the hit chance. This step makes scrub useful as cover and makes positioning matter, which p4 named as the most interesting decision.
- **Balance and metrics, as context only.**
  - p2, p3 and p4 won in rounds 3, 4 and 5 with no squad losses. p1 reached the call limit in round 4 with 2 of 3 enemies dead. There were 8 rejections in 112 actions and no crashes.
  - Players call the game "too easy" and "repetitive". This step does not tune the stats; hit chance changes the pace first. The leftover 1 AP that players complain about is a task for the later card step.

## Tasks
1. **Show recent events in `observe`** (`game/headless/src/main.rs`):
   - Before the state text, add a section `RECENT EVENTS (last 15; use the log tool for more)`. It lists the last 15 events in the same `[round N] text` format that `act` uses.
   - On the first `observe` of a session, this shows the landing text and Blightling a's opening turn.
   - Update the `observe` tool description so it mentions the recent events.
2. **Rules line** (`game.rs` `render_text`):
   - Replace the single `Rule:` line with one `RULES:` line:
     `RULES: move = 1 AP to an adjacent passable free hex; attack = 2 AP, adjacent enemy only, hit chance applies; unused AP is lost at the end of a turn.`
   - Keep the `Goal:` line.
3. **Reasons for rejected actions** (`game.rs`, in `act` when the action is not legal):
   - The error is `'<action>' is not a legal action now: <reason>. Call the actions tool for the list.`
   - Add a private helper `illegal_reason(&self, &Action) -> String` that checks in this order:
     - Move:
       - `<name> has 0 AP, a move needs 1`
       - `(q, r) is off the map`
       - `(q, r) is not adjacent to <name> at (q, r) (distance d)`
       - `(q, r) is rock`
       - `(q, r) is occupied by <unit name>`
     - Attack:
       - `no living unit has id N`
       - `<target> is on your side`
       - `<name> has N AP, an attack needs 2`
       - `<target> is not adjacent (distance d)`
   - Keep the `The game is over: …` error unchanged.
4. **Hit chance** (`game.rs`; add a public `hit_chance(attacker, target) -> HitChance` that the AI and the UI can both use):
   - Use named constants:
     - `BASE_HIT = 75`
     - `COVER_SCRUB = -25`: the target stands on scrub.
     - `FLANK_BONUS = +20`: at least one other living unit of the attacker's faction is adjacent to the target.
   - Clamp the result to 5..=95.
   - `HitChance` has the fields `chance`, `base`, `cover` and `flank`.
   - Distance and height do not apply yet. Attacks are adjacent-only, and the map has no height.
5. **Roll** (`apply`, `Action::Attack`):
   - Draw one roll from the seeded `self.rng` with `Rng::percent()`. Check its range in `rng.rs`; with a 0..=99 roll, it is a hit when `roll < chance`.
   - The attack costs 2 AP whether it hits or misses.
   - Event text:
     - Hit: `Ada attacks Blightling a [4]: 75% to hit, roll 42, HIT for 3 damage. Blightling a HP 5/8. AP left: 1.`
     - Miss: `… roll 88, MISS. AP left: 1.`
   - Remove `#[allow(dead_code)]` from `rng`.
6. **UI for hit chance:**
   - The attack description in `legal_actions` becomes
     `Attack Blightling a [4] at (q, r), HP 8/8, 3 damage, 55% to hit (base 75, cover -25, flank +20).`
     List only the modifiers that are not zero.
   - Add `hit_chance: Option<u32>` to `ActionInfo`. It is `None` for moves and `end_turn`.
   - The legend says that scrub gives cover: `" scrub (cover: -25% to hit a unit on it)`.
7. **Enemy AI** (`ai.rs`):
   - Enemies use the same hit-chance rules and the same roll.
   - The targeting rule stays as it is: lowest HP, and on a tie the lowest id.
   - Do not add other AI changes.
8. **Fixing tests with randomness:**
   - Add a test-only way to force the next rolls, for example `#[cfg(test)] fn test_force_rolls(&mut self, rolls: &[u32])`, backed by a queue that the roll reads before it uses `rng`.
   - Use it in the existing tests that expect a hit: `attack_costs_ap_and_deals_damage`, `dead_unit_removed_from_order_and_map`, `victory_when_all_enemies_dead`, `enemy_ai_attacks_lowest_hp_adjacent` and `enemy_ai_steps_then_attacks`.
   - Update the expected texts in these tests to the new format.

## Acceptance criteria
- `cargo test` and `cargo clippy -- -D warnings` pass for the workspace.
- The new and updated unit tests pass:
  - `hit_chance_base`: an attacker and a target on plain, with no allies next to the target, give 75.
  - `hit_chance_cover`: a target on scrub gives 50, and the description contains `cover -25`.
  - `hit_chance_flank`: a second squad unit next to the target gives 95, which is 75 + 20. Scrub together with flanking gives 70.
  - `hit_chance_clamped`: the chance stays within 5..=95. Test this through the clamp function with extreme inputs.
  - `attack_hit_and_miss`:
    - With a forced low roll, the attack hits: the target loses 3 HP and the event contains `HIT`.
    - With a forced roll of 99, the attack misses: HP does not change, the event contains `MISS`, and the attacker's AP still drops by 2.
  - `enemy_attack_uses_hit_chance`: with a forced roll of 99, an enemy attack misses, and the event contains `MISS`.
  - `rejection_reasons`. Each case checks for a substring:
    - attack with 1 AP gives `an attack needs 2`;
    - attack on a target that is not adjacent gives `not adjacent`;
    - attack on an own unit gives `on your side`;
    - unknown id gives `no living unit`;
    - move off the map gives `off the map`;
    - move to a hex that is not adjacent gives `not adjacent`;
    - move onto rock gives `is rock`;
    - move onto a unit gives `occupied by`.
  - `rules_line_in_render`: `render_text` contains `RULES:` and `an adjacent enemy only`.
  - `replay_is_deterministic` still passes, now with rolls involved: the same seed and the same script give an identical snapshot, events and text.
  - `defeat_when_all_squad_dead` still reaches a defeat for every listed seed.
  - The seed-7 map test (`SEED_7_MAP`) still passes, because rolls are drawn after map generation.
- A headless test in `game/headless` (or a manual check, written down in the build notes):
  - The first `observe` contains `RECENT EVENTS` and the text `Blightling a's turn`.
  - A rejected `attack` with 1 AP returns an error that contains the reason.

## Out of scope
- Cards, decks and hands. This is the next MVP 1 step and addresses the leftover AP.
- Ranged attacks, distance and height modifiers, the `flank` action, and the mine and climb actions.
- Changes to unit stats, damage, HP, AP or the number of enemies.
- Smarter enemy AI: targeting by hit chance, seeking cover, retreating, or showing enemy intent.
- Making the `observe` JSON shorter, or removing the tile list.
- Changes to the harness crate, metrics or `harness.toml`. Renaming the MCP tools `observe`, `actions`, `act` and `log`.
- Anything from MVP 2 or later (fog of war, larger maps, mutation, the apex). Changes to `docs/DESIGN.md`.
