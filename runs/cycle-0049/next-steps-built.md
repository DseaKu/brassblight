# Next step: Slice 29: choose a mutation bonus when it appears

## Why
- **MVP 1 to 4, UI 1 to 3 and slices 25 to 28 are complete.** `runs/cycle-0048/build-attempt-1.md` says that the gate passes.
- **A pilot can die before they get the chance to use a mutation level.** `runs/cycle-0048/sessions/p2/log.jsonl`:
  - Line 39: Brask reaches level 1 as round 6 starts (offer: claw, plates, heart).
  - Ada and Cog act, then the Brassback acts before Brask.
  - Line 43: Brask is destroyed. The offer could never be chosen.
  - Design 3.4 says that the player selects a bonus at each level. Waiting for the unit's own turn works against this, mostly for slow units.
- **Players try to choose for another unit and are rejected** (p1 log, `mutate plates` in Brask's turn; p2 log, `mutate claw` in Tilda's turn).
- **The level-up text confuses 3 of 4 players** (players 1, 2 and 3). They read `(each mutation level, with any bonus: its hits now ignore 1 carapace point...)` as part of the chosen bonus. Player 3 also finds no place in UNITS that shows the effect.
- **Player 1's `march` was refused** because of a dormant Blightling. The text says only `an enemy is in sight`.
- **No balance change.** All 4 runs ended in RETREAT this cycle, but cycle 47 had 3 VICTORY with the same numbers (slice 28 changed text only).

## Tasks

`game/core/src/game.rs` is too large to read at once, so search it first.

### A. Choose for any squad unit (`game/core`)
1. `Action::Mutate` gets an optional target unit id.
   - `mutate <key>` means the active unit, as now.
   - `mutate <key> <id>` means that squad unit. With the active unit's own id, it is the same as `mutate <key>`.
   - Change the parser, `Display` and the error texts for wrong forms.
2. In any squad unit's turn, the legal actions hold the offer of **each squad unit on the map**:
   - First the active unit's choices, written `mutate <key>` as now.
   - Then the other units by id, written `mutate <key> <id>`.
   - Dead, turned and extracted units have no choices.
3. `mutate` applies everything to the target unit: stats, Thick Hide HP, the next offer of a higher level, the events and the action description (`bonus_effect_now`). The descriptions for other units name the unit.
   - It costs 0 AP and does not change the active unit, its AP or the turn order of this round.
   - Steam Heart on a unit that has not acted yet in this round gives the extra AP in that turn.
4. Update every text that says that only the active unit can choose:
   - `choice_note`, for example `Brask can choose in any squad turn (0 AP).`
   - The offer actions in the level-up events. They show the id form (`mutate claw 2`), which is valid in every squad turn.
   - `mutation_offer_text`, used for a rejected `mutate`.
   - `mutation_note`: it names every unit with an open offer, also when the active unit has none.
   - The MUTATION rules in `observe`, and the action help line `mutate = ...`.
5. `march` keeps its current rule for open offers.

### B. Say where the carapace effect comes from (`game/core`)
6. Change `carapace_level_note` to say that this is a level effect and not part of the bonus, for example `(level effect, not the bonus: its hits now ignore 1 carapace point of the apex)`.
7. In UNITS, in both the full and the brief mode, a squad unit whose level ignores carapace shows it next to the mutation clock, for example `level ignores 1 apex carapace`. The value is the smaller of the level and the carapace. Show nothing at level 0 or against an apex without carapace.
8. The `march` refusal says `an enemy is in sight (a dormant one also counts): ...`.

### C. Text mode and render
9. `game/headless/src/main.rs`:
   - Update `INSTRUCTIONS`, the tool descriptions and the batch comment.
   - A batch still stops before a `mutate <key>` after a turn ended by itself.
   - A `mutate <key> <id>` names its unit, so it still runs.
10. `game/render`:
    - The MUTATION OFFER block in `panel.rs` shows one heading for each unit with an offer, with the unit's name. Each line is clickable.
    - The keys Q, W and T keep choosing from the first offer shown.
11. The HUD (`hud.rs`) is the main view of the owner. `Details` is closed at the start. The HUD now shows the buttons of `offered(&self.legal)` below the title `<active unit>: choose a bonus`. With the new legal actions, this gives up to 9 buttons with a wrong title. Change it:
    - Show the buttons of **one** unit at a time, with the name of this unit in the title.
    - At the start of each squad turn, show the offer of the active unit. If it has none, show the first other unit with an offer.
    - A click on a squad card with `+ BONUS` shows the offer of this unit. The click also centers the camera on the unit, as now.
    - After a choice, show the next open offer, if there is one.
    - The three buttons do not cover another HUD part at 1280x720, 1920x1080 and 3024x1800 pixels.
12. The tip `Offer` in `tips.rs` says `Do it in the turn of this unit.` Change it to the new rule. Check the help screen and `game/render/README.md` for the old rule.

The UI goals of the owner still apply: XCOM from the top, the mouse alone is sufficient, few key bindings. Add no new key.

## Acceptance criteria
- The gate passes:
  - `cargo build --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
- Do not run `cargo fmt`.
- Update the tests that search many seeds for a changed text before the first full test run. They do not fail quickly.
- The tool names stay `observe`, `actions`, `act`, `log`.
- **Core tests:**
  - In Ada's turn, `mutate <key> <Brask's id>` gives Brask the bonus. Ada stays active with the same AP.
  - Thick Hide on a unit that is not active raises its HP and max HP at once.
  - Steam Heart before the unit's turn gives the extra AP in that turn, and the turn order of this round does not change.
  - A unit with two reached levels gets the second offer after the first choice.
  - `mutate <key> <own id>` works.
  - A wrong id, an enemy id, a unit without an offer and a key outside the offer are rejected with a clear reason, and the state does not change.
  - Dead, turned and extracted units are not in the legal actions.
  - The same seed and actions give the same state.
- **Text tests:**
  - The MUTATION note names another unit's offer when the active unit has none.
  - The carapace text in UNITS at level 0, at level 1 and above the carapace value.
  - The new `march` refusal with a dormant enemy in sight.
- **Headless tests:**
  - `end_turn; mutate <key> <id>` runs both actions.
  - `end_turn; mutate <key>` keeps its current behaviour.
- **Render tests:**
  - Click the offer line of a unit that is not active in `Details`.
  - With two open offers, the HUD shows 3 buttons, and the title has the name of their unit.
  - A click on the squad card of the other unit changes the title and the buttons. A click on a button gives the bonus to this unit.
  - Each legal `mutate` action is available with the mouse from the HUD, with `Details` closed.
- **Screenshot** at 1920x1080 and 1280x720: the HUD with offers of two or more units. Look at it and report what you see.

## Out of scope
- Balance changes of any kind.
- Changes to mutation levels, bonuses, offer size, offer randomness or the turning rule.
- Choosing a bonus during an enemy turn, or choosing automatically.
- Changes to the hand, discard, `march` or `go` rules, hit chances or the apex.
- Changes to the JSONL log format or the `log` tool.
- New features, research, cards or enemy types.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
