# Next step: Slice 28: short `act` results and rejections, and four unclear lines

## Why
- **MVP 1 to 4, UI 1 to 3 and slices 25 to 27 are complete.**
  - `runs/cycle-0047/build-attempt-1.md` says that build, clippy and tests pass.
  - This cycle has 3 VICTORY and 1 unfinished run, so no balance change is needed.
- **Every `act` result repeats fixed text.**
  - In `runs/cycle-0047/sessions/p4/claude.json`, each step adds about 4,000 to 5,000 new input tokens.
  - The result on line 41 repeats the map legend, the fog legend, the THREATS rules, the UNITS speed rule and the mutation clock phrase for each unit.
  - It also shows many empty map rows, and each RESULT text a second time under EVENTS.
  - Player 4 reports that the output size limits how far they can play.
- **A rejected action prints the whole list again**, although nothing changed (`act_single` and `with_legal_list` in `game/headless/src/main.rs`). Players 2 and 4 report this. The metrics have 18 rejected actions.
- **Four lines confused players.**
  - Player 1: `level 3, all 3 bonus levels reached, 1 bonus to choose` reads as a contradiction.
  - Players 2 and 3: the boiler says `+1 max AP from the next turn`, but UNITS shows max AP 4 at once.
  - Player 4: the list says `repair` gives +4 HP, but it restored 2.
  - Player 3: the apex was hunting, and nothing near the list said why `repair` was missing.

## Tasks

`game/core/src/game.rs` is too large to read at once, so search it first. Do the parts in the order A to D.

### A. Brief state for `act` results (`game/core`)
1. Give `head_text`, `play_text` and `turn_order_text` a brief mode. `render_text_compact` uses it. **`render_text` (`observe`) keeps its current text**, except for the changes in part D.
2. The brief mode changes only fixed explanations:
   - **First line:** the BLIGHT part keeps the value and `rises from round 6` while it has not started. Drop the mutation formula.
   - **Turn order:** keep the list from the active unit and `acted: ...`. Drop `still to act` and the note about unknown enemies.
   - **UNITS header:** only `UNITS`.
   - **Mutation clock:** `mutation 5/15, turns in 10 rounds at the latest (level 1, next at 6)`. Keep the unstable and offer parts.
   - **SQUAD MATERIALS:** drop the parenthesis.
   - **THREATS header:** `THREATS (next enemy attacks if no unit moves first):`. The enemy lines do not change.
   - **Map:** header `MAP (axial q, r; 2 characters per hex)`. Leave out rows with nothing seen.
   - **Legend:** one short line with each glyph and its name, including the apex name, plus the remembered glyphs `p s r k`. Keep the Neighbors line.
3. All other lines stay the same in both modes: values, warnings, SIGNS, TRACKS, WRECKS, CACHES, PODS, TRAPS and LANDING ZONE.

### B. Shorter list and events (`game/headless`, `game/core`)
4. Remove `Arguments are absolute target coordinates.` from every action description. Say `coordinates are absolute` once in the LEGAL ACTIONS header. Remove the now unused `replace` in `game/render/src/radial.rs`.
5. Shorten `ALSO_AVAILABLE` to one short line that still names `go q r`, `march q r`, `extract` and the batch form with its limit of 6.
6. In `act` results, EVENTS leaves out each event whose text equals a RESULT text shown above (one event for each result). Change the header to say so. If no event remains, leave out the section. The JSONL log and the `log` tool do not change.

### C. Short rejection (`game/headless`)
7. In an expedition, a rejected call where no action was done returns:
   - the error, without `Call the actions tool for the list.`
   - one line: `Nothing changed. Legal now for Ada [1], AP 3/3: move 1 -3, move 1 -4, ..., play aim, end_turn (details: actions).`
8. This applies to a single action, a batch whose first action is rejected, and the errors for a missing, empty or too long `action`.
9. A partial batch still shows the state and the full list. Ship rejections do not change.
10. Update `INSTRUCTIONS` and the `act` tool description where they promise the full list after a rejected action.

### D. Four clear lines (`observe` and `act`)
11. A unit at the top level shows `level 3 of 3` instead of `level 3, all 3 bonus levels reached`.
12. The boiler and Steam Heart effect texts say: `+1 max AP (UNITS shows it at once; the unit gets the extra AP from its next turn)`. Keep the speed part. Update every copy of the text.
13. The `repair` action line shows the HP that it restores now, for example `restore 2 HP (11 -> 13)`.
14. Add a NOTE to the actions list when `repair` is missing only because of an awake enemy: the unit has lost HP and has `REPAIR_AP` or more. Example: `NOTE: no repair: Brassback [10] is awake, 4 hexes away.` Use the same enemy choice as the discard line.

## Acceptance criteria
- The gate passes:
  - `cargo build --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
- Do not run `cargo fmt`.
- Update the tests that search many seeds for a changed text before the first full test run. They do not fail quickly.
- The tool names stay `observe`, `actions`, `act`, `log`.
- **Brief state tests:**
  - On a new expedition, `render_text_compact()` is at least 1,500 characters shorter than the same state without the rules in the full mode.
  - HP, AP, positions, hands, items, offers, warnings, sign lines, track lines and map rows with seen hexes are the same in both modes.
  - The brief legend names every glyph that can show on the map.
- **`act` tests:**
  - A single successful action does not show its result text a second time under EVENTS.
  - Enemy events still show.
  - A rejected single action has no `LEGAL ACTIONS` block. It names every legal action text, and the state does not change.
  - A partial batch still has the state and the full list.
- **Line tests:**
  - The level 3 line, with and without an open offer.
  - The `repair` line when less than 4 HP are missing, and with the trait mechanic.
  - The repair NOTE with an awake enemy in range. It is absent with a dormant enemy, at full HP, and with fewer than 2 AP.
- **Report in the build summary** the character counts of one `act` result for `end_turn` and of one rejected action, before and after, for seed 1.

## Out of scope
- Balance changes of any kind.
- Changes to rules, legal actions, hit chances, the apex, enemies, cards or the discard rule.
- Changes to what `observe` contains (rules or JSON) apart from part D and the action descriptions in part B.
- Changes to the JSON fields, the JSONL log format or the `log` tool.
- Changes to `march`, `go` or the batch stop reasons.
- New features, research, cards or enemy types.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
