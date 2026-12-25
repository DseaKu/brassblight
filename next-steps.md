# Next step: UI 1b: complete the new UI with a larger map, clear texts and the README

## Why
- **The owner asks for a better UI.** The owner gives these goals. They apply to all UI steps:
  1. The game feels like a regular XCOM game, but from the top.
  2. The game is easy to control. The mouse alone is sufficient. There are few key bindings.
  3. A click on a tile opens a radial menu with all available actions for this tile. The UI uses the radial menu a lot.
  4. A log like in Baldur's Gate 3 opens and closes. The player can check there what happened.
  5. The art style stays as it is. The style comes later.
  6. The window is larger.
- **UI 1 is almost complete.** Its builder stopped at the time limit in cycle 0040, because the computer was asleep. The work is in commit `d57886f`, and the gate passes. The full text of UI 1 is in `runs/cycle-0040/next-steps-built.md`.
- **These parts of UI 1 work:** the resizable window, `radial.rs`, `hud.rs`, `log_view.rs`, and the options `--menu`, `--log`, `--details`, `--size`. Do not write them again.
- **The map is too small.** At 1920x1080, the known part of the map uses approximately a quarter of the window. The remaining window is empty.

## Tasks

### A. Larger map with a camera (`game/render`)
1. Draw the map with a larger scale. The start scale at 1920x1080 is approximately 1.5 to 2 times the current scale. Use whole numbers for the scale of the sprites in real pixels.
2. The camera centers on the active squad unit at the start of its turn. When an enemy in sight acts, the camera does not move.
3. The mouse wheel over the map changes the scale in steps. The smallest scale shows the full map. The wheel over the log or the details scrolls the text, as now.
4. The player moves the map with the mouse: drag with the left or the middle button. A drag never opens the radial menu and never does an action. A short click works as now.
5. A click on a squad card centers the camera on this unit.
6. The camera cannot move so far that the map is out of the window.
7. If the apex or another enemy in sight is out of the window, show a small arrow at the window edge in its direction. A click on the arrow centers the camera on it.
8. The radial menu, the tooltips and the target marks use the camera position. An open menu closes when the camera moves.

### B. Clear texts and small corrections
9. The unit card shows `turns in 19`. A new player does not understand it. Show `blight: enemy in 19 rounds`, or an equally short and clear text. Do not change the text mode.
10. `End turn !` in the radial menu does not explain the `!`. Show the reason in the entry, for example `3 AP lost`.
11. The first event box covers a part of the map corner with 8 rows. Show a maximum of 4 rows when the log is closed.
12. Use one name for the hint of an unavailable card. A grey card shows the reason in its tooltip.

### C. Complete UI 1
13. Update `game/render/README.md`: the mouse control, the camera, the options `--menu`, `--log`, `--details`, `--size`, and a section `UI goals of the owner` with the 6 goals from `Why`.
14. Read the acceptance criteria and the test list in `runs/cycle-0040/next-steps-built.md`. Add each test that is missing.
15. The slowest render test needs approximately 55 s. Make it need less than 25 s, and keep what it checks.

## Acceptance criteria
- The gate passes:
  - `cargo build --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
- Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`. The text mode does not change.
- No rule and no game value changes. `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change.
- **Render tests to add** (plain functions, no window necessary):
  - A click gives the correct hex for each scale step, for a moved camera, and at scale factor 1 and 2.
  - A drag gives no action and no menu.
  - The camera stays inside its limits at 1280x720, 1920x1080 and 3024x1800 pixels.
  - The smallest scale shows the full map between the HUD bars.
  - An enemy in sight and out of the window has an arrow. An enemy in the window has no arrow.
- **Screenshots:** make these at 1920x1080 and look at each one:
  - the start of an expedition
  - a radial menu on a far hex
  - a radial menu on an enemy next to a squad unit
  - the open log after some rounds
  - the smallest scale
  - the ship screen

  Report what you see. Correct overlaps and text that is cut.

## Out of scope
- New art, sprites, animations and sound.
- A new content or order of the ship screen and the market view. This is UI 2.
- A help screen and saved games.
- Changes to rules, values, AI, cards, enemies or research.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.

## Note for the lead agent
- The next step is **UI 2**: the ship screen and the market with separate areas and radial menus. The ship screen is now a wall of text with 40 rows, and most rows are not legal. Then comes **UI 3**: a help screen, tips in the first expedition, and simple animations.
- The player agents use only the text mode, so their reports say nothing about the UI. Use the build report and the UI goals of the owner.
- Slice 24 (apex tracks) is postponed, not cancelled. Its text is in commit `759161c`, file `next-steps.md`. Do not plan it before UI 2 and UI 3, unless a serious bug needs a correction first.
- Keep the 6 UI goals of the owner in the next step.
