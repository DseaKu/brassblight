# Next step: UI 1: a larger window, a radial menu, a short HUD and a log that opens and closes

## Why
- **The owner asks for this step.** The owner played the window mode after cycle 0039. The game rules are good for now. The next goal is a UI that is easy to control.
- **The owner gives these UI goals. They also apply to later UI steps:**
  1. The game feels like a regular XCOM game, but from the top.
  2. The game is easy to control. The mouse alone is sufficient. There are few key bindings.
  3. A click on a tile opens a radial menu with all available actions for this tile. The UI uses the radial menu a lot.
  4. A log like in Baldur's Gate 3 opens and closes. The player can check there what happened.
  5. The art style stays as it is. The style comes later.
  6. The window is larger.
- **The window is too small.** `main.rs` uses `with_scale_factor_override(1.0)`, 1600x900 pixels and `resizable: false`. On the owner's screen (3024x1964 pixels, scale factor 2), the window has only 800x450 points.
- **The panel is a wall of text.** It has approximately 40 rows. The player must read it to find the keys.
- **Slice 24 (apex tracks) is postponed, not cancelled.** Its text is in commit `759161c`, file `next-steps.md`.

## Priority
Do the parts in the order A to F. The gate must pass at the end. If the step is too large, complete the parts in this order and report clearly which parts are open. Do not leave a part half done.

## Tasks

### A. Larger window (`game/render/src/main.rs`, `lib.rs`, `layout.rs`)
1. Remove the scale factor override and the fixed size. The window opens maximized, and the player can resize it. The minimum size is 1280x720 points.
2. Calculate the layout from the current window size. Do not use the constants `SCREEN_W` and `SCREEN_H` for the positions.
3. The map uses the full window behind the HUD. Its scale is the largest whole number at which the whole map fits between the HUD bars.
4. Text and buttons use the scale factor of the screen. They have the same size in points on each screen.
5. Mouse positions are correct at scale factor 1 and 2, and after a resize.
6. `--screenshot` uses 1920x1080 pixels at scale factor 1. Add `--size WxH` to change this size.
7. The ship screen, the market view and the result screen also use the larger window. Their text becomes larger, and each row stays visible. Do not change their content in this step.

### B. Radial menu (new module `game/render/src/radial.rs`)
8. A left click on a hex opens a radial menu at this hex. The menu shows all actions that the active unit can do now for this hex:
   - **Free hex:** `move`, `go`, `climb`, `flank`, `mine`, `leap`, `trap`.
   - **Enemy:** `attack` and each card with this enemy as a target. Show the hit chance and the damage.
   - **Other squad unit:** each card or item with this unit as a target.
   - **Active unit:** `search`, `salvage`, `absorb`, `repair`, `extract`, `escape`, the cards and items without a target, and `end turn`.
9. Each entry shows a short name and its AP cost. The mouse on an entry shows the full description and its warning (`ActionInfo::warning`).
10. Take the entries from the legal actions of the core. Do not calculate a rule again in `render`. For `go`, the core can get a read-only function for the path and the AP cost.
11. The menu opens also when only one action is available.
12. If no action is available, show a short text at the hex with the reason, for example `Out of range`.
13. A click on an entry does the action and closes the menu. A click outside the menu, a right click or `Esc` closes it without an action.
14. The menu stays fully in the window at the edges of the map. Entries do not overlap, also with 10 entries.
15. **Fast control:** a right click on a hex, with no open menu, does the default action: `attack` on an enemy, else `move` or `go`. If the default action has a warning, open the radial menu and do not do the action.

### C. Short HUD in place of the panel (new module `game/render/src/hud.rs`)
16. **Top bar:** the turn order as a row of unit sprites with the active unit marked, the round, the goal with the apex sign, and the blight counter.
17. **Left side:** one small card for each squad unit with its sprite, name, HP bar, AP, mutation and `turns in N`. A click on a card shows the position of this unit on the map.
18. **Bottom bar:** the active unit with its HP and AP points, its cards and one-use items as buttons, and the buttons `End turn`, `Log` and `Details`.
    - A click on a card without a target plays it.
    - A click on a card with a target marks the legal targets. A click on a target plays it. `Esc` or a right click cancels.
