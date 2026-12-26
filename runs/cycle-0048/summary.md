# Cycle 0048

## Build
Passed the gate. Game changed: true.

Slice 28 is complete: all four parts are in. Build, clippy with `-D warnings`, and all workspace tests pass. I did not run `cargo fmt`.

## Sizes (seed 1, characters)

| `act` result | Before | After |
|---|---|---|
| `end_turn` | 7,273 | 4,637 |
| Rejected action (`attack 99`) | 1,469 | 223 |

## What changed
- **A. Brief state (`game/core/src/game.rs`):** `render_text_compact` now uses a brief mode with short headers, a one-line legend and a short mutation clock, and it leaves out map rows with nothing seen. The warning at blight 15/15 stays in both modes. `observe` keeps its text apart from part D.
- **B. Shorter list and events:**
  - The coordinates sentence is gone from every action and stands once in the list header. The unused `replace` in `radial.rs` is removed.
  - `ALSO_AVAILABLE` is one short line.
  - EVENTS leaves out one event for each RESULT, and the whole section when nothing is left. This also works when the result ends with the OPEN TURN note, and for ship actions. The JSONL log and the `log` tool did not change.
- **C. Short rejection:** when no action was done in an expedition, the result is the error plus one `Nothing changed. Legal now for ...` line. Partial batches and ship rejections work as before. `INSTRUCTIONS` and the tool descriptions say this now.
- **D. Clear lines:**
  - The top level shows `level 3 of 3`.
  - The boiler and Steam Heart texts are new in every copy.
  - The repair line reads, for example, `restore 2 HP (8 -> 10); max HP 10.`
  - `NOTE: no repair: ...` names the nearest awake enemy. It also shows in the render panel, which uses the same notes.

## Tests
- **Brief state:**
  - Only the fixed texts differ from the full mode, and a new expedition is at least 1,500 characters shorter.
  - The blight and mutation clock is correct, and the legend names every glyph on all three planets.
- **`act`:**
  - A result is not repeated under EVENTS, also with the open-turn note, and enemy attacks still show.
  - Rejections are short, name every legal action and change nothing.
  - The result sizes stay under a limit.
- **Lines:** the repair NOTE shows and is absent in the listed cases. I extended existing tests for the level 3 line, the repair line (also with a mechanic) and the partial batch.
- I updated the older tests that checked the changed texts.

## Not done or worth knowing
- There was nothing I could not do.
- An unstable unit (mutation 12 or more) still shows plain `level 3`, because the confusing phrase never appeared there.
- There is no new visible entity, so `assets/manifest.toml` did not change.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 301,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 19,
  "rejected_actions": 18,
  "sessions": 4
}
```

## Next step
Next step: Slice 29: choose a mutation bonus when it appears

See next-steps.md.
