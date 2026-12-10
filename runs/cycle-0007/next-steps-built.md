# Next step: Distance — a ranged basic attack for Ada (range stat and distance modifier)

## Why
- **I found no engine bugs this cycle.** I checked every report claim that had evidence against the four session logs. All of them follow the rules:
  - p1 and p4 report a MISS at 95% (p1 line 14 and p4 line 23, both `roll 95, MISS`). The roll is in 0..=99, and a hit needs `roll < chance` (`game.rs:37`, `game.rs:929`). So 95 misses at 95%, which is correct.
  - p1 says the action list does not show damage. `strike_description` (`game.rs:790`) already prints `HP x/y, 3 damage` for each attack and jab, so the claim is wrong.
  - p2 says Brask has "no attack card". The basic attack needs no card, and Brask attacked in p2 lines 21 and 31. The player was confused, as in cycle 4.
  - p3 says Blightling a "did not act" in round 1. Blightling a has speed 6, so it acted first, before Ada (p3 line 1).
  - Height works. In p2, Blightling a climbed (line 14) and then hit Ada with `height +15` (lines 23 and 33). Ada's attacks on it showed `height -15` (lines 16, 25 and 34).
  - Enemies lose 1 AP after almost every attack ("1 AP unused, lost" in all four logs). This follows the AI rules, because enemies have no 1-AP action. It is a balance and AI question, not a bug.
- **High ground exists, but squad players don't use it.**
  - No session has a `climb` action (metrics `action_kinds`). In the logs, the only climb was by an enemy (p2 line 14).
  - p3 and p4 say they never reached a ridge or tested height.
  - The cause: every squad attack is adjacent. A ridge helps only when an enemy walks up next to it, so climbing 2 AP onto one is rarely worth it.
- **The three squad units play the same.** All three have range 1 and the same HP, AP and damage. Only speed and deck differ.
  - p1: "the repeated jab and attack cycle".
  - p3: "repeated flank kills felt rote".
  - p4: "the dull moments were the long walks".
  - Ada's deck already has three Aim cards (`cards.rs:40`), so a long-range shooter fits her.
- **MVP 1 is not complete.** Design §3.3 lists four hit-chance factors: cover, distance, height and flanking.
  - Distance is the only factor still missing. `hit_chance` says "Distance does not apply yet" (`game.rs:572`).
  - A range stat plus a distance modifier adds this factor and gives high ground a real use: shooting from a ridge.
  - The basic actions `mine` and `flank` stay for later steps.
- **Balance is context only.** p3 won in round 4 without a squad loss, and p1, p2 and p4 call the enemies weak. Do not tune in this step.

## Tasks
1. **Range stat** (`game.rs`):
   - Add `range: u32` to `Stats`, with doc comment: "the farthest hex distance of the basic attack".
   - Values: Ada 4, Brask 1, Cog 1, all Blightlings 1.
   - Add the constant `Game::ADA_RANGE = 4`, or keep the value in the squad table next to speed.
   - Spawn order, rng use, map and decks stay unchanged.
2. **Attack at range:**
   - `attack <id>` is legal when the target is a living enemy at distance `1..=range` of the attacker and AP >= 2.
   - Replace `adjacent_foes` for attacks with `foes_in_range(e, range)`, sorted by id.
   - **Jab stays adjacent only.** Jab keeps using distance 1.
   - `target_problem` takes the maximum distance:
     - For max 1, keep the current text: `Blightling c [6] is not adjacent (distance 2)`.
     - For max > 1, use the new text: `Blightling c [6] is out of range (distance 5, Ada's range 4)`.
   - Terrain and units do **not** block attacks: there is no line of sight.
3. **Distance modifier** (`hit_chance`, `HitChance`):
   - Add the constant `DISTANCE_PENALTY = -10` and the field `distance: i32` on `HitChance`. The value is `DISTANCE_PENALTY * (d - 1)` for hex distance `d` (0 when adjacent).
   - Add `distance` to `HitChance::new`, then update every caller and the existing tests.
   - New `describe()` order: base, cover, flank, height, distance, aim, brace. It still lists only non-zero values, and clamping is unchanged.
   - Flank, cover, height, aim and brace work as before at any distance. For example, flank still means another unit of the attacker's side stands next to the *target*.
   - Update the `hit_chance` doc comment.
