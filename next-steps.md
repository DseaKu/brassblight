# Next step: Cards (Aim, Brace, Jab) with a per-unit deck, plus attack modifiers in events and legal actions in `act`

## Why
- **No engine bugs this cycle.** The session logs agree with the reports where the reports have evidence. Every "odd" behaviour that players reported is correct by the rules:
  - p2 saw Blightling b hit Brask at 50% and then at 70% (log lines 14 and 22). Brask stood on scrub (cover -25). In round 3, Blightling c was also next to him (flank +20), so 75 - 25 + 20 = 70.
  - p4 saw enemies hit Ada at 95% (lines 20 and 28). Two Blightlings were next to Ada, so the flank bonus applied.
  - p4 said Blightling a "did not attack Ada in round 1". Log line 1 shows that a finished its opening turn at (-3, -2) before Ada moved. Ada's hex (-2, -1) is at distance 2 from there.
  - The real problem: **enemy attack events show only the final chance** (`Blightling b attacks Brask [2]: 70% to hit, roll 11, …`). The squad's `actions` list shows the breakdown, but enemy attacks do not. p2, p3 and p4 could not explain the numbers. The design says agents must see everything a human can see.
- **A rejection reason was misleading (small).** p2 log line 20: `attack 6` returned only `Cog has 1 AP, an attack needs 2`. Cog at (-2, 1) was also at distance 2 from c at (0, 0). `illegal_reason` stops at the first failed check, so the range problem was hidden.
- **Unused AP is still wasted.** Of 40 squad `end_turn` actions in the four logs, 31 lost AP. Examples:
  - p1: 10 of 11.
  - p2: 9 of 10.
  - p3: 7 of 9.
  - p4: 5 of 10.

  The reason: 3 AP, with an attack costing 2 and a move costing 1, leaves 1 AP after "attack" or after "move + move". All four reports name this as the most frustrating part, for example p3's "Cog's 1-AP stall" and p1's "every unit wasted AP almost every turn". The last step said that cards would solve this.
- **Cards are the last missing MVP 1 feature.** Speed order, AP, basic actions and hit chance are in. Design §3.3 asks for cards that "are extra actions and cost AP", with "a deck for each unit". All reports say that no cards were offered.
- **Sessions end before the game does.** 3 of 4 sessions reached the call limit in round 4. The metrics show about 53 agent calls for 24–30 actions, so roughly half of all calls are `observe` and `actions` between acts. Cards add actions, so this gets worse unless `act` already returns the next legal actions. The builder is allowed to extend tool output.
- **Balance, as context only.** The game is still easy: p3 won in round 4, and the squad lost at most 6 HP per unit. Do not tune stats in this step. Tune them after MVP 1 has all of its features.

## Tasks
1. **Modifier breakdown in attack events** (`game.rs` `apply`, `Action::Attack`):
   - Use `HitChance::describe()` in the event head, for squad and enemies alike: `Blightling b attacks Brask [2]: 70% to hit (base 75, cover -25, flank +20), roll 11, HIT for 2 damage. Brask HP 6/10. AP left: 1.`
   - The `MISS` form changes in the same way.
2. **List every failed check in rejections** (`illegal_reason`):
   - Collect all failed checks and join them with `; `. Example: `Cog has 1 AP, an attack needs 2; Blightling c [6] is not adjacent (distance 2)`.
   - Checks that make the other checks meaningless still return alone: unknown id, off the map, and `on your side`.
3. **Legal actions after `act`** (`game/headless/src/main.rs`):
   - Move the list formatting of the `actions` tool into a helper.
   - Append that list (header `LEGAL ACTIONS for <name> [id] …`) to the output of a successful `act`, and also to an `act` error, unless the game is over.
   - Update the `act` tool description to say this. The `actions` tool stays as it is.
