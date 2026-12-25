# Cycle 0038

## Build
Passed the gate. Game changed: true.

Slice 22 is complete. The build, `clippy` and all tests pass. I did not run `cargo fmt`, and I did not commit.

**What changed**
- **Texts:**
  - The BLIGHT line, Steam Heart, the carapace note and the apex hunt have the new wording.
  - A search at full HP does not show `+0 HP`.
- **`springs` and `leap`:**
  - The research costs 1 bio material after `analyse bio`.
  - `fit springs` adds 2 `leap` cards to the deck of the unit.
  - `play leap <q> <r>` follows the rules of the step. A leap that wakes an enemy stops a batch.
- **`seismograph`:**
  - The research costs 2 minerals. The upgrade works at once and stays after a DEFEAT.
  - The APEX SIGN line and the JSON field `pos` show the exact hex. `go` accepts this hex, also when it is unseen.
- **Window mode:** It supports the new card, both research lines and the seismograph hex.
- **Documents:** The rules text, the ship help, the tool descriptions and `game/render/README.md` are up to date.

**Two additions in the window mode**
- The ship screen was 3 rows too long. The reason of a locked action is now on the same row when it fits. The font size is the same. The market view also uses this layout.
- The new option `--card KEY` selects a card at the start. I needed it for the `leap` screenshot.

**Tests**
- I added 21 core tests, 3 headless tests and 4 render tests. They cover the acceptance criteria.
- I changed old test expectations only for the new texts, research and card.
- `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with unchanged ranges.

**Screenshots (seed 1)**
- **Ship screen:** All rows are visible, and there is free space below them. `research springs` (1 bio material) and `research seismograph` (2 minerals) have `[click]`. `fit springs` is grey with its reason. The stock line shows `SHIP UPGRADES: none`.
- **`leap` targets:** 8 hexes around Ada have a teal ring. The rocks and ridges at distance 2 have no ring. The panel lists the same 8 targets with `key 1`.

The images are `/tmp/bbshot/ship.png` and `/tmp/bbshot/leap1.png`.

**Not done:** Nothing from the step is missing. I did not test the mouse and the keys by hand in a real window. The render tests cover this input. `assets/manifest.toml` has no new entry, because there is no new visible entity.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 296,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 13,
  "rejected_actions": 14,
  "sessions": 4
}
```

## Next step
Next step: Slice 23: add blight pods as a chosen source of mutation, and fix four small problems

See next-steps.md.
