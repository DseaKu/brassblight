# Cycle 0009

## Build
Passed the gate. Game changed: true.

Unplayed cards are now discarded at the end of each unit's turn, so the hand keeps cycling. `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` all pass (85 core tests, 11 headless tests).

**What changed**
- **`game/core/src/cards.rs`**
  - New `Deck::discard_hand()`: moves the whole hand to the discard pile in hand order and returns those cards (an empty `Vec` for an empty hand).
  - `DECK_CYCLE_TEXT` now reads: "At the end of its turn a unit discards all unplayed cards. A played card goes to the discard pile. When the draw pile is empty, the discard pile is shuffled into a new draw pile."
  - The module doc is updated to match.
- **`game/core/src/game.rs`**
  - `end_turn` keeps its order (zero AP, clear `aimed`, log the end-turn line). If the unit has cards left, it then discards them and logs `{name} discards the unplayed hand: {cards}.`, before the next turn or round starts.
  - `braced` is untouched, and the `act` result text is unchanged; the discard only shows up as an event.
  - The `EndTurn` action description now lists the cards that will be discarded, in the three formats from Task 3.
  - The `RULES:` line says "…draws up to {HAND_SIZE} cards at the start of its turn and discards all unplayed cards at the end of it", still built from the constant.
  - Doc comments for `start_turn_cards` and `end_turn` are updated.
- **`game/headless/src/main.rs`**: the MCP instructions now say unplayed cards are discarded at the end of the turn. No tool was renamed.

**New tests**
- `cards.rs`: `discard_hand_moves_all`, plus an exact-text check of `DECK_CYCLE_TEXT` in `keys_roundtrip`.
- `game.rs`:
  - `unplayed_hand_discarded_at_end_turn`
  - `every_turn_draws_full_hand` (seeds 1–20, 6 rounds; it also checks that every squad unit other than the active one holds 0 cards)
  - `brace_survives_discard`
  - `end_turn_description_lists_discards`
  - `render_shows_discard_rule`
- headless: `instructions_mention_discard`, which also checks that the `end_turn` result line is unchanged and that the discard appears in the event list.

**Existing tests I changed, all because of the new rule**
- `draw_at_turn_start`:
  - The kept card is now in the discard pile, and Ada draws a fresh hand of 2 in round 2.
  - Cog and Brask now have empty hands with 2 cards in their discard piles at that point; the step didn't list this, but it follows directly from the rule.
- `rules_line_in_render`, `render_shows_cards` and `render_shows_rules`: only the RULES and CARDS text checks were updated.

None of the protected tests needed changes: `SEED_7_MAP`, the spawn, shuffle, defeat and reshuffle tests, the AI and mine tests, and both replay-determinism tests. `end_turn_zeroes_ap` also needed no changes.

Nothing from the step was left undone, and I added no new entity types, so `assets/manifest.toml` is unchanged.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 144,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 5,
  "rejected_actions": 3,
  "sessions": 4
}
```

## Next step
Next step: Flank — a 1-AP basic action that dashes 2 hexes to join an ally next to an enemy

See next-steps.md.