4. **Card model** (new module `game/core/src/cards.rs`, exported in `lib.rs`):
   - `enum Card { Aim, Brace, Jab }` with `key()` (`aim`, `brace`, `jab`), `ap_cost()` (1 for all) and a one-line `rules_text()`.
   - Constants:
     - `AIM_BONUS = 20`
     - `BRACE_MODIFIER = -20`
     - `JAB_DAMAGE = 1`
     - `HAND_SIZE = 2`
   - A component `Deck { draw: Vec<Card>, hand: Vec<Card>, discard: Vec<Card>, aimed: bool, braced: bool }`. Only squad units get it; enemies have no deck.
   - Starting decks (6 cards each, as constants):
     - Ada: aim ×3, jab ×2, brace ×1.
     - Brask: brace ×3, jab ×2, aim ×1.
     - Cog: aim ×2, jab ×2, brace ×2.
   - Add `Rng::shuffle<T>(&mut self, v: &mut [T])` (Fisher–Yates with `below`).
   - In `Game::new`, shuffle each deck with `self.rng` **after** the enemy spawns, in the order Ada, Brask, Cog. Shuffles never read the test-forced rolls.
5. **Drawing** (`begin_turn`, squad units only):
   - First set `braced = false`, because Brace lasts until the unit's next turn.
   - Then draw cards until the hand holds `HAND_SIZE`. When the draw pile is empty, shuffle the discard pile into a new draw pile and log `<name> shuffles N discarded cards into a new draw pile.` Stop when both piles are empty.
   - Log `<name> draws <keys>. Hand: <keys>.` only when at least one card was drawn.
   - Unplayed cards stay in the hand.
   - In `end_turn`, set `aimed = false`.
6. **Play action** (`game.rs`):
   - Add `Action::Play { card: Card, target: Option<u32> }`.
   - Text form: `play aim`, `play brace`, `play jab <unit id>`. Parse errors list the valid card keys, and the `unknown action` message adds the verb `play`.
   - `legal_actions_raw` lists play actions only when the unit has the card in hand and AP >= 1. Each card kind appears once, in enum order:
     - `play aim` when not aimed.
     - `play brace` when not braced.
     - `play jab N` for each adjacent enemy, by id.
   - A played card moves from the hand to the discard pile.
   - Effects and event texts:
     - **Aim:** sets `aimed`. Event: `Ada plays Aim: +20 to hit on her next attack or jab this turn. AP left: 2.` Use neutral wording instead if it is simpler, for example `…on the next attack or jab of Ada this turn`. Do not guess pronouns. The next attack or jab of that unit gets `aim +20` and then clears `aimed`.
     - **Brace:** sets `braced`. Event: `Brask plays Brace: attacks on Brask get -20 to hit until Brask's next turn. AP left: 0.` Every attack on a braced unit gets `brace -20`.
     - **Jab:** an attack on an adjacent enemy that does 1 damage and uses the normal hit chance and roll. Event: `Ada jabs Blightling a [4]: 75% to hit (base 75), roll 42, HIT for 1 damage. Blightling a HP 7/8. AP left: 0.` A kill destroys the target as usual.
   - `HitChance` gets the fields `aim` and `brace`. `describe()` lists the non-zero parts in this order: base, cover, flank, aim, brace. Clamping is unchanged.
   - `illegal_reason` for `Play`:
     - `Ada has no 'jab' card in hand (hand: aim, brace)`
     - `Ada has 0 AP, a card needs 1`
     - `jab needs a target: 'play jab <unit id>'`
     - The same target checks as for attack (`no living unit`, `on your side`, `not adjacent`).
     - `Ada is already aimed` and `Brask is already braced`.
7. **Showing cards** (`render_text`, `snapshot`, `legal_actions`):
   - Change the `RULES:` line to add `card = 1 AP, play with 'play <card> [target]'; a unit draws up to 2 cards at the start of its turn`. Keep `unused AP is lost at the end of a turn.`
   - Add a `CARDS:` line with the `rules_text()` of all three cards.
   - Under each squad unit in UNITS, add the line `      hand: aim, jab | draw pile 4 | discard 0 | status: aimed, braced`. Show `status: none` when the unit has no status.
   - Enemy lines are unchanged. The braced status of squad units must be visible, because it changes enemy hit chances.
   - JSON `UnitView`:
     - `cards`: `null` for enemies, otherwise `{hand: [keys], draw_pile: n, discard_pile: n}`. The draw order stays hidden.
     - `statuses: [..]`.
   - `ActionInfo` descriptions for play actions:
     - `play jab N`: `Jab Blightling a [4] at (q, r), HP 8/8, 1 damage, 75% to hit (base 75).`, and `hit_chance` is `Some`.
     - `aim` and `brace`: their `rules_text`.
   - Attack descriptions show `aim +20` while the unit is aimed.
   - Update the MCP `instructions` string and the tool descriptions in `main.rs` with the `play` examples. Do not rename any tool.
