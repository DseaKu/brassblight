# Next step: Slice 14: the black market with new mechs and new pilots, in text mode and window mode

## Why
- **The black market is the next item of MVP 3** (design 3.1, design 5). The black market and mission selection are missing.
- **The owner postponed this plan in cycle 0028.** The window step is now built. The builder report says that the gate passes.
- **The squad stays weak.** All four players end expedition 1 in RETREAT. The Brassback stays alive. New mechs and pilots give a way to grow.
- **Permanent death has a small effect.** A free recruit gets the same stats and deck. In p3, Brask dies and Tilda takes the place with no difference.
- **Materials need more uses.** The reports show about 4 to 6 minerals from a successful first expedition.
- **One text is wrong.** UNITS says `all 3 bonus levels reached` while an offer is still open (p2, p4). `Game::mutation_text` confirms this.
- **Ship events show `[round 0]`** after expedition rounds (p1).
- **The ship screen has little free space.** It has about 50 rows, and it uses most of them now. The market needs its own view.

## Tasks
1. **Add mech models** (new module `game/core/src/market.rs`, `gear.rs`):
   - A `SquadMember` has a name, a mech model, an optional pilot trait and upgrades.
   - The model sets max HP, damage, range, speed and deck. The place sets only the id and the start hex.
   - `Game::squad_stats` and `Game::squad_deck` use the member, not the place.
   - The start squad uses `strider`, `bulwark` and `tinker` for places 1, 2 and 3.
   - `Game::new(seed)` gives the same game as before.

   | Key | Max HP | Damage | Range | Speed | Deck | Cost |
   |---|---|---|---|---|---|---|
   | `strider` | 10 | 3 | 4 | 5 | `ADA_DECK` | 3 minerals |
   | `bulwark` | 10 | 3 | 1 | 3 | `BRASK_DECK` | 3 minerals |
   | `tinker` | 10 | 3 | 1 | 4 | `COG_DECK` | 3 minerals |
   | `rampart` | 15 | 3 | 1 | 2 | `BRASK_DECK` | 6 minerals |
   | `ripper` | 10 | 4 | 1 | 4 | `COG_DECK` | 8 minerals, 1 bio |

2. **Add pilots with traits** (`market.rs`):

   | Key | Name | Trait | Effect | Cost |
   |---|---|---|---|---|
   | `agna` | Agna | gunner | +5 to hit on attack, jab and harpoon | 3 minerals |
   | `corvin` | Corvin | veteran | +2 max HP | 3 minerals |
   | `sabeth` | Sabeth | mechanic | `repair` restores up to 6 HP | 3 minerals |

   - The player can hire each pilot one time in a campaign.
   - A trait adds to upgrades and mutation bonuses. The hit chance text shows `gunner +5`.
   - A turned pilot keeps the trait.
   - The `repair` text and JSON show the value of the active unit.
3. **Add the ship actions** (`campaign.rs`):
   - `buy <model key> <unit id>` changes the mech of this place. The upgrades move to the new mech. The old mech is gone.
   - Reject `buy` if the mech already has this model.
   - `hire <pilot key> <unit id>` puts the pilot in this place. The old pilot leaves the crew. The mech and upgrades stay.
   - Each rejection gives all reasons, as `fit` does.
   - The action list has one line for each model and each pilot, with `<unit id>`.
   - Such a line is legal when one unit or more can take it. It names these unit ids.
   - Add a public getter that gives the legality and the reason for one `ShipAction`.
4. **Keep the roster rules:**
   - An extracted pilot keeps the name, trait, mech model and upgrades.
   - A dead or turned pilot is lost with the mech.
   - The free recruit stays, so the player can always launch. The recruit has no trait.
   - The recruit gets the start model of the place and no upgrades.
5. **Show the market in text mode** (`campaign.rs`, `game.rs`, `game/headless/src/main.rs`):
   - The ship text has a MARKET section with stats, deck, trait, cost and hired pilots.
   - The ship JSON has `market`. Each roster entry has `mech`, `trait` and `deck`.
   - The roster text shows the mech model, the trait and the deck of each place.
   - UNITS and the expedition JSON show the mech model and the trait.
   - Replace fixed range texts such as `Ada 4, others 1`. The range comes from the mech.
   - Update the MCP instructions and the tool descriptions.
6. **Show the market in the window mode** (`game/render`):
   - Add a market view on the ship. Key `M` or a click on a line opens and closes it.
   - The market view shows the stock, the roster, the models and the pilots. It shows costs and reasons.
   - The player selects a model or a pilot, then the mech, as with `fit`.
   - `Esc` cancels a selection. Without a selection, `Esc` closes the market view. `L` still does `launch`.
   - The roster shows the mech model and the trait. Keep the sprite of the place.
   - In the expedition panel, add the model and the trait to an existing line. Do not add rows.
   - `--screenshot` with `--market` shows the market view.
   - Do not write rules in `game/render`. Update `game/render/README.md`.
7. **Make these texts clear:**
   - With an open offer, the mutation text shows the number of bonuses to choose. It does not say only `all 3 bonus levels reached`.
   - HIT CHANCE: add `a hit needs a roll (0 to 99) below the chance`.
   - Text outputs show `[ship]` for ship events. `log.jsonl` keeps round 0.
   - SHIP RULES list the source of each material. Apex parts come only from the destroyed Brassback.
8. **Change the mutation keys in the window mode** (`game/render`):
   - `Q`, `W` and `T` take bonus 1, 2 and 3 of the open offer. Remove `F1`, `F2` and `F3`.
   - Reason: on a Mac keyboard, `F1` to `F3` change the brightness and need `fn`. The click stays.
   - Update the key hints, the tests and `game/render/README.md`.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- `slice11_measurements_rush_and_grow` passes without a change to its range.
- You can change old test expectations only for new texts and new signatures.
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
  - A unit at level 3 with an open offer shows the number of bonuses to choose.
- Headless tests that the builder must add:
  - The batch `hire sabeth 1; launch` gives a session with Sabeth as unit 1.
  - `actions` on the ship shows the `buy` and `hire` lines with costs and locked reasons.
  - The ship state shows the deck of a recruit.
  - A ship event shows `[ship]` in the `log` tool.
- Render tests that the builder must add:
  - `M` and a click open and close the market view.
  - `Q`, `W` and `T` take the correct bonus. `F1` to `F3` do nothing.
  - Keys and clicks alone can do one `buy` and one `hire`.
  - A `buy` or `hire` that is not legal shows its reason and does not change the state.
  - Every legal ship action, with each unit id, has a key or a click.
  - The text of the market view and of the ship view fits, with no cut rows. Test this with a selection open.
- Make one screenshot of the market view and one of the ship view. Report what you see.

## Out of scope
- Mission selection, planet types, new apex monsters and ship upgrades. These are later slices.
- Escape device, one-use items, perks and new cards.
- Random market stock, sales of items and saved games.
- New sprites, sound and animations.
- Changes to enemy stats, carapace, hit chance base values, discard rule, blight clock, mutation values or material sources.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
- These player reports, which need no change:
  - p3, discard near the Brassback: the Brassback hunts at that time, so it counts as awake. The rule works.
  - p3, no possible win: the carapace takes no damage off from mutation 6 (`apex::hit_damage`). The players did not reach this value.
  - p4, `play harpoon 2`: the number is the target id, and unit 2 is Brask. The message is correct.
  - p4, mutation without kills: the blight causes it. The BLIGHT rule says this.
  - p1, Steam Heart: `Game::mutate` does not change the AP or the turn order of the current round.
  - p2 and p3, long `observe` output and salvage wording: not necessary for this step.
