# Next step: Slice 20: replace the bore item with a steam trap, and make the carapace text clear

## Why
- **MVP 1–4 features are in the build.** This step uses design §3.2: "One-use items, for example traps". It supports pillar 1, "Hunt the apex", and pillar 2, "Grow before you hunt".
- **Caches still do not pay off.** `slice19_measurements` gives `grow` 30 victories and `loot2` 23 victories. Slice 19 missed its target.
- **`bore` is a weak item and a trap for the player.**
  - On Rustmoor, the carapace is 1. A unit with mutation level 1 ignores it fully.
  - `play bore` stays legal for this unit (`game.rs`, `Card::Bore`). The code checks only for an apex with a carapace in sight.
  - The player then loses 1 AP and 1 use for no effect.
  - In p1 and p3, Brask finds `bore x3` and never plays it.
- **The fight repeats the same actions.**
  - p4: "many turns were the same attack-attack-end cycle".
  - p3: "Many turns were one or two attacks with misses".
  - A trap adds a choice of position.
- **All 4 players do not understand the carapace note.** They ask why "mutation level 1 ignores it".
- **The boiler text is not exact.** p4 sees the new speed at once. The text says "from the next turn".

## Tasks

### A. Replace `bore` with `trap` (`cards.rs`, `cache.rs`, `game.rs`)
1. Remove `bore`: the card, its rules, its texts, its script rule in `apex_tests.rs` and its tests.
2. Every planet then has these caches: `surge`, `trap`, boiler and barrel.
3. A `trap` cache gives `ITEM_USES` uses, in the same way as the other one-use item.

### B. Trap rules
4. Add the action `play trap <q> <r>`. It costs 1 AP and 1 use.
5. The target hex must be adjacent to the unit and passable. It must have no unit and no trap.
6. The action list shows each legal target hex.
7. A trap stays on the map until an enemy triggers it.
8. A trap triggers when an enemy completes a move to the trap hex or to an adjacent hex.
   - This applies to Blightlings, the apex and turned pilots. It does not apply to squad units.
   - Put the check in the common move code. Then hunt moves and roam moves both use it.
   - One move triggers only one trap.
9. The effect:
   - The enemy takes `TRAP_DAMAGE` = 4. This damage ignores the carapace.
   - The enemy loses all its remaining AP, and its turn ends.
   - A roaming apex starts to hunt. A dormant enemy wakes.
10. The event always appears, also outside sight. Example: `The trap at (2, -1) snaps: Brassback [10] takes 4 damage. HP 24/28.`
11. A trap can kill.
    - The unit that placed the trap gets the kill and the mutation. A unit that left the map gets nothing.
    - The squad collects the materials as usual.
    - **Caution:** `destroy` assumes that the active unit never dies in its own turn. A trap breaks this rule. Correct the turn order for this case.

### C. Show the traps
12. **Text mode:** Show each trap on the map with an unused glyph, for example `T`. Add a TRAPS line.
13. **JSON:** Add `traps` with the position and the unit id of the owner.
14. **THREATS:** If a trap stops the planned path of an enemy, show `[trap at (q, r) stops it]`. Do not show an attack or `(lethal)` for this enemy.
15. **Window mode:**
    - Add a `trap` sprite in `game/sprites`. Add its entry to `assets/manifest.toml` with status `draft`.
    - The player presses the item key and then clicks a target hex. `Esc` cancels.
    - The panel shows the trap items.

### D. Measure
16. Change the script rules in `apex_tests.rs`. A unit with a trap places it if all these conditions apply:
    - The apex hunts, is in sight and is 5 hexes or less from the unit.
    - A legal target hex is 2 hexes or more from the apex.
    - No other trap is on the map.
    - The script then selects the legal target hex nearest to the apex.
17. Add the ignored test `slice20_measurements` for `grow`, `loot2` and `loot`. Use Rustmoor and seeds 1–100.
    - Also report the number of traps that the units place and trigger.
18. Target: `loot2` wins at least as many games as `grow`, and 60 games or fewer.
19. If `loot2` wins fewer games than `grow`, set `TRAP_DAMAGE` to 6. If it wins more than 60, set it to 3.
20. Write the numbers in the doc comment of the test. If you miss the target, report this.

### E. Texts
21. Change the carapace note for the mutation case. Example: `carapace 1: no effect (Ada has mutation level 1; each level ignores 1 carapace point)`.
22. Add this fact to the level-up event on planets with a carapace. Example: `Cog reaches mutation level 1 (its hits now ignore 1 carapace point).`
23. Change the boiler text: `+1 max AP from the next turn of the unit on and -2 speed from the next round on (speed sets only the turn order)`. Check this against the code first.
24. Update the rules text, the tool descriptions and `game/render/README.md` for the trap.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change to their ranges.
- You can change old test expectations only for `bore`, the trap and the new texts.
- **Core tests to add:**
  - `play trap` removes 1 use and 1 AP.
  - It is illegal on a non-adjacent hex, a blocked hex, a unit hex and a trap hex.
  - An enemy move next to a trap triggers it. A squad move does not.
  - The trap damage ignores the carapace.
  - The triggered enemy makes no attack in that turn.
  - A trap starts the hunt of a roaming apex.
  - A trap kills an active enemy. The next unit then gets its turn.
  - A trap kills the apex. The game shows the return message.
  - The owner gets the kill mutation.
  - THREATS shows the trap stop.
  - Two runs with the same seed and actions give the same result.
- **Render tests to add:**
  - The map shows a trap.
  - The player places a trap with the item key and a click.
  - The panel does not cut the warnings in random games.
- Make one screenshot with a trap on the map. Report what you see.

## Out of scope
- Changes to the apex, Blightling, squad, market, mutation, blight or carapace values.
- Changes to the hand limit, the keep rule or the deck contents.
- Enemy AI that avoids traps. Other trap types.
- The escape device, ship upgrades, sensors and saved games.
- New enemy types, new animations and sound.
- A change of a manifest status to `approved`.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
- These player reports need no change:
  - p1, the Regrowth warning: the offer text shows the current mutation of the unit.
  - p1, "1 bonus to choose" at level 3: one choice is open.
  - p2, `aim` without a target: the action list already shows the warning.
  - p3, `go` uses all AP before `search`: this is the normal AP rule.
  - p3 and p4, lost cards at the end of a turn: the keep rule stays.