8. **AI** (`ai.rs`):
   - No behaviour change. Enemies have no deck, so they never get play actions.
   - Their attacks pick up `brace` through `hit_chance`.
   - Update the doc comment.

## Acceptance criteria
- `cargo build`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
- Existing tests are updated for the new attack event format, which now includes the breakdown in parentheses. They still pass, including:
  - `SEED_7_MAP`
  - `defeat_when_all_squad_dead`, for all listed seeds
  - `three_enemies_spawn_deterministically`
- New unit tests in core:
  - `starting_decks`: each squad unit has 6 cards with the given mix across draw pile and hand. Enemies have no `Deck`.
  - `deck_shuffle_deterministic`: two games with the same seed give the same hands and piles. At least one of seeds 1, 2, 3 gives a different hand order for Ada than another one, which shows that the shuffle is real.
  - `draw_at_turn_start`: on Ada's first turn she holds 2 cards and her draw pile holds 4. She plays one card and ends the turn. At her next turn she holds 2 cards again, and the event `Ada draws …` exists.
  - `reshuffle_when_draw_pile_empty`: use a test helper that sets the piles: empty draw pile, 3 discarded cards. After the next draw, the shuffle event exists, the hand holds 2 cards and the draw pile holds 1.
  - `play_aim`:
    - After `play aim`, `hit_chance` has `aim == 20`, the attack description contains `aim +20`, and AP has dropped by 1.
    - After one attack (forced roll), the aim is used up.
    - An aim that was not used is gone after `end_turn`.
    - `play aim` while aimed is rejected with `already aimed`.
  - `play_brace`:
    - A braced squad unit gets `brace -20` in the enemy's `hit_chance`, and the enemy attack event contains `brace -20`.
    - At the start of the unit's next turn, the brace is gone.
  - `play_jab`:
    - With a forced low roll, the target loses 1 HP and the event contains `jabs` and `HIT for 1 damage`.
    - With roll 99, the target keeps its HP, the event contains `MISS`, and the AP still drops by 1.
    - A jab after aim shows `aim +20`.
    - A jab can kill a target with 1 HP.
  - `play_rejections`, as substrings: `no 'jab' card in hand`, `needs a target`, `not adjacent`, `on your side`, `a card needs 1`, `already braced`.
  - `rejection_lists_all_reasons`: an attack with 1 AP on an enemy that is not adjacent gives an error that contains both `an attack needs 2` and `not adjacent`.
  - `enemy_attack_event_shows_breakdown`: an enemy attack on a squad unit on scrub with forced roll 99 gives an event that contains `(base 75, cover -25` and `MISS`.
  - `parse_roundtrip` also covers `play aim`, `play brace` and `play jab 4`. `play fly` gives an error that lists `aim, brace, jab`.
  - `render_shows_cards`: `render_text` contains `CARDS:`, a `hand:` line for each squad unit, and the new RULES text. The snapshot has `cards.hand` for squad units and `cards: null` for enemies.
  - `replay_is_deterministic`: still passes, and the script now contains at least one `Action::Play`. Adjust the policy if needed, for example by preferring a play action on some steps.
- New headless tests (`game/headless`):
  - `act_output_lists_next_legal_actions`: after a successful `act`, the output contains `LEGAL ACTIONS for` and `end_turn`.
  - `act_error_lists_legal_actions`: a rejected `act` output also contains the list.
  - `first_observe_shows_opening_events` still passes.

## Out of scope
- Cards for enemies, more card kinds than these three, card rewards, deck building, upgrades or mech classes.
- Changes to unit stats, HP, damage, AP, speed, the number of enemies, or hand size beyond `HAND_SIZE = 2`. Difficulty tuning comes in a later step.
- Enemy AI changes: targeting by hit chance or brace, cover seeking, retreat, or showing enemy intent or threat previews.
- Ranged attacks, distance and height modifiers, the `flank`, `mine` and `climb` actions.
- Showing the draw pile order. Shortening the observe JSON.
- Changes to the harness crate, metrics, call limits or `harness.toml`. Renaming the MCP tools `observe`, `actions`, `act` or `log`.
- Anything from MVP 2 or later. Changes to `docs/DESIGN.md`.
