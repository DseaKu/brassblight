# Next step: Flank — a 1-AP basic action that dashes 2 hexes to join an ally next to an enemy

## Why
- **I found no engine bugs this cycle.** I checked every report claim against the four session logs.
  - **Rejections:** all 3 rejected actions were correct and had clear reasons. They are p1 line 14 (`attack 6` with 1 AP), p2 line 10 (`move 0 -2` is not adjacent) and p4 line 10 (`play aim` while already aimed).
  - **The discard rule from cycle 9 works.** Every squad `end_turn` with cards left logs `… discards the unplayed hand: …` after the end-turn line (for example p2 lines 4, 8 and 12). The next turn starts with a fresh hand of 2. Reshuffles happen and are logged (p2 lines 30 and 33).
  - **Brace still lasts after the discard.** In p2 line 27, Cog braced in round 3 and Blightling b's attack showed `brace -20`. In line 30 it still applied at the start of round 4, before Cog's turn: `90% (base 75, flank +20, height +15, brace -20)`. p2's "brace did not save Cog" is correct maths, not a bug.
  - **p2's "flank +20 even when the flanking unit was on the other side":** this is not a bug. The rule is "another unit of the attacker's side stands next to the target", with no facing. Examples: p2 line 14 (Cog at (-2, 1) is next to c at (-3, 2)) and p2 line 39 (Brask at (-2, -1) is next to a at (-3, 0)).
  - p4's unused-AP turns at lines 13 and 17 were player mistakes, as p4 says. An attack was legal in both turns.
- **MVP 1 is not complete.** Design §3.3 lists five basic actions: move, mine, climb, **flank** and basic attack. Flank is the last one missing. Steps 0008 and 0009 both deferred it to "the next step".
- **Approach turns are the main dead time, and flank addresses it.** It rewards teamwork (the flanking units get the `flank +20` bonus) and gives a 1-AP option that moves a unit into the fight.
  - **p2 lines 19–21:** Brask walked 2 hexes to (-1, -1) and ended with `1 AP unused, lost`. Cog was already fighting next to c.
  - **p4 lines 5–7:** Cog walked 2 hexes and ended with `1 AP unused, lost`. p4 line 8: Brask ended round 1 with `3 AP unused, lost`.
  - **Count:** 14 squad turns ended with AP unused (p1 4, p2 2, p3 3, p4 5). Squad units made 20 single-hex moves.
  - **Reports:** p1 says "Boring: waiting for enemies to walk into range… squad units spent their AP on walking". p4 says "Brask does almost nothing early… speed 3 makes it slow to reach the fight". p2 calls "1 AP left and only bad options" a dead turn.
- **Balance and UI wishes are context only, not for this step.** They include jab being weak, Ada being strong, a lethal-hit warning, warnings on end turn, and reshuffle previews.

## Tasks
1. **Rules of the flank action:**
   - Text form: `flank <q> <r>`, with absolute coordinates of the destination.
   - Squad only. Cost `Action::FLANK_AP = 1`.
   - The destination must meet all of these conditions:
     - It is at hex distance **exactly 2** from the unit. For 1 hex, use `move`.
     - It is passable, not a ridge, and free of units.
     - It is next to at least one living enemy that has **another** living squad unit next to it. The moving unit does not count. Such an enemy is a "flanked target".
   - **The "via" hex** is the first hex in `here.neighbors()` order that meets all of these:
     - it is next to the destination
     - it is passable
     - it is not a ridge
     - it is free of units
   - If there is no such hex, the flank is not legal.
   - The starting hex may be a ridge.
   - A flank uses no rng and no roll.
2. **`game/core/src/game.rs` — `Action`:**
   - Add the variant `Flank { to: Hex }` with serde `{"kind":"flank","to":{…}}`, and the constant `FLANK_AP`.
   - Update `ap_cost`, `Display` (`flank 2 -1`) and `parse`:
     - `["flank", q, r]` parses to `Flank`.
     - `["flank", ..]` with the wrong number of arguments returns: `'<s>' needs two coordinates. Use 'flank <q> <r>' with the absolute coordinates of a free hex 2 steps away next to an enemy that another squad unit stands next to, e.g. 'flank 2 -1'.`
     - The unknown-action message lists `flank` among the verbs and `'flank 2 -1'` among the examples.
