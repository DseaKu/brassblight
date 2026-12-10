# Cycle 0004

## Build
Passed the gate. Game changed: true.

Cards (Aim, Brace, Jab) are in, along with the three fixes the step asked for. Build, clippy with `-D warnings` and the tests all pass: 54 tests in core and 6 in headless. I changed only files under `game/`.

**What changed**
- **Hit chance in attack events:** every attack and jab event now shows the full breakdown, for the squad and enemies alike. For example: `Blightling b attacks Ada [1]: 55% to hit (base 75, brace -20), roll 99, MISS. AP left: 1.` `HitChance` has the new `aim` and `brace` fields. They are listed in the order the step gives and clamped as before.
- **Rejections:** `illegal_reason` now lists every failed check, joined with `; `. An unknown id, a hex off the map and a target on your side still return alone. To make that possible for moves, the off-map check now comes before the AP check.
- **Card module:** the new `cards.rs` has the cards, their keys, AP cost and rules text, the constants, the three starting decks and the `Deck` component. Only squad units get a deck. I also added `Rng::shuffle`. Decks are shuffled after the enemy spawns, in the order Ada, Brask, Cog, so the seed-7 map and the enemy spawns are unchanged.
- **Turns:** at the start of its turn a squad unit loses Brace, then draws up to 2 cards. When its draw pile is empty it reshuffles the discard pile, and both steps are logged. `end_turn` clears Aim.
- **Playing cards:** the new action `Action::Play { card, target }` accepts `play aim`, `play brace` and `play jab <id>`. The legal action list, effects, event texts and rejection reasons follow the step. The Aim event uses neutral wording: `…on the next attack or jab of Ada this turn`.
- **Display:** the RULES line now covers cards, and there is a new CARDS line. Each squad unit has a line like `hand: … | draw pile N | discard N | status: …`. In the JSON, squad units have `cards` (enemies have `null`) and every unit has `statuses`. The action descriptions include jabs with their hit chance.
- **Headless:** a helper builds the legal action list. A successful `act` and a rejected `act` both end with that list (`LEGAL ACTIONS for Cog [3], AP 3/3 …`), but not once the game is over. I updated the `instructions` string and the tool descriptions, and no tool was renamed.
- **Enemy AI:** only the doc comment changed. Brace applies to enemy attacks through `hit_chance`.

**Tests**
- **New in core:** `starting_decks`, `deck_shuffle_deterministic`, `draw_at_turn_start`, `reshuffle_when_draw_pile_empty`, `play_aim`, `play_brace`, `play_jab`, `play_rejections`, `rejection_lists_all_reasons`, `enemy_attack_event_shows_breakdown` and `render_shows_cards`. I also added `play_actions_listed_in_card_order`, `Rng::shuffle_is_a_seeded_permutation`, and four unit tests in `cards.rs`.
- **Updated in core:** `parse_roundtrip`, `replay_is_deterministic` (its script now includes `Action::Play`), `hit_chance_*`, `attack_*`, `rules_line_in_render` and the two AI tests that check the event format.
- **Headless:** new `act_output_lists_next_legal_actions`, `act_error_lists_legal_actions` and `no_legal_actions_after_game_over`. I updated `rejected_attack_gives_reason`, which now also checks that both failed checks are listed.

**Things to know**
- The `actions` tool now uses the same helper, so its header changed from `for the active unit` to `for <name> [id], AP x/y`. The rest of its output is the same.
- Core rejection messages still end with `Call the actions tool for the list.`, even though the list now follows them in headless.
- Ada's starting hand differs between seeds 1 and 2, but seeds 2 and 3 happen to give her the same order. Brask's and Cog's decks differ, so the shuffle works.
- I did not change `assets/manifest.toml`. Cards are held by the existing squad units, not a new entity type on the map.
- I did not run the headless binary by hand, because that needed approval. Instead I printed real `act` and `observe` output from a temporary test, checked it and then removed the test.

## Director
Orchestra: **logic**. The asset orchestra needs game/render (MVP 4). Only the logic orchestra is available.

## Players
```json
{
  "actions": 161,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 5,
  "rejected_actions": 5,
  "sessions": 4
}
```

## Next step
Next step: High ground (ridge terrain, `climb` action and height modifier), plus the missing rules text

See next-steps.md.
