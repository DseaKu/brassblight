# Next step: Slice 15: mission selection with three planets and two new apex monsters

## Why
- **Mission selection is the last missing item of MVP 3** (design 3.1, design 5). The ship has materials, analysis, research, upgrades and the black market.
- **Each expedition has the same apex.** All four players can hunt only the Brassback. p1 wins in round 13. p2, p3 and p4 end in RETREAT.
- **The design wants a choice.** The player selects a planet and its apex. At the start, only easy planets are open.
- **A mutation offer confuses a player** (p3). The p3 log shows the offer for Brask. Then `mutate claw` fails in the turn of Ada. The error does not name Brask.
- **A lethal attack has no mark** (p2). Cog has 6 HP, the Brassback does 6 damage, and Cog dies.
- **The carapace note disappears** (p2). The p3 log shows `HIT for 4 damage` with no carapace text.
- **`observe` is too long** (p2, p4). The JSON sends about 400 tiles, and many tiles are unseen.
- **Mechs are expensive for the income** (p3). No player buys a mech with success. The p4 report says `buy` works, but p4 does no `buy`.

## Tasks
1. **Add the planets** (new module `game/core/src/mission.rs`):

   | Key | Name | Level | Rock / scrub / ridge (%) | Apex |
   |---|---|---|---|---|
   | `rustmoor` | Rustmoor | easy, open | 12 / 18 / 8 (as now) | Brassback |
   | `fumefen` | Fume Fen | easy, open | 8 / 35 / 5 | Sporemaw |
   | `ironreach` | Iron Reach | hard, locked | 15 / 10 / 18 | Gearhorn |

   | Apex | HP | Damage | Speed | Range | Carapace | Apex parts | Pay for VICTORY |
   |---|---|---|---|---|---|---|---|
   | Brassback | 26 | 6 | 4 | 1 | 2 | 2 | 3 minerals |
   | Sporemaw | 34 | 4 | 3 | 2 | 0 | 2 | 3 minerals |
   | Gearhorn | 34 | 7 | 5 | 1 | 3 | 3 | 8 minerals, 3 bio |

   - Each apex has 3 AP, the id `APEX_ID` and the map glyph `A`.
   - Each apex uses the current roam, hunt and AI code. Do not add new AI behaviour.
   - Each planet has six Blightlings with the current values.
   - `HexMap::generate` uses one roll for each hex, as now. The planet sets the limits.
   - `Game::new(seed)` and `Game::with_squad` give Rustmoor. Their result does not change.
   - Add a constructor that takes the seed, the planet and the squad.
2. **Use the planet values everywhere** (`game.rs`, `apex.rs`):
   - Replace the fixed `APEX_NAME`, stats, carapace and parts with the values of the planet.
   - Events, rules, goal text, APEX SIGN, batch stop reasons and outcome texts show the correct apex name.
   - The CARAPACE rule shows the damage for this planet. It explains range 2 for the Sporemaw.
   - Add `PLANET: <name>` to the state text. Add `planet` and `apex.name` to the JSON.
3. **Add the ship action** (`campaign.rs`):
   - `select <planet key>` sets the planet for the next `launch`. It costs nothing.
   - The default is `rustmoor`. The selection stays after an expedition.
   - Iron Reach opens after one VICTORY on Rustmoor or Fume Fen.
   - A rejected `select` gives the reason: locked, selected already or unknown key.
   - A VICTORY adds the pay of the planet to the stock. RETREAT and DEFEAT give no pay.
   - The expedition report shows the planet and the pay.
   - The ship text and JSON have `PLANETS`. Show the level, terrain, apex values, rewards, lock state and victories.
   - SHIP RULES say that apex parts come from each destroyed apex.
4. **Tune the two new apex monsters** (`apex_tests.rs`):
   - Extend `measure_apex` so that it takes a planet and a squad.
   - The upgraded squad has `plating` on all units and `lens` on Ada.
   - You can change the Sporemaw HP from 28 to 48 and its damage from 4 to 6.
   - You can change the Gearhorn HP from 28 to 40 and its damage from 6 to 7.
   - Report the result table with seeds 1 to 20.
