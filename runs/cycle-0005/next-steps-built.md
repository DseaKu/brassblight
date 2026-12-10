# Next step: High ground (ridge terrain, `climb` action and height modifier), plus the missing rules text

## Why
- **No engine bugs this cycle.** I checked every report claim that had evidence against the four session logs. All of them follow the rules:
  - p4 says Brask's round-2 attack showed `flank +20` with only b adjacent. In fact, p4 log line 20 reads `Brask attacks Blightling b [5]: 75% to hit (base 75)`, with no flank. The `flank +20` lines are enemy attacks on Brask, and both b and c stood next to Brask (lines 22 and 29). That is correct.
  - p3 says Brask "could not attack" without a damage card. The basic attack needs no card, and Brask attacked in p3 line 33. In round 4 (line 41), Brask was 3 hexes from c and ended the turn without moving, so the player made a mistake.
  - p3 says c (speed 2) acted before Brask (speed 3). In p3 line 41, Brask's turn comes before c's.
  - p1 lost 3 AP with Brask because the agent sent two `end_turn` calls in one batch (p1 lines 26–27). The event says `3 AP unused, lost`, so this was player error.
  - Brace expires at the start of the unit's own turn (p3 lines 29 → 37), which is what the rules text says.
  - No session reached a reshuffle: there is no `shuffles` event in any log. Ada's draw pile reached 0 in p3 round 5.
- **Cards fixed the wasted AP.** Last cycle, 31 of 40 `end_turn`s lost AP. This cycle, 10 of 48 did (p1 5/11, p2 0/11, p3 2/13, p4 3/13). There were 36 card plays out of 161 actions. No session hit the call limit (3 of 4 did last cycle). p1 and p2 won in round 4. p3 lost Cog, and p4 had Brask at 2/10 when the session stopped in round 5.
- **Real gaps in rule information (design §6: agents must see everything a human can see):**
  - The flank rule appears nowhere. The `RULES:` line says only "hit chance applies", and the legend explains only cover. p2 and p4 both say they could not plan around `flank +20`.
  - The deck cycle is not stated. The `CARDS:` texts never say that unplayed cards stay in the hand, that played cards go to the discard pile, or that the discard pile is reshuffled. p1, p2 and p4 all asked about this.
  - The text map draws a unit's glyph over its tile, and the UNITS lines do not show terrain. So the text view cannot show whether a unit stands on scrub, which gives cover. Height will need the same fix.
- **MVP 1 is not complete.** Design §3.3 lists these basic actions: move, mine, climb, flank and basic attack. It lists these hit-chance factors: cover, distance, height and flanking. Still missing are **climb**, **height**, **distance**, **mine** and the **flank action**.
  - Climb and height belong together: one terrain feature delivers both.
  - It also answers the "checklist" complaint in the reports (p1: "monsters never forced a decision about position"; p2: "the same turn repeated") without tuning stats.
  - Distance needs ranged attacks, which is a bigger step. Mine and the flank action come later.
- **Balance is context only.** Flank +20 appears in most hit lines in all four logs, and aim plus flank often reaches the 95% cap. Do not tune in this step.

## Tasks
1. **Ridge terrain** (`game/core/src/map.rs`):
   - Add `Terrain::Ridge` with glyph `^`, serde `"ridge"` and `passable() == true`. Add `Terrain::is_high()`, which is true only for `Ridge`.
   - `HexMap::generate` keeps exactly one `rng.below(100)` roll per hex. Thresholds: `< 12` rock, `< 30` scrub, `< 38` ridge, otherwise plain. The rng sequence stays the same, so ridges only replace former plain hexes.
   - Ridges are passable, so the enemy spawns (`pick_enemy_hexes`) and the deck shuffles for a seed stay the same.
   - Squad start hexes are still set to `Plain`.
2. **Climb action** (`game/core/src/game.rs`):
   - Add `Action::Climb { to: Hex }` and `Action::CLIMB_AP = 2`. The text form is `climb <q> <r>`. Add `climb` to the valid verbs in the `unknown action` message, and give `climb 1` a parse error with an example.
   - Climb is legal when all of these hold:
     - The active unit stands on a non-ridge hex.
     - `to` is an adjacent, unoccupied ridge.
     - AP >= 2.
   - A `move` onto a ridge is legal only when the unit already stands on a ridge (walking along the ridge). Moving down from a ridge is a normal `move`.
   - Event: `Ada climbs onto the ridge at (1, -1). AP left: 1.`
   - `legal_actions_raw` order: moves, climbs, attacks, card plays, `end_turn`.
   - `ActionInfo` description: `Climb onto the ridge at (q, r): high ground, +15 to hit units below, -15 for units below to hit this unit. Arguments are absolute target coordinates.`
   - `illegal_reason` lists all failed checks, joined with `; `. Off the map still returns alone. The checks:
     - Climb with too little AP: `Ada has 1 AP, a climb needs 2`
     - Climb to a hex that is not adjacent: same text as for moves.
     - Climb onto rock: `(q, r) is rock`
     - Climb onto a non-ridge hex: `(q, r) is not a ridge (plain): use 'move q r'`
     - Climb onto an occupied hex: `(q, r) is occupied by <name>`
     - Climb while already on a ridge: `Ada already stands on a ridge: use 'move q r'`
     - Move from low ground onto a ridge: `(q, r) is a ridge: climb onto it with 'climb q r' (2 AP)`