3. **Shared helpers** (private, used by the legality check, the action list, `illegal_reason` and `apply`):
   - `flanked_targets(e, to) -> Vec<(Entity, Vec<Entity>)>`: the enemies next to `to` (by id) that another squad unit (not `e`) stands next to. Each enemy comes with those squad units, sorted by id.
   - `flank_via(e, to) -> Option<Hex>`.
4. **`legal_actions_raw`:**
   - Squad units only, with `ap >= FLANK_AP`.
   - Order: for each flanked-target enemy by id, go through the target's `Hex::neighbors()` in order. Push each legal destination once and skip duplicates.
   - Flanks come after mines and before attacks.
   - Update the doc comment.
5. **`illegal_reason` for `Flank { to }`:**
   - These checks return alone:
     - `{to} is off the map`
     - for an enemy: `{name} cannot flank`
   - Otherwise collect every failed check, joined with `; `:
     - `{name} has {ap} AP, a flank needs 1`
     - `{to} is not 2 hexes from {name} at {here} (distance {d})`
     - `{to} is rock`
     - `{to} is a ridge: a flank cannot end on a ridge`
     - `{to} is occupied by {other}`
     - `no enemy next to {to} has another squad unit next to it`
     - only when d == 2: `no free hex without rock or ridge between {here} and {to}`
6. **`legal_actions` description** (`hit_chance` is `None`):
   - `Flank: dash 2 hexes via {via} to {to} and end next to {targets}. Squad attacks on a flanked enemy get flank +20. Arguments are absolute target coordinates.`
   - Each target reads `Blightling a [4] (already next to it: Brask [2])`. List several allies with `, ` and several targets with ` and `.
   - Build `+20` from `FLANK_BONUS`.
7. **`apply`:**
   - Set the position, spend `FLANK_AP`, then log and return `{name} flanks {target labels joined with " and "}: dashes via {via} to {to}. AP left: {ap}.`
   - Example: `Ada flanks Blightling a [4]: dashes via (1, 0) to (2, -1). AP left: 2.`
8. **`RULES:` line** (`render_text`): after the mine part, add `flank = {FLANK_AP} AP, squad only, dash exactly 2 hexes (through a free hex; no rock or ridge on the way or at the end) onto a free hex next to an enemy that another squad unit already stands next to`. Build it from the constants. Update the module doc in line 1 so it mentions flank.
9. **`game/headless/src/main.rs`:**
   - Mention `'flank <q> <r>'` (1 AP, the rule in short) in three places: the MCP `instructions`, the `actions` tool description and the `act` argument description.
   - Do not rename any tool.
10. **`ai.rs`:** no change. Enemies never get flank actions.

## Acceptance criteria
- `cargo build`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
- **These tests pass with their expected values unchanged:**
  - `SEED_7_MAP`, the spawn tests and the shuffle tests
  - all AI tests, mine tests and discard tests
  - `replay_is_deterministic` and `replay_with_mine_is_deterministic`
- **Existing tests may change only for these reasons:**
  - the RULES text and the parse error and help texts
  - the `rank` match in `legal_actions_list_climb`: add `Flank` between `Mine` and `Attack`, keeping the order sorted
- **Test setup for the new flank tests:**
  - `test_clear_map` and `test_make_active(1)`.
  - Ada (1) at (0, 0), Blightling a (4) at (2, 0) and Brask (2) at (3, 0).
  - Cog (3) at (-2, 4), Blightling b (5) at (-5, 0) and Blightling c (6) at (0, -5).
  - Choose the placement order so that `test_place` never collides.
