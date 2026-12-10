# Next step: Discard unplayed cards at the end of each turn so the hand keeps cycling

## Why
- **I found no engine bugs this cycle.** I checked the report claims against the four session logs:
  - **Rejections:** all 5 rejected actions were correct and had clear reasons. These are p1 line 3 (occupied hex), p3 line 13 and p4 lines 14 and 25 (1 AP, an attack needs 2), and p4 line 21 (no jab in hand).
  - **p3's "inconsistent flank":** this is not a bug. In p3 line 11, Blightling a got `flank +20` on Cog at (0, 2) because Blightling c stood at (0, 3), next to Cog. In p3 line 26, a was dead and b was at (0, -2), so there was no flank. The rule worked.
  - **Mine works:** in p2 line 13, rock became scrub and the squad got +1 mineral. Later Blightling c stood on that rubble (p2 line 21) and got `cover -25` against Ada (p2 line 31), as designed. p2's "rubble vs scrub" complaint is not a bug, because the message says `breaks into rubble (scrub: …)`.
  - **p1's "dead units in the turn order":** p1 took this back themselves, and `destroy` removes the unit from `order` (`game.rs:589-598`).
- **Cards clog the hand and stop cycling.** This is a real defect in the card system: the deck stops working as a deck.
  - `HAND_SIZE` is 2. `Deck::refill` only draws up to 2, and unplayed cards stay in the hand. A unit that holds two cards it does not want to play never draws again. Brask's deck is 3 of 6 brace.
  - **p1:** Brask drew `brace, brace` in round 1 (line 8). He then had 4 more turns (lines 16–18, 26 and 33), drew **no card at all**, and never played a card. Cog held a brace from round 2 to the end (lines 12 and 30).
  - **p2:** Cog had `brace, brace` (line 14), so he moved and braced but could not attack. In round 4 Brask drew nothing and ended with 3 AP unused (line 37).
  - **p3:** Brask had `brace, brace` at lines 17 and 24, and drew nothing in round 4.
  - **p4:** Brask held `brace, brace` from line 19 to the end. His `play jab 5` was rejected for that reason (line 21).
  - All four reports name this problem. p4 calls brace "a hoarding trap… the cards also clog the hand". p1 says Brask "held brace, brace all game long". p2 and p3 report the same.
- **AP is still wasted.** 14 squad turns ended with `AP unused, lost` (p1: 6, p2: 3, p3: 4, p4: 1). Mine was used once.
  - If a unit discards its hand at the end of its turn, unplayed cards are lost, so the last AP gets a natural use: play brace or aim, or lose it.
  - A fresh hand of 2 every turn also makes reshuffles happen and be visible. The 6-card deck now reshuffles about every 3 turns.
- **MVP order:** this fixes the card cycle, which is part of MVP 1. The `flank` basic action is still missing from MVP 1. It should be the next step, after this card-cycle fix.
- **Balance is context only, not for this step:** Ada is too strong, Blightlings are too weak, jab is weak, and enemies waste AP.

## Tasks
1. **`game/core/src/cards.rs`**
   - Add `Deck::discard_hand(&mut self) -> Vec<Card>`. It moves every card from the hand to the discard pile, in hand order, and returns the moved cards. With an empty hand it returns an empty `Vec`.
   - Change `DECK_CYCLE_TEXT` to: `At the end of its turn a unit discards all unplayed cards. A played card goes to the discard pile. When the draw pile is empty, the discard pile is shuffled into a new draw pile.` Keep it one line, with no double spaces and the same ending.
   - Update the module doc ("Unplayed cards stay in the hand" is no longer true).
2. **`game/core/src/game.rs`, `end_turn`:**
   - Keep the existing order: zero the AP, clear `aimed`, log `… ends the turn (…)`.
   - Then, if the unit has a `Deck` with a non-empty hand, call `discard_hand` and log `{name} discards the unplayed hand: {card_keys}.`, for example `Brask discards the unplayed hand: brace, brace.`
   - All of this happens before the next unit's `begin_turn` and before `start_round`.
   - **Do not touch `braced`.** Brace still lasts until the unit's next turn starts.
   - The return value of `end_turn` (the `act` result) stays exactly as it is now. The discard appears only as an event.
