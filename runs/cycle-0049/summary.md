# Cycle 0049

## Build
Passed the gate. Game changed: true.

Slice 29 is done: in any squad unit's turn, the player can now choose a mutation bonus for any squad unit on the map. Build, clippy with `-D warnings` and all workspace tests pass. I did not run `cargo fmt`.

## What changed

**Core**
- `mutate <key> <id>` works next to `mutate <key>`. The active unit's own id means the same as no id.
- The legal actions list the active unit's choices first, then the other units by id. Dead, turned and extracted units have none.
- A choice applies to the target unit at once. The active unit, its AP and this round's turn order do not change.
- The events, UNITS, the MUTATION note, the rejection texts and the rules in `observe` all state the new rule.
- The level-up text now says `(level effect, not the bonus: ...)`, and UNITS shows `level ignores N apex carapace` in the full and the brief mode.
- The `march` refusal says that a dormant enemy also counts.
- The Regrowth text is now correct for a unit that has not acted yet this round.

**Text mode**
- The instructions, tool descriptions and batch comment are updated.
- `mutate <key> <id>` runs after a turn that ended by itself. A later `end_turn` in the same batch still stops, because it was meant for the earlier unit.

**Render**
- The HUD shows one unit's offer at a time, with its name in the title. A click on a `+ BONUS` card switches to that unit.
- `Details` has one heading with clickable lines for each unit with an offer.
- Q, W and T choose from the offer that the HUD shows. If the player selected a unit by its card, `Details` lists that unit first, so both views agree.
- The tip, the help screen and the README have the new rule.

## Tests added
- **Core:** all the listed core and text criteria, plus no `mutate` actions in enemy turns and the Regrowth text.
- **Headless:** batches with and without an id, and the new texts.
- **Render:** offer order, the HUD title and buttons with card clicks at all three window sizes, the reset at a new turn, and clicks in `Details`. The random-game mouse test now reaches every legal `mutate` with `Details` closed.

The balance scripts in the core tests still let each unit choose only in its own turn, so their numbers stay comparable with earlier slices.

## Screenshots
I looked at 1920x1080 and 1280x720 with two and three open offers. The title names the correct unit (Ada; Brask after Ada's choice). The three buttons sit below the squad cards, all text fits, and nothing overlaps. 3024x1800 is covered only by the layout test, not by a screenshot.

Nothing in the step was left out.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 271,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 15,
  "rejected_actions": 10,
  "sessions": 4
}
```

## Next step
Next step: Slice 30: a second enemy, the ranged Spitter, and `aim` that cannot be wasted

See next-steps.md.
