# Next step: Slice 13: the window mode gets the mutation choice and a simple ship screen

The owner of the project selected this step. The plan that the logic lead wrote in cycle 0028 is
in commit `087619d` ("Slice 13: add the black market with new mechs and new pilots"). The logic lead
can use it again after this step: `git show 087619d:next-steps.md`.

## Why
- **A human player cannot choose a mutation bonus.** In `game/render`, `mutate <key>` has no click and no key (`input_hint` in `input.rs` returns `None`). The bonuses at mutation 3, 6 and 9 are important against the Brassback.
- **A human player has no ship.** Slice 12 adds the ship, materials, research and upgrades to the text mode only. The window mode stays one expedition without upgrades.
- The two modes must offer the same game.

## Tasks
1. **Add the mutation choice** (`game/render`):
   - If the active unit has an open offer, the panel shows each offered bonus with its key and its full effect text.
   - Keys: `F1`, `F2` and `F3` take bonus 1, 2 and 3 of the offer, in the order of the legal actions. The number keys stay for the cards.
   - A click on the line of a bonus does the same.
   - If there is no offer, the keys do nothing and the panel says why.
   - Mark a squad unit with an open offer on the map or in the unit list, also when it is not active.
2. **Use the campaign of slice 12 in the window mode:**
   - A normal start opens the ship screen. The session uses the same campaign code and the same action texts as the text mode. Do not write rules in `game/render`.
   - Use `Campaign` (`game/core/src/campaign.rs`): `ship_act`, `expedition_act`, `ship_actions`, `expedition`, `stock`, `roster` and `reports`. If the window needs more read access, add small getters there.
   - The end of an expedition shows its result. One key or click then opens the ship screen.
   - `R` restarts the full campaign with the same seed. Because progress is lost, ask for a second `R` to confirm. Any other input cancels.
3. **Add a simple ship screen** (text and simple shapes only):
   - Show the stock of the three materials, the last expedition result, the roster with the upgrades of each mech, and the free slots.
   - List `analyse`, `research`, `fit` and `launch` with their costs. Draw an action that is not legal in a grey color, with the reason.
   - A click on a legal action does it. `L` does `launch`.
   - For `fit`, the player selects the upgrade and then the mech. `Esc` cancels the selection.
   - Show the result of the last input, as the expedition panel does.
4. **Keep the tools for reviewers working:**
   - `--actions FILE` accepts the ship actions and more than one expedition.
   - `--screenshot PATH` can show the ship screen and an expedition.
   - Select one clear rule for an actions file that starts with an expedition action. Write it in the README.
5. **Update `game/render/README.md`:** the ship screen, the new keys and the text that says `mutate` has no key.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- Render tests that the builder must add:
  - Each offered bonus has a key hint and a click. The key applies the correct bonus to the active unit.
  - Without an offer, the mutation keys change nothing and give a reason.
  - A session starts on the ship, and `launch` starts expedition 1 with the session seed.
  - A sequence with only keys and clicks does this: `analyse minerals`, `research plating`, `fit plating 1`, `launch`. Ada then has +3 max HP.
  - An action that is not legal shows its reason and does not change the state.
  - After a retreat, the ship screen opens, and a second `launch` works.
  - One `R` does not restart the campaign. Two do.
  - Every legal action of the ship and of the expedition has a key or a click, except `go`.
- Change the old test in `input.rs` that skips `Action::Mutate`, so that it covers `mutate`.
- Make two screenshots, one of the ship screen and one of an open mutation offer. Check that no text overlaps or leaves the panel. Report what you see.
- Tests in `game/core` and `game/headless` pass without a change to their expectations.

## Out of scope
- Changes to rules, costs, balance, enemies, cards or upgrades.
- A click or a key for `go`.
- Black market, mission selection and saved games.
- New sprites, sound, animations and other menus.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