- **New tests in `game.rs`:**
  - `parse_flank`:
    - `flank 2 -1` parses and round-trips through `Display`.
    - The serde JSON is `{"kind":"flank","to":{"q":2,"r":-1}}`.
    - `flank`, `flank 1` and `flank 1 2 3` give the "needs two coordinates" error with `flank <q> <r>`.
    - `Action::FLANK_AP == 1`.
  - `flank_listed`:
    - The flank actions are exactly `flank 2 -1` then `flank 1 1`, in this order, after the mines and before the attacks.
    - Each has `ap_cost` 1 and `hit_chance` `None`.
    - The description of `flank 2 -1` is exactly `Flank: dash 2 hexes via (1, 0) to (2, -1) and end next to Blightling a [4] (already next to it: Brask [2]). Squad attacks on a flanked enemy get flank +20. Arguments are absolute target coordinates.`
  - `flank_moves_and_sets_up_attack`:
    - `flank 2 -1` returns `Ada flanks Blightling a [4]: dashes via (1, 0) to (2, -1). AP left: 2.` The same text is the last event.
    - Ada is at (2, -1) with 2 AP.
    - `attack 4` is then listed at `95% to hit (base 75, flank +20)`.
    - Flanking uses no roll: with `test_force_rolls(&[50])`, the next attack's event shows `roll 50`.
  - `flank_via_avoids_blocks`:
    - With (1, 0) set to rock, the via hexes are (1, -1) for `flank 2 -1` and (0, 1) for `flank 1 1`.
    - With (1, 0) set to ridge, the via for `flank 2 -1` is (1, -1).
    - With (1, 0), (1, -1) and (0, 1) set to rock, no flank is listed. `flank 2 -1` is rejected and the reason contains `no free hex without rock or ridge between (0, 0) and (2, -1)`.
  - `flank_rejections`. Each case checks the full error text from `test_rejection`:
    - `flank 1 0` contains `(1, 0) is not 2 hexes from Ada at (0, 0) (distance 1)`.
    - A rock destination contains `is rock`.
    - A ridge destination contains `a flank cannot end on a ridge`.
    - With Cog placed on (2, -1), the reason contains `(2, -1) is occupied by Cog`.
    - `flank 9 9` gives exactly `(9, 9) is off the map`.
    - With `test_set_ap(1, 0)`, the reason contains `Ada has 0 AP, a flank needs 1`.
    - Brask moved away from a: no flank is listed, and `flank 2 -1` contains `no enemy next to (2, -1) has another squad unit next to it`.
    - **The moving unit does not count:**
      - Setup: Ada at (1, 0), next to a, with Brask far away.
      - `flank 3 -1` is not legal, and the reason contains the "no enemy next to" text.
  - `flank_lists_every_flanked_enemy`:
    - Setup: the base setup plus b at (1, -1) and Cog at (0, -1).
    - `flank 2 -1` is listed exactly once.
    - Its description contains `Blightling a [4] (already next to it: Brask [2]) and Blightling b [5] (already next to it: Cog [3])`.
    - The event after acting names `Ada flanks Blightling a [4] and Blightling b [5]`.
  - `enemies_never_flank`:
    - With a Blightling active, `legal_actions_raw` has no `Flank`, and `illegal_reason(&Flank{..})` is exactly `Blightling a cannot flank`.
    - For seeds 1..=20 and 6 rounds of squad `end_turn`, no enemy event contains ` flanks `.
  - `render_shows_flank`: `RULES:` contains `flank = 1 AP, squad only, dash exactly 2 hexes`.
- **Headless:** the existing tests pass. A new test checks that the instructions, the `actions` description and the `act` argument description each contain `flank <q> <r>`. An `act` call with `flank` returns an error that starts with `ERROR: 'flank' needs two coordinates`.

## Out of scope
- **AI changes:** enemies flanking, enemies using spare AP, or any change to enemy behaviour.
- **Other actions:**
  - flank distances other than exactly 2
  - flanking onto ridges or through units
  - pathfinding longer than one via hex
  - a target-id form of the flank action
- **Value changes:** any change to `FLANK_BONUS` or other hit-chance values, HP, damage, AP, speed, range, jab or card values, deck contents, `HAND_SIZE`, or the discard rule.
- **UI warnings and hints:** lethal-hit warnings, "attack available" warnings on end turn, reshuffle previews, threat display, and dead-unit markers.
- **Line of sight, minerals use, new terrain.**
- **Harness and tools:** changes to the harness crate, metrics, call limits, `harness.toml` or `tools/`, and renaming the MCP tools `observe`, `actions`, `act` or `log`.
- **Anything from MVP 2 or later.** Changes to `docs/DESIGN.md`.