3. **Height modifier** (`hit_chance`, `HitChance`):
   - Add the constant `HEIGHT_BONUS = 15` and the field `height` to `HitChance`:
     - `+15` when the attacker stands on a ridge and the target does not.
     - `-15` when the target stands on a ridge and the attacker does not.
     - `0` otherwise.
   - `HitChance::new` gets `height`. `describe()` order: base, cover, flank, height, aim, brace. Clamping is unchanged.
   - The same function serves squad attacks, jabs and enemy attacks.
4. **Enemy AI** (`ai.rs`):
   - The BFS path is unchanged; ridges are passable.
   - When the next step enters a ridge from low ground:
     - With AP >= 2, return `Action::Climb { to: step }`.
     - Otherwise, return `EndTurn`.
   - Targeting is unchanged. Update the doc comment.
5. **Rules text** (`render_text`, `cards.rs`):
   - Change the `RULES:` line to add `climb = 2 AP onto an adjacent free ridge (^); moving along or down a ridge is a normal move`.
   - Add a `HIT CHANCE:` line: `base 75; cover -25 if the target stands on scrub; flank +20 if another unit of the attacker's side stands next to the target; height +15 if the attacker stands on a ridge and the target does not, -15 if the target stands on a ridge and the attacker does not; aim +20; brace -20; clamped to 5..95.` Build it from the constants.
   - End the `CARDS:` line with `Unplayed cards stay in the hand. A played card goes to the discard pile. When the draw pile is empty, the discard pile is shuffled into a new draw pile.`
   - Map legend: add `^ ridge (high ground, enter with climb)`.
6. **Terrain under units:**
   - Each UNITS line shows the terrain after the position, for example `at (0, 0)   on plain`.
   - JSON `UnitView` gets `terrain`.
7. **Headless** (`game/headless/src/main.rs`):
   - Add `climb 1 -1` examples to the MCP `instructions` string and the `act` and `actions` tool descriptions. Do not rename any tool.

## Acceptance criteria
- `cargo build`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
- **Map:**
  - `SEED_7_MAP` is updated. A new test checks that the new seed-7 map string, with every `^` replaced by `.`, equals the old string, which is kept as `SEED_7_MAP_BEFORE_RIDGES`.
  - `three_enemies_spawn_deterministically`, `deck_shuffle_deterministic` and `defeat_when_all_squad_dead` (all seeds) pass without changes to their expected values.
- **New core tests:**
  - `ridge_terrain`: the glyph is `^`, the tile is passable, `is_high()` is true, and the serialized terrain is `"ridge"`. At least one of seeds 1–5 generates a ridge.
  - `climb_onto_ridge`:
    - After `climb` from plain, the unit is on the ridge, AP has dropped by 2, and the event `… climbs onto the ridge at …` exists.
    - From the ridge, `move` to an adjacent ridge costs 1 AP, and `move` down to plain costs 1 AP.
  - `move_onto_ridge_rejected`: a `move` from plain onto a ridge is rejected with `climb onto it with 'climb`.
  - `climb_rejections`, as substrings: `a climb needs 2`, `not a ridge`, `already stands on a ridge`, `is occupied by`, `not adjacent`, `is rock`. One climb with 1 AP onto a non-adjacent hex must list both reasons.
  - `legal_actions_list_climb`:
    - With 3 AP next to a free ridge, the list contains `climb q r` and no `move q r` for that hex.
    - With 1 AP, there is no climb.
    - On a ridge, an adjacent ridge appears as `move`.
  - `hit_chance_height`:
    - Attacker on a ridge, target on plain: `height == 15`, and `describe()` contains `height +15`.
    - Reversed: `-15`.
    - Both on ridges: `0`.
    - The order is checked with `(base 75, cover -25, flank +20, height +15, aim +20)`.
  - `enemy_attack_shows_height`: an enemy on plain attacks a squad unit on a ridge with forced roll 99. The event contains `height -15` and `MISS`.
  - `enemy_ai_climbs`: on a cleared map, an enemy is surrounded only by ridge hexes on the way to the squad. On its turn it climbs, and the event `Blightling … climbs onto the ridge` exists. No `debug_assert` fires.
  - `parse_roundtrip` covers `climb 1 -1`. `climb 1` and `fly 1 1` give errors, and the `fly 1 1` error lists `climb`.
  - `render_shows_rules`:
    - `render_text` contains `HIT CHANCE:` with `flank +20 if another unit` and `height +15`.
    - The `CARDS:` line contains `discard pile is shuffled into a new draw pile`.
    - The legend contains `^ ridge`.
    - Every UNITS line shows `on <terrain>`.
    - The snapshot has a `terrain` field for each unit.
  - `replay_is_deterministic` still passes. Its script contains at least one `Action::Climb`; place a ridge next to a squad unit with a test helper if needed.
- **Headless:** existing tests pass, and a test checks that the `act` tool description contains `climb`.

## Out of scope
- Ranged attacks and distance modifiers. The `mine` and `flank` basic actions.
- Line of sight, ridges that block attacks, or ridges that give cover. Fall damage or a climb-down cost.
- Changes to unit stats, HP, damage, AP, speed, enemy count, card values, deck contents or `HAND_SIZE`. Do not tune the flank bonus.
- Enemy AI changes beyond climbing on its path, for example seeking high ground, picking targets by hit chance, or retreating.
- Confirmation prompts or guards for `end_turn` with unused AP.
- Changes to the harness crate, metrics, call limits or `harness.toml`. Renaming the MCP tools `observe`, `actions`, `act` or `log`.
- Anything from MVP 2 or later. Changes to `docs/DESIGN.md`.