4. **Action list:**
   - The attack `ActionInfo` description includes the distance. Example: `Attack Blightling a [4] at (-1, 3), distance 3, HP 8/8, 3 damage, 55% to hit (base 75, distance -20).`
   - The jab description gets the same `distance 1` part, for consistency.
   - `hit_chance` stays filled.
5. **Enemy AI** (`ai.rs`):
   - Rule 1 uses `distance <= range` instead of `== 1`. With range 1, the behaviour is identical.
   - Pathing and target choice are unchanged. Update the module doc comment.
6. **Rules text** (`render_text`):
   - In `RULES:`, replace `an adjacent enemy only` with: `an enemy within the attacker's range (see 'range' in UNITS; range 1 = adjacent only); terrain and units do not block attacks; jab is adjacent only`.
   - In `HIT CHANCE:`, add `distance -10 per hex beyond the first` after the height clause. Build it from the constant.
   - Each UNITS line shows `range N` after `damage N`.
   - JSON `UnitView` gets `range`.
7. **Headless** (`game/headless/src/main.rs`):
   - The `actions` and `act` tool descriptions and the MCP `instructions` say that attacks reach enemies within the unit's range (Ada 4, others 1) and that jab is adjacent only.
   - Do not rename any tool.

## Acceptance criteria
- `cargo build`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
- `SEED_7_MAP`, `three_enemies_spawn_deterministically`, `deck_shuffle_deterministic` and `defeat_when_all_squad_dead` pass without changes to their expected values.
- Existing tests that use `HitChance::new`, the RULES text or attack descriptions may change only in the parts this step changes.
- **New core tests:**
  - `hit_chance_distance`:
    - Distances 1, 2, 3 and 4 give `distance` 0, -10, -20 and -30.
    - `HitChance::new` with cover -25, flank +20, height +15, distance -20 and aim +20 describes as `(base 75, cover -25, flank +20, height +15, distance -20, aim +20)`.
    - Clamping still holds: a raw value below 5 gives 5.
  - `ada_ranged_attack`, on a cleared map:
    - With Blightling b at distance 3 from Ada, `attack 5` is in `legal_actions_raw`.
    - Its `ActionInfo` contains `distance 3` and `distance -20`.
    - With forced roll 0, the attack HITs for 3 damage, and the event contains `distance -20`.
    - At distance 4 the attack is legal with `distance -30`.
    - At distance 5 it is rejected with `out of range (distance 5, Ada's range 4)`.
  - `melee_range_one`: Cog with an enemy at distance 2 has no `attack` in the list. `attack <id>` is rejected with `is not adjacent (distance 2)`.
  - `jab_stays_adjacent`: Ada holds a jab, and an enemy is at distance 2. The list contains `attack <id>` but no `play jab <id>`, and `play jab <id>` is rejected with `not adjacent`.
  - `ranged_from_ridge`:
    - Ada on a ridge shooting a target on plain at distance 3 gets `height +15` and `distance -20`.
    - A second friendly unit next to the target adds `flank +20`.
  - `render_shows_range`:
    - Ada's UNITS line contains `range 4`. Brask's, Cog's and each Blightling's line contains `range 1`.
    - `RULES:` contains `within the attacker's range` and `jab is adjacent only`.
    - `HIT CHANCE:` contains `distance -10 per hex beyond the first`.
    - Every snapshot unit has a `range` field.
  - All existing AI tests pass unchanged. Add `enemy_range_one_still_walks`: a Blightling at distance 2 from Ada steps toward her and does not attack from distance 2.
  - `replay_is_deterministic` passes, and its script contains an Ada attack at distance >= 2.
- **Headless:** existing tests pass. A test checks that the `act` tool description contains `range`.

## Out of scope
- Line of sight, and terrain or units that block attacks. Range for jab or for enemies. New enemy types or ranged enemies.
- The `mine` and `flank` basic actions.
- Enemy AI changes beyond `distance <= range` in rule 1, for example these:
  - targeting by hit chance
  - avoiding Ada
  - spending the leftover 1 AP
  - seeking high ground
- Changes to HP, damage, AP, speed, enemy count, card values, deck contents, `HAND_SIZE`, the flank, cover, height, aim or brace values, or the map generator.
- Showing deck or draw-pile contents. Confirmation prompts for `end_turn`.
- Changes to the harness crate, metrics, call limits or `harness.toml`. Renaming the MCP tools `observe`, `actions`, `act` or `log`.
- Anything from MVP 2 or later. Changes to `docs/DESIGN.md`.
