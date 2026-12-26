# Cycle 0046

## Build
Passed the gate. Game changed: true.

Slice 26 is built, parts A, B and C. `cargo build`, `cargo clippy -D warnings` and `cargo test` all pass on the whole workspace. The ranges of `slice11_measurements_rush_and_grow` and `slice15_measurements` are unchanged, and I did not run `cargo fmt`.

**Main finding:** the "squad finds tracks" stop fires very often and cuts most marches short. It was a stop reason in 116 of 167 marches. The old trail near the landing zone counts as newer tracks at almost every step along it. I built the rule as written.

## What changed

**Core**
- **Same code path:** each step and turn end of a `march` runs the same code as `move` and `end_turn`.
- **Result line:** the stop reasons come first, because the window cuts long texts. For example: `March toward (-10, 0) stopped: dormant enemy came into sight: Blightling a [4]. 0 rounds passed. Ada (-1, 0) distance 9, ... Now: Ada, AP 2/3.`
- **Short events:** a march also stops for an enemy that is in sight only for a moment, and for an HP loss that healing hides.
- **Extra stops, not in the step:** an enemy dies (for example in a trap), or an enemy out of sight attacks.
- **Texts:** I updated the parse help and the rules text.

**Headless**
- A batch always stops after a `march`, and `BATCH STOPPED` says so.
- The action list header, `INSTRUCTIONS` and the tool descriptions name `march`.

**Window**
- `March / up to 3 rounds` is next to `Go` or `Move`. It is also on the hex of a squad unit, to gather a split squad.
- The mouse on the entry shows `March: whole squad, up to 3 rounds. ...`.
- A right click still moves only one unit.
- `hex_tip` is unchanged. The help screen and the README are updated.

## Tests added
- **Core:** the new file `march_tests.rs` has 16 tests for all listed cases. The "same rules" test replays marches on 36 real maps as single actions.
- **Headless:** 2 tests, for the walk with its stop reason and for the batch stop. They use `march -12 6`, because `(3, -2)` is rock on seed 1.
- **Render:** 2 tests, for the menu with and without an enemy in sight, and for a march by mouse with its stop reasons.
- I changed old tests only where they list the verbs, the action header or the number of menu entries.

## Screenshots (1280x720)
- **Menu on the unseen hex (5, -4):** `Go / 3 AP 6 steps` is above the marked hex and `March / up to 3 rounds` is below it. `Go: 6 steps, into unseen ground` is under them. The hex stays free.
- **After a march:** the last-events box shows the full stop reason and cuts the rest of the line. The log has all of it.
- **Help screen:** it still fits.

## Measurement (seeds 1 to 20)
One march can have several stop reasons.

| | Rustmoor | Fume Fen | Iron Reach |
|---|---|---|---|
| Marches in total (per run) | 57 (1–5) | 60 (1–7) | 50 (1–5) |
| Round at the end of the run | 1–2 | 1–4 | 1–3 |
| Runs that ended with the apex in sight | 10 | 7 | 7 |
| Runs that ended with another enemy | 10 | 13 | 13 |
| Stop: newer tracks | 40 | 47 | 29 |
| Stop: enemy or apex in sight | 20 | 20 | 20 |
| Stop: apex starts to hunt | 5 | 1 | 9 |
| Marches with HP lost | 0 | 0 | 2 |

No other stop reason occurred, and no march reached the round limit.

## For the next step
- **Tracks:** to make marches longer, stop only for tracks from after the landing, or only for the first track.
- **Blocked target:** a march to a target that the squad knows it cannot reach is accepted and costs a whole round. The step lists this as a stop reason, not as a rejection.

Nothing in the step was left out.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 301,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 14,
  "rejected_actions": 18,
  "sessions": 4
}
```

## Next step
Next step: Slice 27: `march` passes old tracks, `aim` cannot be wasted, discards say why

See next-steps.md.
