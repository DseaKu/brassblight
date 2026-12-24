# Cycle 0029

## Build
Passed the gate. Game changed: true.

Slice 13 is complete: the window mode now has the ship screen, more than one expedition and the mutation choice.

The build, clippy with `-D warnings`, and all tests pass (core 291, headless 59, render 56, sprites 10). I ran the tests for each package, not as one `cargo test --workspace` command. The core and headless tests are not changed.

## What changed
- **Mutation choice:**
  - The panel shows each offered bonus with its key and its full effect.
  - `F1` to `F3` or a click on the line takes the bonus.
  - Each unit with an open offer has a white plus on the map and `+ OFFER` in the unit list.
- **Campaign:**
  - A normal start opens the ship screen.
  - The end of an expedition opens a result screen. One key or click then opens the ship.
  - `R` asks for a second `R`. Any other input only cancels the restart.
- **Ship screen:** It shows all items that the step lists. Actions that are not legal are grey and show the reason.
- **Text rows:** Text now has fixed rows, so the click areas agree with the drawing. The panel shows fewer events when it is full.
- **Actions files:** If the first action is an expedition action, the program does `launch` first. The README has this rule.
- **Core:** I added one small getter, `ExpeditionReport::reason`.
- **Two fixes for the campaign:** A recruit now has the sprite of its place in the squad. The hit text of a turned pilot now includes the lens upgrade.

## Tests
I added render tests for each acceptance criterion. Random walks also check that each legal action has a key or a click, and that the text stays in the panel. The old test in `input.rs` now covers `mutate`.

## Screenshots
I looked at the ship screen, an open mutation offer and the result screen. No text overlaps or leaves the panel. The first offer mark was hard to see, so I changed it to the white plus.

## Limits
- I did not test a real window by hand. The tests use the same click and key functions, but not the Bevy input code.
- `--screenshot` without an actions file now shows the ship, not the map. For the map, use an actions file with the line `launch`.
- On a Mac, `F1` to `F3` can need the `fn` key. The click always works.
- In a very full fight, the panel can cut the last lines of the action list. It then shows how many rows are missing. The random walks did not cause this.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 311,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 13,
  "rejected_actions": 22,
  "sessions": 4
}
```

## Next step
Next step: Slice 14: the black market with new mechs and new pilots, in text mode and window mode

See next-steps.md.
