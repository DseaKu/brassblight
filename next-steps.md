# Next step: Slice 21: add the escape device, record session results, and make three texts clear

## Why
- **MVP 1–4 features are in the build.** Two design items are not complete:
  - §3.1 and §4 name the escape device. The build does not have it.
  - §6 requires measurable results for each session. The `game_over` log entry has no damage taken and no mutation level.
- **Pilots die, and the player has no way to save them.**
  - p2 loses Cog (round 9) and Ada (round 12).
  - p3 loses Cog in round 11. The threat line shows `(lethal)` before this loss.
  - p1 and p4 leave with units at low HP.
- **The boiler text and the state do not agree for the players.**
  - p1 and p4 see the new speed at once. The text says "from the next round on".
  - `game.rs` changes the speed stat at once. Only the turn order changes at the next round.
- **The source of mutation is not clear.**
  - p2, p3 and p4 see mutation increase without kills. They do not connect this with the blight.
- **The carapace text is still not clear.**
  - p2 reads "no effect" as "the attack does no damage".
  - p4 does not understand "already ignore the full carapace".
- **Slice 20 misses its measurement target.**
  - `loot2` wins 25 games and `grow` wins 30. `TRAP_DAMAGE` 4 or 6 does not change this.
  - **Decision:** keep `TRAP_DAMAGE` = 6. Stop the cache tuning. Do not try to reach this target in this step.
  - The trap works in real games. p2 and p4 trigger traps and call them strong.

## Tasks

### A. Escape device (`gear.rs`, `campaign.rs`, `game.rs`)
1. Add `Upgrade::Escape` with the key `escape`. It uses one equipment slot.
2. `analyse minerals` unlocks its research. The research costs 1 mineral. `fit` uses the normal `FIT_COST`.
3. Add the expedition action `escape`. It costs 1 AP.
   - It is legal if the mech of the active unit has the device.
   - The unit leaves the map at once, from any hex.
4. The device works one time. At the return, the mech does not have it. The other upgrades stay.
5. An escaped unit keeps its pilot and its mech. The return removes its mutation, as for an extracted unit.
6. **Outcome rules:**
   - VICTORY: the apex is dead, and one unit or more extracts at L.
   - RETREAT: all other cases with one unit or more that extracts or escapes.
   - DEFEAT: no unit extracts or escapes.
7. **Materials:** they go to the ship only if one unit or more extracts at L. An escape alone does not carry them.
8. The action list states the effect. Example: `escape (1 AP): Cog leaves the map; the device is used; an escape carries no materials`.
9. The end text states the loss of materials. Also state that an escape does not count for VICTORY.
10. Use the turn-order code of `extract`. A batch must stop after `escape`, in the same way as after `extract`.
11. A BLIGHT WARNING for a unit with the device names `escape`. A THREATS line with `(lethal)` needs no change.

### B. Session results (`game.rs`, `campaign.rs`, `game/headless/src/main.rs`)
12. Count the damage that each squad unit takes.
13. Add `units` to the expedition report and to the `game_over` log entry. Each element has these fields:
    - `id`, `name`
    - `fate`: `extracted`, `escaped`, `dead` or `turned`
    - `round`: the round in which the unit leaves the game
    - `damage_taken`, `mutation`, `mutation_level`, `kills`
14. Add `apex_destroyed` to the same entry. Keep all current fields.
15. The LAST EXPEDITION text on the ship shows one short line for each unit.

### C. Window mode (`game/render`)
16. Add an unused key for `escape`. The panel shows the key only if the active mech has the device.
17. The ship screen can research and fit `escape`.
18. The panel does not cut the warnings or the end text.

### D. Clear texts
19. **Boiler:** `+1 max AP from the next turn of the unit on; -2 speed at once (speed sets only the turn order, which changes from the next round)`.
20. **BLIGHT line:** state the formula. Example: `BLIGHT 2/15 (rises each round; mutation of a squad unit = blight + 2 per own kill; a unit turns into an enemy at mutation 15)`.
21. **Carapace, full block by mutation:** `carapace 1 ignored: Ada has mutation level 1`.
22. **Carapace, jab at minimum damage:** `carapace 1 does not reduce this hit (minimum 1 damage)`.
23. **Level-up event above the carapace:** `(carapace 1: ignored since level 1)`.
24. **Rules text:** state that flank works for both sides. An enemy next to your unit gives +10 to another enemy.
25. **Batch result with a rejected action:** the first line states the partial result. Example: `PARTIAL: 3 of 4 actions done; action 4 was rejected.` Keep the `isError` value as it is now.
26. Update the rules text, the tool descriptions and `game/render/README.md`.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change to their ranges.
- You can change old test expectations only for the new texts, the new research and the new report fields.
- **Core tests to add:**
  - `escape` is illegal without the device and with 0 AP.
  - `escape` removes the unit, and the next unit gets its turn.
  - The device is not on the mech after the return. A second upgrade stays.
  - The escaped pilot and mech stay in the roster.
  - All units escape: the result is RETREAT, and the stock gets no materials.
  - One unit extracts and one unit escapes, with a dead apex: the result is VICTORY, and the stock gets the materials.
  - One unit escapes and the other units die: the result is RETREAT.
  - A dead apex with only escapes gives RETREAT and no pay.
  - The report shows the correct `fate`, `damage_taken`, `mutation`, `mutation_level` and `kills`.
  - Two runs with the same seed and actions give the same result.
- **Headless tests to add:**
  - The `game_over` entry has the new fields.
  - A batch stops after `escape`.
  - A batch with a rejected action starts with the `PARTIAL` line.
- **Render tests to add:**
  - The escape key gives the `escape` action only with the device.
  - The ship screen shows the `escape` research.
- Make one screenshot of the panel for a unit with the device. Report what you see.

## Out of scope
- Changes to apex, Blightling, squad, card, trap, cache, market, mutation, blight or carapace values.
- Changes to the hand limit, the keep rule or the deck contents.
- New cache targets and new measurement scripts.
- Ship upgrades, sensors and saved games.
- New enemy types, new sprites, new animations and sound.
- A change of a manifest status to `approved`.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
- These player reports need no change:
  - p1, enemy "flank +10": this is the normal rule. Task 24 explains it.
  - p3, the `mine` error names Cog: Cog is the active unit at that time.
  - p3, long `go` routes: the result already shows the route length.
  - p2 and p4, weak jab and strong enemies: balance stays for this step.