3. **`EndTurn` action description** (`game.rs` around line 946): list the cards that will be discarded.
   - AP left and cards in hand: `End the turn of the active unit (1 AP unused, lost; unplayed cards discarded: brace).`
   - 0 AP and cards in hand: `End the turn of the active unit (unplayed cards discarded: brace, jab).`
   - Empty hand: the text stays as it is now.
4. **`RULES:` line** (`render_text`, around line 1175): replace `a unit draws up to {HAND_SIZE} cards at the start of its turn` with `a unit draws up to {HAND_SIZE} cards at the start of its turn and discards all unplayed cards at the end of it`. Keep it built from the constant.
5. **Update doc comments** for `start_turn_cards` and `end_turn`.
6. **`game/headless/src/main.rs`:** update the MCP `instructions` text (line 32, "draws up to …") so it says that unplayed cards are discarded at the end of the turn. Do not rename any tool.

## Acceptance criteria
- `cargo build`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
- These tests pass without changes to their expected values:
  - `SEED_7_MAP`
  - `three_enemies_spawn_deterministically`
  - `deck_shuffle_deterministic`
  - `defeat_when_all_squad_dead`
  - `reshuffle_when_draw_pile_empty`
  - all AI tests
  - all mine tests
- Existing tests may change only where the new rule changes the result:
  - `draw_at_turn_start`: the kept card is now in the discard pile, and Ada draws a fresh hand of 2 in round 2.
  - `end_turn_zeroes_ap`, only if its event checks need it. The `act` result `Ada ends the turn (3 AP unused, lost).` must stay the same.
  - The RULES and CARDS text, and the end-turn description texts.
- **New tests in `cards.rs`:**
  - `discard_hand_moves_all`: a hand `[Aim, Brace]` with discard `[Jab]` returns `[Aim, Brace]`. After it, the hand is empty and the discard pile is `[Jab, Aim, Brace]`. An empty hand returns an empty `Vec`.
- **New tests in `game.rs`:**
  - `unplayed_hand_discarded_at_end_turn`:
    - Setup: `Game::new(1)` and `test_set_piles(1, draw [Jab, Jab, Aim, Aim], hand [Brace, Brace], discard [])`.
    - `EndTurn` returns `Ada ends the turn (3 AP unused, lost).`
    - The next event is exactly `Ada discards the unplayed hand: brace, brace.`
    - Ada's piles are hand 0, draw 4, discard 2.
    - At Ada's next turn the events contain `Ada draws jab, jab. Hand: jab, jab.`
  - `every_turn_draws_full_hand`:
    - For seeds 1..=20, end every turn without playing a card for 6 rounds.
    - Every squad turn start has a `"<name> draws "` event with exactly `HAND_SIZE` cards.
    - At the start of each of their turns, every squad unit holds `HAND_SIZE` cards.
    - `all_cards()` of each deck always equals its starting deck, sorted, so no card is lost or duplicated.
    - At least one reshuffle event happens.
  - `brace_survives_discard`: Ada plays `brace` and ends the turn. Then `test_deck(1).braced` is true and the hand is empty. A following enemy attack on Ada shows `brace -20`, or `hit_chance` on Ada has `brace == BRACE_MODIFIER`.
  - `end_turn_description_lists_discards`: check the three cases from Task 3, which are AP and cards, 0 AP and cards, and an empty hand.
  - `render_shows_discard_rule`: `RULES:` contains `discards all unplayed cards at the end of it`, and the `CARDS:` line contains the new `DECK_CYCLE_TEXT`.
- **Determinism:** `replay_is_deterministic` and `replay_with_mine_is_deterministic` still give identical events and snapshots on two runs with the same seed.
- **Headless:** existing tests pass. A new test checks that the MCP instructions contain `discard`.

## Out of scope
- The `flank` basic action, which is the next step.
- These card changes:
  - changes to `HAND_SIZE`, deck contents, card values, card AP costs, or new cards
  - a "keep/reserve a card" option or a separate discard/cycle action
  - discarding at any other time
- Changes to HP, damage, AP, speed, range, enemy count, or the cover, flank, height, distance, aim or brace values.
- AI changes, including enemies using their spare AP. Enemies still have no deck.
- Warnings for wasteful plays, such as aim with no attack left or unused AP.
- Changes to the mine action or any use for minerals.
- Line of sight.
- Changes to the harness crate, metrics, call limits, `harness.toml` or `tools/`. Renaming the MCP tools `observe`, `actions`, `act` or `log`.
- Anything from MVP 2 or later. Changes to `docs/DESIGN.md`.
