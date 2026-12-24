# Cycle 0033

## Build
Passed the gate. Game changed: true.

Slice 17 is built and the gate passes: build, clippy and all workspace tests. **No tested Brassback cell reaches the balance target**, so the first hunt stays too hard for `grow`.

## What I changed
- **Panel:**
  - It shows the apex values and the carapace line, the `BLIGHT WARNING` lines (style `Bad`) and the `FAR SIGN` line.
  - An attack, jab or harpoon on the apex shows its damage and the carapace note.
  - All these texts come from `game/core`. The apex line does not show after the death of the apex.
- **Threat labels:** `Layout::threat_labels` in `layout.rs` is a pure function. It finds the nearest free place for each label. Each label has a dark background.
- **Sprite sheet:** `--sprites` works only with `--screenshot PATH`. Without it, the program exits with code 2. No manifest status changed.
- **Carapace note:** the text is now `mutation level ignores M`, also in the rules and the MCP instructions.
- **README:** `game/render/README.md` describes the new parts.

## Brassback measurements
These are the victories of 100 (seeds 1–100, start squad, carapace 1):

| HP | damage 6: rush / grow | damage 5: rush / grow |
|---|---|---|
| 26 | 14 / 28 | 22 / 30 |
| 28 | **12 / 30** | 18 / 32 |
| 30 | 10 / 29 | 15 / 29 |
| 32 | 9 / 24 | 14 / 25 |

- **Selected cell:** carapace 1, HP 28, damage 6. Your rule for the case without a target cell gives this cell.
- **`slice11_measurements_rush_and_grow` does not check the target.** It checks the measured values with a margin of 3: `grow` 27–33 and `rush` 9–15.
- `slice15_measurements` passes with no change to its ranges.

## Tests
- **Render tests:**
  - the apex line on the three planets
  - the damage and the note on the apex
  - the blight warnings and the far sign
  - no cut of these lines in random games
  - labels that cover no marks and no other labels
  - the content of the sprite sheet
  - exit code 2
- **Core tests:** I added the ignored test `slice17_tuning_table`. The piercer test now also uses the Gearhorn. I changed old expectations only for the new note text and the new Brassback values.
- The old test `options` needed the new field `sprites`.

## Screenshots
- **Sprite sheet** (`/tmp/bb17-sprites.png`): all 18 sprites are clear, and each one has its id and `status: draft`.
- **Expedition** (`/tmp/bb17-apex.png`): the Brassback is next to Ada. The labels `75%` and `50%` are readable, and the HP bars and glyphs stay free.

## Open point
A label can still cover a part of a sprite. In the expedition screenshot, `75%` covers most of the Brassback sprite.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 310,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 16,
  "rejected_actions": 11,
  "sessions": 4
}
```

## Next step
Next step: Slice 18: supply caches with run rewards, and full warnings in the window mode

See next-steps.md.
