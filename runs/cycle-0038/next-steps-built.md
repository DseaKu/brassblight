# Next step: Slice 22: add research gear with a new card, add one ship upgrade, and fix four texts

## Why
- **Balance is good enough for this step.** p1, p2 and p4 win on Rustmoor. p3 loses in round 13.
- **Slice 21 works in the logs.** The `game_over` entries have `units` and `apex_destroyed`. No player uses `escape`.
- **MVP 3 is not complete.** §3.1 says: "Research gives new gear, new cards, and ship upgrades."
  - `gear.rs` has five mech upgrades. No research gives a new card.
  - The build has no ship upgrade.
- **§3.2 names sensors.** They give knowledge of the apex location. The build shows only a direction and a distance band.
- **Players report long walks.** p3 spends full turns on moves of 3 hexes. p1 has many turns with no enemy in sight.
- **The BLIGHT line is wrong in rounds 1–5.**
  - The line says "rises each round". `blight_for_round` returns 0 up to round 5.
  - p3 sees `turns in 19 rounds` and a limit of 15. The two numbers do not agree for p3.
- **The Steam Heart text is wrong.** `mutation.rs` says "-2 speed from the next round on". The speed changes at once (p1).
- **The level-up carapace note confuses players.** p2, p3 and p4 do not understand `(carapace 1: ignored since level 1)`.
- **The start of the apex hunt has no reason.** p2 and p4 see only `The Brassback starts hunting.`

## Tasks

### A. Text fixes (do these first)
1. **BLIGHT line, rounds 1–5** (`game.rs`, `blight_text`):
   - Use `BLIGHT 0/15 (starts to rise in round 6, then rises each round; …)`.
   - Calculate `6` from `MUTATION_PER_ROUND_AFTER`.
   - Keep the rest of the line. Keep the later text from round 6 on.
2. **Steam Heart** (`mutation.rs`): use `+1 max AP from the next turn of the unit on; -2 speed at once (speed sets only the turn order, which changes from the next round)`. Use the constants.
3. **Level-up event** (`carapace_level_note`):
   - Show a carapace note only if the new level ignores one more point.
   - Show no note at higher levels. Keep the notes on hit lines.
4. **Apex hunt out of sight** (`wake_seen`): use `The Brassback <why> and starts hunting (out of sight).` Do not show the position.
5. **Search at full HP:** do not show `+0 HP` in the action text or in the result.

### B. Mech upgrade `springs` with the card `leap` (`gear.rs`, `cards.rs`, `campaign.rs`, `game.rs`)
6. Add `Upgrade::Springs` with the key `springs`. It uses one equipment slot.
7. `analyse bio` unlocks its research. The research costs 1 bio material. `fit` uses `FIT_COST`.
8. A mech with `springs` adds 2 `leap` cards to the deck of its unit.
9. Add `Card::Leap`. The action is `play leap <q> <r>`. It costs 1 AP.
10. A legal target obeys all these rules:
    - The distance from the unit is exactly 2.
    - The squad has seen the hex.
    - The hex is free and passable. It is not a ridge.
11. The leap ignores the hex between the start and the target. It uses no random value.
12. A leap has the same effects as a move: fog update, wake, batch stop and `[wakes …]` mark.
13. `leap` follows the normal hand, discard and HAND NOTE rules.
14. `go` does not use `leap`.

### C. Ship upgrade `seismograph` (`campaign.rs`, `game.rs`)
15. Add a separate type for ship upgrades. Its first value is `seismograph`.
16. `analyse minerals` unlocks its research. `research seismograph` costs 2 minerals.
17. The upgrade is active at once. It needs no `fit` and no slot. A DEFEAT does not remove it.
18. `fit seismograph 1` gives a clear error: `seismograph is a ship upgrade; it works without 'fit'`.
19. With the upgrade, the APEX SIGN line also gives the exact hex of the living apex. Example: `…, 10-12 hexes away; seismograph: at (5, -4)`.
20. Add the hex to the JSON `apex_sign` as `pos`. Without the upgrade, the field is absent.
21. The upgrade does not reveal terrain, fog or other enemies.
22. The ship text and the ship JSON show the owned ship upgrades.

### D. Window mode (`game/render`) and documents
23. `leap` works like `trap`: the player selects the card, then clicks a marked hex.
24. The panel shows the key only if the active unit has `leap` in its hand.
25. The ship screen can research `springs` and `seismograph`, and can fit `springs`.
26. The panel shows the `seismograph` hex in the apex sign line.
27. All rows of the ship screen and the panel stay visible. Do not make the font smaller.
28. Update the rules text, the ship help text, the tool descriptions and `game/render/README.md`.

## Acceptance criteria
- The gate passes:
  - `cargo build --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
- Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change to their ranges.
- You can change old test expectations only for the new texts, research, card and fields.
- **Core tests to add:**
  - The BLIGHT line is correct in round 1, round 5 and round 6.
  - A level above the carapace value gives a level-up event with no carapace note.
  - The hunt of an apex out of sight gives the reason and no position.
  - The deck has 2 `leap` cards only with `springs`.
  - `play leap` moves the unit 2 hexes, costs 1 AP and moves the card to the discard pile.
  - `play leap` can pass over a rock.
  - `play leap` is illegal for these targets: distance 1, distance 3, unseen, occupied, rock and ridge.
  - A leap into the alert range wakes a dormant enemy.
  - `research seismograph` pays 2 minerals, and a second research is illegal.
  - The upgrade stays after a DEFEAT.
  - `apex_sign` has `pos` only with the upgrade. The number of visible hexes does not change.
  - `go` to the `seismograph` hex is legal.
  - Two runs with the same seed and actions give the same result.
- **Headless tests to add:**
  - `act` runs `research seismograph`, and the next expedition shows the hex.
  - A batch stops if a `leap` wakes an enemy.
- **Render tests to add:**
  - The `leap` card and a click give the `play leap` action.
  - The ship screen shows the two new research lines and fits its area.
- Make one screenshot of the ship screen and one of the `leap` targets. Report what you see.

## Out of scope
- Changes to apex, Blightling, squad, cache, trap, market, mutation, blight or carapace values.
- Changes to the hand size, the keep rule or the start decks.
- A change to the rule of `aim`. The action list already shows a warning.
- A shorter `observe` output.
- A second ship upgrade, more new cards and saved games.
- New enemy types, new sprites, new animations and sound.
- A change of a manifest status to `approved`.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
