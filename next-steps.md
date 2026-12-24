# Next step: Slice 11: close MVP 2 with field repair, a later blight and clear warnings

## Why
- **All MVP 2 features exist, but the growth path is too weak (pillar 2).** Slice 10 misses its balance target.
  - `grow` wins 8 of 20 games on seeds 1..20. The target is 10 to 16.
  - On seeds 21..100, `grow` wins 20 of 80 games and loses 55.
- **The squad cannot recover.** Only Patch from one wreck and the Regrowth bonus give HP.
  - p2 loses Cog and Brask. p4 loses Cog and Brask. p3 loses Ada.
  - p4 reports that it had no way to heal.
- **The mutation clock is short.** The builder reports that a unit with 3 kills turns in round 12. The median `grow` game ends in round 13.
- **A kill can turn a unit without a warning.**
  - p4 log: Ada kills, gets to mutation 15 and turns. The squad loses the game.
- **A bonus can be useless.**
  - p1 log: Brask takes `regrow` near mutation 12. Regrowth then stops.
- **The harpoon text is wrong for players.** "Only from a wreck" describes the source of the card.
  - p1 and p4 do not know where they can play it.
  - p4 thinks that the unit must stand on the wreck. The code has no such rule.
  - p1 log: Brask holds 2 `harpoon` cards until round 15.
- **The label `highest level` is not clear** (p1, p3).
- After this step, MVP 2 is closed. The next step starts MVP 3.

## Tasks
1. **Add the basic action `repair`** (design 3.3; `game/core/src/game.rs`):
   - Add `REPAIR_AP = 2` and `REPAIR_HP = 3`.
   - A squad unit restores up to `REPAIR_HP` HP to itself, not above max HP.
   - `repair` is legal only if all these conditions are true:
     - The unit has HP below max HP.
     - The unit has `REPAIR_AP` AP or more.
     - No awake enemy in sight is `DISCARD_RANGE` hexes or less from the unit.
   - A turned pilot and other enemies never repair.
   - The action preview shows the HP gain.
   - A rejected `repair` gives the reason.
   - Log each repair with the unit name and the new HP.
   - Add `repair` to JSON, the rules text, the legend, the MCP instructions and the tool descriptions.
2. **Update the batch** (`act_batch` in `game/headless/src/main.rs`):
   - After a turn that ends without `end_turn`, stop before `repair`. Use the same rule as for `salvage`.
3. **Add the render key** (`game/render`):
   - Add a free key for `repair`. Show the key hint as for `salvage`.
   - Update `game/render/README.md`.
4. **Warn before a kill** (previews of `attack`, `jab` and `harpoon`):
   - Show the warning only if the hit damage is equal to or more than the target HP.
   - Calculate the mutation of the attacker after the kill.
   - If this value is 12 to 14, show it with `unstable`. If the unit has Regrowth, show that Regrowth stops.
   - If the unit turns at its next turn, say this clearly.
   - Include the blight rise at the next round start in this check.
   - Example: `[a kill gives Ada mutation 15: Ada turns at the start of its next turn, before it can act]`.
5. **Correct the texts:**
   - `harpoon` and `patch` (`cards.rs`): "You get this card only from a wreck. You can play it on any hex."
   - `mutate regrow`: show that it works only below mutation 12, and show the current mutation. At 12 or more, say that it has no effect.
   - Replace `highest level` with `all 3 bonus levels reached`.
   - `BLIGHT WARNING`: say that the unit turns at the start of its turn, before it can act.
6. **Balance the clock and the repair** (`apex_tests.rs`):
   - Both scripts use `repair` if it is legal and the unit misses `REPAIR_HP` HP or more.
   - Use `repair` only if the script has no better attack or card. Do not use it at a blight warning.
   - Target for seeds 1..20: `grow` wins 10 to 16 games. `rush` wins 6 games or fewer, and fewer than `grow`.
   - You can change these values:
     - `MUTATION_PER_ROUND_AFTER`: 3 to 6.
     - `REPAIR_HP`: 2 to 5.
     - `APEX_HP`: 24 to 36.
     - `APEX_DAMAGE`: 5 or 6.
   - `TURN_LIMIT` stays 15. `MUTATION_LIMIT` stays 12.
   - If you get to the target, set the test range back to 10 to 16. Change the slice label.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- Core tests that the builder must add:
  - `repair` restores `REPAIR_HP` HP, costs `REPAIR_AP` AP and does not go above max HP.
  - `repair` is not legal at full HP or with 1 AP.
  - `repair` is not legal with an awake enemy in sight at 6 hexes. It is legal at 7 hexes.
  - A dormant enemy near the unit does not stop `repair`.
  - The kill warning shows only for a hit that can kill.
  - The kill warning includes the blight rise at the next round.
  - The `regrow` text at mutation 11 and at mutation 12 is correct.
  - The same seed and actions give the same result with `repair`.
- Headless test: `repair` in a batch does not run after an automatic turn change.
- Render test: the key runs `repair` only if it is legal.
- Write these numbers in the commit message, for each script:
  - Victories, retreats, defeats, squad deaths, turned pilots, repairs and the median end round.
  - Give the numbers for seeds 1..20 and seeds 21..100. Select values with seeds 1..20 only.
- If you cannot get to the target, report the best values and the reason.

## Out of scope
- MVP 3 work: ship, research, materials between runs, market, saved games.
- A `discard` action for cards, new cards, perks, one-use items or a use for minerals.
- Changes to the discard rule, card values, hit chance values or mutation bonus values.
- Changes to Blightling stats, apex movement, sight, `SIGNS` or `APEX SIGN`.
- The report that the Brassback waits before it moves (p3). The log shows that it moves on its next turn.
- The report that the hand preview is wrong (p4). The preview applies to `end_turn` with the current AP.
- New sprites, sound and menus.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
