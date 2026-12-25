# Next step: UI 2: a new ship screen and market with tiles and radial menus

## Why
- **UI 1b is complete.** The build report of cycle 0041 says that the build, clippy and all tests pass.
- **The ship screen is still a wall of text.** The build report says this. `ship.rs` draws the report, roster, planets and all actions as text rows.
- **This screen does not agree with the UI goals of the owner.** It has no radial menu. It does not feel like an XCOM base.
- **The player reports show no confirmed bug.** All 4 sessions run to their end without an error.
  - Player 1 sees `go` stop at rock. `go` to a cache or wreck plans through unseen hexes. This is intended.
  - Player 4 sees a mutation offer and then the loss of Cog. Both events come from one action. This is not a bug.
  - Player 3 sees `Rules: call observe.` in each state. This line is intended.
- **No balance change is necessary now.** The logs show wins and retreats. Player 3 kills the Brassback in round 11.

**The UI goals of the owner.** They apply to all UI steps:
1. The game feels like a regular XCOM game, but from the top.
2. The game is easy to control. The mouse alone is sufficient. There are few key bindings.
3. A click on a tile opens a radial menu with all available actions for this tile. The UI uses the radial menu a lot.
4. A log like in Baldur's Gate 3 opens and closes. The player can check there what happened.
5. The art style stays as it is. The style comes later.
6. The window is larger.

## Tasks

Change only `game/render`. Get all data, costs and reasons from `Campaign` and the core types. Use only the existing sprites.

### A. The ship screen with tiles
1. Replace the text rows of `ship.rs` with separate areas. Use one module for the positions of these areas. Painting and clicks use the same positions.
2. **Top bar:** the stock with a name for each material, the ship upgrades, the finished expeditions and the buttons `Log` and `Menu`.
3. **Three mech tiles:** each tile shows the sprite, pilot name, model, trait, HP, damage, range, speed and the two slots. Each slot shows its upgrade or `free`.
4. **Station tiles:** `Analysis`, `Research`, `Black market` and `Last expedition`. Before the first expedition, `Last expedition` is grey.
5. **Three planet tiles:** each tile shows the apex sprite, planet name, level, apex name and state (`SELECTED`, `open`, `LOCKED`).
6. **Launch button:** one large button. It names the selected planet.
7. **Tooltips:** put all long texts into tooltips. Examples are trait effects, apex values, rewards and lock reasons.
8. Show the result of the last input in one message area. Use a maximum of 2 rows.

### B. Radial menus on the ship
9. Use the ring of `radial.rs` for the ship. Make `Entry` hold a game action or a ship action. Do not copy the ring code.
10. A click on a tile opens or does the following:

| Tile | Result of a left click |
|---|---|
| Mech | A menu with `fit` for each upgrade (6 entries) |
| `Analysis` | A menu with the 3 `analyse` actions |
| `Research` | A menu with all `research` actions, also `seismograph` |
| Planet | Selects the planet at once. A locked planet shows its reason. |
| `Black market` | Opens the market |
| `Last expedition` | Opens the result view |

11. A menu entry shows its name and cost. An entry that is not legal is grey.
12. The mouse on an entry shows the description. For a grey entry, it also shows `Not now: <reason>.`.
13. A click on a grey entry does nothing to the campaign. It shows the reason, and the menu stays open.
14. A click outside the menu, a right click or `Esc` closes the menu.
15. After a legal action, the menu closes and the tiles show the new values.

### C. The market
16. Show the three mech tiles, 5 model tiles and 3 pilot tiles. Add a button `Back to the ship`.
17. A click on a model tile or pilot tile opens a menu with one entry for each mech. An example is `Replace Ada [1]`.
18. A hired pilot has a grey tile with the word `HIRED`.
19. Remove `Session::selected` and the old selection flow in two clicks. The radial menu replaces it.

### D. The log and the result view
20. The button `Log` on the ship opens and closes the events of `campaign.events()`. Use the code of `log_view.rs`. The mouse wheel scrolls it.
21. Replace the text rows of the result screen with one centered box. It shows the outcome, reason, round, planet, pay and lost pilots.
22. The box shows one row for each squad unit, with its sprite. It has a button `To the ship`.
23. After an expedition, the first input only closes the result view, as now.

### E. Options and README
24. Add the option `--ship-menu KEY` for screenshots. The keys are `mech1`, `mech2`, `mech3`, `analysis`, `research`, a model key and a pilot key.
25. `--market` and `--log` work on the ship.
26. Update `game/render/README.md`: the ship screen, the market, the mouse control and the options.
27. The optional keys `L`, `M`, `P` and `Esc` continue to work.

## Acceptance criteria
- The gate passes:
  - `cargo build --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
- Do not run `cargo fmt`.
- The tool names stay `observe`, `actions`, `act`, `log`. The text mode does not change.
- No rule and no game value changes. `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change.
- Change the old ship and market tests to the new areas. Keep what they check.
- Each render test needs less than 25 s.
- **Render tests to add** (no window necessary):
  - The mouse alone can do each legal ship action. Check this in several campaign states.
  - A click on a grey entry does not change `campaign.snapshot()` and shows the reason.
  - `Esc`, a right click and a click outside close the menu without an action.
  - A click on an open planet tile selects the planet. A click on a locked tile does not.
  - No two tiles overlap at 1280x720, 1920x1080 and 3024x1800 pixels. Also check scale factor 2.
  - All tiles and all menu entries stay in the window at these sizes.
  - Each text fits in its tile, for all models, pilots, planets and upgrades.
  - The first input on the result view only closes it.
- **Screenshots:** make these at 1920x1080 and look at each one:
  - the ship at the start
  - the menu of a mech after `analyse minerals` and `research plating`
  - the `Research` menu
  - the market with the menu of a model
  - the ship with the open log
  - the result view

  Also make the ship and the market at 1280x720. Report what you see. Correct overlaps and text that is cut.

## Out of scope
- New art, sprites, animations and sound.
- A help screen, tips and saved games.
- Changes to the expedition screen, except shared code for menus and the log.
- Changes to rules, values, AI, cards, enemies, research or market offers.
- Changes to `game/core`, `game/headless`, `docs/`, `harness/`, `tools/`, `harness.toml`.

## Note for the lead agent
- The next step is **UI 3**: a help screen, tips in the first expedition and simple animations.
- The player agents use only the text mode. Their reports say nothing about the UI.
- Put these small text problems into the next step that changes the core:
  - `go` shows two step counts without a clear difference: `3 steps` and `Route: 4 steps` (player 3).
  - Players do not understand what `turns in N rounds` counts (players 2 and 3).
  - The order of open mutation offers is not clear (player 2).
- Slice 24 (apex tracks) is postponed, not cancelled. Its text is in commit `759161c`, file `next-steps.md`.
- Keep the 6 UI goals of the owner in the next UI step.
