# Next step: Slice 17: finish MVP 4 for human players and lower the Brassback carapace

## Why
- **Slice 16 is built.** The builder reports a passing gate. All 7 missing sprites have the status `draft`.
- **MVP 4 still has gaps for a human player.**
  - `game/render/src` has no `carapace`, `far_sign` or `blight_warnings`.
  - `game/render/README.md` says that the panel does not show the far sign and the blight warnings.
  - A human player cannot see why an attack on the apex does only 1 damage.
  - The builder reports that the hit chance text covers adjacent units.
  - The builder saw 4 new sprites only on a temporary sprite sheet.
- **The first hunt stays too hard.**
  - No player wins in cycle 32. p1 and p2 end an expedition in RETREAT. p3 and p4 do not finish.
  - In the p1 log, the Brassback destroys Cog and Brask in expedition 1, and Orrin in expedition 2.
  - p2 uses harpoons and still leaves the apex at 7 of 26 HP in round 14.
- **HP and damage do not solve this.**
  - The builder measures HP 20 to 26 and damage 5 to 6.
  - `grow` wins only 27 to 33 of 100 in all cells.
  - Carapace 2 changes a 3 damage attack into 1 damage. This step tests carapace 1.

## Tasks
1. **Show the missing information in the window mode** (`game/render/src/view.rs`, `panel.rs`; `game/core` only for access):
   - Add an apex line with the name and the values: HP, damage, speed, range and carapace. Use `ApexKind::describe()`.
   - Add one short line if the carapace is more than 0: `each mutation level ignores 1 carapace`.
   - In LEGAL ACTIONS, show the damage and the carapace note for `attack`, `jab` and `harpoon` on the apex.
   - Show the same damage and note as the text mode. Do not calculate them again in `render`.
   - Show each blight warning with the same facts as the text mode. Use the style `Bad`.
   - Show the far sign with the same facts as the `FAR SIGN` line.
   - `cut_rows` must not remove the apex line, the warnings or the far sign in a normal expedition state.
2. **Make the threat hit chances readable** (`game/render/src/main.rs`, `layout.rs`):
   - Put the label position into a pure function in `layout.rs`.
   - A label must not cover an HP bar, a unit glyph or a mutation offer mark.
   - Two labels must not cover each other. This includes two enemies with the same target.
   - Draw a dark background behind each label.
3. **Add a sprite sheet for the human review** (`game/render`):
   - Add the option `--sprites`. It works only with `--screenshot PATH`.
   - The image shows each sprite of `sprites::ALL` with its id and its manifest status.
   - Use a large whole-number scale and a ground-coloured background.
   - Do not change a manifest status. Approval is not the task of the builder.
4. **Lower the Brassback carapace** (`game/core/src/mission.rs`, `apex_tests.rs`):
   - Add the ignored test `slice17_tuning_table`.
   - Measure `rush` and `grow` with the start squad on seeds 1–100.
   - Use carapace 1, HP 26, 28, 30 and 32, and damage 5 and 6.
   - **Target:** `grow` wins 38 to 55. `rush` wins 25 or fewer, and at least 15 fewer than `grow`.
   - Test damage 6 first, with HP from low to high. Then test damage 5 in the same order.
   - Select the first cell that meets the target.
   - If no cell meets the target, use only cells where `rush` wins at least 15 fewer than `grow`.
   - From these cells, select the cell with `grow` nearest to the range 38 to 55.
   - If no such cell exists, keep carapace 2, HP 26 and damage 6.
   - Report the full table and the selected cell.
5. **Make the carapace note clearer** (`game/core/src/apex.rs`):
   - Change `mutation ignores M` to `mutation level ignores M`.
   - p1 reads this text together with `bonuses: none` and does not understand the source.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- **`slice11_measurements_rush_and_grow`:**
  - You can change its seeds to 1–100 and change its ranges.
  - If the selected cell meets the target, the test checks the target of task 4.
  - If it does not, the test checks the measured values with a margin of 3. Report this clearly.
- `slice15_measurements` passes with no change to its ranges.
- You can change old test expectations only for the new note text and the new Brassback values.
- Keep a test for `mutation level ignores 2`. Use an apex with carapace 2 or more.
- Render tests that the builder must add:
  - The panel shows the apex line with the carapace on Rustmoor, Fume Fen and Iron Reach.
  - An attack on the apex shows the damage and the carapace note in LEGAL ACTIONS.
  - A state with a blight warning shows the warning.
  - A state with a far sign shows the far sign.
  - Threat labels do not cover HP bars, glyphs or offer marks of adjacent units.
  - Two adjacent enemies with the same target give two labels that do not overlap.
  - `--sprites` without `--screenshot` exits with code 2.
  - The sprite sheet contains each id of `sprites::ALL`.
- Make two screenshots and report what you see:
  - The sprite sheet.
  - An expedition with an apex next to a squad unit.
- Update `game/render/README.md`.

## Out of scope
- Sound, animations, new sprites and changes to the existing sprites.
- Escape device, one-use items, perks, points of interest, new cards, ship upgrades and saved games.
- New enemy types and new AI behaviour.
- Changes to the Sporemaw, Gearhorn, Blightling, squad, card, market or mutation values.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
- These player reports need no change:
  - p1, mutation from hits and attacks: the logs show no such gain. Mutation is blight plus 2 per kill.
  - p2, `go -1 5` goes the wrong way: the log shows steps toward the target.
  - p2, `end_turn; end_turn` ends a second unit: this is the intended rule.
  - p3, apex moves only 1 hex: the game does not log moves out of sight.
  - p3, apex sign without sight, and `repair` near a hidden apex: both agree with the rules.
  - p3 and p4, lost aim card: the action list already gives a warning.
  - p4, an enemy climbs: enemies climb if a ridge is on their path.