5. **Fix the four clarity problems:**
   - Mutation offer event: add `Brask chooses in the turn of Brask (0 AP).`, with the correct name.
   - A rejected `mutate` names each other unit that has an open offer.
   - THREATS adds `(lethal)` when the damage is equal to or more than the target HP. Use the damage after Scale Plates.
   - Apply this mark to the planned target and to `also in range`. Add `lethal` to the JSON.
   - Attacks on an apex with carapace always show `(carapace -N)`, also `-0`. This includes the preview and the result.
6. **Make `observe` shorter** (`game/headless/src/main.rs`):
   - The JSON `tiles` list contains only visible and remembered hexes.
   - Add `unseen_tiles` with the count of the other hexes.
   - The core snapshot does not change.
   - Update the MCP instructions and the tool descriptions for this change and for `select`.
7. **Show the missions in the window mode** (`game/render`):
   - The ship view shows the three planets, the selected planet, the apex and the lock state.
   - A click selects a planet. Key `P` selects the next open planet.
   - A click on a locked planet shows the reason.
   - The expedition panel shows the correct apex name. Do not add rows.
   - The new apex monsters use the `blightling` sprite, as the Brassback does now.
   - Add `sporemaw` and `gearhorn` to `assets/manifest.toml` with the status `needs-sprite`.
   - Do not write rules in `game/render`. Update `game/render/README.md`.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- `slice11_measurements_rush_and_grow` passes without a change to its range.
- You can change old test expectations only for new texts, new signatures, pay and `tiles`.
- A new measurement test passes with seeds 1 to 20:
  - Fume Fen, start squad, `grow` script: 8 to 16 victories.
  - Iron Reach, start squad, `grow` script: fewer victories than Rustmoor.
  - Iron Reach, upgraded squad: 4 victories or more, and more than the start squad.
- If a range is not possible inside the tuning limits, report the table and the reason. Do not change other rules.
- Core tests that the builder must add:
  - `Game::new(seed)` is equal to the new constructor with Rustmoor and the start squad.
  - Each planet gives its apex name, stats and carapace.
  - The same seed, planet and actions give the same result.
  - The Sporemaw attacks from distance 2.
  - `select ironreach` fails before a VICTORY and works after a VICTORY.
  - A VICTORY adds the pay and apex parts. RETREAT and DEFEAT add no pay.
  - A rejected `mutate` names the unit with the open offer.
  - `(lethal)` shows at the exact HP limit. It does not show one HP above the limit.
  - `(carapace -0)` shows at a sufficient mutation level.
- Headless tests that the builder must add:
  - The batch `select fumefen; launch` gives a session on Fume Fen with the Sporemaw.
  - `actions` on the ship shows the `select` lines, with the locked reason for Iron Reach.
  - `tiles` has no unseen hex, and `tiles` plus `unseen_tiles` gives 469.
- Render tests that the builder must add:
  - A click and `P` select a planet. A locked planet shows its reason.
  - Every legal ship action has a key or a click.
  - The ship view fits, with no cut rows.
  - The expedition panel shows `Sporemaw` on Fume Fen.
- Make one screenshot of the ship view. Report what you see.

## Out of scope
- New AI behaviour, new enemy types, traps and points of interest.
- Escape device, one-use items, perks, new cards, ship upgrades and saved games.
- New sprites, sound and animations.
- Changes to the Brassback values, Blightling values, squad values, market costs or mutation values.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
- These player reports need no change:
  - p1, mutation rises with no kill: the blight causes this, and the BLIGHT rule says it.
  - p1, "unstable": the TURNING rule already defines it.
  - p1, `hire` removes mutation: the return to the ship removes all mutations (design 3.1).
  - p4, the Brassback does not move: the p4 log shows normal roam and hunt turns.
  - p3, `go` stops before a wreck: the result text already gives the reason.
  - p4, `AP 0/3` before a turn: this is not necessary for this step.
