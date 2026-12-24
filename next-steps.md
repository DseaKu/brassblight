# Next step: Slice 13: add the black market with new mechs and new pilots

## Why
- **The black market is the next item of MVP 3.** Materials, analysis, research and mech upgrades work (design 3.1, design 5). The black market and mission selection are missing.
- **Minerals have too little use.** The `game_over` entries show 9, 10, 11 and 4 collected minerals for p1 to p4. p1 reports that the use is not clear.
- **Permanent death has a small effect.** A free recruit gets the same stats and deck. p4 shows this: Tilda replaces Cog with no difference.
- **The squad stays weak.** Three of four first expeditions end in RETREAT. New mechs and pilots give a way to grow between expeditions.
- **The logs and the code show no new rule bug.** Some texts are not clear:
  - p3 log, round 3: the chance is 75%, the roll is 75, and the result is MISS. The state text does not give the rule.
  - p1 and p3: the unit shows `all 3 bonus levels reached`, but an offer is still open.
  - p3 and p4: ship events show `[round 0]` after expedition rounds.
  - p2: the ship roster does not show the deck. `Campaign::ship_text` confirms this.
  - p1: the ship text does not say where apex parts come from.

## Tasks
1. **Add mech models** (new module `game/core/src/market.rs`, `gear.rs`):
   - A `SquadMember` has a name, a mech model, an optional pilot trait and upgrades.
   - The model sets max HP, damage, range, speed and deck. The place sets only the id and the start hex.
   - `Game::squad_stats` and `Game::squad_deck` use the model, not the place.

   | Key | Max HP | Damage | Range | Speed | Deck | Cost |
   |---|---|---|---|---|---|---|
   | `strider` | 10 | 3 | 4 | 5 | `ADA_DECK` | 3 minerals |
   | `bulwark` | 10 | 3 | 1 | 3 | `BRASK_DECK` | 3 minerals |
   | `tinker` | 10 | 3 | 1 | 4 | `COG_DECK` | 3 minerals |
   | `rampart` | 15 | 3 | 1 | 2 | `BRASK_DECK` | 6 minerals |
   | `ripper` | 10 | 4 | 1 | 4 | `COG_DECK` | 8 minerals, 1 bio |

   - The start squad uses `strider`, `bulwark` and `tinker` for places 1, 2 and 3.
   - `Game::new(seed)` gives the same game as before.
2. **Add pilots with traits** (`market.rs`):

   | Key | Name | Trait | Effect | Cost |
   |---|---|---|---|---|
   | `agna` | Agna | gunner | +5 to hit on attack, jab and harpoon | 3 minerals |
   | `corvin` | Corvin | veteran | +2 max HP | 3 minerals |
   | `sabeth` | Sabeth | mechanic | `repair` restores up to 6 HP | 3 minerals |

   - Each pilot can be hired one time in a campaign.
   - The traits add to upgrades and mutation bonuses. The hit chance text shows `gunner +5`.
   - A turned pilot keeps the trait, as it keeps the upgrades.
3. **Add the ship actions** (`campaign.rs`):
   - `buy <model key> <unit id>` changes the mech of this place. The upgrades move to the new mech. The old mech is gone.
   - Reject `buy` if the mech already has this model.
   - `hire <pilot key> <unit id>` puts the pilot in this place. The old pilot leaves the crew. The mech and upgrades stay.
   - Each rejection gives all reasons, as `fit` does.
4. **Keep the roster rules:**
   - An extracted pilot keeps the name, trait, mech model and upgrades.
   - A dead or turned pilot is lost with the mech.
   - The free recruit stays, so the player can always launch. The recruit has no trait.
   - The recruit gets the start model of the place and no upgrades.
5. **Show the market** (`campaign.rs`, `game.rs`, `game/headless/src/main.rs`):
   - The ship text has a MARKET section with stats, deck, trait, cost and hired pilots.
   - The action list has one line for each model and each pilot, with `<unit id>`. Do not add one line for each unit.
   - The ship JSON has `market`. Each roster entry has `mech`, `trait` and `deck`.
   - The roster text shows the mech model, the trait and the deck of each place.
   - UNITS and the expedition JSON show the mech model and the trait.
   - Remove the fixed texts `Ada 4, others 1`. The range comes from the mech.
   - Update the MCP instructions and the tool descriptions.
6. **Make these texts clear:**
   - HIT CHANCE: add `a hit needs a roll (0 to 99) below the chance`.
   - With an open offer, the mutation text also shows the number of bonuses to choose.
   - Text outputs show `[ship]` for ship events. `log.jsonl` keeps round 0.
   - SHIP RULES list the source of each material. Apex parts come only from the destroyed Brassback.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- `slice11_measurements_rush_and_grow` passes without a change to its range.
- Core tests that the builder must add:
  - `Game::new(seed)` is equal to `with_squad` with the start squad.
  - Each of the five models gives its stats and deck in an expedition.
  - `buy` rejects a missing cost, an unknown unit id and the same model.
  - `buy` keeps the pilot, the trait and the upgrades.
  - `plating` adds to the max HP of `rampart`. `piston` adds to the damage of `ripper`.
  - `hire` rejects a missing cost and a second hire of the same pilot.
  - Each of the three traits has its effect in an expedition.
  - An extracted pilot keeps the model and the trait.
  - A dead pilot and a turned pilot give a recruit with the start model and no trait.
  - The same seed and actions give the same result for two expeditions with market purchases.
- Headless tests that the builder must add:
  - The batch `hire sabeth 1; launch` gives a session with Sabeth as unit 1.
  - `actions` on the ship shows the `buy` and `hire` lines with costs and locked reasons.
  - The ship state shows the deck of a recruit.
  - A ship event shows `[ship]` in the `log` tool.
  - The text of an open offer shows the number of bonuses to choose.

## Out of scope
- Mission selection, planet types, new apex monsters and ship upgrades. These are later slices.
- Escape device, one-use items, perks and new cards.
- Random market stock, sales of items and saved games.
- A ship screen or new sprites in `game/render`.
- Changes to enemy stats, hit chance base values, discard rule, blight clock, mutation values or material sources.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
- These player reports, which need no change:
  - The salvage warning. The action list already names the cards that the unit discards.
  - No carapace note on `jab`. A jab does 1 damage, which is the minimum.
  - `aim` with a dormant enemy. A dormant enemy in sight counts for `aim`.
  - The size of the `observe` output.
