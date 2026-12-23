# Next step: Slice 7: mutation levels with 1-of-3 bonuses, stronger Blightlings, late blight warning fix

## Why
- **The core loop works.** All 4 sessions of cycle 22 finish.
  - p1 wins in round 11.
  - p3 wins in round 15.
  - p4 wins in round 16.
  - p2 retreats in round 17 with 2 kills.
- **MVP 2 is not complete.** Mutation bonuses and the apex monster are missing.
  - Pillar 2 says "Grow before you hunt". Pillar 3 says "Mutation is power and danger".
  - The blight clock gives danger only. A kill gives the squad no power and no choice.
  - Growth must come before the apex. This step adds growth.
- **Combat is not dangerous.** The logs show this.
  - Squad combat damage is 6 (p1), 6 (p2), 9 (p3) and 9 (p4), from 30 HP.
  - The squad destroys 11 Blightlings. No unit dies.
  - p1 and p3 call the Blightlings too weak. p4 says they hit hard, but no unit of p4 is in real danger.
  - The new bonuses make the squad stronger. Thus the Blightlings must also get stronger.
- **Real bug: the blight warning can come too late.**
  - A unit dies at the start of its turn.
  - `blight_warnings` (`game.rs`, `too_late`) uses `arrival > death_round`. An arrival in the death round is also too late.
  - The builder of slice 6 reports this problem in `runs/cycle-0022/build-attempt-1.md`.
- **Smaller gap: `go` takes long routes without a reason.**
  - p1 log line 6: Brask walks 3 steps to (-1, 3). The target (3, 2) is still 4 hexes away.
  - p3 also reports a route that goes around rock.

## Tasks
1. **Fix the blight warning** (`game/core/src/game.rs`, `blight_warnings`):
   - A unit is too late when `arrival >= death_round`.
   - The active unit that arrives in this round stays safe, because its burn of this round is done.
2. **Personal mutation** (new module `game/core/src/mutation.rs`, `game.rs`):
   - The mutation of a squad unit is `blight + KILL_MUTATION * own kills`. `KILL_MUTATION` is 2.
   - The unit that does the last hit gets the kill. A jab kill counts.
   - The blight burn starts for a unit when its mutation is `MUTATION_LIMIT` or more. It does not use the shared blight level alone.
   - `blight_warnings` uses the burn round of each unit. Keep one helper for "rounds until the limit of this unit".
   - `BLIGHT x/12` stays the shared time part.
   - Display the value on each squad line in UNITS: `mutation 5/12 (level 1, next at 6)`.
3. **Levels and offers:**
   - `MUTATION_LEVELS` is `[3, 6, 9]`. Each level gives one choice.
   - When a unit reaches a level, it gets an offer of 3 different bonuses that it does not have.
   - Draw offers from a separate `Rng` that comes from the seed. Maps, spawns, decks and attack rolls must not change.
   - If a unit reaches two levels, show one offer at a time.
   - Log `Cog reaches mutation level 1. Choose: mutate hide, mutate claw, mutate eye.`
4. **Six bonuses** (each unit can have each bonus one time):

   | Key | Name | Effect |
   |---|---|---|
   | `hide` | Thick Hide | +4 max HP and +4 HP, at once |
   | `claw` | Brass Claw | +1 damage on the basic attack (not on jab) |
   | `eye` | Lens Eye | +10 to hit on attack and jab. Show it as `mutation +10` in the hit breakdown |
   | `plates` | Scale Plates | each enemy hit does 1 less damage (minimum 1) |
   | `heart` | Steam Heart | +1 max AP and -2 speed. It starts at the next turn or round |
   | `regrow` | Regrowth | +1 HP at the start of each turn, up to max HP. It stops when the mutation of the unit is at the limit |

5. **The `mutate <key>` action** (`Action`, `legal_actions`, `act`):
   - It costs 0 AP. Only the active unit can use it, and only for a key in its offer.
   - It does not block other actions. The offer stays until the unit chooses.
   - List the `mutate` actions first in LEGAL ACTIONS, with the effect text. `end_turn` stays last.
   - A rejected `mutate` gives the reason and the keys of the offer.
   - Add a line at the end of the actions list: `MUTATION: Cog has a free bonus to choose (0 AP).`
6. **Batch rules** (`batch_stop_reason`, `headless/src/main.rs` `act_batch`):
   - A batch stops when a squad unit reaches a new mutation level.
   - `mutate` does not run after an automatic turn change, the same as `play` and `end_turn`.
7. **Balance:** set `ENEMY_DAMAGE` from 3 to 4. Make no other balance change to the enemies.
8. **`go` route text** (`game.rs`, `go`):
   - When the path is longer than the hex distance, add `Route: 7 steps (straight distance 4).`
   - Put this sentence before `Stopped:`.
9. **State, texts and docs:**
   - JSON squad units get `mutation`, `mutation_level`, `mutations` and `mutation_offer`.
   - Update the rules text, `SPEED_RULE` (a unit with Steam Heart has 4 AP), the MCP instructions and the tool descriptions.
   - `game/render`: handle the new `Action` variant so that the crate builds. An `--actions` file must accept `mutate`.
   - Update `game/render/README.md`.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- Core tests that the builder must add:
  - A unit with an arrival round equal to a death round of `round + 2` or later gets a warning. An earlier arrival gets no warning.
  - A kill adds 2 mutation to the killer only.
  - At mutation 3, 6 and 9 the unit gets an offer of 3 different bonuses that it does not have.
  - The same seed and the same actions give the same offers. The map, spawns and hands of seeds 1..5 do not change.
  - Each of the six bonuses has its effect. `regrow` stops at the limit and does not go above max HP.
  - `mutate` with a key that is not in the offer is rejected. No AP changes.
  - A unit with 2 kills burns 4 rounds before a unit with 0 kills. Its warning shows the correct death round.
  - With 0 kills, the burn starts in the same round as before.
  - The `go` route text shows only on a longer path.
  - A Blightling hit does 4 damage, and 3 damage against `plates`.
- Headless tests:
  - A batch stops at a new mutation level.
  - A `mutate` after an automatic turn change does not run.
  - `observe` shows the offer as text and JSON.
- Update the old tests that use an enemy damage of 3.
- Measured numbers for the commit message, seeds 1..20, with a script that hunts, fights and takes the first offered bonus:
  1. The round of the first mutation choice: min, median and max.
  2. Squad HP lost in combat and squad deaths, with enemy damage 3 and with 4.
  3. The number of victories, retreats and defeats, with enemy damage 4.

## Out of scope
- The apex monster, pack behavior, new enemy types, enemy mutation.
- A pilot that mutates completely and becomes an enemy. The blight burn stays the only end state.
- Changes to hit chance base values, aim, brace, jab, deck contents, the discard rule, the dormant rule, spawn, ranges or the blight constants.
- Healing other than `hide` and `regrow`. A use for minerals.
- Changes to sensing, signs or `go` path selection.
- New keys or panel layout in the render mode, new sprites, sound, menus, save games.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