19. **Mutation offer:** 3 buttons with the name and the full effect. They do not hide the active unit.
20. **Warnings:** a `BLIGHT WARNING`, a `(lethal)` threat and the return hint show in a clear colour below the top bar. They show only when they apply.
21. **`Details`:** this button opens and closes the current text panel on the right. The panel is closed at the start. It keeps its full content, so no information is lost.
22. **Tooltip:** the mouse on a hex shows the terrain and its effect, the content (cache, wreck, pod, trap) and the unit with its values. For an enemy, show also its next attack from THREATS.
23. The HUD and the open menus take the click. A click on them never goes to the map below.

### D. Log (new module `game/render/src/log_view.rs`)
24. The button `Log` opens and closes a log panel on the right. The log is closed at the start. Only one of `Log` and `Details` is open at a time.
25. The log shows all events of this expedition, not only the last 10. The newest event is at the bottom. The mouse wheel scrolls.
26. Each round has a heading. Use colours for squad actions, enemy actions, damage, and warnings.
27. An attack entry shows the hit chance, the roll and the damage, as the event text does now.
28. When the log is closed, the last 3 events show for a short time above the bottom bar.
29. Add the events of the enemy turns to the log in their correct order.

### E. Few key bindings
30. The player can do each action of an expedition, the ship, the market and the restart with the mouse only.
31. The UI does not show key names, except `Esc`. The current keys can stay in the code as an option.
32. Add a small menu button in the top bar. It opens a radial menu or a list with `Restart` and `Close`. `Restart` needs a confirmation.

### F. Screenshots and README
33. Add screenshot options: `--menu Q,R` opens the radial menu at a hex, `--log` opens the log, and `--details` opens the details.
34. Update `game/render/README.md`. Add a section `UI goals of the owner` with the 6 goals from `Why`.

## Acceptance criteria
- The gate passes:
  - `cargo build --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
- Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`. The text mode does not change.
- No rule and no game value changes. `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change.
- You can change old render tests only for the new layout and the new input.
- **Render tests to add** (plain functions, no window necessary):
  - The layout fits at 1280x720, 1920x1080 and 3024x1800 pixels. HUD parts do not overlap.
  - A click position gives the correct hex at scale factor 1 and 2.
  - In random games, each legal action is available with the mouse: from a radial menu, a card button, an offer button or `End turn`.
  - The radial menu has the correct entries for a free hex, an enemy, a squad unit, the active unit and a cache hex.
  - 1 to 12 entries do not overlap, and the menu stays in the window at each corner.
  - A right click attacks an enemy in range, moves to a free hex, and opens the menu if the action has a warning.
  - A click on the HUD does not give a map action.
  - The log contains all events of an expedition in the correct order.
  - `Log` and `Details` are never open together.
- **Screenshots:** make these at 1920x1080 and look at each one:
  - the start of an expedition
  - a radial menu on a far hex
  - a radial menu on an enemy next to a squad unit
  - the open log
  - the ship screen

  Report what you see. Correct overlaps and text that is cut.

## Out of scope
- New art, sprites, animations and sound. Simple shapes in the current colours are sufficient.
- A new content or order of the ship screen and the market view. This is the next UI step.
- Zoom and scroll of the map, a help screen and saved games.
- Changes to rules, values, AI, cards, enemies or research.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.

## Note for the lead agent
- The owner wants more UI steps after this one. The proposed next step is **UI 2**: the ship screen and the market with separate areas and radial menus. Then comes **UI 3**: a help screen, tips in the first expedition, and simple animations.
- The player agents use only the text mode, so their reports say nothing about the UI. Use the build report and the UI goals of the owner.
- Do not plan slice 24 before UI 2 and UI 3, unless a serious bug needs a correction first.
