# Next step: Slice 12: start MVP 3 with the ship, materials and mech upgrades, and fix `go`

## Why
- **MVP 2 has all its features.** These are the large map, fog, resources, threats, the apex, mutation and extraction. MVP 3 is the earliest incomplete MVP.
- **The MVP 2 balance stays weak.** All players retreat or lose in cycle 0027.
  - The `grow` script wins 10 of 20 games on seeds 1..20.
  - It wins only 18 of 80 games on seeds 21..100.
  - Do not tune this now. The ship upgrades change the balance.
- **Bug: `go` does not stop when the Brassback starts to hunt.** The logs and the code agree.
  - p3 log, round 2: "The Brassback starts hunting." appears. Ada then walks one more step toward it. Ada dies in round 3.
  - p1 log, round 15: the same event appears. Ada walks on from (0, -5) to (0, -6).
  - `Game::go` checks only for enemies in sight, seen wakes and AP. A batch already stops for this event.
- **An open turn at 0 AP is not clear.** p1 and p3 report it.
  - The logs show it: p1 round 2 (Cog) and p3 round 2 (Cog), both at (-1, 1).
  - The landing zone rule causes it, but the result does not say this.
- **Materials have no use.** The minerals go to a ship that does not exist (design 3.1).

## Tasks
1. **Stop `go` at the start of the hunt** (`Game::go`, `game/core/src/game.rs`):
   - Stop after the step that starts the hunt. Do this also if the Brassback is out of sight.
   - Add the reason `the Brassback starts hunting`. Do not show the position of a hidden Brassback.
2. **Explain the open turn:**
   - A squad unit can have 0 AP and an open turn on a landing-zone hex.
   - In this case, add a note to the `act` result and to `actions`.
   - The note says: the turn stays open for `extract`. Use `extract` or `end_turn`.
3. **Add the campaign** (new module `game/core/src/campaign.rs`):
   - A campaign has two phases: ship and expedition.
   - A new campaign starts on the ship with 4 minerals, 2 bio material and 0 apex parts.
   - The ship action `launch` starts an expedition.
   - Expedition 1 uses the session seed. Each later seed comes from the session seed and the expedition number (`core::Rng`).
   - The end of an expedition returns the campaign to the ship.
4. **Add the materials** (design 3.2):
   - `mine` gives 1 mineral, as now.
   - `salvage` also gives 2 minerals.
   - A destroyed Blightling gives 1 bio material. A turned pilot gives none.
   - The destroyed Brassback gives 2 apex parts.
   - VICTORY and RETREAT add the expedition materials to the ship stock.
   - DEFEAT loses the expedition materials. The ship stock stays.
5. **Add analysis, research and upgrades** (design 3.1). Each analysis and each research works once per campaign.

   | Analysis | Cost | Unlocks research |
   |---|---|---|
   | `analyse minerals` | 1 mineral | `plating` |
   | `analyse bio` | 1 bio | `lens`, `piston` |
   | `analyse apex` | 1 apex part | `piercer` |

   | Research | Cost | Upgrade effect on one mech |
   |---|---|---|
   | `research plating` | 2 minerals | +3 max HP |
   | `research lens` | 1 bio | +5 to hit on attack, jab and harpoon |
   | `research piston` | 2 minerals, 2 bio | +1 damage on the basic attack |
   | `research piercer` | 1 apex part, 2 minerals | the attacks of this mech ignore 1 carapace point |

   - `fit <key> <unit id>` costs 1 mineral. It needs the research.
   - Each mech has 2 equipment slots. A mech cannot fit the same upgrade two times.
   - Upgrades add to mutation bonuses. A turned pilot keeps the upgrades.
   - UNITS shows the upgrades. The hit chance text shows `lens +5`.
   - `Game::new(seed)` stays an expedition without upgrades. Add a constructor that accepts the upgrades of the squad.
6. **Add the roster:**
   - An extracted pilot keeps the mech and its upgrades.
   - A dead or turned pilot is lost. The mech and its upgrades are lost too.
   - On the ship, a free recruit with a basic mech fills each empty place. This is temporary until the black market exists.
   - A recruit has a new original name. The recruit uses the deck and the stats of the empty place.
   - Mutation, mutation bonuses, cards and HP loss do not go to the next expedition.
7. **Connect the headless mode** (`game/headless/src/main.rs`):
   - `observe` on the ship shows these items as text and JSON: stock, analysis, research, roster, upgrades and last expedition result.
   - `actions` on the ship lists the legal ship actions with costs. It also shows locked items and the reason.
   - `act` accepts `analyse`, `research`, `fit` and `launch`. A rejected action gives the reason.
   - A batch stops after `launch`. A batch also stops after the action that ends an expedition.
   - The log has one `game_over` entry for each expedition. Add the expedition number and all three materials.
   - Keep the fields of the `act` log entries. Use round 0 on the ship.
   - Update the MCP instructions and the tool descriptions.
   - Say clearly: the session starts on the ship, and `launch` starts the expedition.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- Core tests that the builder must add:
  - `go` stops at the start of a hidden hunt. The text does not contain the Brassback position.
  - `go` continues normally if the Brassback already hunts and stays out of sight.
  - Each material source gives the correct amount.
  - VICTORY and RETREAT keep the materials. DEFEAT loses only the expedition materials.
  - `analyse`, `research` and `fit` reject a missing cost, a missing requirement and a repeat.
  - `fit` rejects a third upgrade.
  - Each of the four upgrades has its effect in an expedition.
  - An extracted pilot keeps the upgrades. A dead pilot and a turned pilot are replaced without upgrades.
  - Mutation is 0 at the start of the next expedition.
  - The same seed and actions give the same result for two expeditions.
  - Expedition 1 without upgrades is equal to `Game::new(seed)`.
- Headless tests that the builder must add:
  - A new session starts on the ship.
  - The batch `analyse minerals; research plating; fit plating 1; launch` gives Ada +3 max HP.
  - A retreat returns to the ship, and a second `launch` works.
  - The log has two `game_over` entries after two expeditions.
  - The 0 AP note shows on a landing-zone hex.
- `slice11_measurements_rush_and_grow` passes without a change to its range.

## Out of scope
- Black market, mission selection, planet types, new apex monsters and ship upgrades. These are later MVP 3 slices.
- Saved games on disk. One process holds one campaign.
- Escape device, one-use items, perks and new cards.
- A ship screen in `game/render`. The render mode stays one expedition without upgrades.
- Changes to enemy stats, hit chance base values, discard rule, blight clock, `repair` or mutation values.
- New sprites, sound and menus.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
- These player reports, which need no change:
  - Enemies climb ridges. This is an existing rule in `ai.rs`. Only the 1-hex attack move does not climb.
  - No carapace note at mutation level 2 or higher. The carapace takes 0 damage then.
