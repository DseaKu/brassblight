# Next step: UI 4: the level-up window in the middle, and a bonus or `decline` before any other action

## Why
- **Feedback of the owner, 2026-12-26** (`docs/FEEDBACK.md`, point 1): "If level up, make the selection central and the player has to select one or decline. Otherwise he can't make his action."
- **Now the offer is easy to miss.** It is a small list at the left, below the squad cards (`game/render/src/hud.rs`, `offers`). The player can ignore it, and `mutate_is_listed_first_and_blocks_nothing` in `mutation_tests.rs` makes this a rule. The owner changes this rule.

## Goal
When a squad unit has an open offer, the player first selects a bonus or declines. The window shows this in the middle. Text mode has the same rule.

## Tasks

### A. The rule (`game/core`)
- **New action `decline`**, with the same forms as `mutate`: `decline` for the active unit, `decline 2` for unit 2. It costs no AP and it is valid in the turn of each squad unit.
- `decline` closes the open offer. The unit gets no bonus for this level, and the level is used. If the unit has one more unused level, the next offer opens at once, as after `mutate`.
- `Mutation` counts the declined levels, because `draw_offer` compares the number of bonuses with the level. Without the count, the same level gives a new offer.
- A decline changes nothing else: no mutation, no HP, no AP.
- **An open offer blocks.** While a squad unit has an open offer, each action except `mutate` and `decline` is rejected and costs nothing. This includes `end_turn`, `move`, `go`, `march`, `attack` and `play`.
- The reason is short and names the valid actions, for example: `Brask [2] must choose first: mutate hide 2, mutate claw 2, mutate eye 2, decline 2`.
- `legal_actions` lists only the `mutate` and `decline` actions while an offer is open: first those of the active unit, then the other units by id.
- `march`, `go` and a list of several actions stop when a new offer opens. Check that this is already so, and correct it if it is not.
- An offer ends without a choice only when its unit turns or is lost, or when the expedition ends.
- The turn of an enemy does not stop. The block applies when the next squad turn starts.

### B. Text mode (`game/headless`)
- `observe`, `actions` and the rules text name `decline` and the block, in short sentences.
- The log has one line for a decline, for example `Ada declines the bonus of level 1.`

### C. The level-up window (`game/render`)
- A window opens **in the middle of the screen** when a squad unit has an open offer and the animation is complete. The map behind it is darker.
- It shows the sprite and the name of the unit, the level, and three large cards side by side. Each card has the name of the bonus and its full effect. Below them is one button `Decline`, with the text `No bonus for this level`.
- One click on a card or on `Decline` makes the choice. The window then shows the next open offer, or it closes. With more than one open offer, it shows for example `1 of 3`.
- The player cannot close it: a right click, `Esc` and a click outside do nothing. `Log`, `Help` and `Menu` still work.
- While it is open, the map, the cards of the bottom bar and `End turn` do not react.
- Remove the old offer list at the left. Keep the mark `+ BONUS` on the squad card and the mark on the map.
- Put the window in its own file, for example `game/render/src/choice.rs`, with a title, a list of cards (name, text, cost, reason when locked), an optional button and a flag `can close`. The next step uses the same window on the ship, so it must hold 1 to 8 cards. Do not change the ship in this step.
- Update the tip and the help text about the offer.

### D. Tests and balance
- Replace `mutate_is_listed_first_and_blocks_nothing` with tests for the new rule.
- The automatic players of the measurement tests choose a bonus at once. Do not let them use `decline`. The balance targets stay the same. If a value moves out of its range, find the cause and report it. Do not change a target range.

## Acceptance criteria
- The gate passes:
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and the build.
- Do not run `cargo fmt`.
- Run the tests of the changed module first, and the full test run after that. Tests with fixed action lists can fail now, because an open offer rejects the next action. Correct the lists, not the rule.
- **Rule tests:** each other action is rejected with an open offer and changes nothing; `decline` uses the level and gives no bonus; a unit with two unused levels gets the second offer after a `decline`; the offer of a unit that is not active also blocks; a turned unit does not block.
- **Window tests:** one, two and three open offers; a click on each card; `Decline`; right click, `Esc` and a click outside do nothing; no overlap and no cut text at 1280x720 and 1920x1080.
- **Screenshots** at 1280x720 and 1920x1080 with the window open. Look at them and report what you see.

## Out of scope
- The menus of the ship and the market. This is the next step.
- New bonuses, new levels, and changes to the mutation values.
- New enemies and changes to the balance values.
- New sprites, colours and fonts.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
