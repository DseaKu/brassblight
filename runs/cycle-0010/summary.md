# Cycle 0010

## Build
Passed the gate. Game changed: true.

Flank is in: squad units can now spend 1 AP to dash exactly 2 hexes onto a free hex next to an enemy that another squad unit already stands next to. Build, clippy (`-D warnings`) and `cargo test --workspace` all pass: 93 core tests and 12 headless tests. Only `game/core/src/game.rs` and `game/headless/src/main.rs` changed.

**What changed**
- **`game.rs`**
  - New `Action::Flank { to }` with `FLANK_AP = 1`. Its text form is `flank 2 -1` and its JSON is `{"kind":"flank","to":{…}}`.
  - Parsing and the error messages follow the step exactly: a wrong argument count gives the "needs two coordinates" message, and the unknown-action message now lists `flank` and `'flank 2 -1'`.
  - New private helpers:
    - `flanked_targets(e, to)` and `flank_via(e, to)`, as the step asks.
    - Small helpers they share: `allies_next_to`, `flanked_foes`, `flank_open`, `flank_fits`, `flank_targets_text`, `by_id`.
  - I added one constant the step didn't ask for: `FLANK_DISTANCE = 2`. The "2 hexes" in the rule texts is built from it.
  - Flanks are listed after mines and before attacks, in the order the step gives, with no duplicates.
  - The rejection reasons, the action description, the result text, the `RULES:` line and the module doc all match the step. A flank uses no rng and no roll.
- **`main.rs`**: the MCP instructions, the `actions` description and the `act` argument description now mention `'flank <q> <r>'`. I also added `'flank 2 -1'` to the example list in the instructions. No tool was renamed.
- **`ai.rs`**: unchanged, as the step says. Enemies get no flank actions, and the reason for an enemy is `{name} cannot flank`.

**Existing tests I changed (all for reasons the step allows)**
- The `rank` match in `legal_actions_list_climb`: `Flank` added between `Mine` and `Attack`.
- `parse_roundtrip`: its verb-list check now includes `flank`.
- `render_shows_mine`: it checked the RULES text `"…1 mineral; attack = 2 AP"`, which now reads `"…1 mineral; flank = 1 AP"`. This is a mine test, and the step also says mine tests must keep their expected values. I changed it anyway, because the new RULES text breaks the old string and RULES text changes are allowed.

**New tests**
- **`game.rs`**: `parse_flank`, `flank_listed`, `flank_moves_and_sets_up_attack`, `flank_via_avoids_blocks`, `flank_rejections`, `flank_lists_every_flanked_enemy`, `enemies_never_flank`, `render_shows_flank`.
  - They use the setup from the step. In seed 1, Blightling c starts on (-5, 0), so c is placed before b to avoid a collision.
  - Beyond the required cases, they also check:
    - a unit standing on the via hex blocks it
    - failed checks are joined with `; `
    - several allies next to one enemy are listed by id
    - the flank leaves the rng untouched
- **Headless**: `tools_mention_flank` checks the three texts and that `act flank` returns an error starting with `ERROR: 'flank' needs two coordinates`.

Nothing was left undone. No new visible entity was added, so `assets/manifest.toml` is unchanged.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 147,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 5,
  "rejected_actions": 4,
  "sessions": 4
}
```

## Next step
Next step: THREATS — show each enemy's next attack (target and hit chance) in the state

See next-steps.md.
